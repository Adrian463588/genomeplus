//! Bounded-memory AG5 Single-Cell Omics Sparse CSR Pipeline (`R08 brisc` adaptation).
//! Operates strictly on sparse CSR counts (`MAX_NNZ = 5_000_000`) to stay well under
//! 16 GB Windows x64 workstation RAM limits; preserves existing `single_cell.rs` untouched.

use crate::{Error, local_file, process_util};
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    time::Duration,
};

pub const MAX_NNZ: usize = 5_000_000;
pub const MAX_CELLS_SPARSE: usize = 50_000;
pub const MAX_GENES_SPARSE: usize = 30_000;
const MAX_HVG_CAP: usize = 500;
const HDF5_MAGIC: &[u8; 8] = b"\x89HDF\r\n\x1a\n";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SparseScConfig {
    pub k_clusters: usize,
    pub n_pcs: usize,
    pub top_hvgs: usize,
    pub min_genes: usize,
    pub min_counts: f64,
    pub max_mito_pct: f64,
    pub seed: u64,
    pub genes_as_rows: bool,
}

impl Default for SparseScConfig {
    fn default() -> Self {
        Self {
            k_clusters: 3,
            n_pcs: 4,
            top_hvgs: 200,
            min_genes: 1,
            min_counts: 1.0,
            max_mito_pct: 50.0,
            seed: 42,
            genes_as_rows: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SparseCsrMatrix {
    pub n_cells: usize,
    pub n_genes: usize,
    pub cell_ids: Vec<String>,
    pub gene_ids: Vec<String>,
    pub indptr: Vec<usize>,
    pub indices: Vec<usize>,
    pub data: Vec<f64>,
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct H5adRuntimeCapability {
    pub available: bool,
    pub python_path: Option<String>,
    pub anndata_version: Option<String>,
    pub h5py_version: Option<String>,
    pub brisc_installed: bool,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SparseCellPoint {
    pub cell_id: String,
    pub pc1: f64,
    pub pc2: f64,
    pub cluster: usize,
    pub total_counts: f64,
    pub genes_detected: usize,
    pub mito_pct: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SparseClusterSummary {
    pub cluster: usize,
    pub cell_count: usize,
    pub mean_counts: f64,
    pub mean_genes: f64,
    pub pseudobulk_total: f64,
    pub top_markers: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SparseSingleCellResult {
    pub input_sha256: String,
    pub input_format: String,
    pub n_cells_raw: usize,
    pub n_cells_retained: usize,
    pub n_genes: usize,
    pub nnz_raw: usize,
    pub hvg_selected: usize,
    pub n_pcs: usize,
    pub k_clusters: usize,
    pub seed: u64,
    pub explained_variance_ratio: Vec<f64>,
    pub points_preview: Vec<SparseCellPoint>,
    pub clusters: Vec<SparseClusterSummary>,
    pub top_hvg_genes: Vec<String>,
    pub limitations: Vec<String>,
}

fn open_text_and_hash(path: &Path) -> Result<(Box<dyn BufRead>, String), Error> {
    let mut f = local_file::open_regular(path)?;
    if f.metadata()?.len() > local_file::MAX_IMPORT_BYTES {
        return Err(Error::Invalid("Single-cell file exceeds 4 GiB limit."));
    }
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut first2 = [0u8; 2];
    let mut got2 = false;
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        if !got2 && n >= 2 {
            first2 = [buf[0], buf[1]];
            got2 = true;
        }
        hasher.update(&buf[..n]);
    }
    let sha = format!("{:x}", hasher.finalize());

    let f2 = local_file::open_regular(path)?;
    let reader: Box<dyn BufRead> = if got2 && first2 == [0x1f, 0x8b] {
        Box::new(BufReader::new(MultiGzDecoder::new(BufReader::new(f2))))
    } else {
        Box::new(BufReader::new(f2))
    };
    Ok((reader, sha))
}

fn read_id_list(path: Option<&Path>, expected: usize, prefix: &str) -> Result<Vec<String>, Error> {
    let Some(p) = path else {
        return Ok((0..expected).map(|i| format!("{prefix}_{i}")).collect());
    };
    let (mut r, _) = open_text_and_hash(p)?;
    let mut ids = Vec::with_capacity(expected);
    let mut line = String::new();
    while r.read_line(&mut line)? > 0 {
        let s = line.trim();
        if !s.is_empty() {
            // Handle 10x features.tsv (`gene_id\tgene_symbol\tfeature_type`) -> prefer gene_symbol if present
            let cols: Vec<&str> = s.split('\t').collect();
            let pick = if cols.len() >= 2 && !cols[1].trim().is_empty() {
                cols[1].trim()
            } else {
                cols[0].trim()
            };
            ids.push(pick.to_owned());
        }
        line.clear();
    }
    if ids.len() != expected {
        return Err(Error::Invalid(
            "Barcodes or features TSV line count does not match MatrixMarket header dimensions.",
        ));
    }
    Ok(ids)
}

/// Loads a bounded 10x/MatrixMarket `.mtx` or `.mtx.gz` sparse matrix into cell-major CSR.
pub fn load_mtx_csr(
    mtx_path: &Path,
    barcodes_path: Option<&Path>,
    features_path: Option<&Path>,
    genes_as_rows: bool,
) -> Result<SparseCsrMatrix, Error> {
    let (mut reader, sha256) = open_text_and_hash(mtx_path)?;
    let mut line = String::new();

    // Header banner
    if reader.read_line(&mut line)? == 0 || !line.trim_start().starts_with("%%MatrixMarket") {
        return Err(Error::Invalid(
            "Invalid MatrixMarket file: missing %%MatrixMarket header banner.",
        ));
    }
    if !line.to_ascii_lowercase().contains("coordinate") {
        return Err(Error::Invalid(
            "Only sparse coordinate MatrixMarket matrices are supported.",
        ));
    }

    // Skip comments until dimension line `rows cols nnz`
    let (rows, cols, nnz) = loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Err(Error::Invalid(
                "Truncated MatrixMarket file: missing dimensions.",
            ));
        }
        let s = line.trim();
        if s.is_empty() || s.starts_with('%') {
            continue;
        }
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() != 3 {
            return Err(Error::Invalid("Invalid MatrixMarket dimension line."));
        }
        let r: usize = parts[0]
            .parse()
            .map_err(|_| Error::Invalid("Invalid MatrixMarket row count."))?;
        let c: usize = parts[1]
            .parse()
            .map_err(|_| Error::Invalid("Invalid MatrixMarket col count."))?;
        let n: usize = parts[2]
            .parse()
            .map_err(|_| Error::Invalid("Invalid MatrixMarket nnz count."))?;
        break (r, c, n);
    };

    let (n_genes, n_cells) = if genes_as_rows {
        (rows, cols)
    } else {
        (cols, rows)
    };
    if n_cells == 0 || n_genes == 0 || n_cells > MAX_CELLS_SPARSE || n_genes > MAX_GENES_SPARSE {
        return Err(Error::Invalid(
            "Sparse matrix dimensions exceed bounded workstation caps (<= 50,000 cells, <= 30,000 genes).",
        ));
    }
    if nnz > MAX_NNZ {
        return Err(Error::Invalid(
            "Sparse non-zero entry count exceeds 5,000,000 NNZ safety bound.",
        ));
    }

    let cell_ids = read_id_list(barcodes_path, n_cells, "cell")?;
    let gene_ids = read_id_list(features_path, n_genes, "gene")?;

    let mut row_entries: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n_cells];
    let mut parsed_nnz = 0usize;

    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let s = line.trim();
        if s.is_empty() || s.starts_with('%') {
            continue;
        }
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() < 3 {
            return Err(Error::Invalid("Malformed MatrixMarket coordinate triplet."));
        }
        let r1: usize = parts[0]
            .parse()
            .map_err(|_| Error::Invalid("Invalid 1-based row index."))?;
        let c1: usize = parts[1]
            .parse()
            .map_err(|_| Error::Invalid("Invalid 1-based column index."))?;
        let v: f64 = parts[2]
            .parse()
            .map_err(|_| Error::Invalid("Invalid numeric count in MatrixMarket entry."))?;
        if !v.is_finite() || v < 0.0 {
            return Err(Error::Invalid(
                "Single-cell MatrixMarket counts must be finite and non-negative.",
            ));
        }
        if r1 == 0 || r1 > rows || c1 == 0 || c1 > cols {
            return Err(Error::Invalid(
                "MatrixMarket coordinate index out of bounds.",
            ));
        }
        let (cell_idx, gene_idx) = if genes_as_rows {
            (c1 - 1, r1 - 1)
        } else {
            (r1 - 1, c1 - 1)
        };
        if v > 0.0 {
            row_entries[cell_idx].push((gene_idx, v));
        }
        parsed_nnz += 1;
        if parsed_nnz > MAX_NNZ {
            return Err(Error::Invalid("Exceeded 5,000,000 non-zero entry guard."));
        }
    }

    if parsed_nnz != nnz {
        return Err(Error::Invalid(
            "MatrixMarket NNZ entry count does not match declared header count.",
        ));
    }

    let mut indptr = Vec::with_capacity(n_cells + 1);
    let mut indices = Vec::with_capacity(parsed_nnz);
    let mut data = Vec::with_capacity(parsed_nnz);
    indptr.push(0);
    for mut entries in row_entries {
        entries.sort_unstable_by_key(|(g, _)| *g);
        for (g, val) in entries {
            indices.push(g);
            data.push(val);
        }
        indptr.push(indices.len());
    }

    Ok(SparseCsrMatrix {
        n_cells,
        n_genes,
        cell_ids,
        gene_ids,
        indptr,
        indices,
        data,
        sha256,
    })
}

/// Detects optional local Python `anndata` / `h5py` reader for HDF5 `.h5ad` extraction.
pub fn detect_h5ad_runtime(repo_root: &Path) -> H5adRuntimeCapability {
    let mut candidates = vec![repo_root.join("output/rna-venv/Scripts/python.exe")];
    if let Ok(cwd) = std::env::current_dir() {
        for anc in cwd.ancestors().take(4) {
            let cand = anc.join("output/rna-venv/Scripts/python.exe");
            if !candidates.contains(&cand) {
                candidates.push(cand);
            }
        }
    }
    let py = candidates
        .into_iter()
        .find(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned());
    let bin = py.as_deref().unwrap_or("python");
    let probe_code = "import json, importlib.util as u; out={'ad':None,'h5':None,'brisc':bool(u.find_spec('brisc'))}; \
        \nif u.find_spec('anndata'): import anndata; out['ad']=getattr(anndata,'__version__','installed')\n\
        if u.find_spec('h5py'): import h5py; out['h5']=getattr(h5py,'__version__','installed')\n\
        print(json.dumps(out))";
    let mut probe = process_util::hidden_command(bin);
    probe.args(["-c", probe_code]);
    if let Ok(out) =
        process_util::run_output_with_timeout(&mut probe, Duration::from_secs(10), 64 * 1024)
        && out.status.success()
        && let Ok(v) = serde_json::from_slice::<serde_json::Value>(&out.stdout)
    {
        let ad = v.get("ad").and_then(|x| x.as_str()).map(str::to_owned);
        let h5 = v.get("h5").and_then(|x| x.as_str()).map(str::to_owned);
        let brisc = v.get("brisc").and_then(|x| x.as_bool()).unwrap_or(false);
        let avail = ad.is_some() && h5.is_some();
        return H5adRuntimeCapability {
            available: avail,
            python_path: Some(bin.to_owned()),
            anndata_version: ad,
            h5py_version: h5,
            brisc_installed: brisc,
            note: if avail {
                "Local Python anndata + h5py runtime ready for bounded sparse .h5ad CSR extraction."
                    .into()
            } else {
                "anndata/h5py missing; .mtx/.mtx.gz runs natively in Rust while .h5ad requires anndata+h5py.".into()
            },
        };
    }

    H5adRuntimeCapability {
        available: false,
        python_path: None,
        anndata_version: None,
        h5py_version: None,
        brisc_installed: false,
        note: "Python anndata/h5py runtime not detected; use native Rust .mtx/.mtx.gz input or provision venv.".into(),
    }
}

/// Validates HDF5 signature cleanly and delegates bounded sparse extraction of `.h5ad` via venv `anndata` -> MatrixMarket temp.
pub fn load_h5ad_csr(repo_root: &Path, h5ad_path: &Path) -> Result<SparseCsrMatrix, Error> {
    let mut f = local_file::open_regular(h5ad_path)?;
    if f.metadata()?.len() > local_file::MAX_IMPORT_BYTES {
        return Err(Error::Invalid(".h5ad file exceeds 4 GiB limit."));
    }
    let mut magic = [0u8; 8];
    if f.read_exact(&mut magic).is_err() || &magic != HDF5_MAGIC {
        return Err(Error::Invalid(
            "Malformed .h5ad file: missing HDF5 magic signature.",
        ));
    }
    let cap = detect_h5ad_runtime(repo_root);
    let py = cap
        .python_path
        .filter(|_| cap.available)
        .ok_or(Error::Invalid(
            "Local Python anndata+h5py runtime unavailable for .h5ad extraction; convert to MatrixMarket .mtx or install anndata.",
        ))?;

    let tmp_dir = tempfile::tempdir()?;
    let mtx_out = tmp_dir.path().join("x.mtx");
    let obs_out = tmp_dir.path().join("obs.tsv");
    let var_out = tmp_dir.path().join("var.tsv");
    let script_path = tmp_dir.path().join("extract_h5ad.py");

    let script = r#"
import sys, anndata, scipy.sparse as sp
src, mtx_p, obs_p, var_p = sys.argv[1:5]
ad = anndata.read_h5ad(src, backed='r')
n_obs, n_vars = ad.shape
if n_obs > 50000 or n_vars > 30000:
    raise ValueError("H5AD dimensions exceed bounded workstation guard")
X = ad.X[:]
if not sp.issparse(X):
    X = sp.csr_matrix(X)
X = X.tocsr()
if X.nnz > 5000000:
    raise ValueError("H5AD nnz exceeds 5,000,000 guard")
with open(obs_p, "w", encoding="utf-8") as fh:
    for oid in ad.obs_names:
        fh.write(f"{oid}\n")
with open(var_p, "w", encoding="utf-8") as fh:
    for vid in ad.var_names:
        fh.write(f"{vid}\n")
coo = X.tocoo()
with open(mtx_p, "w", encoding="utf-8") as fh:
    fh.write("%%MatrixMarket matrix coordinate real general\n")
    fh.write(f"{n_obs} {n_vars} {coo.nnz}\n")
    for r, c, v in zip(coo.row, coo.col, coo.data):
        fh.write(f"{int(r)+1} {int(c)+1} {float(v)}\n")
"#;
    let mut sf = File::create(&script_path)?;
    sf.write_all(script.as_bytes())?;
    drop(sf);

    let mut extract = process_util::hidden_command(&py);
    extract.args([
        script_path.to_string_lossy().as_ref(),
        h5ad_path.to_string_lossy().as_ref(),
        mtx_out.to_string_lossy().as_ref(),
        obs_out.to_string_lossy().as_ref(),
        var_out.to_string_lossy().as_ref(),
    ]);
    let out = process_util::run_output_with_timeout(
        &mut extract,
        Duration::from_secs(120),
        2 * 1024 * 1024,
    )?;
    if !out.status.success() {
        return Err(Error::Invalid(
            "Bounded .h5ad sparse extraction failed (unsupported matrix or exceeded dimension/NNZ guard).",
        ));
    }
    let (orig_sha, _) = crate::formats::hash_regular_file(h5ad_path)?;
    let mut csr = load_mtx_csr(&mtx_out, Some(&obs_out), Some(&var_out), false)?;
    csr.sha256 = orig_sha;
    let _ = fs::remove_dir_all(tmp_dir.path());
    Ok(csr)
}

fn splitmix64(state: &mut u64) -> f64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^= z >> 31;
    (z as f64) / (u64::MAX as f64)
}

/// Runs sparse QC, log1p-CP10K normalization, CSR gene HVG selection (`R08`),
/// deterministic seeded power-iteration PCA, and seeded k-means clustering.
pub fn run_sparse_sc_pipeline(
    csr: &SparseCsrMatrix,
    cfg: &SparseScConfig,
    input_format: &str,
) -> Result<SparseSingleCellResult, Error> {
    if !(2..=8).contains(&cfg.k_clusters) {
        return Err(Error::Invalid("Cluster count k must be between 2 and 8."));
    }
    if !(2..=10).contains(&cfg.n_pcs) {
        return Err(Error::Invalid(
            "PCA components n_pcs must be between 2 and 10.",
        ));
    }

    let mito_mask: Vec<bool> = csr
        .gene_ids
        .iter()
        .map(|g| {
            let up = g.to_ascii_uppercase();
            up.starts_with("MT-") || up.starts_with("MT.")
        })
        .collect();

    struct RetainedCell {
        orig_idx: usize,
        total: f64,
        genes_detected: usize,
        mito_pct: f64,
    }
    let mut retained: Vec<RetainedCell> = Vec::new();
    for cell_i in 0..csr.n_cells {
        let start = csr.indptr[cell_i];
        let end = csr.indptr[cell_i + 1];
        let mut total = 0.0f64;
        let mut detected = 0usize;
        let mut mito = 0.0f64;
        for idx in start..end {
            let v = csr.data[idx];
            if v > 0.0 {
                total += v;
                detected += 1;
                if mito_mask[csr.indices[idx]] {
                    mito += v;
                }
            }
        }
        let mito_pct = if total > 0.0 {
            (mito / total) * 100.0
        } else {
            0.0
        };
        if detected >= cfg.min_genes && total >= cfg.min_counts && mito_pct <= cfg.max_mito_pct {
            retained.push(RetainedCell {
                orig_idx: cell_i,
                total,
                genes_detected: detected,
                mito_pct,
            });
        }
    }

    let n_ret = retained.len();
    if n_ret < cfg.k_clusters || n_ret < 3 {
        return Err(Error::Invalid(
            "Too few cells passed QC filters for clustering.",
        ));
    }

    // 1. Exact streaming CSR log1p-CP10K gene sums and squared sums (`R08 hvg.pyx` formula)
    let mut g_sum = vec![0.0f64; csr.n_genes];
    let mut g_sum_sq = vec![0.0f64; csr.n_genes];
    for rc in &retained {
        let scale = 10_000.0 / rc.total;
        let start = csr.indptr[rc.orig_idx];
        let end = csr.indptr[rc.orig_idx + 1];
        for idx in start..end {
            let g = csr.indices[idx];
            let norm = (csr.data[idx] * scale).ln_1p();
            g_sum[g] += norm;
            g_sum_sq[g] += norm * norm;
        }
    }

    let n_f = n_ret as f64;
    let mut gene_vars: Vec<(usize, f64)> = (0..csr.n_genes)
        .map(|g| {
            let var = ((n_f * g_sum_sq[g]) - (g_sum[g] * g_sum[g])) / (n_f * (n_f - 1.0));
            (g, if var.is_finite() { var.max(0.0) } else { 0.0 })
        })
        .collect();
    gene_vars.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let hvg_k = cfg.top_hvgs.clamp(2, MAX_HVG_CAP).min(csr.n_genes);
    let hvg_cols: Vec<usize> = gene_vars.iter().take(hvg_k).map(|(g, _)| *g).collect();
    let mut gene_to_hvg = vec![usize::MAX; csr.n_genes];
    for (pos, &g) in hvg_cols.iter().enumerate() {
        gene_to_hvg[g] = pos;
    }

    // Materialize ONLY the bounded `[n_ret x hvg_k]` standardized slice (`<= 50k * 500`, zero full gene densification)
    let mut mat = vec![0.0f64; n_ret * hvg_k];
    let mut hvg_means = vec![0.0f64; hvg_k];
    let mut hvg_stds = vec![1.0f64; hvg_k];
    for (hi, &g) in hvg_cols.iter().enumerate() {
        hvg_means[hi] = g_sum[g] / n_f;
        let v = ((n_f * g_sum_sq[g]) - (g_sum[g] * g_sum[g])) / (n_f * (n_f - 1.0));
        hvg_stds[hi] = v.max(1e-12).sqrt();
    }
    for (ri, rc) in retained.iter().enumerate() {
        let base = ri * hvg_k;
        for hi in 0..hvg_k {
            mat[base + hi] = -hvg_means[hi] / hvg_stds[hi];
        }
        let scale = 10_000.0 / rc.total;
        let start = csr.indptr[rc.orig_idx];
        let end = csr.indptr[rc.orig_idx + 1];
        for idx in start..end {
            let hi = gene_to_hvg[csr.indices[idx]];
            if hi != usize::MAX {
                let norm = (csr.data[idx] * scale).ln_1p();
                mat[base + hi] = (norm - hvg_means[hi]) / hvg_stds[hi];
            }
        }
    }

    // 2. Seeded deterministic deflated power-iteration PCA on standardized `[n_ret x hvg_k]`
    let n_pcs = cfg.n_pcs.min(hvg_k).min(n_ret);
    let mut rng_state = cfg.seed ^ 0x5555_aaaa_1234_9876;
    let total_var: f64 = mat.iter().map(|x| x * x).sum::<f64>().max(1e-12);
    let mut work = mat;
    let mut pcs = vec![vec![0.0f64; n_ret]; n_pcs];
    let mut exp_ratios = Vec::with_capacity(n_pcs);

    for pc_slot in pcs.iter_mut().take(n_pcs) {
        let mut v: Vec<f64> = (0..hvg_k)
            .map(|_| splitmix64(&mut rng_state) - 0.5)
            .collect();
        let vn: f64 = v.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-12);
        for x in &mut v {
            *x /= vn;
        }
        let mut scores = vec![0.0f64; n_ret];
        for _iter in 0..24 {
            // scores = X * v
            for (ri, s_ref) in scores.iter_mut().enumerate() {
                let row = &work[ri * hvg_k..(ri + 1) * hvg_k];
                *s_ref = row.iter().zip(v.iter()).map(|(a, b)| a * b).sum();
            }
            // v_new = X^T * scores
            let mut v_next = vec![0.0f64; hvg_k];
            for (ri, &s) in scores.iter().enumerate() {
                let row = &work[ri * hvg_k..(ri + 1) * hvg_k];
                for (vj, &x) in v_next.iter_mut().zip(row.iter()) {
                    *vj += s * x;
                }
            }
            let norm_v: f64 = v_next.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-12);
            for x in &mut v_next {
                *x /= norm_v;
            }
            v = v_next;
        }
        for (ri, s_ref) in scores.iter_mut().enumerate() {
            let row = &work[ri * hvg_k..(ri + 1) * hvg_k];
            *s_ref = row.iter().zip(v.iter()).map(|(a, b)| a * b).sum();
        }
        let s_var: f64 = scores.iter().map(|s| s * s).sum();
        exp_ratios.push((s_var / total_var).clamp(0.0, 1.0));
        *pc_slot = scores.clone();

