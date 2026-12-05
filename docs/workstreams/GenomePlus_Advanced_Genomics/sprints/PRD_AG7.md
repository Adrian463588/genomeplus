# AG7 — Evolution and networks
Status: PASSED (2026-12-05). Dependencies: AG6.
## Objective
Newick/phyloXML tree explorer, interactive graph with evidence-linked edges.
## References
R10 cmzmasek/forester; R14 CDCgov/MicrobeTrace
## Acceptance criteria
Roundtrip topology, branch lengths, node identity, keyboard navigation.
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
Roundtrip topology, branch lengths, node identity, keyboard navigation. Existing functionality unchanged; no release claim without evidence.
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
Verified `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace --offline --locked` (`61/61` PASS incl. `ag7_evo_networks`), `evo-check tree tol_156.xml`, and `apps/desktop` (`typecheck`, `build`, `test:e2e` `8/8` PASS). Evidence: [verification.md](../../../../evidence/ag7/verification.md).
