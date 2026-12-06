//! Differential expression (RNA-seq) validation and pinned PyDESeq2 execution.
use crate::{Error, formats, local_file, process_util};
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{BufRead, BufReader, Read},
    path::Path,
    time::Duration,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RnaSampleDesign {
    pub sample: String,
    pub condition: String,
    pub layout: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RnaDesignValidation {
    pub valid: bool,
    pub total_genes: usize,
    pub prefiltered_genes: usize,
    pub samples: Vec<RnaSampleDesign>,
    pub condition_counts: BTreeMap<String, usize>,
    pub design_formula: String,
    pub counts_sha256: String,
    pub metadata_sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PcaSamplePoint {
    pub sample: String,
    pub pc1: f64,
    pub pc2: f64,
    pub condition: String,
    pub layout: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HeatmapRow {
    pub gene_id: String,
    pub values: Vec<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeGeneRow {
    pub gene_id: String,
    pub base_mean: f64,
    pub log2_fold_change: f64,
    pub pvalue: Option<f64>,
    pub padj: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RnaSeqResult {
    pub engine: String,
    pub engine_version: String,
    pub design: String,
    pub contrast: Vec<String>,
    pub alpha: f64,
    pub samples: BTreeMap<String, usize>,
    pub input_genes: usize,
    pub genes_after_prefilter: usize,
    pub adjusted_p_values: usize,
    pub adjusted_p_below_alpha: usize,
    pub pca_variance_ratio: Vec<f64>,
    pub visualization_transform: String,
    pub input_sha256: BTreeMap<String, String>,
    pub pca_points: Vec<PcaSamplePoint>,
    pub heatmap_samples: Vec<String>,
    pub heatmap_rows: Vec<HeatmapRow>,
    pub volcano_points: Vec<DeGeneRow>,
    pub top_genes: Vec<DeGeneRow>,
    pub r_deseq2_status: String,
    pub limitations: Vec<String>,
}

fn open_text(path: &Path) -> Result<Box<dyn BufRead>, Error> {
    let mut file = local_file::open_regular(path)?;
    let mut magic = [0u8; 2];
    let n = file.read(&mut magic)?;
    drop(file);
    let file = local_file::open_regular(path)?;
    if n == 2 && magic == [0x1f, 0x8b] {
        Ok(Box::new(BufReader::new(MultiGzDecoder::new(
            BufReader::new(file),
        ))))
    } else {
        Ok(Box::new(BufReader::new(file)))
    }
}

pub fn validate_rnaseq_inputs(
    counts_path: &Path,
    metadata_path: &Path,
) -> Result<RnaDesignValidation, Error> {
    let (counts_sha256, counts_bytes) = formats::hash_regular_file(counts_path)?;
    let (metadata_sha256, meta_bytes) = formats::hash_regular_file(metadata_path)?;
    if counts_bytes > 12_000_000 || meta_bytes > 500_000 {
        return Err(Error::Invalid(
            "Use a compact count matrix and sample sheet.",
        ));
    }

    let meta_reader = open_text(metadata_path)?;
    let mut meta_lines = meta_reader.lines();
    let header_line = meta_lines
        .next()
        .ok_or(Error::Invalid("Sample metadata CSV is empty."))??;
    let mcols: Vec<String> = formats::split_csv_line(header_line.trim_end_matches(['\r', '\n']))
        .into_iter()
        .map(|s| s.trim().to_owned())
        .collect();
    let idx_file = mcols
        .iter()
        .position(|c| c == "file" || c == "sample")
        .ok_or(Error::Invalid(
            "Sample sheet requires 'file' or 'sample' column.",
        ))?;
    let idx_cond = mcols
        .iter()
        .position(|c| c == "condition")
        .ok_or(Error::Invalid("Sample sheet requires 'condition' column."))?;
    let idx_layout = mcols
        .iter()
        .position(|c| c == "type" || c == "layout")
        .ok_or(Error::Invalid(
            "Sample sheet requires 'type' or 'layout' column.",
        ))?;

    let mut meta_map: BTreeMap<String, RnaSampleDesign> = BTreeMap::new();
    for line in meta_lines {
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            continue;
        }
        let parts = formats::split_csv_line(line);
        if parts.len() != mcols.len() {
            return Err(Error::Invalid("Sample metadata row column count mismatch."));
        }
        let file_val = parts[idx_file].trim();
        let sample = file_val.strip_suffix("fb").unwrap_or(file_val).to_owned();
        let condition = parts[idx_cond].trim().to_owned();
        let layout = parts[idx_layout].trim().to_owned();
        if sample.is_empty() || condition.is_empty() || layout.is_empty() {
            return Err(Error::Invalid(
                "Sample identifier, condition, and sequencing layout cannot be empty.",
            ));
        }
        if meta_map
            .insert(
                sample.clone(),
                RnaSampleDesign {
                    sample,
                    condition,
                    layout,
                },
            )
            .is_some()
        {
            return Err(Error::Invalid("Sample identifiers must be unique."));
        }
    }

    let counts_reader = open_text(counts_path)?;
    let mut clines = counts_reader.lines();
    let cheader = clines
        .next()
        .ok_or(Error::Invalid("Counts matrix is empty."))??;
    let ccols: Vec<String> = cheader
        .trim_end_matches(['\r', '\n'])
        .split('\t')
        .map(str::to_owned)
        .collect();
    if ccols.first().map(String::as_str) != Some("gene_id") || ccols.len() < 5 || ccols.len() > 101
    {
        return Err(Error::Invalid(
            "Counts matrix requires 'gene_id' and 4–100 sample columns.",
        ));
    }
    let count_samples: BTreeSet<String> = ccols[1..].iter().cloned().collect();
    let meta_samples: BTreeSet<String> = meta_map.keys().cloned().collect();
    if count_samples != meta_samples {
        return Err(Error::Invalid(
            "Count matrix sample columns must match sample metadata identifiers.",
        ));
    }

    let mut lib_sizes = vec![0u64; ccols.len() - 1];
    let mut seen_genes = BTreeSet::new();
    let mut total_genes = 0usize;
    let mut prefiltered_genes = 0usize;
    for line in clines {
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            continue;
        }
        let parts: Vec<_> = line.split('\t').collect();
        if parts.len() != ccols.len() || parts[0].is_empty() {
            return Err(Error::Invalid("Counts matrix row column mismatch."));
        }
        if !seen_genes.insert(parts[0].to_owned()) {
            return Err(Error::Invalid("Gene identifiers must be unique."));
        }
        let mut row_sum = 0u64;
        for (i, cell) in parts[1..].iter().enumerate() {
            let val = cell
                .parse::<u64>()
                .map_err(|_| Error::Invalid("Counts must be non-negative integers."))?;
            lib_sizes[i] = lib_sizes[i].saturating_add(val);
            row_sum = row_sum.saturating_add(val);
        }
        total_genes += 1;
        if row_sum >= 10 {
            prefiltered_genes += 1;
        }
        if total_genes > 50_000 {
            return Err(Error::Invalid("Counts matrix exceeds 50,000 genes."));
        }
    }
    if lib_sizes.contains(&0) {
        return Err(Error::Invalid(
            "Each sample must have a positive total library size.",
        ));
    }
    if prefiltered_genes < 2 {
        return Err(Error::Invalid(
            "Too few genes have at least 10 total reads.",
        ));
    }

    let mut ordered_samples = Vec::with_capacity(ccols.len() - 1);
    let mut condition_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut layout_conditions: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for s in &ccols[1..] {
        let row = meta_map.get(s).unwrap().clone();
        *condition_counts.entry(row.condition.clone()).or_default() += 1;
        layout_conditions
            .entry(row.layout.clone())
            .or_default()
            .insert(row.condition.clone());
        ordered_samples.push(row);
    }
    if condition_counts.len() != 2 || condition_counts.values().any(|&c| c < 2) {
        return Err(Error::Invalid(
            "Design requires two conditions with at least 2 biological replicates each.",
        ));
    }
    if layout_conditions.values().any(|set| set.len() < 2) {
        return Err(Error::Invalid(
            "Confounded design: every sequencing layout/batch must contain both conditions.",
        ));
    }

    Ok(RnaDesignValidation {
        valid: true,
        total_genes,
        prefiltered_genes,
        samples: ordered_samples,
        condition_counts,
        design_formula: "~ layout + condition".into(),
        counts_sha256,
        metadata_sha256,
    })
}

pub fn run_pydeseq2(
    repo_root: &Path,
    counts_path: &Path,
    metadata_path: &Path,
) -> Result<RnaSeqResult, Error> {
    let _ = validate_rnaseq_inputs(counts_path, metadata_path)?;
    let python = repo_root.join("output/rna-venv/Scripts/python.exe");
    let script = repo_root.join("scripts/pasilla.py");
    if !python.is_file() || !script.is_file() {
        return Err(Error::Invalid(
            "Pinned PyDESeq2 environment (output/rna-venv) or scripts/pasilla.py is missing.",
        ));
    }

    let temp_dir = tempfile::tempdir()?;
    let out_dir = temp_dir.path().join("rnaseq-out");

    let mut cmd = process_util::hidden_command(&python);
    cmd.arg(&script)
        .arg(counts_path)
        .arg(metadata_path)
        .arg(&out_dir)
        .env("PYTHONNOUSERSITE", "1");
    let output =
        process_util::run_output_with_timeout(&mut cmd, Duration::from_secs(300), 4 * 1024 * 1024)
            .map_err(|_| Error::Invalid("Failed to start local PyDESeq2 runner."))?;

    if !output.status.success() {
        return Err(Error::Invalid(
            "PyDESeq2 differential expression failed on the provided count matrix and design.",
        ));
    }

    #[derive(Deserialize)]
    struct RawSummary {
        engine: String,
        engine_version: String,
        design: String,
        contrast: Vec<String>,
        alpha: f64,
        samples: BTreeMap<String, usize>,
        input_genes: usize,
        genes_after_prefilter: usize,
        adjusted_p_values: usize,
        adjusted_p_below_alpha: usize,
        pca_variance_ratio: Vec<f64>,
        visualization_transform: String,
        input_sha256: BTreeMap<String, String>,
    }

    let summary: RawSummary =
        serde_json::from_str(&fs::read_to_string(out_dir.join("summary.json"))?)?;

    let pca_csv = fs::read_to_string(out_dir.join("pca.csv"))?;
    let mut pca_points = Vec::new();
    for line in pca_csv.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<_> = line.split(',').collect();
        if cols.len() >= 5 {
            pca_points.push(PcaSamplePoint {
                sample: cols[0].to_owned(),
                pc1: cols[1].parse().unwrap_or(0.0),
                pc2: cols[2].parse().unwrap_or(0.0),
                layout: cols[3].to_owned(),
                condition: cols[4].to_owned(),
            });
        }
    }

    let heatmap_csv = fs::read_to_string(out_dir.join("heatmap.csv"))?;
    let mut h_lines = heatmap_csv.lines();
    let heatmap_samples: Vec<String> = h_lines
        .next()
        .unwrap_or("")
        .split(',')
        .skip(1)
        .map(str::to_owned)
        .collect();
    let mut heatmap_rows = Vec::new();
    for line in h_lines {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<_> = line.split(',').collect();
        if cols.len() > 1 {
            heatmap_rows.push(HeatmapRow {
                gene_id: cols[0].to_owned(),
                values: cols[1..]
                    .iter()
                    .map(|v| v.parse::<f64>().unwrap_or(0.0))
                    .collect(),
            });
        }
    }

    let de_csv = fs::read_to_string(out_dir.join("differential-expression.csv"))?;
    let mut tested_rows = Vec::new();
    for line in de_csv.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<_> = line.split(',').collect();
        if cols.len() >= 7 {
            let base_mean = cols[1].parse::<f64>().unwrap_or(0.0);
            let log2_fold_change = cols[2].parse::<f64>().unwrap_or(0.0);
            let pvalue = cols[5].parse::<f64>().ok().filter(|v| v.is_finite());
            let padj = cols[6].parse::<f64>().ok().filter(|v| v.is_finite());
            if padj.is_some() {
                tested_rows.push(DeGeneRow {
                    gene_id: cols[0].to_owned(),
                    base_mean,
                    log2_fold_change,
                    pvalue,
                    padj,
                });
            }
        }
    }
    tested_rows.sort_by(|a, b| {
        a.padj
            .unwrap_or(1.0)
            .partial_cmp(&b.padj.unwrap_or(1.0))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.gene_id.cmp(&b.gene_id))
    });
    let top_genes = tested_rows.iter().take(60).cloned().collect();
    // Bounded volcano representation: include all significant genes (up to 1200) + deterministic sample of non-significant genes.
    let mut volcano_points = Vec::new();
    let mut nonsig_step = 0usize;
    for row in &tested_rows {
        if row.padj.is_some_and(|p| p < summary.alpha) {
            if volcano_points.len() < 1500 {
                volcano_points.push(row.clone());
            }
        } else {
            nonsig_step += 1;
            if nonsig_step.is_multiple_of(8) && volcano_points.len() < 2200 {
                volcano_points.push(row.clone());
            }
        }
    }

    let tools = crate::benchmark::detect_external_tools(repo_root);
    let r_deseq2_status = tools.r_deseq2.unwrap_or_else(|| {
        "Not installed in local environment (PyDESeq2 0.5.4 executed; R DESeq2 cross-check requires provisioning R + DESeq2).".into()
    });

    Ok(RnaSeqResult {
        engine: summary.engine,
        engine_version: summary.engine_version,
        design: summary.design,
        contrast: summary.contrast,
        alpha: summary.alpha,
        samples: summary.samples,
        input_genes: summary.input_genes,
        genes_after_prefilter: summary.genes_after_prefilter,
        adjusted_p_values: summary.adjusted_p_values,
        adjusted_p_below_alpha: summary.adjusted_p_below_alpha,
        pca_variance_ratio: summary.pca_variance_ratio,
        visualization_transform: summary.visualization_transform,
        input_sha256: summary.input_sha256,
        pca_points,
        heatmap_samples,
        heatmap_rows,
        volcano_points,
        top_genes,
        r_deseq2_status,
        limitations: vec![
            "Differential expression identifies statistical associations under the specified model, not causal mechanisms.".into(),
            "PCA and heatmap reflect log2(median-ratio-normalized count + 1) exploratory transformation.".into(),
        ],
    })
}
