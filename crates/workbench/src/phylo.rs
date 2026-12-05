//! Clean-room AG7 Phylogenetic Tree Explorer (`R10 forester` Newick + PhyloXML adaptation).
//! Authored from published Newick/PhyloXML syntax specifications without copying GPL-3.0 code.

use crate::{Error, formats, local_file};
use serde::{Deserialize, Serialize};
use std::path::Path;

const MAX_NODES: usize = 25_000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PhyloNodeView {
    pub node_id: usize,
    pub parent_id: Option<usize>,
    pub label: String,
    pub branch_length: Option<f64>,
    pub confidence: Option<f64>,
    pub depth: usize,
    pub is_leaf: bool,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PhyloEdgeView {
    pub parent_id: usize,
    pub child_id: usize,
    pub branch_length: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PhyloTreeInspection {
    pub format: String,
    pub source_sha256: String,
    pub node_count: usize,
    pub leaf_count: usize,
    pub max_depth: usize,
    pub total_branch_length: f64,
    pub nodes: Vec<PhyloNodeView>,
    pub edges: Vec<PhyloEdgeView>,
    pub canonical_newick: String,
    pub canonical_phyloxml: String,
}

#[derive(Clone, Debug)]
struct NodeRec {
    label: String,
    branch_length: Option<f64>,
    confidence: Option<f64>,
    children: Vec<NodeRec>,
}

fn parse_newick(raw: &str) -> Result<NodeRec, Error> {
    let body = raw.trim().strip_suffix(';').unwrap_or(raw.trim()).trim();
    if body.is_empty() {
        return Err(Error::Invalid("Empty Newick tree."));
    }
    let bytes = body.as_bytes();
    let mut pos = 0usize;

    fn skip_ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && b[*i].is_ascii_whitespace() {
            *i += 1;
        }
    }

    fn parse_sub(b: &[u8], i: &mut usize, count: &mut usize) -> Result<NodeRec, Error> {
        skip_ws(b, i);
        *count += 1;
        if *count > MAX_NODES {
            return Err(Error::Invalid("Tree exceeds maximum supported node limit."));
        }
        let mut children = Vec::new();
        if *i < b.len() && b[*i] == b'(' {
            *i += 1;
            loop {
                children.push(parse_sub(b, i, count)?);
                skip_ws(b, i);
                if *i < b.len() && b[*i] == b',' {
                    *i += 1;
                } else {
                    break;
                }
            }
            if *i >= b.len() || b[*i] != b')' {
                return Err(Error::Invalid("Unbalanced parentheses in Newick tree."));
            }
            *i += 1;
        }
        skip_ws(b, i);
        let start = *i;
        while *i < b.len() && !matches!(b[*i], b':' | b',' | b')' | b';') {
            *i += 1;
        }
        let label = std::str::from_utf8(&b[start..*i])
            .unwrap_or("")
            .trim()
            .trim_matches('\'')
            .trim_matches('"')
            .to_owned();
        let mut branch_length = None;
        if *i < b.len() && b[*i] == b':' {
            *i += 1;
            let num_start = *i;
            while *i < b.len() && !matches!(b[*i], b',' | b')' | b';') {
                *i += 1;
            }
            let num_txt = std::str::from_utf8(&b[num_start..*i]).unwrap_or("").trim();
            if !num_txt.is_empty() {
                let v: f64 = num_txt
                    .parse()
                    .map_err(|_| Error::Invalid("Invalid branch length in Newick tree."))?;
                if !v.is_finite() || v < 0.0 {
                    return Err(Error::Invalid(
                        "Branch length must be finite and non-negative.",
                    ));
                }
                branch_length = Some(v);
            }
        }
        let confidence = if !children.is_empty() {
            label.parse::<f64>().ok()
        } else {
            None
        };
        Ok(NodeRec {
            label,
            branch_length,
            confidence,
            children,
        })
    }

    let mut count = 0usize;
    let root = parse_sub(bytes, &mut pos, &mut count)?;
    skip_ws(bytes, &mut pos);
    if pos != bytes.len() {
        return Err(Error::Invalid("Trailing characters after Newick root."));
    }
    Ok(root)
}

fn unescape_xml(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn parse_phyloxml(raw: &str) -> Result<NodeRec, Error> {
    let mut stack: Vec<NodeRec> = Vec::new();
    let mut finished_roots: Vec<NodeRec> = Vec::new();
    let mut total_nodes = 0usize;
    let mut rest = raw;

    while let Some(lt) = rest.find('<') {
        let text = rest[..lt].trim();
        let after_lt = &rest[lt + 1..];
        let gt = after_lt
            .find('>')
            .ok_or(Error::Invalid("Malformed PhyloXML tag."))?;
        let tag_raw = after_lt[..gt].trim();
        rest = &after_lt[gt + 1..];

        if tag_raw.starts_with('?') || tag_raw.starts_with('!') {
            continue;
        }
        if tag_raw == "clade" || tag_raw.starts_with("clade ") {
            total_nodes += 1;
            if total_nodes > MAX_NODES {
                return Err(Error::Invalid("PhyloXML tree exceeds maximum node limit."));
            }
            let self_closing = tag_raw.ends_with('/');
            let rec = NodeRec {
                label: String::new(),
                branch_length: None,
                confidence: None,
                children: Vec::new(),
            };
            if self_closing {
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(rec);
                } else {
                    finished_roots.push(rec);
                }
            } else {
                stack.push(rec);
            }
        } else if tag_raw == "/clade" {
            let done = stack
                .pop()
                .ok_or(Error::Invalid("Unbalanced </clade> in PhyloXML."))?;
            if let Some(parent) = stack.last_mut() {
                parent.children.push(done);
            } else {
                finished_roots.push(done);
            }
        } else if let Some(top) = stack.last_mut() {
            if tag_raw == "/name" || tag_raw == "/scientific_name" {
                if top.label.is_empty() && !text.is_empty() {
                    top.label = unescape_xml(text);
                }
            } else if tag_raw == "/branch_length" && !text.is_empty() {
                let v: f64 = text
                    .parse()
                    .map_err(|_| Error::Invalid("Invalid <branch_length> in PhyloXML."))?;
                if !v.is_finite() || v < 0.0 {
                    return Err(Error::Invalid(
                        "PhyloXML branch_length must be non-negative.",
                    ));
                }
                top.branch_length = Some(v);
            } else if tag_raw == "/confidence"
                && top.confidence.is_none()
                && !text.is_empty()
                && let Ok(v) = text.parse::<f64>()
            {
                top.confidence = Some(v);
            }
        }
    }

    if !stack.is_empty() || finished_roots.is_empty() {
        return Err(Error::Invalid("Invalid or empty PhyloXML phylogeny."));
    }
    Ok(finished_roots.remove(0))
}

fn write_newick(node: &NodeRec, out: &mut String) {
    if !node.children.is_empty() {
        out.push('(');
        for (idx, child) in node.children.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            write_newick(child, out);
        }
        out.push(')');
    }
    if !node.label.is_empty() {
        let safe = node.label.replace([',', ':', '(', ')', ';'], "_");
        out.push_str(&safe);
    }
    if let Some(len) = node.branch_length {
        out.push(':');
        out.push_str(&format!("{len:.9}"));
    }
}

