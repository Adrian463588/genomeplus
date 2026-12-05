# Sprint 8 Specification — Advanced Genetics, Single-Cell, and Pangenome Modules (GP-13)

**Status:** Specified and validated locally on bounded research fixtures. Research use only — not clinical genetic counseling or diagnosis.

## 1. Mendelian Pedigree & VCF Population Genetics (`genetics.rs`)

### 1.1 Mendelian Cross Simulator
- **Modes:** `autosomal_recessive`, `autosomal_dominant`, `x_linked_recessive`, `x_linked_dominant`.
- **Inputs:** Mother genotype (`AA`, `Aa`, `aa` or `XAXA`, `XAXa`, `XaXa`), Father genotype (`AA`, `Aa`, `aa` or `XAY`, `XaY`), sex-stratified output for X-linked modes.
- **Model:** Single-locus Mendelian segregation assuming independent assortment, complete penetrance, no de novo mutation, and no linkage disequilibrium.
- **Output:** Exact genotype probability table, phenotype classification (`unaffected`, `carrier`, `affected`), and model assumptions.

### 1.2 VCF Population Statistics & Hardy-Weinberg Equilibrium
- **Input:** Local VCF / BGZF VCF (<= 100 samples, <= 50,000 records).
- **Per-variant metrics (biallelic diploid calls):**
  - `n_called`, `n_missing` (`./.`, `.|.`, `.`), `missing_rate`
  - Genotype counts: `n_aa` (`0/0`), `n_ab` (`0/1` or `1/0`), `n_bb` (`1/1`)
  - Allele counts: `ac_ref = 2*n_aa + n_ab`, `ac_alt = 2*n_bb + n_ab`, `an = 2*n_called`
  - `af = ac_alt / an`, `maf = min(af, 1 - af)` (None if `an == 0`)
  - Observed heterozygosity `ho = n_ab / n_called`, expected heterozygosity `he = 2 * af * (1 - af)`
  - **Exact HWE p-value** computed via Wigginton, Cutler & Abecasis (2005) exact test for diploid genotypes (exact probability summed over all valid heterozygote counts with fixed `n_ab + 2*n_bb` and `n_called`), plus Pearson `chi_square` when `he > 0`.

## 2. Single-Cell Expression QC, PCA & Clustering (`single_cell.rs`)

- **Input:** Bounded CSV/TSV cell-by-gene count matrix (`<= 5,000` cells, `<= 5,000` genes), non-negative numeric counts.
- **Per-cell QC:** `total_counts`, `genes_detected` (`count > 0`), `mito_pct` (sum of `MT-` / `mt-` prefixed genes / `total_counts * 100`).
- **Normalization:** `log1p(10_000 * count / total_counts)` (CP10K log-normalization).
- **Feature Selection:** Top `min(500, n_genes)` highly variable genes by variance across filtered cells.
- **Dimensionality Reduction:** Deterministic 2D PCA on centered HVG matrix using symmetric covariance matrix Jacobi eigendecomposition (exact eigenvalues & eigenvectors, deterministic sign convention: largest-magnitude loading positive).
- **Clustering:** Deterministic k-means (`k` in `2..=8`, farthest-first seeded initialization + Lloyd iterations up to 50 steps) with mean **Silhouette score** in `[-1, 1]` and top mean-difference marker genes per cluster.

## 3. Pangenome Variation Graph Viewer (`pangenome.rs`)

- **Input:** Bounded **GFA v1.0** file (`<= 10,000` segments, `<= 40,000` links) supporting `H`, `S`, `L`, and `P` records.
- **Topology & Metrics:**
  - `segment_count`, `total_bases`, `link_count`, `path_count`
  - Branching / bubble nodes (`in_degree > 1 || out_degree > 1`)
  - Deterministic layered DAG layout `(layer_x, lane_y)` via Kahn's topological sort (with explicit cycle flag if back-edges exist)
  - Path traversal extraction for haplotype highlighting (`P` records).

## 4. Independent Verification Criteria
- Independent Python script `scripts/verify_sprint08.py` recomputes HWE exact p-values, allele frequencies, CP10K + 2D PCA + k-means clustering + Silhouette score, and GFA v1.0 topology/bubble nodes and verifies agreement within `1e-6`.
