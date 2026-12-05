//! Single-cell expression QC, CP10K log-normalization, deterministic 2D PCA, and k-means clustering.
use crate::{Error, formats, local_file};
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Read},
    path::Path,
};

const MAX_CELLS: usize = 5_000;
const MAX_GENES: usize = 5_000;
const MAX_HVGS: usize = 500;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SingleCellPoint {
    pub cell_id: String,
    pub pc1: f64,
    pub pc2: f64,
    pub cluster: usize,
    pub total_counts: f64,
    pub genes_detected: usize,
    pub mito_pct: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClusterSummary {
    pub cluster: usize,
    pub cell_count: usize,
    pub mean_counts: f64,
    pub mean_genes: f64,
    pub top_markers: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SingleCellResult {
    pub input_sha256: String,
    pub total_cells: usize,
    pub retained_cells: usize,
    pub total_genes: usize,
    pub hvg_count: usize,
    pub k_clusters: usize,
    pub silhouette_score: Option<f64>,
    pub explained_variance_ratio: [f64; 2],
    pub cells: Vec<SingleCellPoint>,
    pub clusters: Vec<ClusterSummary>,
    pub method: String,
    pub limitations: Vec<String>,
}

pub fn analyze_single_cell(path: &Path, k_clusters: usize) -> Result<SingleCellResult, Error> {
    if !(2..=8).contains(&k_clusters) {
        return Err(Error::Invalid("Select between 2 and 8 clusters."));
    }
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

    let mut lines = reader.lines();
    let header_line = lines
        .next()
        .ok_or(Error::Invalid("Single-cell matrix is empty."))??;
    let sep = if header_line.contains('\t') {
        '\t'
    } else {
        ','
    };
    let header_parts: Vec<String> = header_line
        .trim_end_matches(['\r', '\n'])
        .split(sep)
        .map(|s| s.trim().to_owned())
        .collect();
    if header_parts.len() < 4 || header_parts.len() - 1 > MAX_GENES {
        return Err(Error::Invalid(
            "Single-cell matrix must contain 3 to 5,000 genes.",
        ));
    }
    let genes = header_parts[1..].to_vec();
    let n_genes = genes.len();
    let mito_mask: Vec<bool> = genes
        .iter()
        .map(|g| {
            let up = g.to_ascii_uppercase();
            up.starts_with("MT-") || up.starts_with("MT.")
        })
        .collect();

    let mut raw_ids = Vec::new();
    let mut raw_counts: Vec<Vec<f64>> = Vec::new();
    for line in lines {
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            continue;
        }
        let cols: Vec<_> = line.split(sep).collect();
        if cols.len() != n_genes + 1 || cols[0].trim().is_empty() {
            return Err(Error::Invalid("Single-cell matrix row shape mismatch."));
        }
        let mut row = Vec::with_capacity(n_genes);
        for c in &cols[1..] {
            let v: f64 = c
                .trim()
                .parse()
                .map_err(|_| Error::Invalid("Single-cell matrix must contain numbers."))?;
            if !v.is_finite() || v < 0.0 {
                return Err(Error::Invalid("Single-cell counts must be non-negative."));
            }
            row.push(v);
        }
        raw_ids.push(cols[0].trim().to_owned());
        raw_counts.push(row);
        if raw_ids.len() > MAX_CELLS {
            return Err(Error::Invalid("Single-cell matrix exceeds 5,000 cells."));
        }
    }

    let total_cells = raw_ids.len();
    if total_cells < k_clusters + 1 {
        return Err(Error::Invalid(
            "Single-cell matrix has too few cells for the selected cluster count.",
        ));
    }

    // Per-cell QC and CP10K log1p normalization
    let mut cell_ids = Vec::new();
    let mut cell_totals = Vec::new();
    let mut cell_detected = Vec::new();
    let mut cell_mito = Vec::new();
    let mut norm_matrix = Vec::new();

    for (id, row) in raw_ids.into_iter().zip(raw_counts) {
        let total: f64 = row.iter().sum();
        if total <= 0.0 {
            continue;
        }
        let detected = row.iter().filter(|&&v| v > 0.0).count();
        let mito_sum: f64 = row
            .iter()
            .zip(&mito_mask)
            .filter_map(|(&v, &m)| m.then_some(v))
            .sum();
        let norm: Vec<f64> = row
            .iter()
            .map(|&v| (10_000.0 * v / total).ln_1p())
            .collect();
        cell_ids.push(id);
        cell_totals.push(total);
        cell_detected.push(detected);
        cell_mito.push(100.0 * mito_sum / total);
        norm_matrix.push(norm);
    }

    let n_cells = norm_matrix.len();
    if n_cells < k_clusters + 1 {
        return Err(Error::Invalid(
            "Too few non-empty cells remain after QC filtering.",
        ));
    }

    // Select top HVGs by sample variance
    let mut gene_vars: Vec<(usize, f64)> = (0..n_genes)
        .map(|g| {
            let mean = norm_matrix.iter().map(|r| r[g]).sum::<f64>() / n_cells as f64;
            let var = norm_matrix
                .iter()
                .map(|r| (r[g] - mean).powi(2))
                .sum::<f64>()
                / (n_cells - 1) as f64;
            (g, var)
        })
        .collect();
    gene_vars.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    let hvg_indices: Vec<usize> = gene_vars
        .into_iter()
        .filter(|(_, v)| *v > 0.0)
        .take(MAX_HVGS)
        .map(|(g, _)| g)
        .collect();
    let p = hvg_indices.len();
    if p < 2 {
        return Err(Error::Invalid(
            "Single-cell matrix has fewer than 2 variable genes.",
        ));
    }

    // Center HVG matrix X (n_cells x p)
    let mut x = vec![vec![0.0; p]; n_cells];
    for (col_j, &g) in hvg_indices.iter().enumerate() {
        let mean = norm_matrix.iter().map(|r| r[g]).sum::<f64>() / n_cells as f64;
        for i in 0..n_cells {
            x[i][col_j] = norm_matrix[i][g] - mean;
        }
    }

    // Symmetric covariance matrix C = X^T X / (n - 1)
    let mut cov = vec![0.0f64; p * p];
    let denom = (n_cells - 1) as f64;
    for row in &x {
        for a in 0..p {
            let va = row[a];
            for b in a..p {
                cov[a * p + b] += va * row[b];
            }
        }
    }
    for a in 0..p {
        for b in a..p {
            let val = cov[a * p + b] / denom;
            cov[a * p + b] = val;
            cov[b * p + a] = val;
        }
    }

    let (eigenvalues, eigenvectors) = jacobi_eigen(&cov, p);
    let total_var: f64 = eigenvalues.iter().filter(|&&v| v > 0.0).sum();
    let pc_coords = project_top2(&x, &eigenvectors, p);
    let explained = if total_var > 0.0 {
        [
            (eigenvalues[0].max(0.0) / total_var),
            (eigenvalues[1].max(0.0) / total_var),
        ]
    } else {
        [0.0, 0.0]
    };

    // Cluster on top-2 PCA coordinates (or HVG space — 2D PCA coordinates give crisp, transparent clustering)
    let clusters_assign = deterministic_kmeans(&pc_coords, k_clusters);
    let silhouette_score = mean_silhouette(&pc_coords, &clusters_assign, k_clusters);

    let cells: Vec<SingleCellPoint> = (0..n_cells)
        .map(|i| SingleCellPoint {
            cell_id: cell_ids[i].clone(),
            pc1: pc_coords[i][0],
            pc2: pc_coords[i][1],
            cluster: clusters_assign[i],
            total_counts: cell_totals[i],
            genes_detected: cell_detected[i],
            mito_pct: cell_mito[i],
        })
        .collect();

    let mut cluster_summaries = Vec::with_capacity(k_clusters);
    for c in 0..k_clusters {
        let members: Vec<usize> = (0..n_cells).filter(|&i| clusters_assign[i] == c).collect();
        let count = members.len();
        let mean_counts = if count > 0 {
            members.iter().map(|&i| cell_totals[i]).sum::<f64>() / count as f64
        } else {
            0.0
        };
        let mean_genes = if count > 0 {
            members
                .iter()
                .map(|&i| cell_detected[i] as f64)
                .sum::<f64>()
                / count as f64
        } else {
            0.0
        };
        let mut marker_scores: Vec<(usize, f64)> = (0..n_genes)
            .map(|g| {
                let in_mean = if count > 0 {
                    members.iter().map(|&i| norm_matrix[i][g]).sum::<f64>() / count as f64
                } else {
                    0.0
                };
                let rest = n_cells - count;
                let out_mean = if rest > 0 {
                    (0..n_cells)
                        .filter(|&i| clusters_assign[i] != c)
                        .map(|i| norm_matrix[i][g])
                        .sum::<f64>()
                        / rest as f64
                } else {
                    0.0
                };
                (g, in_mean - out_mean)
            })
            .collect();
        marker_scores.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| genes[a.0].cmp(&genes[b.0]))
        });
        let top_markers = marker_scores
            .into_iter()
            .filter(|(_, diff)| *diff > 0.0)
            .take(3)
            .map(|(g, _)| genes[g].clone())
            .collect();
        cluster_summaries.push(ClusterSummary {
            cluster: c,
            cell_count: count,
            mean_counts,
            mean_genes,
            top_markers,
        });
    }

    Ok(SingleCellResult {
        input_sha256: sha256,
        total_cells,
        retained_cells: n_cells,
        total_genes: n_genes,
        hvg_count: p,
        k_clusters,
        silhouette_score,
        explained_variance_ratio: explained,
        cells,
        clusters: cluster_summaries,
        method: "CP10K log1p normalization -> top HVGs -> symmetric covariance PCA -> deterministic k-means".into(),
        limitations: vec![
            "Exploratory clustering depends on k and HVG selection; biological cell types require marker validation.".into(),
            "Bounded to 5,000 cells and 5,000 genes for workstation responsiveness.".into(),
        ],
    })
}