        // Rank-1 deflation: work -= scores * v^T
        for (ri, &s) in scores.iter().enumerate() {
            let row = &mut work[ri * hvg_k..(ri + 1) * hvg_k];
            for (hi, val) in row.iter_mut().enumerate() {
                *val -= s * v[hi];
            }
        }
    }

    // 3. Seeded deterministic k-means on PCA coordinates
    let k = cfg.k_clusters;
    let mut cent_ids: Vec<usize> = (0..n_ret).collect();
    for i in (1..cent_ids.len()).rev() {
        let j = ((splitmix64(&mut rng_state) * ((i + 1) as f64)) as usize).min(i);
        cent_ids.swap(i, j);
    }
    let mut centroids: Vec<Vec<f64>> = cent_ids
        .iter()
        .take(k)
        .map(|&ri| (0..n_pcs).map(|c| pcs[c][ri]).collect())
        .collect();
    let mut assign = vec![0usize; n_ret];
    for _ in 0..25 {
        let mut changed = false;
        for ri in 0..n_ret {
            let mut best_c = 0usize;
            let mut best_d = f64::INFINITY;
            for (ci, cen) in centroids.iter().enumerate() {
                let d: f64 = (0..n_pcs)
                    .map(|c| {
                        let diff = pcs[c][ri] - cen[c];
                        diff * diff
                    })
                    .sum();
                if d < best_d {
                    best_d = d;
                    best_c = ci;
                }
            }
            if assign[ri] != best_c {
                assign[ri] = best_c;
                changed = true;
            }
        }
        if !changed {
            break;
        }
        let mut sums = vec![vec![0.0f64; n_pcs]; k];
        let mut counts = vec![0usize; k];
        for ri in 0..n_ret {
            let c = assign[ri];
            counts[c] += 1;
            for p in 0..n_pcs {
                sums[c][p] += pcs[p][ri];
            }
        }
        for ci in 0..k {
            if counts[ci] > 0 {
                for p in 0..n_pcs {
                    centroids[ci][p] = sums[ci][p] / counts[ci] as f64;
                }
            }
        }
    }

    // 4. Pseudobulk counts & top marker genes per cluster from sparse CSR
    let mut cluster_gene_sums = vec![vec![0.0f64; hvg_k]; k];
    let mut c_counts = vec![0usize; k];
    let mut c_totals = vec![0.0f64; k];
    let mut c_genes_sum = vec![0usize; k];
    for (ri, rc) in retained.iter().enumerate() {
        let cl = assign[ri];
        c_counts[cl] += 1;
        c_totals[cl] += rc.total;
        c_genes_sum[cl] += rc.genes_detected;
        let start = csr.indptr[rc.orig_idx];
        let end = csr.indptr[rc.orig_idx + 1];
        for idx in start..end {
            let hi = gene_to_hvg[csr.indices[idx]];
            if hi != usize::MAX {
                cluster_gene_sums[cl][hi] += csr.data[idx];
            }
        }
    }

    let mut clusters = Vec::with_capacity(k);
    for cl in 0..k {
        let n_cl = c_counts[cl];
        let mut gene_scores: Vec<(usize, f64)> = cluster_gene_sums[cl]
            .iter()
            .enumerate()
            .map(|(hi, &s)| (hvg_cols[hi], s))
            .collect();
        gene_scores.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
        let top_markers = gene_scores
            .into_iter()
            .take(5)
            .filter(|(_, s)| *s > 0.0)
            .map(|(g, _)| csr.gene_ids[g].clone())
            .collect();
        clusters.push(SparseClusterSummary {
            cluster: cl,
            cell_count: n_cl,
            mean_counts: if n_cl > 0 {
                c_totals[cl] / n_cl as f64
            } else {
                0.0
            },
            mean_genes: if n_cl > 0 {
                c_genes_sum[cl] as f64 / n_cl as f64
            } else {
                0.0
            },
            pseudobulk_total: c_totals[cl],
            top_markers,
        });
    }

    let stride = (n_ret / 1500).max(1);
    let points_preview: Vec<SparseCellPoint> = retained
        .iter()
        .enumerate()
        .step_by(stride)
        .map(|(ri, rc)| SparseCellPoint {
            cell_id: csr.cell_ids[rc.orig_idx].clone(),
            pc1: pcs[0][ri],
            pc2: if n_pcs >= 2 { pcs[1][ri] } else { 0.0 },
            cluster: assign[ri],
            total_counts: rc.total,
            genes_detected: rc.genes_detected,
            mito_pct: rc.mito_pct,
        })
        .collect();

    Ok(SparseSingleCellResult {
        input_sha256: csr.sha256.clone(),
        input_format: input_format.to_owned(),
        n_cells_raw: csr.n_cells,
        n_cells_retained: n_ret,
        n_genes: csr.n_genes,
        nnz_raw: csr.data.len(),
        hvg_selected: hvg_k,
        n_pcs,
        k_clusters: k,
        seed: cfg.seed,
        explained_variance_ratio: exp_ratios,
        points_preview,
        clusters,
        top_hvg_genes: hvg_cols.iter().take(20).map(|&g| csr.gene_ids[g].clone()).collect(),
        limitations: vec![
            "Cluster labels are exploratory k-means partitions in log1p-CP10K HVG PCA space; marker validation requires differential expression.".into(),
            "Bounded CSR allocation avoids full cell x gene dense matrix expansion on 16 GB workstations.".into(),
        ],
    })
}
