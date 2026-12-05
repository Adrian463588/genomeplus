# AG8 — Scientific AI
Status: PASSED (2026-12-05). Dependencies: AG3, AG4.
## Objective
Regulatory model evaluation and optional read-only plant MCP tools; local evidence assistant.
## References
R03 musharna/plant-genomics-mcp; R04 PxA-Labs/interpretable-regulatory-genomics
## Acceptance criteria
No leakage, baseline metrics, citation validity, offline and injection tests.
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
No leakage, baseline metrics, citation validity, offline and injection tests. Existing functionality unchanged; no release claim without evidence.
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
Verified `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace --offline --locked` (`63/63` PASS incl. `ag8_scientific_ai`), `sci-ai-check mcp-offline`, and `apps/desktop` (`typecheck`, `build`, `test:e2e` `8/8` PASS). Evidence: [verification.md](../../../../evidence/ag8/verification.md).
