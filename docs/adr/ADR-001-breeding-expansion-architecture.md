# ADR-001: Breeding Expansion Engine & Dependency Architecture

- **Date:** 2026-12-05
- **Status:** Accepted

## Context

GenomePlus needs quantitative genetics (VanRaden GRM, population PCA, LD $r^2$, OLS single-marker GWAS with multiple-testing correction, GBLUP K-fold/LOEO cross-validation, Henderson tabular $A$-matrix), multi-environment trial comparison (CIMMYT wheat, CQI/WCR coffee, rice), and BrAPI v2.1 / MIAPPE interoperability inside an offline-locked Windows x64 Tauri v2 workspace.

## Decision

1. **Extend `crates/workbench` cleanly** with two cohesive modules (`breeding.rs` and `quantgen.rs`) rather than introducing extra build-time workspace crates or uncached third-party linear algebra crates.
2. **Implement deterministic, zero-dependency Rust numerical kernels**:
   - Exact VanRaden (2008) Method 1 scaling with ploidy `== 2` guard and explicit missingness tracking.
   - Exact cyclic Jacobi symmetric eigensolver on the standardized genotype Gram matrix $K = \frac{1}{M} X X^T$ (`tol = 1e-12`).
   - Pairwise Pearson $r^2$ LD estimator and OLS + Cholesky + Student-$t$ incomplete-beta GWAS + Benjamini-Hochberg FDR + Bonferroni.
   - Cholesky ridge/GBLUP solver supporting leakage-free accession K-fold and Leave-One-Environment-Out (LOEO) evaluation.
   - Topologically sorted Henderson tabular additive $A$-matrix with cycle detection and exact Wright inbreeding ($F_i = A_{ii} - 1$).
3. **Independent Verification Gate**: Cross-check every Rust numerical routine against NumPy (`2.3.4`), SciPy (`1.16.3`), and scikit-learn (`1.7.2`) via `scripts/verify_breeding.py` on real public datasets (CIMMYT Wheat, Zenodo Cattle, Mrode pedigree) with strict numerical tolerances (`< 1e-8` GRM/LD, `> 0.9999` PCA subspace cosine, `< 1e-6` GWAS/GBLUP, `< 1e-12` Henderson $A$).

## Consequences

- Keeps `Cargo.lock` completely offline-locked and reproducible on Windows without adding C/Fortran BLAS build dependencies.
- Preserves fast incremental builds and full control over ploidy, missingness, and provenance metadata.
