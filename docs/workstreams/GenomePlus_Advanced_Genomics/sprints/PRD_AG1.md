# AG1 — Dataset Hub
Status: VERIFIED_PASS (2026-12-05). Dependencies: AG0.
## Objective
Manifest resolution, hash verification, immutable cache and dataset provenance.
## References
R01 K81ta/mona
## Acceptance criteria
Tampering, offline install from cache, interrupted import and lockfile roundtrip.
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
Tampering, offline install from cache, interrupted import and lockfile roundtrip. Existing functionality unchanged; no release claim without evidence.
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
All AG1 checks PASSED (`cargo test -p genomeplus-workbench --test ag1_dataset_hub` 6/6; Golden Baseline `38/38` + `8/8` Playwright; see `docs/evidence/ag1/verification.md`).
