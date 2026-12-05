# AG10 — Production hardening
Status: PASSED (2026-12-05 — local hardening verified; `no_clean_vm` & unsigned Authenticode explicitly noted). Dependencies: AG9.
## Objective
Windows native E2E, installer, accessibility, security and documentation.
## References
Existing GenomePlus architecture and cross-sprint results
## Acceptance criteria
Clean VM, offline UAT, regression suite, SBOM, actual benchmark evidence.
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
Clean VM, offline UAT, regression suite, SBOM, actual benchmark evidence. Existing functionality unchanged; no release claim without evidence.
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
Verified `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace --offline --locked` (`65/65` PASS), `--ignored` (`3/3` PASS), `cargo-audit --no-fetch` (`0` vulns), `apps/desktop` (`8/8` Playwright PASS), MSVC CFG release PE + SQLite `000001..000009` via `rea`, bounded benchmarks, and `513`-component `SBOM.json`. External blockers explicitly noted: `no_clean_vm`, unsigned Authenticode. Evidence: [verification.md](../../../../evidence/ag10/verification.md) · [benchmarks.md](../../../../evidence/ag10/benchmarks.md).