fn jacobi_eigen(matrix: &[f64], n: usize) -> (Vec<f64>, Vec<Vec<f64>>) {
    let mut a = matrix.to_vec();
    let mut v = vec![0.0f64; n * n];
    for i in 0..n {
        v[i * n + i] = 1.0;
    }
    let max_iter = 40 * n * n;
    for _ in 0..max_iter {
        let mut p = 0;
        let mut q = 1;
        let mut max_off = 0.0;
        for i in 0..n {
            for j in (i + 1)..n {
                let val = a[i * n + j].abs();
                if val > max_off {
                    max_off = val;
                    p = i;
                    q = j;
                }
            }
        }
        if max_off < 1e-12 {
            break;
        }
        let app = a[p * n + p];
        let aqq = a[q * n + q];
        let apq = a[p * n + q];
        let tau = (aqq - app) / (2.0 * apq);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;

        a[p * n + p] = app - t * apq;
        a[q * n + q] = aqq + t * apq;
        a[p * n + q] = 0.0;
        a[q * n + p] = 0.0;

        for r in 0..n {
            if r != p && r != q {
                let arp = a[r * n + p];
                let arq = a[r * n + q];
                let nrp = c * arp - s * arq;
                let nrq = s * arp + c * arq;
                a[r * n + p] = nrp;
                a[p * n + r] = nrp;
                a[r * n + q] = nrq;
                a[q * n + r] = nrq;
            }
        }
        for r in 0..n {
            let vrp = v[r * n + p];
            let vrq = v[r * n + q];
            v[r * n + p] = c * vrp - s * vrq;
            v[r * n + q] = s * vrp + c * vrq;
        }
    }

    let mut pairs: Vec<(f64, Vec<f64>)> = (0..n)
        .map(|col| {
            let mut vec = (0..n).map(|row| v[row * n + col]).collect::<Vec<_>>();
            // Canonical sign: largest-magnitude entry positive
            if let Some((_, &max_v)) = vec.iter().enumerate().max_by(|a, b| {
                a.1.abs()
                    .partial_cmp(&b.1.abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            }) && max_v < 0.0
            {
                for x in &mut vec {
                    *x = -*x;
                }
            }
            (a[col * n + col], vec)
        })
        .collect();
    pairs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let evals = pairs.iter().map(|(v, _)| *v).collect();
    let evecs = pairs.into_iter().map(|(_, vec)| vec).collect();
    (evals, evecs)
}

fn project_top2(x: &[Vec<f64>], evecs: &[Vec<f64>], p: usize) -> Vec<[f64; 2]> {
    x.iter()
        .map(|row| {
            let c1 = (0..p).map(|j| row[j] * evecs[0][j]).sum();
            let c2 = (0..p).map(|j| row[j] * evecs[1][j]).sum();
            [c1, c2]
        })
        .collect()
}

fn deterministic_kmeans(points: &[[f64; 2]], k: usize) -> Vec<usize> {
    let n = points.len();
    // Deterministic farthest-first seeding starting from the point with largest norm
    let first = (0..n)
        .max_by(|&a, &b| {
            let na = points[a][0].powi(2) + points[a][1].powi(2);
            let nb = points[b][0].powi(2) + points[b][1].powi(2);
            na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(0);
    let mut centroids = vec![points[first]];
    while centroids.len() < k {
        let next = (0..n)
            .max_by(|&a, &b| {
                let da = centroids
                    .iter()
                    .map(|c| (points[a][0] - c[0]).powi(2) + (points[a][1] - c[1]).powi(2))
                    .fold(f64::INFINITY, f64::min);
                let db = centroids
                    .iter()
                    .map(|c| (points[b][0] - c[0]).powi(2) + (points[b][1] - c[1]).powi(2))
                    .fold(f64::INFINITY, f64::min);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0);
        centroids.push(points[next]);
    }

    let mut assign = vec![0usize; n];
    for _ in 0..50 {
        let mut changed = false;
        for (i, pt) in points.iter().enumerate() {
            let best = (0..k)
                .min_by(|&a, &b| {
                    let da = (pt[0] - centroids[a][0]).powi(2) + (pt[1] - centroids[a][1]).powi(2);
                    let db = (pt[0] - centroids[b][0]).powi(2) + (pt[1] - centroids[b][1]).powi(2);
                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or(0);
            if assign[i] != best {
                assign[i] = best;
                changed = true;
            }
        }
        if !changed {
            break;
        }
        for (c, centroid) in centroids.iter_mut().enumerate() {
            let mut sx = 0.0;
            let mut sy = 0.0;
            let mut cnt = 0usize;
            for (i, pt) in points.iter().enumerate() {
                if assign[i] == c {
                    sx += pt[0];
                    sy += pt[1];
                    cnt += 1;
                }
            }
            if cnt > 0 {
                centroid[0] = sx / cnt as f64;
                centroid[1] = sy / cnt as f64;
            }
        }
    }
    assign
}

fn mean_silhouette(points: &[[f64; 2]], assign: &[usize], k: usize) -> Option<f64> {
    let n = points.len();
    if n < 3 || k < 2 {
        return None;
    }
    let dist = |i: usize, j: usize| {
        ((points[i][0] - points[j][0]).powi(2) + (points[i][1] - points[j][1]).powi(2)).sqrt()
    };
    let mut sum = 0.0;
    let mut counted = 0usize;
    for i in 0..n {
        let ci = assign[i];
        let same: Vec<usize> = (0..n).filter(|&j| j != i && assign[j] == ci).collect();
        if same.is_empty() {
            continue;
        }
        let a = same.iter().map(|&j| dist(i, j)).sum::<f64>() / same.len() as f64;
        let mut b = f64::INFINITY;
        for c in 0..k {
            if c == ci {
                continue;
            }
            let other: Vec<usize> = (0..n).filter(|&j| assign[j] == c).collect();
            if !other.is_empty() {
                let d = other.iter().map(|&j| dist(i, j)).sum::<f64>() / other.len() as f64;
                if d < b {
                    b = d;
                }
            }
        }
        if b.is_finite() {
            let denom = a.max(b);
            if denom > 0.0 {
                sum += (b - a) / denom;
                counted += 1;
            }
        }
    }
    (counted > 0).then(|| sum / counted as f64)
}
