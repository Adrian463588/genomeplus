//! Clean-room AG8 Regulatory Genomics Split & Leakage Evaluator (`R04` adaptation).
//! Enforces chromosome/group disjointness, naive & null controls, and attribution provenance.

use crate::{Error, formats, local_file};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashSet},
    io::{BufRead, BufReader},
    path::Path,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RegulatoryAttribution {
    pub sample_id: String,
    pub chrom: String,
    pub group_id: String,
    pub y_true: f64,
    pub y_pred: f64,
    pub motif_score: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RegulatoryEvalReport {
    pub source_sha256: String,
    pub train_count: usize,
    pub heldout_count: usize,
    pub heldout_chroms: Vec<String>,
    pub leakage_audited: bool,
    pub leakage_detected: bool,
    pub pearson_r: f64,
    pub r_squared: f64,
    pub model_rmse: f64,
    pub model_mae: f64,
    pub naive_baseline_rmse: f64,
    pub skill_vs_naive: f64,
    pub null_shuffled_pearson_r: f64,
    pub null_shuffled_rmse: f64,
    pub composition_gc_r: Option<f64>,
    pub top_attributions: Vec<RegulatoryAttribution>,
}

struct SplitMix64(u64);
impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

fn pearson_r(xs: &[f64], ys: &[f64]) -> f64 {
    if xs.len() < 2 || xs.len() != ys.len() {
        return 0.0;
    }
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let (mut num, mut vx, mut vy) = (0.0, 0.0, 0.0);
    for (x, y) in xs.iter().zip(ys.iter()) {
        let dx = x - mx;
        let dy = y - my;
        num += dx * dy;
        vx += dx * dx;
        vy += dy * dy;
    }
    let denom = (vx * vy).sqrt();
    if denom <= 1e-12 { 0.0 } else { num / denom }
}

pub fn evaluate_regulatory_split(path: &Path, seed: u64) -> Result<RegulatoryEvalReport, Error> {
    let (source_sha256, _) = formats::hash_regular_file(path)?;
    let f = local_file::open_regular(path)?;
    let mut reader = BufReader::new(f);

    let mut header = String::new();
    if reader.read_line(&mut header)? == 0 {
        return Err(Error::Invalid("Empty regulatory TSV/CSV file."));
    }
    let delim = if header.contains('\t') { '\t' } else { ',' };
    let cols: Vec<String> = header
        .trim_end_matches(&['\r', '\n'][..])
        .split(delim)
        .map(|s| s.trim().to_ascii_lowercase())
        .collect();

    let id_i = cols
        .iter()
        .position(|c| c == "sample_id")
        .ok_or(Error::Invalid("Missing `sample_id` column."))?;
    let chr_i = cols
        .iter()
        .position(|c| c == "chrom")
        .ok_or(Error::Invalid("Missing `chrom` column."))?;
    let grp_i = cols
        .iter()
        .position(|c| c == "group_id")
        .ok_or(Error::Invalid("Missing `group_id` column."))?;
    let spl_i = cols
        .iter()
        .position(|c| c == "split")
        .ok_or(Error::Invalid("Missing `split` column."))?;
    let yt_i = cols
        .iter()
        .position(|c| c == "y_true")
        .ok_or(Error::Invalid("Missing `y_true` column."))?;
    let yp_i = cols
        .iter()
        .position(|c| c == "y_pred")
        .ok_or(Error::Invalid("Missing `y_pred` column."))?;
    let motif_i = cols.iter().position(|c| c == "motif_score");
    let gc_i = cols.iter().position(|c| c == "gc_frac");

    let mut train_chroms = HashSet::new();
    let mut train_groups = HashSet::new();
    let mut test_chroms = BTreeSet::new();
    let mut test_groups = HashSet::new();

    let mut train_y = Vec::new();
    let mut held_true = Vec::new();
    let mut held_pred = Vec::new();
    let mut held_gc = Vec::new();
    let mut held_rows = Vec::new();

    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let s = line.trim();
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = s.split(delim).map(|v| v.trim()).collect();
        if parts.len() <= id_i.max(chr_i).max(grp_i).max(spl_i).max(yt_i).max(yp_i) {
            return Err(Error::Invalid("Malformed regulatory split row."));
        }
        let split = parts[spl_i].to_ascii_lowercase();
        let chrom = parts[chr_i].to_owned();
        let group = parts[grp_i].to_owned();
        let y_true: f64 = parts[yt_i]
            .parse()
            .map_err(|_| Error::Invalid("Invalid y_true numeric value."))?;
        let y_pred: f64 = parts[yp_i]
            .parse()
            .map_err(|_| Error::Invalid("Invalid y_pred numeric value."))?;
        if !y_true.is_finite() || !y_pred.is_finite() {
            return Err(Error::Invalid("Non-finite prediction or label value."));
        }
        let motif_score = motif_i
            .and_then(|i| parts.get(i))
            .and_then(|v| v.parse::<f64>().ok());
        let gc_frac = gc_i
            .and_then(|i| parts.get(i))
            .and_then(|v| v.parse::<f64>().ok());

        match split.as_str() {
            "train" => {
                train_chroms.insert(chrom);
                train_groups.insert(group);
                train_y.push(y_true);
            }
            "test" | "val" | "heldout" => {
                test_chroms.insert(chrom.clone());
                test_groups.insert(group.clone());
                held_true.push(y_true);
                held_pred.push(y_pred);
                if let Some(gc) = gc_frac {
                    held_gc.push(gc);
                }
                held_rows.push(RegulatoryAttribution {
                    sample_id: parts[id_i].to_owned(),
                    chrom,
                    group_id: group,
                    y_true,
                    y_pred,
                    motif_score,
                });
            }
            _ => {
                return Err(Error::Invalid(
                    "Unsupported split value (use train/val/test).",
                ));
            }
        }
    }

    if train_y.is_empty() || held_true.len() < 2 {
        return Err(Error::Invalid(
            "Regulatory split requires non-empty `train` and at least 2 held-out rows.",
        ));
    }

    if test_chroms.iter().any(|c| train_chroms.contains(c)) {
        return Err(Error::Invalid(
            "E_SPLIT_LEAKAGE: Chromosome overlap detected between train and held-out splits.",
        ));
    }
    if test_groups.iter().any(|g| train_groups.contains(g)) {
        return Err(Error::Invalid(
            "E_SPLIT_LEAKAGE: Group ID overlap detected between train and held-out splits.",
        ));
    }

    let n = held_true.len() as f64;
    let train_mean = train_y.iter().sum::<f64>() / train_y.len() as f64;
    let model_mse = held_true
        .iter()
        .zip(held_pred.iter())
        .map(|(yt, yp)| (yt - yp).powi(2))
        .sum::<f64>()
        / n;
    let model_rmse = model_mse.sqrt();
    let model_mae = held_true
        .iter()
        .zip(held_pred.iter())
        .map(|(yt, yp)| (yt - yp).abs())
        .sum::<f64>()
        / n;
    let baseline_rmse = (held_true
        .iter()
        .map(|yt| (yt - train_mean).powi(2))
        .sum::<f64>()
        / n)
        .sqrt();
    let skill_vs_naive = if baseline_rmse <= 1e-12 {
        0.0
    } else {
        1.0 - (model_rmse / baseline_rmse)
    };
    let r = pearson_r(&held_true, &held_pred);
    let r_squared = r * r;

    // Seeded Fisher-Yates permutation null control
    let mut perm = held_true.clone();
    let mut rng = SplitMix64(seed);
    for i in (1..perm.len()).rev() {
        let j = (rng.next_u64() as usize) % (i + 1);
        perm.swap(i, j);
    }
    let null_shuffled_pearson_r = pearson_r(&perm, &held_pred);
    let null_shuffled_rmse = (perm
        .iter()
        .zip(held_pred.iter())
        .map(|(yt, yp)| (yt - yp).powi(2))
        .sum::<f64>()
        / n)
        .sqrt();

    let composition_gc_r = if held_gc.len() == held_true.len() {
        Some(pearson_r(&held_true, &held_gc))
    } else {
        None
    };

    held_rows.sort_by(|a, b| {
        b.motif_score
            .unwrap_or(0.0)
            .abs()
            .partial_cmp(&a.motif_score.unwrap_or(0.0).abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    held_rows.truncate(12);

    Ok(RegulatoryEvalReport {
        source_sha256,
        train_count: train_y.len(),
        heldout_count: held_true.len(),
        heldout_chroms: test_chroms.into_iter().collect(),
        leakage_audited: true,
        leakage_detected: false,
        pearson_r: r,
        r_squared,
        model_rmse,
        model_mae,
        naive_baseline_rmse: baseline_rmse,
        skill_vs_naive,
        null_shuffled_pearson_r,
        null_shuffled_rmse,
        composition_gc_r,
        top_attributions: held_rows,
    })
}
