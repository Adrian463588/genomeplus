# Breeding & Computational Genomics Verification Ledger (`GP-RFC-013-BREEDING`)

## 1. Requirement Traceability Matrix (Workstreams B0–B8)

| Workstream | Scope & Deliverables | Status | Verification Evidence |
| --- | --- | --- | --- |
| **B0** | Repo audit, RFC (`docs/rfc/GP-RFC-013-BREEDING.md`), ADR (`docs/adr/ADR-001-breeding-expansion-architecture.md`), upstream SHA/license matrix (`reference-inventory.md`), `rea` reference inspection (`rea-analysis.md`), real public dataset provisioning (`data/breeding/` + `fixtures/breeding/`) | **PASS** | `scripts/provision_breeding_data.py` exit `0`, `datasets.json` checksums, GitHub API pinned SHAs, `rea` ELF/PE facts |
| **B1** | Additive SQLite migration `m20261205_000003_breeding_expansion` (5 breeding tables), CSV/MIAPPE parsers, BrAPI v2.1 JSON export/import, pedigree acyclicity check, Finlay-Wilkinson G×E stability, HTML/CSV/JSON breeding report | **PASS** | `cargo test --test breeding`: `migration_000003_and_breeding_entities_persist`, `pedigree_cycle_detection_and_mrode_exactness`, `brapi_roundtrip_and_safe_breeding_report` |
| **B2** | Bounded dosage CSV loader & QC, bit-packed 2-bit/i8/f32/f64 memory estimator, VanRaden (2008) Method 1 GRM with explicit `ploidy != 2` guard, cyclic Jacobi PCA, pairwise LD $r^2$, OLS GWAS + PC covariates + BH FDR + $\lambda_{\text{GC}}$ | **PASS** | `diploid_quantgen_pipeline_and_polyploid_guard`, `wheat_cattle_rice_real_datasets`, `python-crosscheck.json` (`<= 2.13e-14`) |
| **B3** | Leakage-free GBLUP Dual Ridge CV (Grouped K-Fold & Leave-One-Environment-Out with training-fold-only $p_j$ & GLS $\mu$), Finlay-Wilkinson multi-environment G×E across CIMMYT Wheat 4-env & CQI coffee trials | **PASS** | `python-crosscheck.json` LOEO check (`r=0.8068`, `rmse_diff=5.00e-16`), `wheat_cattle_rice_real_datasets` |
| **B4** | Real Coffee catalogs (117 WCR varieties + 1,338 CQI trials) & published Rice (`sd1`, `Sub1A`), Wheat (`Rht-B1`, `Lr34`), Coffee (`SH3`, `CcDREB1D`), Cattle (`DGAT1`, `MSTN`) `trait_evidence` registry | **PASS** | `wheat_cattle_rice_real_datasets`, `PrecisionBreeding` `Coffee & crops` UI tab |
| **B5** | Henderson (1976) topological tabular $A$-matrix & Wright inbreeding $F$ verified against Mrode (2005) dairy cattle pedigree (`Anc1..Var4` / `1..6`) and Equus diploid Dryad panel (`36 x 250`) | **PASS** | `python-crosscheck.json` (`max_abs_diff = 0.0` exact on Henderson $A$, `4.44e-16` Equus GRM), live WebView2 pedigree heatmap |
| **B6** | 43-entry curated SQLite FTS5 Knowledge Base (`KB-001`..`KB-043`) + EN/ID bilingual synonyms + 50-case held-out offline evaluation (`OLLAMA_NO_CLOUD=1`) | **PASS** | `isolated_ollama_answers_galaxy_qc` PASS; `gemma4:e2b` `49/50 (98.0%)`, `qwen2.5-coder:3b` `48/50 (96.0%)`, `100%` valid citations (`ai-eval-50.json`) |
| **B7** | Pastel Scientific Bento `Precision breeding` React workspace (`breeding.tsx`), 15 typed Tauri IPC commands, SVG GRM heatmap / PCA scatter / Manhattan plot / Predicted scatter / Henderson A heatmap | **PASS** | `npm run typecheck`, `npm run build`, `8/8` Playwright E2E, `native-smoke.json` (`precision_breeding: PASS`, `12` screenshots, `page_errors: []`) |
| **B8** | Hardened Windows release EXE + NSIS setup, `rea` CFG & zero-exposure audit, 15-table ERD, CI update (`.github/workflows/ci.yml`), `cargo-audit` | **PASS** | `GenomePlus.exe` (`97f0458e...`, `guard_cf=enabled`, `exposed=0`), `cargo-audit`: `0` vulns (`1` unmaintained `chrono` warning) |

