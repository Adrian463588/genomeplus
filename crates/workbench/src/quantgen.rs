//! Pure-Rust quantitative genetics & genomic prediction kernels.
//! Zero-dependency matrix, eigenvalue, OLS GWAS, GBLUP CV, LD, and Henderson pedigree A-matrix computations.
use crate::{
    Error,
    breeding::{PedigreeInput, PhenotypeInput, validate_pedigree_acyclic},
    local_file,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap},
    io::Read,
    path::Path,
};

const MAX_GENO_BYTES: usize = 64 * 1024 * 1024;
const MAX_SAMPLES: usize = 10_000;
const MAX_MARKERS: usize = 50_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GenotypeMatrix {
    pub samples: Vec<String>,
    pub markers: Vec<String>,
    pub dosages: Vec<Option<f64>>,
    pub ploidy: i64,
    pub input_sha256: String,
    pub source_path: String,
}

impl GenotypeMatrix {
    pub fn n_samples(&self) -> usize {
        self.samples.len()
    }

    pub fn n_markers(&self) -> usize {
        self.markers.len()
    }

    #[inline]
    pub fn get(&self, sample_idx: usize, marker_idx: usize) -> Option<f64> {
        self.dosages[sample_idx * self.markers.len() + marker_idx]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarkerQcSummary {
    pub marker: String,
    pub call_rate: f64,
    pub maf: f64,
    pub observed_het: f64,
    pub expected_het: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SampleQcSummary {
    pub accession_code: String,
    pub call_rate: f64,
    pub observed_het: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GenotypeSummary {
    pub method: String,
    pub ploidy: i64,
    pub input_sha256: String,
    pub sample_count: usize,
    pub marker_count: usize,
    pub missing_rate: f64,
    pub mean_maf: f64,
    pub mean_observed_het: f64,
    pub mean_expected_het: f64,
    pub polymorphic_markers: usize,
    pub memory_bytes_2bit: usize,
    pub memory_bytes_i8: usize,
    pub memory_bytes_f32: usize,
    pub memory_bytes_f64: usize,
    pub sample_qc: Vec<SampleQcSummary>,
    pub marker_qc_preview: Vec<MarkerQcSummary>,
    pub warnings: Vec<String>,
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GrmResult {
    pub method: String,
    pub ploidy: i64,
    pub input_sha256: String,
    pub samples: Vec<String>,
    pub retained_marker_count: usize,
    pub filtered_marker_count: usize,
    pub denominator: f64,
    pub matrix: Vec<Vec<f64>>,
    pub diag_min: f64,
    pub diag_mean: f64,
    pub diag_max: f64,
    pub offdiag_min: f64,
    pub offdiag_mean: f64,
    pub offdiag_max: f64,
    pub warnings: Vec<String>,
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PcaSampleCoord {
    pub accession_code: String,
    pub coords: Vec<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PcaResult {
    pub method: String,
    pub ploidy: i64,
    pub input_sha256: String,
    pub retained_marker_count: usize,
    pub components_computed: usize,
    pub eigenvalues: Vec<f64>,
    pub explained_variance_ratio: Vec<f64>,
    pub coordinates: Vec<PcaSampleCoord>,
    pub warnings: Vec<String>,
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LdBinSummary {
    pub lag_label: String,
    pub pair_count: usize,
    pub mean_r2: f64,
    pub median_r2: f64,
    pub p90_r2: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LdPair {
    pub marker_a: String,
    pub marker_b: String,
    pub index_lag: usize,
    pub r2: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LdSummaryResult {
    pub method: String,
    pub ploidy: i64,
    pub input_sha256: String,
    pub markers_evaluated: usize,
    pub pair_count: usize,
    pub mean_r2: f64,
    pub median_r2: f64,
    pub p90_r2: f64,
    pub bins: Vec<LdBinSummary>,
    pub top_pairs: Vec<LdPair>,
    pub warnings: Vec<String>,
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GwasMarkerHit {
    pub marker_index: usize,
    pub marker: String,
    pub n_obs: usize,
    pub maf: f64,
    pub beta: f64,
    pub se: f64,
    pub t_stat: f64,
    pub p_value: f64,
    pub neg_log10_p: f64,
    pub bonferroni_p: f64,
    pub fdr_q: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GwasResult {
    pub method: String,
    pub trait_name: String,
    pub environment_filter: Option<String>,
    pub ploidy: i64,
    pub input_sha256: String,
    pub n_samples: usize,
    pub pc_covariates: usize,
    pub markers_tested: usize,
    pub lambda_gc: f64,
    pub hits: Vec<GwasMarkerHit>,
    pub warnings: Vec<String>,
    pub limitations: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CvMode {
    GroupedKFold,
    LeaveOneEnvironmentOut,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CvFoldMetric {
    pub fold_label: String,
    pub train_obs: usize,
    pub test_obs: usize,
    pub train_accessions: usize,
    pub test_accessions: usize,
    pub retained_markers: usize,
    pub pearson_r: Option<f64>,
    pub rmse: f64,
    pub mae: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictionPoint {
    pub fold_label: String,
    pub accession_code: String,
    pub environment_label: String,
    pub observed: f64,
    pub predicted: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GblupCvResult {
    pub method: String,
    pub trait_name: String,
    pub cv_mode: CvMode,
    pub ploidy: i64,
    pub lambda_ridge: f64,
    pub input_sha256: String,
    pub total_observations: usize,
    pub folds: Vec<CvFoldMetric>,
    pub overall_pearson_r: Option<f64>,
    pub overall_spearman_rho: Option<f64>,
    pub overall_rmse: f64,
    pub overall_mae: f64,
    pub predictions: Vec<PredictionPoint>,
    pub warnings: Vec<String>,
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PedigreeIndividualStat {
    pub accession_code: String,
    pub sire_code: String,
    pub dam_code: String,
    pub inbreeding_f: f64,
    pub diagonal_a: f64,
    pub is_founder: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PedigreeAMatrixResult {
    pub method: String,
    pub individuals: Vec<String>,
    pub matrix: Vec<Vec<f64>>,
    pub individual_stats: Vec<PedigreeIndividualStat>,
    pub founder_count: usize,
    pub mean_inbreeding: f64,
    pub max_inbreeding: f64,
    pub warnings: Vec<String>,
    pub limitations: Vec<String>,
}

fn read_regular_text(path: &Path, max_bytes: usize) -> Result<(String, String), Error> {
    let mut file = local_file::open_regular(path)?;
    let meta = file.metadata()?;
    if meta.len() > max_bytes as u64 {
        return Err(Error::Invalid("Genotype file exceeds size limit."));
    }
    let mut buf = Vec::with_capacity(meta.len() as usize);
    file.read_to_end(&mut buf)?;
    if buf.len() > max_bytes {
        return Err(Error::Invalid("Genotype file exceeds size limit."));
    }
    let mut hasher = Sha256::new();
    hasher.update(&buf);
    let digest = format!("{:x}", hasher.finalize());
    let text = String::from_utf8(buf)
        .map_err(|_| Error::Invalid("Genotype CSV must be valid UTF-8 text."))?;
    Ok((text, digest))
}

fn split_csv_line(line: &str, delim: char) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            if in_quotes && chars.peek() == Some(&'"') {
                cur.push('"');
                let _ = chars.next();
            } else {
                in_quotes = !in_quotes;
            }
        } else if c == delim && !in_quotes {
            fields.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    fields.push(cur.trim().to_string());
    fields
}

fn parse_dosage_cell(raw: &str, ploidy: i64) -> Result<Option<f64>, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("NA")
        || trimmed.eq_ignore_ascii_case("NaN")
        || trimmed == "."
        || trimmed == "-9"
    {
        return Ok(None);
    }
    let val: f64 = trimmed
        .parse()
        .map_err(|_| Error::Invalid("Genotype dosage cell is not numeric or NA."))?;
    if !val.is_finite() || val < 0.0 || val > ploidy as f64 + 1e-9 {
        return Err(Error::Invalid(
            "Genotype dosage value is outside [0, ploidy].",
        ));
    }
    Ok(Some(val))
}

pub fn load_dosage_csv(path: &Path, ploidy: i64) -> Result<GenotypeMatrix, Error> {
    if !(2..=12).contains(&ploidy) {
        return Err(Error::Invalid("Ploidy level must be between 2 and 12."));
    }
    let (text, digest) = read_regular_text(path, MAX_GENO_BYTES)?;
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let header_line = lines
        .next()
        .ok_or(Error::Invalid("Genotype dosage CSV has no header."))?;
    let delim = if header_line.contains('\t') && !header_line.contains(',') {
        '\t'
    } else {
        ','
    };
    let header = split_csv_line(header_line, delim);
    if header.len() < 2 {
        return Err(Error::Invalid(
            "Genotype CSV requires an accession column and at least one marker.",
        ));
    }
    let markers: Vec<String> = header[1..].to_vec();
    if markers.len() > MAX_MARKERS {
        return Err(Error::Invalid("Marker count exceeds safety bound."));
    }
    let mut seen_markers = BTreeSet::new();
    for m in &markers {
        if m.is_empty() || !seen_markers.insert(m.as_str()) {
            return Err(Error::Invalid(
                "Genotype marker headers must be non-empty and unique.",
            ));
        }
    }

    let mut samples = Vec::new();
    let mut seen_samples = BTreeSet::new();
    let mut dosages = Vec::new();
    for line in lines {
        let fields = split_csv_line(line, delim);
        if fields.len() != markers.len() + 1 {
            return Err(Error::Invalid(
                "Genotype CSV row width does not match header marker count.",
            ));
        }
        let sample_id = fields[0].trim();
        if sample_id.is_empty() || !seen_samples.insert(sample_id.to_string()) {
            return Err(Error::Invalid(
                "Genotype CSV sample IDs must be non-empty and unique.",
            ));
        }
        if samples.len() >= MAX_SAMPLES {
            return Err(Error::Invalid("Sample count exceeds safety bound."));
        }
        samples.push(sample_id.to_string());
        for cell in &fields[1..] {
            dosages.push(parse_dosage_cell(cell, ploidy)?);
        }
    }
    if samples.len() < 2 {
        return Err(Error::Invalid(
            "Genotype CSV must contain at least 2 samples.",
        ));
    }

    Ok(GenotypeMatrix {
        samples,
        markers,
        dosages,
        ploidy,
        input_sha256: digest,
        source_path: path.display().to_string(),
    })
}

fn compute_marker_stats(
    matrix: &GenotypeMatrix,
    sample_subset: &[usize],
) -> Vec<(usize, f64, f64, f64, f64, f64)> {
    // Returns (non_missing_count, call_rate, alt_freq_p, maf, obs_het, exp_het)
    let ploidy_f = matrix.ploidy as f64;
    let total = sample_subset.len();
    let mut out = Vec::with_capacity(matrix.n_markers());
    for m in 0..matrix.n_markers() {
        let mut count = 0usize;
        let mut sum = 0.0f64;
        let mut het_count = 0usize;
        for &s in sample_subset {
            if let Some(v) = matrix.get(s, m) {
                count += 1;
                sum += v;
                if v > 1e-9 && (ploidy_f - v) > 1e-9 {
                    het_count += 1;
                }
            }
        }
        if count == 0 {
            out.push((0, 0.0, 0.0, 0.0, 0.0, 0.0));
            continue;
        }
        let p = (sum / (ploidy_f * count as f64)).clamp(0.0, 1.0);
        let maf = p.min(1.0 - p);
        let ho = het_count as f64 / count as f64;
        // Hardy-Weinberg expected heterozygosity under polysomic inheritance: 1 - p^ploidy - (1-p)^ploidy
        let he =
            (1.0 - p.powi(matrix.ploidy as i32) - (1.0 - p).powi(matrix.ploidy as i32)).max(0.0);
        out.push((count, count as f64 / total as f64, p, maf, ho, he));
    }
    out
}

pub fn summarize_genotype_matrix(matrix: &GenotypeMatrix) -> GenotypeSummary {
    let all_samples: Vec<usize> = (0..matrix.n_samples()).collect();
    let m_stats = compute_marker_stats(matrix, &all_samples);
    let total_cells = matrix.n_samples() * matrix.n_markers();
    let mut missing_cells = 0usize;
    let mut sample_qc = Vec::with_capacity(matrix.n_samples());
    let ploidy_f = matrix.ploidy as f64;

    for (s_idx, s_name) in matrix.samples.iter().enumerate() {
        let mut present = 0usize;
        let mut het = 0usize;
        for m in 0..matrix.n_markers() {
            if let Some(v) = matrix.get(s_idx, m) {
                present += 1;
                if v > 1e-9 && (ploidy_f - v) > 1e-9 {
                    het += 1;
                }
            } else {
                missing_cells += 1;
            }
        }
        sample_qc.push(SampleQcSummary {
            accession_code: s_name.clone(),
            call_rate: present as f64 / matrix.n_markers().max(1) as f64,
            observed_het: if present > 0 {
                het as f64 / present as f64
            } else {
                0.0
            },
        });
    }

    let mut sum_maf = 0.0;
    let mut sum_ho = 0.0;
    let mut sum_he = 0.0;
    let mut valid_markers = 0usize;
    let mut polymorphic_markers = 0usize;
    let mut marker_qc_preview = Vec::new();
    for (idx, (cnt, call_rate, _p, maf, ho, he)) in m_stats.iter().enumerate() {
        if *cnt > 0 {
            valid_markers += 1;
            sum_maf += maf;
            sum_ho += ho;
            sum_he += he;
            if *maf > 0.0 {
                polymorphic_markers += 1;
            }
        }
        if idx < 100 {
            marker_qc_preview.push(MarkerQcSummary {
                marker: matrix.markers[idx].clone(),
                call_rate: *call_rate,
                maf: *maf,
                observed_het: *ho,
                expected_het: *he,
            });
        }
    }

    let mut warnings = Vec::new();
    let missing_rate = if total_cells > 0 {
        missing_cells as f64 / total_cells as f64
    } else {
        0.0
    };
    if missing_rate > 0.0 {
        warnings.push(format!(
            "Observed missingness {:.2}% ({} / {} cells); downstream GRM/PCA mean-impute per locus.",
            missing_rate * 100.0,
            missing_cells,
            total_cells
        ));
    }
    if matrix.ploidy != 2 {
        warnings.push(format!(
            "Polyploid panel (ploidy={}): diploid-only VanRaden Method 1 GRM and diploid GBLUP are blocked for this matrix.",
            matrix.ploidy
        ));
    }
    let limitations = vec![
        "Bit-packed memory sizing is exact capacity projection for 2-bit biallelic vs 8-bit/32-bit/64-bit numeric storage.".to_string(),
        "Expected heterozygosity uses random mating polysomic HWE approximation 1 - p^ploidy - (1-p)^ploidy.".to_string(),
    ];

    let denom_m = valid_markers.max(1) as f64;
    let memory_bytes_2bit = total_cells.div_ceil(4);
    GenotypeSummary {
        method: "Genotype QC & Memory Estimator".to_string(),
        ploidy: matrix.ploidy,
        input_sha256: matrix.input_sha256.clone(),
        sample_count: matrix.n_samples(),
        marker_count: matrix.n_markers(),
        missing_rate,
        mean_maf: sum_maf / denom_m,
        mean_observed_het: sum_ho / denom_m,
        mean_expected_het: sum_he / denom_m,
        polymorphic_markers,
        memory_bytes_2bit,
        memory_bytes_i8: total_cells,
        memory_bytes_f32: total_cells * 4,
        memory_bytes_f64: total_cells * 8,
        sample_qc,
        marker_qc_preview,
        warnings,
        limitations,
    }
}

pub fn compute_vanraden_grm(matrix: &GenotypeMatrix, maf_min: f64) -> Result<GrmResult, Error> {
    if matrix.ploidy != 2 {
        return Err(Error::Invalid(
            "VanRaden Method 1 GRM is restricted to diploid (ploidy = 2) genotype matrices.",
        ));
    }
    if !(0.0..0.5).contains(&maf_min) {
        return Err(Error::Invalid("MAF filter must be in [0.0, 0.5)."));
    }
    let n = matrix.n_samples();
    let all_samples: Vec<usize> = (0..n).collect();
    let stats = compute_marker_stats(matrix, &all_samples);
    let mut kept: Vec<(usize, f64)> = Vec::new();
    let mut denom = 0.0f64;
    let mut imputed_cells = 0usize;
    for (m, (cnt, call_rate, p, maf, _ho, _he)) in stats.iter().enumerate() {
        let two_pq = 2.0 * p * (1.0 - p);
        if *cnt > 0 && *call_rate >= 0.5 && *maf >= maf_min && two_pq > 1e-12 {
            kept.push((m, 2.0 * p));
            denom += two_pq;
        }
    }
    if kept.is_empty() || denom <= 1e-12 {
        return Err(Error::Invalid(
            "No polymorphic markers passed QC thresholds for VanRaden GRM.",
        ));
    }

    let m_used = kept.len();
    let mut z = vec![0.0f64; n * m_used];
    for s in 0..n {
        for (j, &(m_idx, mean_dosage)) in kept.iter().enumerate() {
            let val = match matrix.get(s, m_idx) {
                Some(v) => v,
                None => {
                    imputed_cells += 1;
                    mean_dosage
                }
            };
            z[s * m_used + j] = val - mean_dosage;
        }
    }

    let mut g = vec![vec![0.0f64; n]; n];
    for i in 0..n {
        let row_i = &z[i * m_used..(i + 1) * m_used];
        for j in i..n {
            let row_j = &z[j * m_used..(j + 1) * m_used];
            let mut dot = 0.0f64;
            for k in 0..m_used {
                dot += row_i[k] * row_j[k];
            }
            let val = dot / denom;
            g[i][j] = val;
            g[j][i] = val;
        }
    }

    let (mut d_min, mut d_max, mut d_sum) = (f64::INFINITY, f64::NEG_INFINITY, 0.0f64);
    let (mut o_min, mut o_max, mut o_sum, mut o_cnt) =
        (f64::INFINITY, f64::NEG_INFINITY, 0.0f64, 0usize);
    for (i, row) in g.iter().enumerate() {
        let d = row[i];
        d_min = d_min.min(d);
        d_max = d_max.max(d);
        d_sum += d;
        for &val in &row[(i + 1)..] {
            o_min = o_min.min(val);
            o_max = o_max.max(val);
            o_sum += val;
            o_cnt += 1;
        }
    }
    let mut warnings = Vec::new();
    if imputed_cells > 0 {
        warnings.push(format!(
            "Mean-imputed {imputed_cells} missing dosage entries to 2*p_j before centering."
        ));
    }
    Ok(GrmResult {
        method: "VanRaden (2008) Method 1 GRM".to_string(),
        ploidy: matrix.ploidy,
        input_sha256: matrix.input_sha256.clone(),
        samples: matrix.samples.clone(),
        retained_marker_count: m_used,
        filtered_marker_count: matrix.n_markers().saturating_sub(m_used),
        denominator: denom,
        matrix: g,
        diag_min: d_min,
        diag_mean: d_sum / n as f64,
        diag_max: d_max,
        offdiag_min: if o_cnt > 0 { o_min } else { 0.0 },
        offdiag_mean: if o_cnt > 0 { o_sum / o_cnt as f64 } else { 0.0 },
        offdiag_max: if o_cnt > 0 { o_max } else { 0.0 },
        warnings,
        limitations: vec![
            "Assumes diploid biallelic dosages (0/1/2) scaled by sum 2*p_j*(1-p_j).".to_string(),
            "Missing genotypes are imputed to locus mean 2*p_j rather than linkage-phased haplotypes.".to_string(),
        ],
    })
}

/// Exact cyclic Jacobi eigensolver for a real symmetric n x n matrix.
/// Returns (eigenvalues_desc, eigenvectors_columns_as_row_major_n_x_n).
fn jacobi_symmetric_eigen(sym: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = sym.len();
    let mut a = sym.to_vec();
    let mut v = vec![vec![0.0f64; n]; n];
    for (i, row) in v.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    if n <= 1 {
        let vals = if n == 1 { vec![a[0][0]] } else { vec![] };
        return (vals, v);
    }

    let max_sweeps = 60;
    for _sweep in 0..max_sweeps {
        let mut max_off = 0.0f64;
        for (i, row) in a.iter().enumerate() {
            for &val in &row[(i + 1)..] {
                max_off = max_off.max(val.abs());
            }
        }
        if max_off < 1e-13 {
            break;
        }
        for p in 0..(n - 1) {
            for q in (p + 1)..n {
                let apq = a[p][q];
                if apq.abs() < 1e-14 {
                    continue;
                }
                let app = a[p][p];
                let aqq = a[q][q];
                let tau = (aqq - app) / (2.0 * apq);
                let t = if tau >= 0.0 {
                    1.0 / (tau + (1.0 + tau * tau).sqrt())
                } else {
                    -1.0 / (-tau + (1.0 + tau * tau).sqrt())
                };
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = t * c;
                let rho = s / (1.0 + c);

                a[p][q] = 0.0;
                a[q][p] = 0.0;
                a[p][p] = app - t * apq;
                a[q][q] = aqq + t * apq;

                for r in 0..n {
                    if r == p || r == q {
                        continue;
                    }
                    let arp = a[r][p];
                    let arq = a[r][q];
                    a[r][p] = arp - s * (arq + rho * arp);
                    a[p][r] = a[r][p];
                    a[r][q] = arq + s * (arp - rho * arq);
                    a[q][r] = a[r][q];
                }
                for row in &mut v {
                    let vrp = row[p];
                    let vrq = row[q];
                    row[p] = c * vrp - s * vrq;
                    row[q] = s * vrp + c * vrq;
                }
            }
        }
    }

    let mut pairs: Vec<(usize, f64)> = (0..n).map(|i| (i, a[i][i])).collect();
    pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal));
    let mut vals = Vec::with_capacity(n);
    let mut vecs = vec![vec![0.0f64; n]; n];
    for (new_col, &(old_col, eval)) in pairs.iter().enumerate() {
        vals.push(eval.max(0.0));
        for row in 0..n {
            vecs[row][new_col] = v[row][old_col];
        }
    }
    (vals, vecs)
}

pub fn compute_population_pca(
    matrix: &GenotypeMatrix,
    maf_min: f64,
    components: usize,
) -> Result<PcaResult, Error> {
    if !(0.0..0.5).contains(&maf_min) {
        return Err(Error::Invalid("MAF filter must be in [0.0, 0.5)."));
    }
    let n = matrix.n_samples();
    if n < 2 {
        return Err(Error::Invalid("PCA requires at least 2 samples."));
    }
    let k = components.clamp(1, (n - 1).min(10));
    let all_samples: Vec<usize> = (0..n).collect();
    let stats = compute_marker_stats(matrix, &all_samples);

    let mut std_cols: Vec<Vec<f64>> = Vec::new();
    for (m_idx, (cnt, call_rate, _p, maf, _ho, _he)) in stats.iter().enumerate() {
        if *cnt < 2 || *call_rate < 0.5 || *maf < maf_min {
            continue;
        }
        let mut present = Vec::new();
        for s in 0..n {
            if let Some(v) = matrix.get(s, m_idx) {
                present.push(v);
            }
        }
        let mean = present.iter().sum::<f64>() / present.len() as f64;
        let var =
            present.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / present.len() as f64;
        let sd = var.sqrt();
        if sd <= 1e-12 {
            continue;
        }
        let mut col = Vec::with_capacity(n);
        for s in 0..n {
            match matrix.get(s, m_idx) {
                Some(v) => col.push((v - mean) / sd),
                None => col.push(0.0),
            }
        }
        std_cols.push(col);
    }

    let m_used = std_cols.len();
    if m_used == 0 {
        return Err(Error::Invalid(
            "No variable markers passed QC filters for PCA.",
        ));
    }
    let mut cov = vec![vec![0.0f64; n]; n];
    for col in &std_cols {
        for i in 0..n {
            let ci = col[i];
            if ci == 0.0 {
                continue;
            }
            for j in i..n {
                cov[i][j] += ci * col[j];
            }
        }
    }
    let scale = 1.0 / m_used as f64;
    for i in 0..n {
        for j in i..n {
            let v = cov[i][j] * scale;
            cov[i][j] = v;
            cov[j][i] = v;
        }
    }

    let (eigenvalues, eigvecs) = jacobi_symmetric_eigen(&cov);
    let trace: f64 = eigenvalues.iter().sum();
    let denom = if trace > 1e-12 { trace } else { 1.0 };
    let top_vals: Vec<f64> = eigenvalues.iter().take(k).copied().collect();
    let explained: Vec<f64> = top_vals.iter().map(|ev| ev / denom).collect();

    // Principal component scores U * sqrt(n * ev) or dual marker-standardized projection sqrt(ev * m_used)
    // Standard sample score convention: X_std * v_k, whose L2 norm matches sqrt(m_used * ev_k), i.e., eigvec_i * sqrt(m_used * ev_k).
    // Deterministic sign convention: orient each eigenvector so its max-abs entry is positive.
    let mut signs = vec![1.0f64; k];
    for comp in 0..k {
        let mut max_abs = 0.0f64;
        let mut max_val = 1.0f64;
        for row in &eigvecs {
            if row[comp].abs() > max_abs {
                max_abs = row[comp].abs();
                max_val = row[comp];
            }
        }
        if max_val < 0.0 {
            signs[comp] = -1.0;
        }
    }

    let mut coordinates = Vec::with_capacity(n);
    for (s_idx, s_name) in matrix.samples.iter().enumerate() {
        let mut coords = Vec::with_capacity(k);
        for comp in 0..k {
            let score =
                eigvecs[s_idx][comp] * (eigenvalues[comp] * m_used as f64).sqrt() * signs[comp];
            coords.push(score);
        }
        coordinates.push(PcaSampleCoord {
            accession_code: s_name.clone(),
            coords,
        });
    }

    let mut warnings = Vec::new();
    if matrix.ploidy != 2 {
        warnings.push(format!(
            "Exploratory standardized dosage PCA on ploidy={} panel without polysomic HWE weighting.",
            matrix.ploidy
        ));
    }
    Ok(PcaResult {
        method: "Standardized Genotype Dual PCA (Jacobi Symmetric Eigendecomposition)".to_string(),
        ploidy: matrix.ploidy,
        input_sha256: matrix.input_sha256.clone(),
        retained_marker_count: m_used,
        components_computed: k,
        eigenvalues: top_vals,
        explained_variance_ratio: explained,
        coordinates,
        warnings,
        limitations: vec![
            "Dual eigendecomposition matches primal SVD up to sign conventions on standardized dosage matrices.".to_string(),
            "Missing genotypes are set to 0 after z-score standardization per marker.".to_string(),
        ],
    })
}

fn percentile_sorted(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let pos = q.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

pub fn compute_ld_r2(
    matrix: &GenotypeMatrix,
    max_markers: usize,
    maf_min: f64,
) -> Result<LdSummaryResult, Error> {
    if !(0.0..0.5).contains(&maf_min) {
        return Err(Error::Invalid("MAF filter must be in [0.0, 0.5)."));
    }
    let n = matrix.n_samples();
    let cap = max_markers.clamp(2, 200);
    let all_samples: Vec<usize> = (0..n).collect();
    let stats = compute_marker_stats(matrix, &all_samples);
    let mut kept_indices = Vec::new();
    for (m_idx, (cnt, call_rate, _p, maf, _ho, _he)) in stats.iter().enumerate() {
        if *cnt >= 3 && *call_rate >= 0.5 && *maf >= maf_min {
            kept_indices.push(m_idx);
            if kept_indices.len() >= cap {
                break;
            }
        }
    }
    if kept_indices.len() < 2 {
        return Err(Error::Invalid(
            "Need at least 2 polymorphic markers to compute pairwise LD r^2.",
        ));
    }

    let mut all_r2 = Vec::new();
    let mut bin_values: [Vec<f64>; 5] =
        [Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let mut top_pairs: Vec<LdPair> = Vec::new();

    for a in 0..(kept_indices.len() - 1) {
        let ma = kept_indices[a];
        for &mb in &kept_indices[(a + 1)..] {
            let mut xs = Vec::new();
            let mut ys = Vec::new();
            for s in 0..n {
                if let (Some(va), Some(vb)) = (matrix.get(s, ma), matrix.get(s, mb)) {
                    xs.push(va);
                    ys.push(vb);
                }
            }
            if xs.len() < 3 {
                continue;
            }
            let cnt = xs.len() as f64;
            let mx = xs.iter().sum::<f64>() / cnt;
            let my = ys.iter().sum::<f64>() / cnt;
            let mut cov = 0.0f64;
            let mut vx = 0.0f64;
            let mut vy = 0.0f64;
            for i in 0..xs.len() {
                let dx = xs[i] - mx;
                let dy = ys[i] - my;
                cov += dx * dy;
                vx += dx * dx;
                vy += dy * dy;
            }
            if vx <= 1e-12 || vy <= 1e-12 {
                continue;
            }
            let r2 = ((cov * cov) / (vx * vy)).clamp(0.0, 1.0);
            let lag = mb - ma;
            let bin_idx = match lag {
                1 => 0,
                2..=5 => 1,
                6..=15 => 2,
                16..=50 => 3,
                _ => 4,
            };
            bin_values[bin_idx].push(r2);
            all_r2.push(r2);
            top_pairs.push(LdPair {
                marker_a: matrix.markers[ma].clone(),
                marker_b: matrix.markers[mb].clone(),
                index_lag: lag,
                r2,
            });
        }
    }
    if all_r2.is_empty() {
        return Err(Error::Invalid("No valid marker pairs yielded LD r^2."));
    }

    all_r2.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    top_pairs.sort_by(|a, b| b.r2.partial_cmp(&a.r2).unwrap_or(Ordering::Equal));
    top_pairs.truncate(25);

    let bin_labels = [
        "lag 1 marker",
        "lag 2-5 markers",
        "lag 6-15 markers",
        "lag 16-50 markers",
        "lag >50 markers",
    ];
    let mut bins = Vec::new();
    for (idx, label) in bin_labels.iter().enumerate() {
        let vals = &mut bin_values[idx];
        if vals.is_empty() {
            continue;
        }
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        let mean_b = vals.iter().sum::<f64>() / vals.len() as f64;
        bins.push(LdBinSummary {
            lag_label: (*label).to_string(),
            pair_count: vals.len(),
            mean_r2: mean_b,
            median_r2: percentile_sorted(vals, 0.5),
            p90_r2: percentile_sorted(vals, 0.9),
        });
    }

    let mean_r2 = all_r2.iter().sum::<f64>() / all_r2.len() as f64;
    Ok(LdSummaryResult {
        method: "Pairwise Genotype Dosage Squared Correlation (r^2)".to_string(),
        ploidy: matrix.ploidy,
        input_sha256: matrix.input_sha256.clone(),
        markers_evaluated: kept_indices.len(),
        pair_count: all_r2.len(),
        mean_r2,
        median_r2: percentile_sorted(&all_r2, 0.5),
        p90_r2: percentile_sorted(&all_r2, 0.9),
        bins,
        top_pairs,
        warnings: vec![format!(
            "Pairwise LD computed over first {} markers passing MAF >= {:.2}.",
            kept_indices.len(),
            maf_min
        )],
        limitations: vec![
            "Physical chromosome/bp map was not supplied in dosage CSV; bins reflect marker column index lag only.".to_string(),
            "Dosage correlation r^2 approximates gametic phase LD without phasing.".to_string(),
        ],
    })
}

/// Solves symmetric positive-definite linear system A x = b via Cholesky decomposition.
fn solve_cholesky(a: &[Vec<f64>], b: &[f64]) -> Result<Vec<f64>, Error> {
    let n = a.len();
    if n == 0 || b.len() != n {
        return Err(Error::Invalid("Invalid linear system dimensions."));
    }
    let mut l = vec![vec![0.0f64; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a[i][j];
            for k in 0..j {
                sum -= l[i][k] * l[j][k];
            }
            if i == j {
                if sum <= 1e-14 {
                    return Err(Error::Invalid(
                        "Matrix is singular or not positive definite during Cholesky solve.",
                    ));
                }
                l[i][j] = sum.sqrt();
            } else {
                l[i][j] = sum / l[j][j];
            }
        }
    }
    // Forward substitution L y = b
    let mut y = vec![0.0f64; n];
    for i in 0..n {
        let mut sum = b[i];
        for k in 0..i {
            sum -= l[i][k] * y[k];
        }
        y[i] = sum / l[i][i];
    }
    // Back substitution L^T x = y
    let mut x = vec![0.0f64; n];
    for i in (0..n).rev() {
        let mut sum = y[i];
        for k in (i + 1)..n {
            sum -= l[k][i] * x[k];
        }
        x[i] = sum / l[i][i];
    }
    Ok(x)
}

fn log_gamma(x: f64) -> f64 {
    // Lanczos approximation (g=7, n=9), ~15 digits accuracy for positive real x
    const COEF: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        return std::f64::consts::PI.ln()
            - (std::f64::consts::PI * x).sin().ln()
            - log_gamma(1.0 - x);
    }
    let z = x - 1.0;
    let mut acc = COEF[0];
    for (idx, &c) in COEF.iter().enumerate().skip(1) {
        acc += c / (z + idx as f64);
    }
    let t = z + 7.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (z + 0.5) * t.ln() - t + acc.ln()
}

fn betacf(a: f64, b: f64, x: f64) -> f64 {
    const MAX_IT: usize = 200;
    const EPS: f64 = 3e-14;
    const FPMIN: f64 = 1e-300;
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0f64;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=MAX_IT {
        let m_f = m as f64;
        let m2 = 2.0 * m_f;
        let aa = m_f * (b - m_f) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;

        let aa2 = -(a + m_f) * (qab + m_f) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa2 * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa2 / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < EPS {
            break;
        }
    }
    h
}

fn regularized_incomplete_beta(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let bt =
        (log_gamma(a + b) - log_gamma(a) - log_gamma(b) + a * x.ln() + b * (1.0 - x).ln()).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        bt * betacf(a, b, x) / a
    } else {
        1.0 - bt * betacf(b, a, 1.0 - x) / b
    }
}

pub fn student_t_two_sided_p(t_abs: f64, df: f64) -> f64 {
    if !t_abs.is_finite() || df <= 0.0 {
        return 1.0;
    }
    if t_abs == 0.0 {
        return 1.0;
    }
    let x = df / (df + t_abs * t_abs);
    regularized_incomplete_beta(0.5 * df, 0.5, x).clamp(1e-300, 1.0)
}

pub fn run_gwas_ols(
    matrix: &GenotypeMatrix,
    phenotypes: &[PhenotypeInput],
    trait_name: &str,
    env_filter: Option<&str>,
    include_pcs: usize,
    maf_min: f64,
) -> Result<GwasResult, Error> {
    if !(0.0..0.5).contains(&maf_min) {
        return Err(Error::Invalid("MAF filter must be in [0.0, 0.5)."));
    }
    let mut pheno_by_acc: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for obs in phenotypes {
        if obs.trait_name != trait_name {
            continue;
        }
        if let Some(ef) = env_filter
            && obs.environment_label != ef
        {
            continue;
        }
        if let Some(v) = obs.value
            && v.is_finite()
        {
            pheno_by_acc
                .entry(obs.accession_code.clone())
                .or_default()
                .push(v);
        }
    }

    let mut matched_indices = Vec::new();
    let mut y_vals = Vec::new();
    for (s_idx, acc) in matrix.samples.iter().enumerate() {
        if let Some(vals) = pheno_by_acc.get(acc)
            && !vals.is_empty()
        {
            matched_indices.push(s_idx);
            y_vals.push(vals.iter().sum::<f64>() / vals.len() as f64);
        }
    }
    let n = matched_indices.len();
    let k_req = include_pcs.min(n.saturating_sub(4));
    if n < k_req + 4 {
        return Err(Error::Invalid(
            "Insufficient genotyped and phenotyped accessions for GWAS OLS.",
        ));
    }

    let mut cov_cols: Vec<Vec<f64>> = vec![vec![1.0f64; n]];
    if k_req > 0 {
        let pca = compute_population_pca(matrix, maf_min.max(0.01), k_req)?;
        let pc_map: HashMap<String, Vec<f64>> = pca
            .coordinates
            .into_iter()
            .map(|c| (c.accession_code, c.coords))
            .collect();
        for comp in 0..k_req {
            let mut col = Vec::with_capacity(n);
            for &s_idx in &matched_indices {
                let coords = &pc_map[&matrix.samples[s_idx]];
                col.push(coords[comp]);
            }
            cov_cols.push(col);
        }
    }

    let p_cov = cov_cols.len();
    let df = (n - p_cov - 1) as f64;
    if df < 2.0 {
        return Err(Error::Invalid(
            "Insufficient residual degrees of freedom in GWAS.",
        ));
    }

    // Build C^T C once (small p_cov x p_cov), add tiny numerical safeguard only on PC diagonal if rank deficient
    let mut ctc = vec![vec![0.0f64; p_cov]; p_cov];
    for i in 0..p_cov {
        for j in i..p_cov {
            let mut dot = 0.0;
            for r in 0..n {
                dot += cov_cols[i][r] * cov_cols[j][r];
            }
            ctc[i][j] = dot;
            ctc[j][i] = dot;
        }
    }
    let project_residual = |vec: &[f64]| -> Result<Vec<f64>, Error> {
        let mut cty = vec![0.0f64; p_cov];
        for i in 0..p_cov {
            let mut dot = 0.0;
            for r in 0..n {
                dot += cov_cols[i][r] * vec[r];
            }
            cty[i] = dot;
        }
        let gamma = solve_cholesky(&ctc, &cty)?;
        let mut resid = vec.to_vec();
        for (i, &g) in gamma.iter().enumerate() {
            for r in 0..n {
                resid[r] -= g * cov_cols[i][r];
            }
        }
        Ok(resid)
    };

    let y_perp = project_residual(&y_vals)?;
    let yy = y_perp.iter().map(|v| v * v).sum::<f64>();
    let marker_stats = compute_marker_stats(matrix, &matched_indices);

    let mut raw_hits: Vec<(usize, usize, f64, f64, f64, f64, f64)> = Vec::new();
    for (m_idx, (cnt, call_rate, p, maf, _ho, _he)) in marker_stats.iter().enumerate() {
        if *cnt < 4 || *call_rate < 0.5 || *maf < maf_min {
            continue;
        }
        let mean_dose = matrix.ploidy as f64 * p;
        let x_vec: Vec<f64> = matched_indices
            .iter()
            .map(|&s_idx| matrix.get(s_idx, m_idx).unwrap_or(mean_dose))
            .collect();
        let x_perp = project_residual(&x_vec)?;
        let xx = x_perp.iter().map(|v| v * v).sum::<f64>();
        if xx <= 1e-12 {
            continue;
        }
        let xy: f64 = x_perp.iter().zip(y_perp.iter()).map(|(a, b)| a * b).sum();
        let beta = xy / xx;
        let sse = (yy - beta * xy).max(1e-16);
        let s2 = sse / df;
        let se = (s2 / xx).sqrt();
        if !se.is_finite() || se <= 1e-15 {
            continue;
        }
        let t_stat = beta / se;
        let p_val = student_t_two_sided_p(t_stat.abs(), df);
        raw_hits.push((m_idx, *cnt, *maf, beta, se, t_stat, p_val));
    }

    let m_tested = raw_hits.len();
    if m_tested == 0 {
        return Err(Error::Invalid(
            "No polymorphic markers passed GWAS QC thresholds.",
        ));
    }

    // Benjamini-Hochberg FDR q-values
    let mut order: Vec<usize> = (0..m_tested).collect();
    order.sort_by(|&a, &b| {
        raw_hits[a]
            .6
            .partial_cmp(&raw_hits[b].6)
            .unwrap_or(Ordering::Equal)
    });
    let mut q_vals = vec![1.0f64; m_tested];
    let mut running_min = 1.0f64;
    for (rev_idx, &orig_idx) in order.iter().rev().enumerate() {
        let rank = m_tested - rev_idx;
        let bh = (raw_hits[orig_idx].6 * m_tested as f64 / rank as f64).min(1.0);
        running_min = running_min.min(bh);
        q_vals[orig_idx] = running_min;
    }

    // Genomic inflation lambda_GC using exact t^2 median vs median(chi2_1) = 0.454936421989575
    let mut chi2_stats: Vec<f64> = raw_hits.iter().map(|h| h.5 * h.5).collect();
    chi2_stats.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let median_stat = percentile_sorted(&chi2_stats, 0.5);
    let lambda_gc = median_stat / 0.454_936_421_989_575;

    let mut hits: Vec<GwasMarkerHit> = raw_hits
        .into_iter()
        .enumerate()
        .map(
            |(idx, (m_idx, cnt, maf, beta, se, t_stat, p_val))| GwasMarkerHit {
                marker_index: m_idx,
                marker: matrix.markers[m_idx].clone(),
                n_obs: cnt,
                maf,
                beta,
                se,
                t_stat,
                p_value: p_val,
                neg_log10_p: -p_val.max(1e-300).log10(),
                bonferroni_p: (p_val * m_tested as f64).min(1.0),
                fdr_q: q_vals[idx],
            },
        )
        .collect();
    hits.sort_by(|a, b| a.p_value.partial_cmp(&b.p_value).unwrap_or(Ordering::Equal));

    Ok(GwasResult {
        method: format!(
            "Single-Marker OLS GWAS with {k_req} Genotype PC Covariates (Fixed Effects)"
        ),
        trait_name: trait_name.to_string(),
        environment_filter: env_filter.map(str::to_string),
        ploidy: matrix.ploidy,
        input_sha256: matrix.input_sha256.clone(),
        n_samples: n,
        pc_covariates: k_req,
        markers_tested: m_tested,
        lambda_gc,
        hits,
        warnings: if k_req == 0 {
            vec!["Running without genotype PC covariates increases population-structure inflation.".to_string()]
        } else {
            vec![]
        },
        limitations: vec![
            "Fixed-effects OLS with PC covariates does not fit a polygenic random-effect kinship variance component (EMMAX/MLM).".to_string(),
            "Replicate trait observations per accession were averaged before testing.".to_string(),
        ],
    })
}

fn pearson_r(xs: &[f64], ys: &[f64]) -> Option<f64> {
    if xs.len() != ys.len() || xs.len() < 2 {
        return None;
    }
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let mut cov = 0.0;
    let mut vx = 0.0;
    let mut vy = 0.0;
    for i in 0..xs.len() {
        let dx = xs[i] - mx;
        let dy = ys[i] - my;
        cov += dx * dy;
        vx += dx * dx;
        vy += dy * dy;
    }
    if vx <= 1e-14 || vy <= 1e-14 {
        return None;
    }
    Some((cov / (vx.sqrt() * vy.sqrt())).clamp(-1.0, 1.0))
}

fn average_ranks(vals: &[f64]) -> Vec<f64> {
    let mut indexed: Vec<(usize, f64)> = vals.iter().copied().enumerate().collect();
    indexed.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal));
    let mut ranks = vec![0.0f64; vals.len()];
    let mut i = 0usize;
    while i < indexed.len() {
        let mut j = i + 1;
        while j < indexed.len() && (indexed[j].1 - indexed[i].1).abs() <= 1e-12 {
            j += 1;
        }
        let avg_rank = 0.5 * ((i + 1) as f64 + j as f64);
        for &(orig_idx, _) in &indexed[i..j] {
            ranks[orig_idx] = avg_rank;
        }
        i = j;
    }
    ranks
}

fn spearman_rho(xs: &[f64], ys: &[f64]) -> Option<f64> {
    if xs.len() != ys.len() || xs.len() < 2 {
        return None;
    }
    let rx = average_ranks(xs);
    let ry = average_ranks(ys);
    pearson_r(&rx, &ry)
}

fn regression_errors(obs: &[f64], pred: &[f64]) -> (f64, f64) {
    let n = obs.len().max(1) as f64;
    let mse = obs
        .iter()
        .zip(pred.iter())
        .map(|(o, p)| (o - p) * (o - p))
        .sum::<f64>()
        / n;
    let mae = obs
        .iter()
        .zip(pred.iter())
        .map(|(o, p)| (o - p).abs())
        .sum::<f64>()
        / n;
    (mse.sqrt(), mae)
}

pub fn evaluate_gblup_cv(
    matrix: &GenotypeMatrix,
    phenotypes: &[PhenotypeInput],
    trait_name: &str,
    cv_mode: CvMode,
    k_folds: usize,
    lambda_ridge: f64,
    maf_min: f64,
) -> Result<GblupCvResult, Error> {
    if matrix.ploidy != 2 {
        return Err(Error::Invalid(
            "Diploid VanRaden GBLUP cross-validation is restricted to diploid (ploidy = 2) panels.",
        ));
    }
    if !lambda_ridge.is_finite() || lambda_ridge <= 0.0 {
        return Err(Error::Invalid("Ridge lambda must be strictly positive."));
    }
    if !(0.0..0.5).contains(&maf_min) {
        return Err(Error::Invalid("MAF filter must be in [0.0, 0.5)."));
    }

    let sample_idx_map: HashMap<&str, usize> = matrix
        .samples
        .iter()
        .enumerate()
        .map(|(idx, s)| (s.as_str(), idx))
        .collect();

    // Aggregate replicates per (accession, environment) so observation rows are clean
    let mut agg: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();
    for obs in phenotypes {
        if obs.trait_name != trait_name || !sample_idx_map.contains_key(obs.accession_code.as_str())
        {
            continue;
        }
        if let Some(v) = obs.value
            && v.is_finite()
        {
            let env = if obs.environment_label.trim().is_empty() {
                obs.trial_code.clone()
            } else {
                obs.environment_label.clone()
            };
            agg.entry((obs.accession_code.clone(), env))
                .or_default()
                .push(v);
        }
    }
    let rows: Vec<(usize, String, String, f64)> = agg
        .into_iter()
        .map(|((acc, env), vals)| {
            let s_idx = sample_idx_map[acc.as_str()];
            let mean = vals.iter().sum::<f64>() / vals.len() as f64;
            (s_idx, acc, env, mean)
        })
        .collect();
    if rows.len() < 4 {
        return Err(Error::Invalid(
            "Need at least 4 genotyped phenotype records for GBLUP cross-validation.",
        ));
    }

    // Build fold assignments
    let fold_defs: Vec<(String, Vec<usize>, Vec<usize>)> = match cv_mode {
        CvMode::GroupedKFold => {
            let mut distinct_accs: Vec<String> = rows
                .iter()
                .map(|r| r.1.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let k = k_folds.clamp(2, distinct_accs.len().min(10));
            if distinct_accs.len() < 3 {
                return Err(Error::Invalid(
                    "Grouped K-fold requires at least 3 distinct genotyped accessions.",
                ));
            }
            // Deterministic grouping in sorted accession order modulo k
            let mut acc_to_fold = HashMap::new();
            for (idx, acc) in distinct_accs.drain(..).enumerate() {
                acc_to_fold.insert(acc, idx % k);
            }
            (0..k)
                .map(|f| {
                    let mut train = Vec::new();
                    let mut test = Vec::new();
                    for (r_idx, r) in rows.iter().enumerate() {
                        if acc_to_fold[&r.1] == f {
                            test.push(r_idx);
                        } else {
                            train.push(r_idx);
                        }
                    }
                    (format!("Fold {}", f + 1), train, test)
                })
                .collect()
        }
        CvMode::LeaveOneEnvironmentOut => {
            let envs: Vec<String> = rows
                .iter()
                .map(|r| r.2.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            if envs.len() < 2 {
                return Err(Error::Invalid(
                    "Leave-One-Environment-Out CV requires at least 2 distinct environments.",
                ));
            }
            envs.into_iter()
                .map(|env| {
                    let mut train = Vec::new();
                    let mut test = Vec::new();
                    for (r_idx, r) in rows.iter().enumerate() {
                        if r.2 == env {
                            test.push(r_idx);
                        } else {
                            train.push(r_idx);
                        }
                    }
                    (format!("LOEO:{env}"), train, test)
                })
                .collect()
        }
    };

    let mut folds_out = Vec::new();
    let mut predictions = Vec::new();
    let mut all_obs = Vec::new();
    let mut all_pred = Vec::new();

    for (fold_label, train_idx, test_idx) in fold_defs {
        if train_idx.len() < 3 || test_idx.is_empty() {
            continue;
        }
        // Aggregate training rows per unique training accession -> avoid singular repeated G rows when multi-env
        let mut train_by_acc: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
        for &r_idx in &train_idx {
            train_by_acc
                .entry(rows[r_idx].0)
                .or_default()
                .push(rows[r_idx].3);
        }
        let train_samples: Vec<usize> = train_by_acc.keys().copied().collect();
        let y_train: Vec<f64> = train_samples
            .iter()
            .map(|s| {
                let vals = &train_by_acc[s];
                vals.iter().sum::<f64>() / vals.len() as f64
            })
            .collect();
        if train_samples.len() < 3 {
            continue;
        }

        // Strict training-fold-only allele frequencies and VanRaden centering
        let train_stats = compute_marker_stats(matrix, &train_samples);
        let mut kept: Vec<(usize, f64)> = Vec::new();
        let mut denom = 0.0f64;
        for (m, (cnt, call_rate, p, maf, _ho, _he)) in train_stats.iter().enumerate() {
            let two_pq = 2.0 * p * (1.0 - p);
            if *cnt > 0 && *call_rate >= 0.5 && *maf >= maf_min && two_pq > 1e-12 {
                kept.push((m, 2.0 * p));
                denom += two_pq;
            }
        }
        if kept.is_empty() || denom <= 1e-12 {
            return Err(Error::Invalid(
                "Training fold has no polymorphic markers passing QC.",
            ));
        }

        let n_tr = train_samples.len();
        let m_used = kept.len();
        let build_z = |sample_list: &[usize]| -> Vec<f64> {
            let mut z = vec![0.0f64; sample_list.len() * m_used];
            for (r, &s_idx) in sample_list.iter().enumerate() {
                for (c, &(m_idx, mean_d)) in kept.iter().enumerate() {
                    z[r * m_used + c] = matrix.get(s_idx, m_idx).unwrap_or(mean_d) - mean_d;
                }
            }
            z
        };
        let z_train = build_z(&train_samples);

        let mut v_mat = vec![vec![0.0f64; n_tr]; n_tr];
        for i in 0..n_tr {
            for j in i..n_tr {
                let mut dot = 0.0f64;
                for c in 0..m_used {
                    dot += z_train[i * m_used + c] * z_train[j * m_used + c];
                }
                let g_ij = dot / denom + if i == j { lambda_ridge } else { 0.0 };
                v_mat[i][j] = g_ij;
                v_mat[j][i] = g_ij;
            }
        }

        // Exact GLS intercept mu = (1^T V^-1 y) / (1^T V^-1 1), alpha = V^-1 (y - mu 1)
        let ones = vec![1.0f64; n_tr];
        let v_inv_1 = solve_cholesky(&v_mat, &ones)?;
        let v_inv_y = solve_cholesky(&v_mat, &y_train)?;
        let denom_mu: f64 = v_inv_1.iter().sum();
        let num_mu: f64 = ones.iter().zip(v_inv_y.iter()).map(|(a, b)| a * b).sum();
        let mu = if denom_mu.abs() > 1e-12 {
            num_mu / denom_mu
        } else {
            y_train.iter().sum::<f64>() / n_tr as f64
        };
        let y_centered: Vec<f64> = y_train.iter().map(|y| y - mu).collect();
        let alpha = solve_cholesky(&v_mat, &y_centered)?;

        let test_samples: Vec<usize> = test_idx.iter().map(|&r| rows[r].0).collect();
        let z_test = build_z(&test_samples);
        let mut fold_obs = Vec::with_capacity(test_idx.len());
        let mut fold_pred = Vec::with_capacity(test_idx.len());
        let mut test_acc_set = BTreeSet::new();

        for (t_pos, &r_idx) in test_idx.iter().enumerate() {
            let mut g_u = 0.0f64;
            for tr in 0..n_tr {
                let mut dot = 0.0f64;
                for c in 0..m_used {
                    dot += z_test[t_pos * m_used + c] * z_train[tr * m_used + c];
                }
                g_u += (dot / denom) * alpha[tr];
            }
            let pred = mu + g_u;
            let obs = rows[r_idx].3;
            fold_obs.push(obs);
            fold_pred.push(pred);
            all_obs.push(obs);
            all_pred.push(pred);
            test_acc_set.insert(rows[r_idx].1.clone());
            predictions.push(PredictionPoint {
                fold_label: fold_label.clone(),
                accession_code: rows[r_idx].1.clone(),
                environment_label: rows[r_idx].2.clone(),
                observed: obs,
                predicted: pred,
            });
        }

        let (rmse, mae) = regression_errors(&fold_obs, &fold_pred);
        folds_out.push(CvFoldMetric {
            fold_label,
            train_obs: train_idx.len(),
            test_obs: test_idx.len(),
            train_accessions: train_samples.len(),
            test_accessions: test_acc_set.len(),
            retained_markers: m_used,
            pearson_r: pearson_r(&fold_obs, &fold_pred),
            rmse,
            mae,
        });
    }

    if all_obs.is_empty() {
        return Err(Error::Invalid(
            "GBLUP cross-validation produced zero test predictions.",
        ));
    }
    let (overall_rmse, overall_mae) = regression_errors(&all_obs, &all_pred);
    Ok(GblupCvResult {
        method: format!(
            "Dual VanRaden GBLUP (GLS intercept + (G + {lambda_ridge:.3}*I)^-1, training-fold-only centering)"
        ),
        trait_name: trait_name.to_string(),
        cv_mode,
        ploidy: matrix.ploidy,
        lambda_ridge,
        input_sha256: matrix.input_sha256.clone(),
        total_observations: rows.len(),
        folds: folds_out,
        overall_pearson_r: pearson_r(&all_obs, &all_pred),
        overall_spearman_rho: spearman_rho(&all_obs, &all_pred),
        overall_rmse,
        overall_mae,
        predictions,
        warnings: vec![],
        limitations: vec![
            "Fixed shrinkage parameter lambda = sigma_e^2 / sigma_g^2 is supplied rather than estimated per fold via REML.".to_string(),
            "Leave-One-Environment-Out predicts additive genomic breeding value without explicit GxE marker-environment interaction kernels.".to_string(),
        ],
    })
}

fn is_unknown_parent(raw: &str) -> bool {
    let t = raw.trim();
    t.is_empty() || t == "0" || t.eq_ignore_ascii_case("NA") || t.eq_ignore_ascii_case("unknown")
}

/// Henderson (1976) tabular algorithm for the numerator relationship matrix A and Wright inbreeding F.
pub fn compute_pedigree_a_matrix(edges: &[PedigreeInput]) -> Result<PedigreeAMatrixResult, Error> {
    if edges.is_empty() {
        return Err(Error::Invalid("Pedigree edge list is empty."));
    }
    validate_pedigree_acyclic(edges)?;

    // Gather all individuals (explicit rows + any referenced founders) preserving input encounter order
    let mut parents: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut rank_of: HashMap<String, usize> = HashMap::new();
    let mut next_rank = 0usize;
    let mut assign_rank = |id: &str| {
        if !rank_of.contains_key(id) {
            rank_of.insert(id.to_owned(), next_rank);
            next_rank += 1;
        }
    };
    for e in edges {
        let child = e.child_code.trim().to_string();
        let sire = if is_unknown_parent(&e.sire_code) {
            "0".to_string()
        } else {
            e.sire_code.trim().to_string()
        };
        let dam = if is_unknown_parent(&e.dam_code) {
            "0".to_string()
        } else {
            e.dam_code.trim().to_string()
        };
        if sire != "0" {
            assign_rank(&sire);
            parents
                .entry(sire.clone())
                .or_insert_with(|| ("0".to_string(), "0".to_string()));
        }
        if dam != "0" {
            assign_rank(&dam);
            parents
                .entry(dam.clone())
                .or_insert_with(|| ("0".to_string(), "0".to_string()));
        }
        assign_rank(&child);
        parents.insert(child, (sire, dam));
    }

    // Kahn's topological sort with deterministic original-input tie-breaking
    let mut in_deg: BTreeMap<String, usize> = BTreeMap::new();
    let mut children_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (id, (s, d)) in &parents {
        let mut deg = 0usize;
        if s != "0" {
            deg += 1;
            children_of.entry(s.clone()).or_default().push(id.clone());
        }
        if d != "0" && d != s {
            deg += 1;
            children_of.entry(d.clone()).or_default().push(id.clone());
        }
        in_deg.insert(id.clone(), deg);
    }

    let mut queue: BinaryHeap<Reverse<(usize, String)>> = in_deg
        .iter()
        .filter(|&(_, deg)| *deg == 0)
        .map(|(k, _)| Reverse((rank_of[k], k.clone())))
        .collect();
    let mut order = Vec::with_capacity(parents.len());
    while let Some(Reverse((_, node))) = queue.pop() {
        order.push(node.clone());
        if let Some(kids) = children_of.get(&node) {
            for k in kids {
                if let Some(d) = in_deg.get_mut(k) {
                    *d = d.saturating_sub(1);
                    if *d == 0 {
                        queue.push(Reverse((rank_of[k], k.clone())));
                    }
                }
            }
        }
    }
    if order.len() != parents.len() {
        return Err(Error::Invalid("Pedigree contains an unresolvable cycle."));
    }

    let n = order.len();
    let idx_of: HashMap<String, usize> = order
        .iter()
        .enumerate()
        .map(|(i, id)| (id.clone(), i))
        .collect();
    let mut a = vec![vec![0.0f64; n]; n];
    let mut stats = Vec::with_capacity(n);
    let mut founder_count = 0usize;
    let mut sum_f = 0.0f64;
    let mut max_f = 0.0f64;

    for (i, id) in order.iter().enumerate() {
        let (sire, dam) = &parents[id];
        let s_idx = idx_of.get(sire).copied();
        let d_idx = idx_of.get(dam).copied();
        if s_idx.is_none() && d_idx.is_none() {
            founder_count += 1;
        }
        for j in 0..i {
            let a_sj = s_idx.map(|si| a[si][j]).unwrap_or(0.0);
            let a_dj = d_idx.map(|di| a[di][j]).unwrap_or(0.0);
            let val = 0.5 * (a_sj + a_dj);
            a[i][j] = val;
            a[j][i] = val;
        }
        let a_sd = match (s_idx, d_idx) {
            (Some(si), Some(di)) => a[si][di],
            _ => 0.0,
        };
        let diag = 1.0 + 0.5 * a_sd;
        a[i][i] = diag;
        let f_i = diag - 1.0;
        sum_f += f_i;
        max_f = max_f.max(f_i);
        stats.push(PedigreeIndividualStat {
            accession_code: id.clone(),
            sire_code: sire.clone(),
            dam_code: dam.clone(),
            inbreeding_f: f_i,
            diagonal_a: diag,
            is_founder: s_idx.is_none() && d_idx.is_none(),
        });
    }

    Ok(PedigreeAMatrixResult {
        method: "Henderson (1976) Tabular Numerator Relationship Matrix A".to_string(),
        individuals: order,
        matrix: a,
        individual_stats: stats,
        founder_count,
        mean_inbreeding: sum_f / n.max(1) as f64,
        max_inbreeding: max_f,
        warnings: vec![],
        limitations: vec![
            "Assumes unrelated base-population founders (sire=0, dam=0 -> F=0).".to_string(),
            "Pedigree-based expectation A does not capture Mendelian sampling variance within full-sib families.".to_string(),
        ],
    })
}