fn write_phyloxml(node: &NodeRec, out: &mut String, indent: usize) {
    let pad = " ".repeat(indent);
    out.push_str(&format!("{pad}<clade>\n"));
    if !node.label.is_empty() {
        out.push_str(&format!(
            "{pad}  <name>{}</name>\n",
            escape_xml(&node.label)
        ));
    }
    if let Some(len) = node.branch_length {
        out.push_str(&format!("{pad}  <branch_length>{len:.9}</branch_length>\n"));
    }
    if let Some(conf) = node.confidence {
        out.push_str(&format!(
            "{pad}  <confidence type=\"support\">{conf:.4}</confidence>\n"
        ));
    }
    for child in &node.children {
        write_phyloxml(child, out, indent + 2);
    }
    out.push_str(&format!("{pad}</clade>\n"));
}

fn build_inspection(root: &NodeRec, fmt: &str, source_sha256: String) -> PhyloTreeInspection {
    let mut nodes: Vec<PhyloNodeView> = Vec::new();
    let mut edges: Vec<PhyloEdgeView> = Vec::new();

    fn assign_preorder(
        n: &NodeRec,
        parent_id: Option<usize>,
        depth: usize,
        nodes: &mut Vec<PhyloNodeView>,
        edges: &mut Vec<PhyloEdgeView>,
    ) -> usize {
        let id = nodes.len();
        nodes.push(PhyloNodeView {
            node_id: id,
            parent_id,
            label: n.label.clone(),
            branch_length: n.branch_length,
            confidence: n.confidence,
            depth,
            is_leaf: n.children.is_empty(),
            x: 0.0,
            y: 0.0,
        });
        if let Some(pid) = parent_id {
            edges.push(PhyloEdgeView {
                parent_id: pid,
                child_id: id,
                branch_length: n.branch_length,
            });
        }
        for c in &n.children {
            assign_preorder(c, Some(id), depth + 1, nodes, edges);
        }
        id
    }

    assign_preorder(root, None, 0, &mut nodes, &mut edges);

    let max_depth = nodes.iter().map(|n| n.depth).max().unwrap_or(0).max(1);
    let leaf_ids: Vec<usize> = nodes
        .iter()
        .filter(|n| n.is_leaf)
        .map(|n| n.node_id)
        .collect();
    let leaf_count = leaf_ids.len().max(1);

    for (slot, nid) in leaf_ids.iter().enumerate() {
        let y = 24.0 + (slot as f64 / (leaf_count.saturating_sub(1).max(1) as f64)) * 332.0;
        nodes[*nid].y = y;
    }

    // Internal node y = average of children's y (reverse preorder order)
    for id in (0..nodes.len()).rev() {
        nodes[id].x = 40.0 + (nodes[id].depth as f64 / max_depth as f64) * 560.0;
        let child_ys: Vec<f64> = edges
            .iter()
            .filter(|e| e.parent_id == id)
            .map(|e| nodes[e.child_id].y)
            .collect();
        if !child_ys.is_empty() {
            nodes[id].y = child_ys.iter().sum::<f64>() / child_ys.len() as f64;
        }
    }

    let total_branch_length: f64 = nodes.iter().filter_map(|n| n.branch_length).sum();
    let mut canonical_newick = String::new();
    write_newick(root, &mut canonical_newick);
    canonical_newick.push(';');

    let mut canonical_phyloxml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<phyloxml xmlns=\"http://www.phyloxml.org\">\n<phylogeny rooted=\"true\">\n",
    );
    write_phyloxml(root, &mut canonical_phyloxml, 2);
    canonical_phyloxml.push_str("</phylogeny>\n</phyloxml>\n");

    PhyloTreeInspection {
        format: fmt.to_owned(),
        source_sha256,
        node_count: nodes.len(),
        leaf_count: leaf_ids.len(),
        max_depth: nodes.iter().map(|n| n.depth).max().unwrap_or(0),
        total_branch_length,
        nodes,
        edges,
        canonical_newick,
        canonical_phyloxml,
    }
}

pub fn inspect_tree_str(
    raw: &str,
    format_hint: Option<&str>,
) -> Result<PhyloTreeInspection, Error> {
    let trimmed = raw.trim();
    let is_xml = matches!(format_hint, Some("phyloxml"))
        || (format_hint.is_none() && (trimmed.starts_with('<') || trimmed.contains("<phylogeny")));
    let root = if is_xml {
        parse_phyloxml(trimmed)?
    } else {
        parse_newick(trimmed)?
    };
    let fmt = if is_xml { "phyloxml" } else { "newick" };
    Ok(build_inspection(&root, fmt, formats::sha256_str(raw)))
}

pub fn inspect_tree_file(path: &Path) -> Result<PhyloTreeInspection, Error> {
    let (sha, _) = formats::hash_regular_file(path)?;
    let raw = std::io::read_to_string(local_file::open_regular(path)?)?;
    let hint = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .and_then(|e| {
            if e == "xml" || e == "phyloxml" {
                Some("phyloxml")
            } else if matches!(e.as_str(), "nwk" | "newick" | "treefile") {
                Some("newick")
            } else {
                None
            }
        });
    let mut res = inspect_tree_str(&raw, hint)?;
    res.source_sha256 = sha;
    Ok(res)
}
