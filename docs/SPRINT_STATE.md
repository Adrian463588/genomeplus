# GenomePlus Sprint & Capability State Ledger

Updated: 2026-12-07 (`v0.2.1` verified binary release preserved; `README.md` humanized 15-section rewrite, `THIRD_PARTY_NOTICES.md` SBOM sync & full QA audit)

## Final Verification Status
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (`0` warnings)
- `cargo test --workspace --offline --locked`: PASS (`74` passed, `0` failed, `5` ignored across `lib`, binary crates, and 16 integration suites incl. `process_lifecycle`; `cargo test --doc` PASS `0` failures)
- `.github/workflows/ci.yml` Rust CI matrix: PASS (`68` passed, `0` failed, `5` ignored, `6` filtered)
- `cargo test -p genomeplus-workbench --offline --locked --test process_lifecycle -- --ignored`: PASS (`wsl_host_ubuntu_is_available_hidden` PASS)
- `cargo test -p genomeplus-workbench --offline --locked -- --ignored`: PASS (`hg002_real_dag_matches_recorded_concordance`, `wheat_cattle_rice_real_datasets`, `pb08_real_apple_mango_sheep_rice_and_coffee_origin_distinction`, `isolated_ollama_answers_galaxy_qc`, `wsl_host_ubuntu_is_available_hidden`)
- `.\output\audit-tools\bin\cargo-audit.exe audit --no-fetch`: PASS (`0` vulnerabilities; `1` unmaintained `chrono` warning across 560 crates)
- `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: PASS (`8/8` Playwright responsive/theme tests; `breeding` lazy chunk `11.19 kB` gzip)
- `scripts/verify_pb.py`: ALL_PASS (`4/4` differential checks `0.0` analytical diff -> [python-crosscheck.json](../evidence/pb/python-crosscheck.json))
- `scripts/eval_assistant.py` (`58` cases EN/ID, `OLLAMA_NO_CLOUD=1`): `gemma4:e2b` `57/58 (98.28%)`, `qwen2.5-coder:3b` `55/58 (94.83%)`, `100%` valid citations ([ai-eval-58.json](../evidence/pb/ai-eval-58.json))
- `scripts/native_smoke.py --breeding-roundtrip`: PASS across packaged `v0.2.1` `GenomePlus.exe` (`terminal_windows_spawned: 0`, `page_errors: []`, `269` acc / `114` trials / `11,915` deduplicated obs roundtrip, PB cross-species guard + `SYN-*` sandbox + Model Card + CQI summary + AG9 live `hg002_chr20` remount/cancel, [native-smoke-v0.2.1.json](../evidence/ag10/native-smoke-v0.2.1.json))

## [COMPLETED & LOCKED]
- **Core Genomics Sprints 0–10 (`GP-01`–`GP-14`, `N01`–`N12`):**
  - SeaORM SQLite WAL + FTS5 schema migrations `000001`–`000004` (`18` domain tables + `knowledge_fts` confirmed via `rea::inspect_sqlite_database`).
  - Streaming Phred+33 FASTQ QC (`qc.rs`), unified coordinate Genome Browser (`browser.rs`), Variant Explorer + ClinVar joins (`variants.rs`, `annotation.rs`), GIAB HG002 benchmark (`benchmark.rs`), PyDESeq2 runner (`rnaseq.rs`), Sprint 8 Mendelian/HWE/single-cell/pangenome modules (`genetics.rs`, `single_cell.rs`, `pangenome.rs`), offline reports (`report.rs`).
  - Loopback-only Ollama assistant (`assistant.rs`, `OLLAMA_NO_CLOUD=1`, 50-entry KB `KB-001`..`KB-050`, 58-case EN/ID eval).
  - Pastel Scientific Bento React UI (`apps/desktop/src/`), FigCraft specs (`design/*.figcraft`), `Ctrl+K` palette, MSVC CFG hardened Windows x64 build (`GenomePlus.exe` + NSIS installer, `rea` `guard_cf: enabled`, `exposed: 0`).
- **Precision Breeding Expansion (`GP-RFC-013-BREEDING`, B0–B8) & B1 Exchange Roundtrip:**
  - Dosage QC, diploid VanRaden GRM, Jacobi PCA, LD $r^2$, OLS GWAS, LOEO/Grouped K-Fold GBLUP, Finlay-Wilkinson G×E, WCR 117 varieties, Mrode Henderson $A$-matrix, BrAPI v2.1 bundle export/import roundtrip (`breeding_exchange.rs`).
- **Predictive Breeding (`GP-PB`, `PB-01`..`PB-10`):**
  - **PB0 & Reference Ingestion:** Clean-room `AlphaSimR` / `AGHmatrix` / `sommer` notes (`docs/evidence/pb/reference-ingestion.md`, `docs/adr/ADR-002-predictive-breeding-architecture.md`), Zenodo datasets (`4912025` Apple, `24826295` Mango, `5004228` Soay Sheep, `21775417` Rice DBN) provisioned in `data/breeding/`.
  - **PB-01/PB-02/PB-04:** Taxonomic/ploidy compatibility guard (`Bos taurus × Ovis aries`, ambiguous geographic coffee names without cultivars, `4x × 2x`), unit-aligned observed parent comparison with explicit `Missing` and zero composite scores (`pb.rs`).
  - **PB-05/PB-06:** Topological pedigree generation timeline (`F0..F2`, rejecting `SYN-*`) + clean-room `SplitMix64` seeded Mendelian sandbox (`SYN-LOC-*`, 1–20 fictional loci, disjoint `SYN-*` IDs).
  - **PB-07:** Retrospective GBLUP Model Card (fold-wise naive mean baseline RMSE, skill score, bias, calibration slope, 90% empirical interval coverage).
  - **PB-03/PB-08:** Real Apple, Mango, Sheep, Rice integration + Coffee origin-vs-cultivar summary (`1,338` CQI records, `378` origins, `28` cultivars) + immutable SQLite `domain_events` trail.
  - **PB-09/PB-10:** `KB-044`..`KB-050`, FigCraft UI design (`design/predictive-breeding.figcraft`), UI panels in `breeding.tsx`, CI workflow updates, release hardening, live screenshots (`docs/screenshots/pb-sandbox.png`).

## [IN PROGRESS]
- None.

## [IN PROGRESS / NEXT] (`GenomePlus_Advanced_Genomics`, `AG0`–`AG10`)
- **AG0 (Reference Engineering & Golden Baseline Lock):** **PASSED (`2026-12-05`)**
  - Golden Baseline locked: `cargo fmt --check` PASS, `cargo clippy -- -D warnings` PASS, `cargo test` `32/32` PASS (`3` ignored preserved), `npm run typecheck && build && test:e2e` `8/8` PASS.
  - All 14 upstream repos (`R01`–`R14`) shallow-cloned into `.research_cache/ag/`, commits pinned, licenses & ASTs verified into `docs/workstreams/GenomePlus_Advanced_Genomics/reference-engineering/`, and `docs/adr/ADR-003-advanced-genomics-architecture.md` authored (`GPL-3.0` quarantine on `R09`/`R10`, zero `axum` from `R07`).
- **AG1 — Offline Dataset Hub (`R01 mona`):** **PASSED (`2026-12-05`)**
  - Clean-room Rust Schema v4 manifest/lockfile (`dataset_hub.rs`), migration `m20261205_000005_ag1_dataset_hub` (`dataset_releases`, `dataset_files`), atomic CAS staging, URL token/AWS/GCP signature redaction, DOS device & traversal rejection, `dataset-check` CLI, 8 typed Tauri IPCs, FigCraft preview (`docs/evidence/ag1/ui-preview.png`), grouped collapsible sidebar (`Data / Analyze / Research / Workflows`), and lazy-loaded `DatasetHub` UI (`3.07 kB` gzip). Verified `38/38` Rust + `8/8` E2E + CLI redaction check.
- **AG2 — Sequence Engine (`R11 BioKIT` + `R06 bwa-mem3`):** **PASSED (`2026-12-05`)**
  - Pure-Rust streaming FASTA assembly QC (`N50`/`L50`/`N90`/`L90`, dual documented GC denominators, bounded curve), canonical k-mer counter (`1<=k<=15`), atomic SE FASTQ trimmer, `bwa-mem3` companion index inspector + argv adapter + SAM summary (`seq_engine.rs`), `seq-engine` CLI, 7 typed Tauri IPCs, FigCraft preview (`docs/evidence/ag2/ui-preview.png`), and lazy `SequenceEngine` UI (`4.36 kB` gzip). Verified `44/44` Rust (incl. *S. cerevisiae* R64 + BioKIT SE trim parity) + `8/8` Playwright E2E; `bwa-mem3` runtime honestly gated `unavailable`.
- **AG3 — Variant Intelligence (`R07 ferro-hgvs` + `R02 DeepVariant`):** **PASSED (`2026-12-05`)**
  - Clean-room pure-Rust HGVS parser/normalizer (`hgvs.rs`, zero `axum`, `E1001..E3002`, 3' rotation shuffle, VCF-to-g.HGVS), DeepVariant 1.10.0 release registry + non-human species guard + gVCF `<*>`/`INFO/END` inspector (`deepvariant.rs`), CLI `hgvs-check`, 6 typed Tauri IPCs, FigCraft preview (`docs/evidence/ag3/ui-preview.png`), and `Variants` HGVS/DV/gVCF panel (`hgvs-panel.tsx`). Verified `48/48` Rust + `8/8` Playwright E2E; DeepVariant binary runtime honestly gated `unavailable`.
- **AG4 — Cohort Genotype & Phenotype (`R05 gpf` Clean-Room):** **PASSED (`2026-12-05`)**
  - Clean-room pure-Rust unit-separated trait summaries, NA/missingness preservation, 3-color DFS pedigree cycle + taxon/ploidy mismatch auditing, and missingness-safe VCF trio Mendelian classification (`cohort_query.rs`) reusing existing breeding & VCF tables. Added CLI `cohort-check`, 3 typed Tauri IPCs, FigCraft preview (`docs/evidence/ag4/ui-preview.png`), and lazy `CohortExplorer` UI (`2.79 kB` gzip). Verified `51/51` Rust + `8/8` Playwright E2E.
- **AG5 — Single-Cell Omics (`R08 brisc` Adaptation):** **PASSED (`2026-12-05`)**
  - Bounded sparse CSR single-cell pipeline (`sc_sparse.rs`, `5M NNZ` cap, MatrixMarket `.mtx`/`.mtx.gz`, HDF5 `.h5ad` extractor via local `anndata 0.13.5`/`h5py 3.14.0`, CSR HVG variance, deterministic seeded PCA, k-means, pseudobulk), additive `formats.rs` kinds, CLI `sc-check`, 2 typed Tauri IPCs, FigCraft preview (`docs/evidence/ag5/ui-preview.png`), and `SparseSingleCellPanel` (`sc-sparse-panel.tsx`) inside `Expression`. Verified `55/55` Rust + `8/8` Playwright E2E.
- **AG6 — Comparative Genomics (`R12 orthosnap` + `R13 orthofisher`):** **PASSED (`2026-12-05`)**
  - Clean-room `comparative.rs`, migration `m20261205_000006_ag6_comparative` (`ortholog_groups`, `ortholog_members`), `workspace/comparative.rs`, CLI `comparative-check`, 4 typed Tauri IPCs (`comparative_*`), FigCraft preview (`docs/evidence/ag6/ui-preview.png`), and lazy `ComparativeGenomics` UI (`2.19 kB` gzip). Verified `58/58` Rust (`ag6_comparative` 3/3 incl. R12 `OG0000005` + R13 `tblout`) + `8/8` Playwright E2E; `hmmsearch` binary honestly gated `unavailable`.
- **AG7 — Evolution & Networks (`R10 forester` + `R14 MicrobeTrace` Clean-Room):** **PASSED (`2026-12-05`)**
  - Clean-room `phylo.rs` + `network.rs`, migration `m20261205_000007_ag7_networks` (`graph_edges`), `workspace/evo_network.rs`, CLI `evo-check`, 4 typed Tauri IPCs (`evo_*`), FigCraft preview (`docs/evidence/ag7/ui-preview.png`), and keyboard-navigable `EvoNetworks` UI (`2.90 kB` gzip). Verified `61/61` Rust (`ag7_evo_networks` 3/3 + `tol_156.xml` `573` leaves) + `8/8` Playwright E2E.
- **AG8 — Scientific AI (`R04` Regulatory + `R03` Offline-First MCP Cache):** **PASSED (`2026-12-05`)**
  - Clean-room `regulatory.rs` + `mcp_cache.rs`, migration `m20261205_000008_ag8_mcp_evidence` (`evidence_snapshots`, 50-KB untouched), `workspace/sci_ai.rs`, CLI `sci-ai-check`, 5 typed Tauri IPCs (`sci_*`), FigCraft preview (`docs/evidence/ag8/ui-preview.png`), and lazy `ScientificAi` UI (`2.23 kB` gzip). Verified `63/63` Rust (`ag8_scientific_ai` 2/2) + `8/8` Playwright E2E.
- **AG9 — Workflow Studio & Unified MultiQC (`R09 OwnGenome` Clean-Room):** **PASSED (`2026-12-05`)**
  - Clean-room `dag_workflow.rs`, migration `m20261205_000009_ag9_workflow_checkpoints` (`workflow_checkpoints`), `workspace/dag_studio.rs`, CLI `dag-check`, 4 typed Tauri IPCs (`dag_*`), FigCraft preview (`docs/evidence/ag9/ui-preview.png`), and `dag-studio-panel.tsx` + `multiqc-panel.tsx`. Verified `65/65` Rust (`ag9_workflow_dag` 2/2) + `8/8` Playwright E2E.
- **AG10 — Production Hardening, Audits, Benchmarks & Release Docs:** **PASSED (`2026-12-05`)**
  - Verified `65/65` Rust + `3/3` `--ignored` + `8/8` Playwright E2E + live 18-screen WebView2 smoke (`docs/evidence/ag10/native-smoke.json`, `page_errors: []`), `cargo-audit --no-fetch` (`0` vulns), MSVC CFG NSIS setup (`6,145,238` B) & `GenomePlus.exe` (`28,175,872` B) verified via `rea` (`guard_cf: enabled`, `cfg_instrumented: enabled`, `exposed: 0`, `33` SQLite tables / `9` migrations), bounded CLI benchmarks, `513`-component CycloneDX `SBOM.json`, and updated release/README docs. External prerequisites (`no_clean_vm`, unsigned Authenticode, host-absent `bwa-mem3`/`deepvariant`/`hmmsearch`) explicitly disclosed.

## [REMAINING]
- Authenticode certificate signing and external clean-VM installer testing (`no_clean_vm`).
