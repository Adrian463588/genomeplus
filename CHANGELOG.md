# Changelog

## Unreleased (`GP-PB` Predictive Breeding & B1 Exchange)

- Implemented clean-room pure-Rust Predictive Breeding core (`pb.rs`, `workspace/predictive_breeding.rs`): taxonomic & ploidy compatibility guard (`Bos taurus × Ovis aries` blocked, ambiguous geographic/unverified labels flagged), unit-aligned observed parent comparison (explicit `Missing`, zero composite ranking), topological generation timeline (`F0..Fk`, `SYN-*` rejection), `AlphaSimR`-aligned seeded `SplitMix64` neutral inheritance sandbox (`SYN-*`), retrospective GBLUP Model Card (fold-wise naive baseline RMSE, skill score, bias, calibration slope, 90% empirical interval coverage), and CQI Coffee geographic-origin vs cultivar summary.
- Added additive SeaORM migration `m20261205_000004_predictive_breeding` (`pb_synthetic_scenarios`, `pb_model_cards`, immutable `domain_events`), 9 typed Tauri IPC commands (`pb_*`), FigCraft UI spec (`design/predictive-breeding.figcraft`), and Pastel Scientific Bento panels (`Parent compare & sandbox` tab, Model Card card, CQI Origin vs Cultivar table, Generation timeline, Domain events drawer) in `breeding.tsx`.
- Provisioned verified public datasets via `scripts/provision_pb_data.py` (Zenodo Apple `4912025`, Mango `24826295`, Soay Sheep `5004228`, Rice DBN `21775417`) and cross-checked mathematical parity (`0.0` analytical delta) via `scripts/verify_pb.py`.
- Expanded SQLite FTS5 KB to `50` entries (`KB-001`..`KB-050`) with 58-case isolated `OLLAMA_NO_CLOUD=1` bilingual eval (`gemma4:e2b`: `57/58`, `qwen2.5-coder:3b`: `55/58`, `100%` citation validity).
- Completed and verified BrAPI v2.1 / GenomePlus breeding bundle export/import roundtrip (`specs/breeding-bundle-roundtrip.md`, `269` accessions, `114` trials, `43,570` observations) end-to-end via `native_smoke.py --breeding-roundtrip`.
- Loaded Precision breeding UI chunk lazily (`breeding-*.js`, `11.19 kB` gzip).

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