## 2. Independent Numerical Differential Summary (`docs/evidence/breeding/python-crosscheck.json`)

| Check | Real Dataset | Rust Implementation | Reference Oracle | Measured Max Delta |
| --- | --- | --- | --- | --- |
| Henderson $A$-Matrix & $F$ | `cattle_pedigree_mrode.csv` (6 animals) | `quantgen::compute_pedigree_a_matrix` | Mrode (2005) Ch. 2 exact | `0.0` |
| VanRaden Method 1 GRM | `dryad_equus_diploid_genotypes.csv` (36 × 250) | `quantgen::compute_vanraden_grm` | NumPy exact matrix product | `4.44e-16` |
| Dual Genotype PCA | `dryad_equus_diploid_genotypes.csv` (36 × 250) | `quantgen::compute_population_pca` | `numpy.linalg.eigh` | `1.67e-16` EV ratio; `1.0` cosine |
| Pairwise Dosage LD $r^2$ | `dryad_equus_diploid_genotypes.csv` (435 pairs) | `quantgen::compute_ld_r2` | `numpy.corrcoef`² | `3.89e-16` mean $r^2$ |
| VanRaden Method 1 GRM | `rice_sanchez_genotypes_220x200.csv` (220 × 200) | `quantgen::compute_vanraden_grm` | NumPy exact matrix product | `2.13e-14` |
| Dual Genotype PCA | `rice_sanchez_genotypes_220x200.csv` (220 × 200) | `quantgen::compute_population_pca` | `numpy.linalg.eigh` | `4.44e-16` EV ratio; `>0.999999999999999` cosine |
| Exploratory Polyploid PCA | `cimmyt_wheat_genotypes_120x400.csv` (`ploidy=6`) | `quantgen::compute_population_pca` | `numpy.linalg.eigh` | `5.55e-17` EV ratio; `>0.999999999999999` cosine |
| OLS GWAS + 2 PCs | `fixtures/breeding/diploid_*` | `quantgen::run_gwas_ols` | `numpy.linalg.lstsq` + `scipy.stats.t.sf` | `5.33e-15` p-value |
| GBLUP Dual LOEO CV | `fixtures/breeding/diploid_*` | `quantgen::evaluate_gblup_cv` | `numpy.linalg.solve` fold-strict | `5.00e-16` RMSE (`r = 0.8068`) |

## 3. Explicit Scientific Limitations & Non-Goals

- **Diploid vs Polyploid Genetics**: VanRaden Method 1 GRM and diploid GBLUP strictly reject matrices where `ploidy != 2` (for example hexaploid *Triticum aestivum* or allotetraploid *Coffea arabica*) instead of silently applying $2p(1-p)$ diploid scaling. Dedicated polyploid dosage models (e.g., `AGHmatrix` Slater/Ashraf tetraploid scaling) are deferred to future work (**NOT IMPLEMENTED**).
- **Fixed Shrinkage & Fixed-Effects GWAS**: `evaluate_gblup_cv` takes an explicit shrinkage parameter $\lambda$ rather than running iterative per-fold REML variance estimation, and `run_gwas_ols` uses fixed-effects genotype PCs rather than random polygenic kinship (`EMMAX`/`MLM`).
- **Missing Genotype Imputation & Unphased LD**: GRM/PCA/GWAS mean-impute missing calls (`2p_j` or `0` standardized) rather than linkage-phased haplotype imputation, and pairwise LD $r^2$ reports marker column index lag when no physical chromosome/bp map accompanies the dosage CSV.
- **Authenticode & Clean VM**: `GenomePlus_0.1.0_x64-setup.exe` is an unsigned Windows x64 installer verified on a live developer Windows 11 host; external clean-VM installation & Authenticode signing remain **NOT RUN** pending maintenance-side certificate setup.
