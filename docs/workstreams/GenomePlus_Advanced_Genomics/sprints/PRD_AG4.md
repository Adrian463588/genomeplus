# AG4 — Genotype–phenotype
Status: proposed / NOT_RUN. Dependencies: AG1.
## Objective
Reuse existing accession, observation, pedigree entities; typed cohort queries.
## References
R05 iossifovlab/gpf
## Acceptance criteria
Missingness, taxon/ploidy, graph cycles, ACL, observation provenance.
Given valid project-scoped inputs and prerequisites, when operation runs, then actual persisted results and provenance are inspectable and exportable. Given invalid or missing prerequisites, reject with typed actionable error and no fabricated result. Given cancellation or restart, preserve consistent state and do not publish partial artifacts as complete.
## Delivery tasks
- [ ] Audit current implementation and dependencies; write ADR for conflicts.
- [ ] Freeze input/output contract, test fixtures and independent oracle.
- [ ] Backend implementation and tests; migration/rollback if needed.
- [ ] Design wireframe, state matrix and accessibility review; reuse design tokens.
- [ ] Slice UI and connect actual typed IPC; validate empty/error/loading/complete.
- [ ] Run real-data and regression tests; document performance and security.
- [ ] Review evidence, update traceability and commit scoped changes if authorized.
## Exit gate
Missingness, taxon/ploidy, graph cycles, ACL, observation provenance. Existing functionality unchanged; no release claim without evidence.
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
Use TEST_PLAN.md record; all checks NOT_RUN. Human signoff pending.
