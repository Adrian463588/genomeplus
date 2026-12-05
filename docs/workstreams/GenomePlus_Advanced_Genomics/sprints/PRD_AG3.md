# AG3 — Variant intelligence
Status: **PASSED (`2026-12-05`)**. Dependencies: AG2.
## Objective
VCF/gVCF explorer, HGVS parser, caller adapter and model registry.
## References
R02 google/deepvariant; R07 fulcrumgenomics/ferro-hgvs
## Acceptance criteria
Reference-matched GIAB evaluation and HGVS fixtures; explicit capability gates.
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
Reference-matched GIAB evaluation and HGVS fixtures; explicit capability gates. Existing functionality unchanged; no release claim without evidence.
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
See [AG3 Verification Record](../../evidence/ag3/verification.md) and [AG3 FigCraft Preview](../../evidence/ag3/ui-preview.png). `ag3_variant_intel` 4/4 PASS (`NG_029146.1:g.6494delG -> g.6496del`, species guard, gVCF `<*>` blocks), 48/48 Rust, 8/8 Playwright E2E; DeepVariant runtime honestly gated as unavailable without fabricated calls.
