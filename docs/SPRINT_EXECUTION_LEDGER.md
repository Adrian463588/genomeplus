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
| **AG2 — Sequence Engine (`R11`, `R06`)** | `NOT_STARTED` | Pending | — |
| **AG3 — Variant Intelligence (`R07`, `R02`)** | `NOT_STARTED` | Pending | — |
| **AG4 — Genotype & Phenotype (`R05`)** | `NOT_STARTED` | Pending | — |
| **AG5 — Single-Cell Omics (`R08`)** | `NOT_STARTED` | Pending | — |
| **AG6 — Comparative Genomics (`R12`, `R13`)** | `NOT_STARTED` | Pending | — |
| **AG7 — Phylo & Networks (`R10`, `R14`)** | `NOT_STARTED` | Pending | — |
| **AG8 — Regulatory & MCP (`R04`, `R03`)** | `NOT_STARTED` | Pending | — |
| **AG9 — Workflow Studio & MultiQC (`R09`)** | `NOT_STARTED` | Pending | — |
| **AG10 — Release Hardening & E2E** | `NOT_STARTED` | Pending | — |

---

## Checkpoint History
- **AG0 (`2026-12-05`)**: Pinned 14 reference repositories, verified SPDX licenses (`R09` GPL-3.0-or-later and `R10` GPL-3.0 strict clean-room quarantine; `R07` no `axum`), locked Golden Baseline (32 Rust + 8 E2E).
- **AG1 (`2026-12-05`)**: Added `crates/workbench/src/dataset_hub.rs` & `workspace/dataset_hub.rs`, migration `m20261205_000005_ag1_dataset_hub`, `dataset-check` CLI (`verify-manifest`, `sanitize-uri`, `offline-install`), 8 typed Tauri IPC commands, FigCraft preview `docs/evidence/ag1/ui-preview.png`, `apps/desktop/src/dataset-hub.tsx` (`3.07 kB` gzip), grouped collapsible sidebar preserving all 12 baseline tabs. Verified `ag1_dataset_hub` 6/6 + full 38/38 Rust + 8/8 Playwright + live CLI redaction check (`X-Amz-Signature=REDACTED`). **Next Sprint Pointer: AG2 (Sequence Engine — `R11 BioKIT` native + `R06 bwa-mem3` adapter).**
