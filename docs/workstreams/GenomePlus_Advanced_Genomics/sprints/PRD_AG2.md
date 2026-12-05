# AG2 — Sequence engine
Status: **PASSED (`2026-12-05`)**. Dependencies: AG1.
## Objective
Streaming FASTA/FASTQ utilities, reference index manager, alignment adapter.
## References
R06 fg-labs/bwa-mem3; R11 JLSteenwyk/BioKIT
## Acceptance criteria
Exact QC counts, malformed input, bounded RSS, alignment oracle.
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
Exact QC counts, malformed input, bounded RSS, alignment oracle. Existing functionality unchanged; no release claim without evidence.
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
See [AG2 Verification Record](../../evidence/ag2/verification.md) and [AG2 FigCraft Preview](../../evidence/ag2/ui-preview.png). `ag2_seq_engine` 6/6 PASS (R64 N50/N90/GC + BioKIT SE FASTQ trim parity), 44/44 Rust, 8/8 Playwright E2E; `bwa-mem3` binary honestly gated as unavailable without fabricating alignments.
