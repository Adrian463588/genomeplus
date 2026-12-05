# AG5 — Single-cell omics
Status: **PASSED (`2026-12-05`)**. Dependencies: AG1.
## Objective
H5AD sparse importer, QC, PCA, clustering, annotated results.
## References
R08 briscverse/brisc
## Acceptance criteria
Matrix dimensions, sparse counts, reference numerical checks, seeded repeatability.
Given valid project-scoped inputs and prerequisites, when operation runs, then actual persisted results and provenance are inspectable and exportable. Given invalid or missing prerequisites, reject with typed actionable error and no fabricated result. Given cancellation or restart, preserve consistent state and do not publish partial artifacts as complete.
## Delivery tasks
- [x] Audit current implementation and dependencies; write ADR for conflicts.
- [x] Freeze input/output contract, test fixtures and independent oracle.
- [x] Backend implementation and tests; migration/rollback if needed.
- [x] Design wireframe, state matrix and accessibility review; reuse design tokens.
- [x] Slice UI and connect actual typed IPC; validate empty/error/loading/complete.
- [x] Run real-data and regression tests; document performance and security.
- [x] Review evidence, update traceability and commit scoped changes if authorized.
## Exit gate
Matrix dimensions, sparse counts, reference numerical checks, seeded repeatability. Existing functionality unchanged; no release claim without evidence.
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
See [AG5 Verification Record](../../evidence/ag5/verification.md) and [AG5 FigCraft Preview](../../evidence/ag5/ui-preview.png). `ag5_single_cell_sparse` 4/4 PASS (`.mtx`/`.mtx.gz`, real `.h5ad` extraction via `anndata 0.13.5`, seeded determinism), 55/55 Rust, 8/8 Playwright E2E.
