# AG3 — Variant intelligence
Status: proposed / NOT_RUN. Dependencies: AG2.
## Objective
VCF/gVCF explorer, HGVS parser, caller adapter and model registry.
## References
R02 google/deepvariant; R07 fulcrumgenomics/ferro-hgvs
## Acceptance criteria
Reference-matched GIAB evaluation and HGVS fixtures; explicit capability gates.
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
Reference-matched GIAB evaluation and HGVS fixtures; explicit capability gates. Existing functionality unchanged; no release claim without evidence.
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
Use TEST_PLAN.md record; all checks NOT_RUN. Human signoff pending.
