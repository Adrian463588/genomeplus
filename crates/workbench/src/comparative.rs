//! Clean-room AG6 Comparative Genomics (`R12 orthosnap` single-copy subgroup pruning
//! + `R13 orthofisher` HMMER tblout importer & sequence SHA provenance).

use crate::{Error, formats, local_file, process_util};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    io::{BufRead, BufReader},
    path::Path,
    time::Duration,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct HmmerCapability {
    pub available: bool,
    pub runtime: String,
    pub binary_path: Option<String>,
    pub version: Option<String>,
    pub prerequisite_note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OrthologMemberRecord {
    pub taxon: String,
    pub gene_id: String,
    pub full_label: String,
    pub sequence_sha256: String,
    pub seq_len: usize,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OrthologSubgroupSummary {
    pub subgroup_code: String,
    pub taxa_count: usize,
    pub support: Option<f64>,
    pub members: Vec<OrthologMemberRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OrthosnapRunResult {
    pub source_tree_sha256: String,
    pub source_fasta_sha256: String,
    pub delimiter: String,
    pub tree_leaf_count: usize,
    pub distinct_taxa_in_tree: usize,
    pub min_occupancy: usize,
    pub support_threshold: f64,
    pub subgroups: Vec<OrthologSubgroupSummary>,
    pub paralog_ambiguous_leaves: Vec<OrthologMemberRecord>,
    pub paralog_ambiguity_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OrthofisherHit {
    pub target_name: String,
    pub query_hmm: String,
    pub evalue: f64,
    pub bitscore: f64,
    pub sequence_sha256: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OrthofisherImportResult {
    pub tblout_sha256: String,
    pub fasta_sha256: String,
    pub max_evalue: f64,
    pub min_bitscore: f64,
    pub total_raw_hits: usize,
    pub passed_hits: usize,
    pub status_summary: String,
    pub hits: Vec<OrthofisherHit>,
}

#[derive(Clone, Debug)]
struct NewickNode {
    label: Option<String>,
    support: Option<f64>,
    children: Vec<NewickNode>,
}

fn parse_newick_tree(raw: &str) -> Result<NewickNode, Error> {
    let s = raw.trim();
    let body = s.strip_suffix(';').unwrap_or(s).trim();
    if body.is_empty() {
        return Err(Error::Invalid("Empty Newick tree."));
    }
    let bytes = body.as_bytes();
    let mut pos = 0usize;

    fn skip_ws(b: &[u8], p: &mut usize) {
        while *p < b.len() && b[*p].is_ascii_whitespace() {
            *p += 1;
        }
    }

    fn read_token(b: &[u8], p: &mut usize) -> String {
        skip_ws(b, p);
        let start = *p;
        while *p < b.len() && !matches!(b[*p], b',' | b')' | b':' | b'(' | b';') {
            *p += 1;
        }
        String::from_utf8_lossy(&b[start..*p]).trim().to_owned()
    }

    fn read_branch_len(b: &[u8], p: &mut usize) -> Result<(), Error> {
        skip_ws(b, p);
        if *p < b.len() && b[*p] == b':' {
            *p += 1;
            let val = read_token(b, p);
            if val.is_empty() || val.parse::<f64>().is_err() {
                return Err(Error::Invalid("Malformed Newick branch length."));
            }
        }
        Ok(())
    }

    fn parse_subtree(b: &[u8], p: &mut usize, depth: usize) -> Result<NewickNode, Error> {
        if depth > 2048 {
            return Err(Error::Invalid("Newick tree exceeds maximum nesting depth."));
        }
        skip_ws(b, p);
        if *p < b.len() && b[*p] == b'(' {
            *p += 1;
            let mut children = Vec::new();
            loop {
                children.push(parse_subtree(b, p, depth + 1)?);
                skip_ws(b, p);
                if *p < b.len() && b[*p] == b',' {
                    *p += 1;
                } else {
                    break;
                }
            }
            if *p >= b.len() || b[*p] != b')' {
                return Err(Error::Invalid("Unclosed '(' in Newick tree."));
            }
            *p += 1;
            let lbl = read_token(b, p);
            let support = if lbl.is_empty() {
                None
            } else {
                lbl.parse::<f64>().ok()
            };
            read_branch_len(b, p)?;
            Ok(NewickNode {
                label: (!lbl.is_empty()).then_some(lbl),
                support,
                children,
            })
        } else {
            let lbl = read_token(b, p);
            if lbl.is_empty() {
                return Err(Error::Invalid("Missing leaf label in Newick tree."));
            }
            read_branch_len(b, p)?;
            Ok(NewickNode {
                label: Some(lbl),
                support: None,
                children: Vec::new(),
            })
        }
    }

    let root = parse_subtree(bytes, &mut pos, 0)?;
    skip_ws(bytes, &mut pos);
    if pos != bytes.len() {
        return Err(Error::Invalid("Trailing characters after Newick root."));
    }
    Ok(root)
}

type FastaHashMap = HashMap<String, (String, usize)>;

fn read_fasta_hashes(path: &Path) -> Result<(String, FastaHashMap), Error> {
    let (sha_file, _) = formats::hash_regular_file(path)?;
    let f = local_file::open_regular(path)?;
    let mut reader = BufReader::new(f);
    let mut map: FastaHashMap = HashMap::new();
    let mut line = String::new();
    let mut cur_id: Option<String> = None;
    let mut seq_buf = String::new();

    let flush =
        |id_opt: Option<String>, seq: &mut String, out: &mut HashMap<String, (String, usize)>| {
            if let Some(id) = id_opt {
                let clean = seq.trim().to_ascii_uppercase();
                let mut hasher = Sha256::new();
                hasher.update(clean.as_bytes());
                let hex = format!("{:x}", hasher.finalize());
                out.insert(id, (hex, clean.len()));
                seq.clear();
            }
        };

    while reader.read_line(&mut line)? > 0 {
        let s = line.trim();
        if let Some(hdr) = s.strip_prefix('>') {
            flush(cur_id.take(), &mut seq_buf, &mut map);
            let id = hdr.split_whitespace().next().unwrap_or("").to_owned();
            if !id.is_empty() {
                cur_id = Some(id);
            }
        } else if !s.is_empty() && cur_id.is_some() {
            seq_buf.push_str(s);
        }
        line.clear();
    }
    flush(cur_id.take(), &mut seq_buf, &mut map);
    if map.is_empty() {
        return Err(Error::Invalid("FASTA contains zero sequences."));
    }
    Ok((sha_file, map))
}

fn collect_leaves<'a>(node: &'a NewickNode, out: &mut Vec<&'a str>) {
    if node.children.is_empty() {
        if let Some(l) = &node.label {
            out.push(l.as_str());
        }
    } else {
        for ch in &node.children {
            collect_leaves(ch, out);
        }
    }
}

/// Clean-room `orthosnap`-style single-copy subgroup pruning over Newick gene trees and FASTA sequences.
pub fn extract_ortholog_subgroups(
    tree_path: &Path,
    fasta_path: &Path,
    delimiter: &str,
    min_occupancy: usize,
    support_threshold: f64,
) -> Result<OrthosnapRunResult, Error> {
    if delimiter.trim().is_empty() {
        return Err(Error::Invalid("Taxon/gene delimiter must not be empty."));
    }
    let delim = delimiter.trim();
    let (tree_sha, _) = formats::hash_regular_file(tree_path)?;
    let tree_text = std::io::read_to_string(local_file::open_regular(tree_path)?)?;
    let root = parse_newick_tree(&tree_text)?;
    let (fasta_sha, seq_map) = read_fasta_hashes(fasta_path)?;

    let mut all_leaves = Vec::new();
    collect_leaves(&root, &mut all_leaves);
    if all_leaves.is_empty() {
        return Err(Error::Invalid("Newick tree has zero leaf tips."));
    }

    let split_leaf = |lbl: &str| -> Result<(String, String), Error> {
        let (tx, gn) = lbl.split_once(delim).ok_or(Error::Invalid(
            "Leaf label missing configured taxon delimiter.",
        ))?;
        Ok((tx.to_owned(), gn.to_owned()))
    };

    let mut distinct_taxa = BTreeSet::new();
    for l in &all_leaves {
        let (tx, _) = split_leaf(l)?;
        distinct_taxa.insert(tx);
    }

    let occ = min_occupancy.max(2);
    let mut subgroups: Vec<OrthologSubgroupSummary> = Vec::new();
    let mut assigned_leaves: HashSet<String> = HashSet::new();

    fn walk_prune(
        node: &NewickNode,
        delim: &str,
        occ: usize,
        support_thresh: f64,
        seq_map: &HashMap<String, (String, usize)>,
        subgroups: &mut Vec<OrthologSubgroupSummary>,
        assigned: &mut HashSet<String>,
    ) -> Result<(), Error> {
        let mut leaves = Vec::new();
        collect_leaves(node, &mut leaves);
        let mut taxa_seen = HashSet::new();
        let mut single_copy = true;
        for &l in &leaves {
            let (tx, _) = l.split_once(delim).ok_or(Error::Invalid(
                "Leaf label missing configured taxon delimiter.",
            ))?;
            if !taxa_seen.insert(tx) {
                single_copy = false;
                break;
            }
        }
        let support_ok = node.support.is_none_or(|s| s >= support_thresh);
        if single_copy && taxa_seen.len() >= occ && support_ok {
            let idx = subgroups.len();
            let mut members = Vec::with_capacity(leaves.len());
            for &l in &leaves {
                let (tx, gn) = l.split_once(delim).unwrap_or((l, l));
                let (sha, len) = seq_map
                    .get(l)
                    .cloned()
                    .unwrap_or_else(|| (String::new(), 0));
                assigned.insert(l.to_owned());
                members.push(OrthologMemberRecord {
                    taxon: tx.to_owned(),
                    gene_id: gn.to_owned(),
                    full_label: l.to_owned(),
                    sequence_sha256: sha,
                    seq_len: len,
                    status: "single_copy".into(),
                });
            }
            subgroups.push(OrthologSubgroupSummary {
                subgroup_code: format!("orthosnap.{idx}"),
                taxa_count: taxa_seen.len(),
                support: node.support,
                members,
            });
            return Ok(());
        }
        for ch in &node.children {
            walk_prune(ch, delim, occ, support_thresh, seq_map, subgroups, assigned)?;
        }
        Ok(())
    }

    walk_prune(
        &root,
        delim,
        occ,
        support_threshold,
        &seq_map,
        &mut subgroups,
        &mut assigned_leaves,
    )?;

    // Explicitly surface multi-copy / orphan unassigned leaves as paralog_ambiguous or pruned
    let mut paralog_ambiguous = Vec::new();
    let mut taxon_leaf_counts: HashMap<String, usize> = HashMap::new();
    for &l in &all_leaves {
        let (tx, _) = split_leaf(l)?;
        *taxon_leaf_counts.entry(tx).or_insert(0) += 1;
    }
    for &l in &all_leaves {
        if !assigned_leaves.contains(l) {
            let (tx, gn) = split_leaf(l)?;
            let is_paralog = taxon_leaf_counts.get(&tx).copied().unwrap_or(0) > 1;
            let (sha, len) = seq_map
                .get(l)
                .cloned()
                .unwrap_or_else(|| (String::new(), 0));
            paralog_ambiguous.push(OrthologMemberRecord {
                taxon: tx,
                gene_id: gn,
                full_label: l.to_owned(),
                sequence_sha256: sha,
                seq_len: len,
                status: if is_paralog {
                    "paralog_ambiguous".into()
                } else {
                    "pruned".into()
                },
            });
        }
    }

    let paralog_ambiguity_count = paralog_ambiguous
        .iter()
        .filter(|m| m.status == "paralog_ambiguous")
        .count();

    Ok(OrthosnapRunResult {
        source_tree_sha256: tree_sha,
        source_fasta_sha256: fasta_sha,
        delimiter: delim.to_owned(),
        tree_leaf_count: all_leaves.len(),
        distinct_taxa_in_tree: distinct_taxa.len(),
        min_occupancy: occ,
        support_threshold,
        subgroups,
        paralog_ambiguous_leaves: paralog_ambiguous,
        paralog_ambiguity_count,
    })
}

/// Parses HMMER `--tblout` hits (`target`, `query`, `evalue`, `bitscore`), joins sequence SHA-256 hashes,
/// and classifies copy status (`single_copy` / `multi_copy` / `below_threshold`).
pub fn import_orthofisher_hits(
    tblout_path: &Path,
    fasta_path: &Path,
    max_evalue: f64,
    min_bitscore: f64,
) -> Result<OrthofisherImportResult, Error> {
    let (tblout_sha256, _) = formats::hash_regular_file(tblout_path)?;
    let (fasta_sha256, seq_map) = read_fasta_hashes(fasta_path)?;
    let f = local_file::open_regular(tblout_path)?;
    let mut reader = BufReader::new(f);
    let mut line = String::new();
    let mut raw_hits: Vec<(String, String, f64, f64)> = Vec::new();
    let mut hmm_counts: BTreeMap<String, usize> = BTreeMap::new();

    while reader.read_line(&mut line)? > 0 {
        let s = line.trim();
        if s.is_empty() || s.starts_with('#') {
            line.clear();
            continue;
        }
        let cols: Vec<&str> = s.split_whitespace().collect();
        if cols.len() < 6 {
            return Err(Error::Invalid(
                "Malformed HMMER tblout line (< 6 whitespace fields).",
            ));
        }
        let target = cols[0].to_owned();
        let query = cols[2].to_owned();
        let evalue: f64 = cols[4]
            .parse()
            .map_err(|_| Error::Invalid("Malformed E-value in HMMER tblout."))?;
        let bitscore: f64 = cols[5]
            .parse()
            .map_err(|_| Error::Invalid("Malformed bitscore in HMMER tblout."))?;
        if evalue <= max_evalue && bitscore >= min_bitscore {
            *hmm_counts.entry(query.clone()).or_insert(0) += 1;
        }
        raw_hits.push((target, query, evalue, bitscore));
        line.clear();
    }

    if raw_hits.is_empty() {
        return Err(Error::Invalid(
            "HMMER tblout file contained zero alignment rows.",
        ));
    }

    let mut passed_hits = 0usize;
    let hits: Vec<OrthofisherHit> = raw_hits
        .iter()
        .map(|(target, query, evalue, bitscore)| {
            let pass = *evalue <= max_evalue && *bitscore >= min_bitscore;
            let status = if !pass {
                "below_threshold".into()
            } else {
                passed_hits += 1;
                if hmm_counts.get(query).copied().unwrap_or(0) > 1 {
                    "paralog_ambiguous".into()
                } else {
                    "single_copy".into()
                }
            };
            let seq_sha = seq_map
                .get(target)
                .map(|(s, _)| s.clone())
                .unwrap_or_default();
            OrthofisherHit {
                target_name: target.clone(),
                query_hmm: query.clone(),
                evalue: *evalue,
                bitscore: *bitscore,
                sequence_sha256: seq_sha,
                status,
            }
        })
        .collect();

    let sc_hmm = hmm_counts.values().filter(|&&c| c == 1).count();
    let mc_hmm = hmm_counts.values().filter(|&&c| c > 1).count();
    let status_summary = format!(
        "{sc_hmm} single-copy HMM(s), {mc_hmm} multi-copy HMM(s) passing E<={max_evalue:.1e} & bitscore>={min_bitscore:.1}"
    );

    Ok(OrthofisherImportResult {
        tblout_sha256,
        fasta_sha256,
        max_evalue,
        min_bitscore,
        total_raw_hits: raw_hits.len(),
        passed_hits,
        status_summary,
        hits,
    })
}

/// Probes optional HMMER (`hmmsearch`) on native PATH or WSL2.
pub fn detect_hmmer() -> HmmerCapability {
    for candidate in ["hmmsearch.exe", "hmmsearch"] {
        let mut cmd = process_util::hidden_command(candidate);
        cmd.arg("-h");
        if let Ok(out) =
            process_util::run_output_with_timeout(&mut cmd, Duration::from_secs(5), 64 * 1024)
            && out.status.success()
        {
            let first = String::from_utf8_lossy(&out.stdout)
                .lines()
                .find(|l| l.contains("HMMER"))
                .map(|l| l.trim().to_owned());
            return HmmerCapability {
                available: true,
                runtime: "native".into(),
                binary_path: Some(candidate.into()),
                version: first,
                prerequisite_note: "Detected native HMMER hmmsearch binary.".into(),
            };
        }
    }
    if process_util::wsl_is_available() {
        let mut cmd = process_util::hidden_command(process_util::wsl_executable());
        cmd.args(["-e", "which", "hmmsearch"]);
        if let Ok(out) =
            process_util::run_output_with_timeout(&mut cmd, Duration::from_secs(10), 64 * 1024)
            && out.status.success()
        {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            if !p.is_empty() {
                return HmmerCapability {
                    available: true,
                    runtime: "wsl".into(),
                    binary_path: Some(p),
                    version: None,
                    prerequisite_note: "Detected hmmsearch via WSL2 Linux runtime.".into(),
                };
            }
        }
    }
    HmmerCapability {
        available: false,
        runtime: "unavailable".into(),
        binary_path: None,
        version: None,
        prerequisite_note: "HMMER (hmmsearch) is not installed; import pre-computed --tblout files directly or install hmmer via bioconda in WSL2.".into(),
    }
}
