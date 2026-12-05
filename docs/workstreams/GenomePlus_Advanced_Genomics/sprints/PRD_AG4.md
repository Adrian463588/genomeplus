# AG4 — Genotype–phenotype
Status: **PASSED (`2026-12-05`)**. Dependencies: AG1.
## Objective
Reuse existing accession, observation, pedigree entities; typed cohort queries.
## References
R05 iossifovlab/gpf
## Acceptance criteria
Missingness, taxon/ploidy, graph cycles, ACL, observation provenance.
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
Missingness, taxon/ploidy, graph cycles, ACL, observation provenance. Existing functionality unchanged; no release claim without evidence.
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
See [AG4 Verification Record](../../evidence/ag4/verification.md) and [AG4 FigCraft Preview](../../evidence/ag4/ui-preview.png). `ag4_cohort_query` 3/3 PASS (unit separation, pedigree cycle/taxon audit, `./.` never coerced to `0/0`, project ACL), 51/51 Rust, 8/8 Playwright E2E.
