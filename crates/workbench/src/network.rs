//! Clean-room AG7 Evidence-Linked Network Explorer (`R14 MicrobeTrace` adaptation).
//! Enforces strict non-causal distance/similarity interpretation and exact node/edge identity roundtrip.

use crate::{Error, formats, local_file};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    io::{BufRead, BufReader},
    path::Path,
};

const MAX_NETWORK_EDGES: usize = 50_000;

pub const NON_CAUSAL_NOTICE: &str = "Similarity and distance edges represent observed genetic or metadata proximity only; they do not establish direct transmission or causality.";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NetworkNodeView {
    pub node_id: String,
    pub degree: usize,
    pub component_id: usize,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NetworkEdgeRecord {
    pub source_node: String,
    pub target_node: String,
    pub distance: f64,
    pub evidence_id: String,
    pub relation: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NetworkGraphSummary {
    pub graph_name: String,
    pub source_sha256: String,
    pub max_distance_threshold: f64,
    pub total_raw_edges: usize,
    pub filtered_edge_count: usize,
    pub node_count: usize,
    pub component_count: usize,
    pub non_causal_notice: String,
    pub nodes: Vec<NetworkNodeView>,
    pub edges: Vec<NetworkEdgeRecord>,
}

pub fn build_evidence_network(
    path: &Path,
    max_distance: f64,
    graph_name: &str,
) -> Result<NetworkGraphSummary, Error> {
    if !max_distance.is_finite() || max_distance < 0.0 {
        return Err(Error::Invalid(
            "Distance threshold must be finite and non-negative.",
        ));
    }
    let name = if graph_name.trim().is_empty() {
        "evidence-network".to_owned()
    } else {
        graph_name.trim().to_owned()
    };

    let (source_sha256, _) = formats::hash_regular_file(path)?;
    let f = local_file::open_regular(path)?;
    let mut reader = BufReader::new(f);

    let mut header = String::new();
    if reader.read_line(&mut header)? == 0 {
        return Err(Error::Invalid("Empty network CSV/TSV file."));
    }
    let delim = if header.contains('\t') && !header.contains(',') {
        '\t'
    } else {
        ','
    };
    let cols: Vec<String> = header
        .trim_end_matches(&['\r', '\n'][..])
        .split(delim)
        .map(|c| c.trim().trim_matches('"').to_ascii_lowercase())
        .collect();

    let src_idx = cols
        .iter()
        .position(|c| matches!(c.as_str(), "source" | "node1" | "from" | "id1"))
        .ok_or(Error::Invalid("Network header missing `source` column."))?;
    let dst_idx = cols
        .iter()
        .position(|c| matches!(c.as_str(), "target" | "node2" | "to" | "id2"))
        .ok_or(Error::Invalid("Network header missing `target` column."))?;
    let dist_idx = cols
        .iter()
        .position(|c| matches!(c.as_str(), "distance" | "dist" | "weight"))
        .ok_or(Error::Invalid("Network header missing `distance` column."))?;
    let evid_idx = cols
        .iter()
        .position(|c| matches!(c.as_str(), "evidence_id" | "evidence" | "provenance"));
    let rel_idx = cols
        .iter()
        .position(|c| matches!(c.as_str(), "relation" | "edge_type" | "type"));

    let mut raw_edges = Vec::new();
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let s = line.trim();
        if s.is_empty() {
            continue;
        }
        if raw_edges.len() >= MAX_NETWORK_EDGES {
            return Err(Error::Invalid(
                "Network edge file exceeds bounded limit of 50,000 edges.",
            ));
        }
        let parts: Vec<&str> = s.split(delim).map(|v| v.trim().trim_matches('"')).collect();
        if parts.len() <= src_idx.max(dst_idx).max(dist_idx) {
            return Err(Error::Invalid("Malformed row in network edge table."));
        }
        let src = parts[src_idx];
        let dst = parts[dst_idx];
        if src.is_empty() || dst.is_empty() {
            return Err(Error::Invalid("Network edge node IDs must not be empty."));
        }
        let dist: f64 = parts[dist_idx]
            .parse()
            .map_err(|_| Error::Invalid("Invalid numeric distance in network edge row."))?;
        if !dist.is_finite() || dist < 0.0 {
            return Err(Error::Invalid(
                "Network distance must be finite and non-negative.",
            ));
        }
        let evidence_id = evid_idx
            .and_then(|i| parts.get(i))
            .map(|v| (*v).to_owned())
            .unwrap_or_default();
        let relation = rel_idx
            .and_then(|i| parts.get(i))
            .filter(|v| !v.is_empty())
            .map(|v| (*v).to_owned())
            .unwrap_or_else(|| "genetic_distance".to_owned());
        raw_edges.push(NetworkEdgeRecord {
            source_node: src.to_owned(),
            target_node: dst.to_owned(),
            distance: dist,
            evidence_id,
            relation,
        });
    }

    if raw_edges.is_empty() {
        return Err(Error::Invalid("Network file contained zero edge rows."));
    }

    let total_raw_edges = raw_edges.len();
    let filtered: Vec<NetworkEdgeRecord> = raw_edges
        .into_iter()
        .filter(|e| e.distance <= max_distance)
        .collect();

    let mut node_names: BTreeSet<String> = BTreeSet::new();
    let mut adj: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for e in &filtered {
        node_names.insert(e.source_node.clone());
        node_names.insert(e.target_node.clone());
        adj.entry(e.source_node.clone())
            .or_default()
            .push(e.target_node.clone());
        adj.entry(e.target_node.clone())
            .or_default()
            .push(e.source_node.clone());
    }

    let mut comp_map: HashMap<String, usize> = HashMap::new();
    let mut next_comp = 0usize;
    for node in &node_names {
        if comp_map.contains_key(node) {
            continue;
        }
        let mut q = VecDeque::new();
        q.push_back(node.clone());
        comp_map.insert(node.clone(), next_comp);
        while let Some(cur) = q.pop_front() {
            if let Some(nbrs) = adj.get(&cur) {
                for nxt in nbrs {
                    if !comp_map.contains_key(nxt) {
                        comp_map.insert(nxt.clone(), next_comp);
                        q.push_back(nxt.clone());
                    }
                }
            }
        }
        next_comp += 1;
    }

    let total_nodes = node_names.len().max(1);
    let nodes: Vec<NetworkNodeView> = node_names
        .iter()
        .enumerate()
        .map(|(idx, nid)| {
            let angle = (idx as f64 / total_nodes as f64) * std::f64::consts::TAU;
            let radius = 135.0;
            NetworkNodeView {
                node_id: nid.clone(),
                degree: adj.get(nid).map(|v| v.len()).unwrap_or(0),
                component_id: comp_map.get(nid).copied().unwrap_or(0),
                x: 380.0 + radius * angle.cos(),
                y: 190.0 + radius * angle.sin(),
            }
        })
        .collect();

    Ok(NetworkGraphSummary {
        graph_name: name,
        source_sha256,
        max_distance_threshold: max_distance,
        total_raw_edges,
        filtered_edge_count: filtered.len(),
        node_count: node_names.len(),
        component_count: next_comp,
        non_causal_notice: NON_CAUSAL_NOTICE.to_owned(),
        nodes,
        edges: filtered,
    })
}

pub fn format_network_csv(edges: &[NetworkEdgeRecord]) -> String {
    let mut out = String::from("source,target,distance,evidence_id,relation\n");
    for e in edges {
        out.push_str(&format!(
            "{},{},{},{},{}\n",
            e.source_node, e.target_node, e.distance, e.evidence_id, e.relation
        ));
    }
    out
}
