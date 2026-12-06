# AG9 — Workflow studio
Status: Live DAG runtime control, attempt-scoped cancellation, verified HG002 chr20 alignment/variant calling, and MultiQC checkpoint reporting implemented (`v0.2.0`). Dependencies: AG2–AG8 + local WSL2 HTS tools for `hg002_chr20`.
## Objective
Typed DAG, checkpoint/recovery, unified scientific reports.
## References
R09 GeiserX/OwnGenome
## Acceptance criteria
Cycle rejection, cancel descendants, resume hashes, export consistency.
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
Cycle rejection, cancel descendants, resume hashes, export consistency. Existing functionality unchanged; no release claim without evidence.

## Runtime acceptance
- [x] Cancel a running attempt from Workflows using its project and server-issued attempt ID. It must stop computation before publishing and retain any previously completed checkpoints. Late or cross-project requests must leave the active attempt intact. *(Verified in `crates/workbench/tests/ag9_workflow_dag.rs::live_cancel_preserves_checkpoints_and_scopes_attempts` and `scripts/native_smoke.py`.)*
- [x] Execute alignment and small-variant calling on the verified public HG002 GRCh38 chr20 subset. Require the pinned inputs and local HTS tools before running. Publish aligned BAM, called VCF and their indexes only when the whole attempt commits. Verify allele concordance against the previously recorded regional analysis. *(Verified in `crates/workbench/tests/ag9_workflow_dag.rs::hg002_missing_assets_leave_no_results` and `--ignored hg002_real_dag_matches_recorded_concordance`: `98,273` bases, `182` SNV TP, `38` Indel TP, `1` Indel FP, `5` Indel FN, reopen + `reused_count == 2`.)*
- [x] Verify runtime states in Windows WebView2, including remounting the panel during an active attempt and recovering from cancellation. Controls must retain existing keyboard behavior and 44 px targets. *(Verified in [native-runtime-smoke.json](../../../evidence/ag9/native-runtime-smoke.json) against `GenomePlus.exe` `v0.2.0`.)*
## Risks
Missing upstream licenses, unsupported runtime or absent dataset blocks dependent tasks. Record exact cause; continue independent work.
## Evidence
The scheduler validates any supported graph topology. The project execution path accepts `fastq_qc` and `aggregate_report`, checks artifact ownership and source SHA-256, and persists results only when execution succeeds. `dag-check run-demo` exercises scheduler planning. Evidence is recorded in [verification.md](../../../evidence/ag9/verification.md).
