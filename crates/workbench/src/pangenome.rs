//! Bounded GFA v1.0 pangenome variation graph parser and layered DAG layout engine.
use crate::{Error, formats, local_file};
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    io::{BufRead, BufReader, Read},
    path::Path,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GfaSegment {
    pub id: String,
    pub length: usize,
    pub sequence_preview: String,
    pub in_degree: usize,
    pub out_degree: usize,
    pub is_bubble_junction: bool,
    pub layer: usize,
    pub lane: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GfaLink {
    pub from_id: String,
    pub from_orient: String,
    pub to_id: String,
    pub to_orient: String,
    pub overlap: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GfaPath {
    pub name: String,
    pub segments: Vec<String>,
    pub total_bases: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PangenomeGraphResult {
    pub input_sha256: String,
    pub version: Option<String>,
    pub segment_count: usize,
    pub total_bases: usize,
    pub link_count: usize,
    pub path_count: usize,
    pub bubble_junction_count: usize,
    pub has_cycles: bool,
    pub segments: Vec<GfaSegment>,
    pub links: Vec<GfaLink>,
    pub paths: Vec<GfaPath>,
    pub limitations: Vec<String>,
}

pub fn inspect_gfa(path: &Path) -> Result<PangenomeGraphResult, Error> {
    let (sha256, _) = formats::hash_regular_file(path)?;
    let mut file = local_file::open_regular(path)?;
    let mut magic = [0u8; 2];
    let n = file.read(&mut magic)?;
    drop(file);
    let file = local_file::open_regular(path)?;
    let reader: Box<dyn BufRead> = if n == 2 && magic == [0x1f, 0x8b] {
        Box::new(BufReader::new(MultiGzDecoder::new(BufReader::new(file))))
    } else {
        Box::new(BufReader::new(file))
    };

    let mut version = None;
    let mut seg_order = Vec::new();
    let mut seg_seqs: HashMap<String, (usize, String)> = HashMap::new();
    let mut links = Vec::new();
    let mut raw_paths: Vec<(String, Vec<String>)> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<_> = line.split('\t').collect();
        match cols[0] {
            "H" => {
                for tag in &cols[1..] {
                    if let Some(v) = tag.strip_prefix("VN:Z:") {
                        version = Some(v.to_owned());
                    }
                }
            }
            "S" => {
                if cols.len() < 3 || cols[1].is_empty() {
                    return Err(Error::Invalid("Malformed GFA segment record."));
                }
                let id = cols[1].to_owned();
                let seq = cols[2];
                let length = if seq == "*" {
                    cols[3..]
                        .iter()
                        .find_map(|t| {
                            t.strip_prefix("LN:i:")
                                .and_then(|v| v.parse::<usize>().ok())
                        })
                        .unwrap_or(0)
                } else {
                    seq.len()
                };
                let preview: String = seq.chars().take(40).collect();
                if seg_seqs.insert(id.clone(), (length, preview)).is_none() {
                    seg_order.push(id);
                }
                if seg_order.len() > 10_000 {
                    return Err(Error::Invalid("GFA exceeds 10,000 segments."));
                }
            }
            "L" => {
                if cols.len() < 6 {
                    return Err(Error::Invalid("Malformed GFA link record."));
                }
                links.push(GfaLink {
                    from_id: cols[1].to_owned(),
                    from_orient: cols[2].to_owned(),
                    to_id: cols[3].to_owned(),
                    to_orient: cols[4].to_owned(),
                    overlap: cols[5].to_owned(),
                });
                if links.len() > 40_000 {
                    return Err(Error::Invalid("GFA exceeds 40,000 links."));
                }
            }
            "P" => {
                if cols.len() < 4 {
                    return Err(Error::Invalid("Malformed GFA path record."));
                }
                let segs: Vec<String> = cols[2]
                    .split(',')
                    .map(|s| s.trim_end_matches(['+', '-']).to_owned())
                    .filter(|s| !s.is_empty())
                    .collect();
                raw_paths.push((cols[1].to_owned(), segs));
            }
            _ => return Err(Error::Invalid("Unsupported GFA record type.")),
        }
    }

    if seg_order.is_empty() {
        return Err(Error::Invalid("GFA file contains no segments."));
    }

    let mut in_deg: HashMap<String, usize> = HashMap::new();
    let mut out_deg: HashMap<String, usize> = HashMap::new();
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for l in &links {
        if !seg_seqs.contains_key(&l.from_id) || !seg_seqs.contains_key(&l.to_id) {
            return Err(Error::Invalid("GFA link references an unknown segment."));
        }
        *out_deg.entry(l.from_id.clone()).or_default() += 1;
        *in_deg.entry(l.to_id.clone()).or_default() += 1;
        adj.entry(l.from_id.clone())
            .or_default()
            .push(l.to_id.clone());
    }

    // Kahn topological layering
    let mut rem_in = in_deg.clone();
    let mut queue: VecDeque<String> = seg_order
        .iter()
        .filter(|id| rem_in.get(*id).copied().unwrap_or(0) == 0)
        .cloned()
        .collect();
    let mut layers: HashMap<String, usize> = HashMap::new();
    for id in &queue {
        layers.insert(id.clone(), 0);
    }
    let mut visited = 0usize;
    while let Some(u) = queue.pop_front() {
        visited += 1;
        let u_layer = layers.get(&u).copied().unwrap_or(0);
        if let Some(nbrs) = adj.get(&u) {
            for v in nbrs {
                let entry = layers.entry(v.clone()).or_insert(0);
                *entry = (*entry).max(u_layer + 1);
                let deg = rem_in.get_mut(v).unwrap();
                *deg -= 1;
                if *deg == 0 {
                    queue.push_back(v.clone());
                }
            }
        }
    }
    let has_cycles = visited < seg_order.len();
    for (idx, id) in seg_order.iter().enumerate() {
        layers.entry(id.clone()).or_insert(idx);
    }

    let mut layer_lanes: BTreeMap<usize, usize> = BTreeMap::new();
    let mut segments = Vec::with_capacity(seg_order.len());
    let mut total_bases = 0usize;
    let mut bubble_junction_count = 0usize;
    for id in &seg_order {
        let (length, preview) = seg_seqs.get(id).cloned().unwrap_or((0, String::new()));
        total_bases += length;
        let ind = in_deg.get(id).copied().unwrap_or(0);
        let outd = out_deg.get(id).copied().unwrap_or(0);
        let is_bubble = ind > 1 || outd > 1;
        if is_bubble {
            bubble_junction_count += 1;
        }
        let layer = layers.get(id).copied().unwrap_or(0);
        let lane_entry = layer_lanes.entry(layer).or_insert(0);
        let lane = *lane_entry;
        *lane_entry += 1;
        segments.push(GfaSegment {
            id: id.clone(),
            length,
            sequence_preview: preview,
            in_degree: ind,
            out_degree: outd,
            is_bubble_junction: is_bubble,
            layer,
            lane,
        });
    }

    let paths = raw_paths
        .into_iter()
        .map(|(name, segs)| {
            let bases = segs
                .iter()
                .map(|s| seg_seqs.get(s).map_or(0, |(len, _)| *len))
                .sum();
            GfaPath {
                name,
                segments: segs,
                total_bases: bases,
            }
        })
        .collect::<Vec<_>>();

    Ok(PangenomeGraphResult {
        input_sha256: sha256,
        version,
        segment_count: segments.len(),
        total_bases,
        link_count: links.len(),
        path_count: paths.len(),
        bubble_junction_count,
        has_cycles,
        segments,
        links,
        paths,
        limitations: vec![
            "Bounded GFA v1.0 topological viewer (max 10,000 segments); does not perform read-to-graph alignment.".into(),
        ],
    })
}
