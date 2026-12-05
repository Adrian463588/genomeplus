# Changelog

## 0.1.0-breeding (`GP-RFC-013-BREEDING` — Computational Genomics & Precision Breeding)

- Added additive SeaORM migration `m20261205_000003_breeding_expansion` (`germplasm_accessions`, `breeding_trials`, `phenotype_observations`, `pedigree_edges`, `trait_evidence`), MIAPPE/BrAPI v2.1 interoperability (`breeding.rs`), pure-Rust zero-dependency quantitative genetics kernels (`quantgen.rs`: bounded dosage QC/memory estimator, diploid-guarded VanRaden Method 1 GRM, cyclic Jacobi PCA, pairwise LD $r^2$, OLS GWAS + PC covariates + BH FDR + $\lambda_{\text{GC}}$, leakage-free Grouped K-Fold / LOEO GBLUP CV, Finlay-Wilkinson G×E stability, and Henderson topological pedigree $A$-matrix + Wright inbreeding $F$).
- Verified 9 differential numerical checks against Python NumPy/SciPy (`scripts/verify_breeding.py`, `docs/evidence/breeding/python-crosscheck.json`) on Mrode cattle pedigree, Dryad Equus SNPs (`36x250`), Oryza sativa rice SNPs (`220x200`), hexaploid CIMMYT wheat (`ploidy=6`), GWAS, and GBLUP LOEO CV with `<= 2.13e-14` max divergence.
- Built the **Precision breeding** React screen (`apps/desktop/src/breeding.tsx`) in Pastel Scientific Bento styling with interactive SVG GRM/Pedigree heatmaps, PCA/Observed-vs-Predicted scatters, Manhattan plot, WCR/CQI coffee & Rice/Wheat/Cattle QTL views, plus 15 typed Tauri commands.
- Expanded SQLite FTS5 KB to 43 entries (`KB-001`..`KB-043`) and evaluated 50 bilingual EN/ID cases against isolated `OLLAMA_NO_CLOUD=1` (`gemma4:e2b`: 49/50 = 98.0%, 100% valid citations; `qwen2.5-coder:3b`: 48/50 = 96.0%, 100% valid citations).

## 0.1.0 (Sprint 10 — UI/UX Overhaul, Hardening & Release Readiness)

- Redesigned the desktop shell to a persistent collapsible left workspace sidebar, searchable Current Project switcher popover, quiet breadcrumbs, `Ctrl+K` command palette, dedicated **Reports** screen, and bottom `Research use only` / `Ask assistant` bar matching the Pastel Scientific Bento design system.
- Rebuilt the **Genome browser** around a single-row coordinate toolbar (`Reference | region | Go | < - + >`), a shared genomic coordinate ruler across stacked `Reference GC (FASTA)`, `Read coverage (BAM)`, `Intervals (BED)`, and clickable lollipop `Variants (VCF)` tracks, stale-response request cancellation, and a collapsible `Details` inspector.
- Fixed an overlapping BED interval double-counting bug caught by unit testing (`covered_bases_in_window` now computes exact merged interval union lengths).
- Merged deduplicated scientific methodology notes into a 33-entry curated SQLite FTS5 catalog (`KB-001`..`KB-033`) with 40-case held-out bilingual English/Indonesian evaluation (`gemma4:e2b`: 39/40 pass, 100% citation validity, p50 736.5 ms; `qwen2.5-coder:3b`: 38/40 pass, 100% citation validity).
- Hardened the Windows x64 executable with MSVC Control Flow Guard (`-C control-flow-guard`), `debug = false`, stripped CodeView PDB paths (`/DEBUG:NONE`), and zero PDB companions, verified with `rea` (`guard_cf: enabled`, `exposed: 0`).
- Added single least-privilege CI workflow (`.github/workflows/ci.yml` with commit-SHA-pinned actions), `.node-version`, `rust-toolchain.toml`, `.github/dependabot.yml`, `THIRD_PARTY_NOTICES.md`, updated `SECURITY.md`, regenerated 430-component `SBOM.json`, and captured live native screenshots for all 11 screens in `docs/screenshots/`.

## 0.1.0-candidate (Sprints 0–9)

- Implemented additive SeaORM SQLite schema (`samples`, `references`, `project_files`, `workflow_runs`, `chat_messages`, `audit_events`, `knowledge_entries`, `knowledge_fts`), streaming FASTQ QC, pure-Rust `BAM/BAI` (`noodles::bgzf`) browser, Variant Explorer + ClinVar join, GIAB HG002 benchmark, `PyDESeq2 0.5.4` RNA-seq runner, and Sprint 8 Mendelian/HWE/single-cell/pangenome modules.
