# GenomePlus Sprint Execution Ledger (Golden Baseline -> AG10)

Canonical evidence ledger tracking verified sprint passes, exact non-regression regression commands, additive migrations, IPC additions, and hardware/environment blockers.

---

## Golden Baseline Lock (Captured Before AG1 Modifications)
- **Commands & Verified Results:**
  - `cargo fmt --all -- --check`: PASS
  - `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
  - `cargo test --workspace --offline --locked`: **32 passed, 0 failed, 3 ignored** (`lib` 3, `breeding` 6, `browser_variants` 4, `predictive_breeding` 6, `qc` 4, `sprint08` 3, `workflows_5_7` 3, `workspace` 6)
  - `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: **8/8 Playwright tests PASS** (`320px..1920px`, Light/Dark)
- **Baseline Invariants Locked:** `12` workspace tabs, `72` Tauri IPC commands, migrations `m20261205_000001..000004`, offline-locked `Cargo.lock`, zero mock clinical/computational data.

---

## Sprint Audit & Status Matrix

| Workstream | Status | Migration / IPC / Menu Delta | Verification Summary |
|---|---|---|---|
| **Core Genomics (`GP-01..14`, `N01..12`)** | `VERIFIED_PASS` | `m20261205_000001..000002`, 47 core IPCs, 11 base tabs | Golden Baseline 32+8 PASS |
| **Breeding (`GP-RFC-013`, B0–B8 + Exchange)** | `VERIFIED_PASS` | `m20261205_000003`, 16 breeding IPCs, Precision breeding tab | `breeding` 6/6 PASS (`1` ignored real dataset UAT) |
| **Predictive Breeding (`PB0–PB10`)** | `VERIFIED_PASS` | `m20261205_000004`, 9 PB IPCs, PB subtabs | `predictive_breeding` 6/6 PASS (`1` ignored real dataset UAT) |
| **AG0 — Reference Engineering (`R01..R14`)** | `VERIFIED_PASS` | `.research_cache/ag/` (14 pinned repos), `ADR-003`, `reference-engineering/*` | All 14 SHAs/licenses/ASTs verified; `GPL-3.0` (`R09`,`R10`) quarantined |
| **AG1 — Offline Dataset Hub (`R01 mona`)** | `VERIFIED_PASS` | `m20261205_000005`, 8 `dataset_hub_*` IPCs, grouped sidebar `Data -> Dataset Hub` | `ag1_dataset_hub` 6/6 PASS, Golden Baseline 38/38 + 8/8 E2E PASS |
| **AG2 — Sequence Engine (`R11`, `R06`)** | `VERIFIED_PASS` | 7 `seq_*` IPCs, CLI `seq-engine`, Analyze -> Sequence engine | `ag2_seq_engine` 6/6 PASS (R64 + SE trim parity), 44/44 Rust + 8/8 E2E PASS; `bwa-mem3` runtime honestly gated |
| **AG3 — Variant Intelligence (`R07`, `R02`)** | `VERIFIED_PASS` | 6 `hgvs_*`/`variant_*` IPCs, CLI `hgvs-check`, `Variants` HGVS + DV + gVCF panels | `ag3_variant_intel` 4/4 PASS (3' shift, species guard, gVCF `<*>`), 48/48 Rust + 8/8 E2E PASS; DV runtime gated |
| **AG4 — Genotype & Phenotype (`R05`)** | `VERIFIED_PASS` | Zero schema delta (reuses existing entities), 3 `cohort_*` IPCs, CLI `cohort-check`, Research -> Cohort explorer | `ag4_cohort_query` 3/3 PASS (unit separation, pedigree cycles, `./.` guard), 51/51 Rust + 8/8 E2E PASS |
| **AG5 — Single-Cell Omics (`R08`)** | `VERIFIED_PASS` | Additive `formats.rs` matrix kinds, 2 `sc_*` IPCs, CLI `sc-check`, `Expression` Sparse CSR + PCA panel | `ag5_single_cell_sparse` 4/4 PASS (`.mtx`, `.mtx.gz`, real `.h5ad`, seed determinism), 55/55 Rust + 8/8 E2E PASS |
| **AG6 — Comparative Genomics (`R12`, `R13`)** | `VERIFIED_PASS` | `m20261205_000006` (`ortholog_groups`, `ortholog_members`), 4 `comparative_*` IPCs, CLI `comparative-check`, Research -> Comparative genomics | `ag6_comparative` 3/3 PASS (R12 published `OG0000005`, paralog ambiguity, R13 `tblout` + SHA-256), 58/58 Rust + 8/8 E2E PASS; `hmmer` gated |
| **AG7 — Phylo & Networks (`R10`, `R14`)** | `VERIFIED_PASS` | `m20261205_000007` (`graph_edges`), 4 `evo_*` IPCs, CLI `evo-check`, Research -> Evolution & networks | `ag7_evo_networks` 3/3 PASS (Newick/PhyloXML `tol_156`, MicrobeTrace edges + non-causal guard, keyboard nav), 61/61 Rust + 8/8 E2E PASS |
| **AG8 — Regulatory & MCP (`R04`, `R03`)** | `NOT_STARTED` | Pending | — |
| **AG9 — Workflow Studio & MultiQC (`R09`)** | `NOT_STARTED` | Pending | — |
| **AG10 — Release Hardening & E2E** | `NOT_STARTED` | Pending | — |

---

## Checkpoint History
- **AG0 (`2026-12-05`)**: Pinned 14 reference repositories, verified SPDX licenses (`R09` GPL-3.0-or-later and `R10` GPL-3.0 strict clean-room quarantine; `R07` no `axum`), locked Golden Baseline (32 Rust + 8 E2E).
- **AG1 (`2026-12-05`)**: Added `crates/workbench/src/dataset_hub.rs` & `workspace/dataset_hub.rs`, migration `m20261205_000005_ag1_dataset_hub`, `dataset-check` CLI (`verify-manifest`, `sanitize-uri`, `offline-install`), 8 typed Tauri IPC commands, FigCraft preview `docs/evidence/ag1/ui-preview.png`, `apps/desktop/src/dataset-hub.tsx` (`3.07 kB` gzip), grouped collapsible sidebar preserving all 12 baseline tabs. Verified `ag1_dataset_hub` 6/6 + full 38/38 Rust + 8/8 Playwright + live CLI redaction check (`X-Amz-Signature=REDACTED`). **Next Sprint Pointer: AG2 (Sequence Engine — `R11 BioKIT` native + `R06 bwa-mem3` adapter).**
- **AG2 (`2026-12-05`)**: Added pure-Rust `crates/workbench/src/seq_engine.rs` & `workspace/seq_engine.rs`, `seq-engine` CLI, 7 typed Tauri IPC commands (`seq_*`), FigCraft preview `docs/evidence/ag2/ui-preview.png`, lazy-loaded `apps/desktop/src/seq-engine.tsx` (`4.36 kB` gzip) under **Analyze -> Sequence engine**. Verified R64 N50/N90/GC + BioKIT SE FASTQ trim oracle parity, cancelled trim zero-leftover cleanup, `ag2_seq_engine` 6/6 + full 44/44 Rust + 8/8 Playwright PASS; external `bwa-mem3` binary honestly reported `unavailable` without mock outputs. **Next Sprint Pointer: AG3 (Variant Intelligence — `R07 ferro-hgvs` + `R02 deepvariant`).**
- **AG3 (`2026-12-05`)**: Added clean-room `crates/workbench/src/hgvs.rs` (zero `axum`), `crates/workbench/src/deepvariant.rs` (model registry, species guard, `<*>` gVCF inspector), `workspace/variant_intel.rs`, CLI `hgvs-check`, 6 typed Tauri IPCs (`hgvs_*`, `variant_*`), FigCraft preview `docs/evidence/ag3/ui-preview.png`, and `apps/desktop/src/hgvs-panel.tsx` inside `Variants` (`Derive g.HGVS` detail button). Verified `ag3_variant_intel` 4/4 + full 48/48 Rust + 8/8 Playwright PASS; DeepVariant runtime honestly gated. **Next Sprint Pointer: AG4 (Cohort Genotype & Phenotype — `R05 gpf`).**
- **AG4 (`2026-12-05`)**: Added clean-room `crates/workbench/src/cohort_query.rs` & `workspace/cohort.rs` reusing existing `germplasm_accessions`, `phenotype_observations`, `pedigree_edges`, and `project_files` VCFs with zero schema breakage; added CLI `cohort-check`, 3 typed Tauri IPCs (`cohort_*`), FigCraft preview `docs/evidence/ag4/ui-preview.png`, and lazy `apps/desktop/src/cohort-explorer.tsx` (`2.79 kB` gzip) under **Research -> Cohort explorer**. Verified `ag4_cohort_query` 3/3 + full 51/51 Rust + 8/8 Playwright PASS. **Next Sprint Pointer: AG5 (Single-Cell Omics — `R08 brisc`).**
- **AG5 (`2026-12-05`)**: Added bounded-memory `crates/workbench/src/sc_sparse.rs` (`5M NNZ` cap), `workspace/single_cell_ag5.rs`, additive `formats::inspect_file` kinds (`single_cell_mtx`, `h5ad`, etc.), CLI `sc-check`, 2 typed Tauri IPCs (`sc_*`), FigCraft preview `docs/evidence/ag5/ui-preview.png`, and `apps/desktop/src/sc-sparse-panel.tsx` inside `Expression`. Verified `ag5_single_cell_sparse` 4/4 (incl. real HDF5 `.h5ad` via `anndata 0.13.5`) + full 55/55 Rust + 8/8 Playwright PASS. **Next Sprint Pointer: AG6 (Comparative Genomics — `R12 orthosnap` + `R13 orthofisher`).**
- **AG6 (`2026-12-05`)**: Added clean-room `crates/workbench/src/comparative.rs` (`R12 orthosnap` single-copy subgroup pruning & paralog ambiguity + `R13 orthofisher` HMMER `tblout` filter + sequence SHA-256 provenance), SeaORM migration `m20261205_000006_ag6_comparative`, `workspace/comparative.rs`, CLI `comparative-check`, 4 typed Tauri IPCs (`comparative_*`), FigCraft preview `docs/evidence/ag6/ui-preview.png`, and lazy `apps/desktop/src/comparative.tsx` (`2.19 kB` gzip) under **Research -> Comparative genomics**. Verified `ag6_comparative` 3/3 (incl. R12 `OG0000005`) + full 58/58 Rust + 8/8 Playwright PASS; external `hmmsearch` runtime honestly gated `unavailable`. **Next Sprint Pointer: AG7 (Evolution & Networks — `R10 forester` + `R14 MicrobeTrace`).**
- **AG7 (`2026-12-05`)**: Added clean-room `crates/workbench/src/phylo.rs` (Newick/PhyloXML topology & branch-length roundtrip) and `crates/workbench/src/network.rs` (MicrobeTrace evidence-linked network with explicit non-causal notice), SeaORM migration `m20261205_000007_ag7_networks`, `workspace/evo_network.rs`, CLI `evo-check`, 4 typed Tauri IPCs (`evo_*`), FigCraft preview `docs/evidence/ag7/ui-preview.png`, and keyboard-navigable lazy `apps/desktop/src/evo-networks.tsx` (`2.90 kB` gzip) under **Research -> Evolution & networks**. Verified `ag7_evo_networks` 3/3 (`tol_156.xml`, `average-graph-links.csv`, ACL) + full 61/61 Rust + 8/8 Playwright PASS. **Next Sprint Pointer: AG8 (Scientific AI — `R04` Regulatory + `R03` Read-Only MCP Cache).**
