# AG9 Verification Evidence — Workflow Studio & MultiQC (`R09 OwnGenome` Clean-Room)

- **Date:** 2026-12-05
- **Clean-Room Scope:** Zero GPL-3.0 code copied from `R09`; zero mandatory Docker dependency. Added clean-room typed DAG scheduler, SHA-256 checkpoint resume engine, descendant cancellation propagation, and unified MultiQC HTML/JSON/CSV generator (`crates/workbench/src/dag_workflow.rs`), SeaORM migration `m20261205_000009_ag9_workflow_checkpoints` (`workflow_checkpoints`), `workspace/dag_studio.rs`, CLI `dag-check`, 4 typed Tauri IPCs (`dag_*`), FigCraft preview `docs/evidence/ag9/ui-preview.png`, and UI panels `apps/desktop/src/{dag-studio-panel.tsx,multiqc-panel.tsx}` embedded inside `Workflows` & `Reports`.
- **Commands Executed & Observed Output:**
  - `cargo fmt --all -- --check`: PASS
  - `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
  - `cargo test --workspace --offline --locked`: **65 passed, 0 failed, 3 ignored** (`ag9_workflow_dag` 2/2 + all prior suites)
  - `cargo run -p genomeplus-workbench --offline --locked -- dag-check run-demo`: topological order `["qc","multiqc"]`, `completed_count:2`, deterministic SHA-256 `input_digest` and `output_digest`.
  - `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: **PASS** (`8/8` Playwright tests PASS)
- **Visual Spec:** [workflow-studio.figcraft](../../../design/workflow-studio.figcraft), rendered & visually inspected at [ui-preview.png](ui-preview.png).
- **Verification Highlights:** Cycle detection rejects cyclic graphs (`E_DAG_CYCLE`); cancelling an upstream node transitions all transitive descendants to `cancelled` without partial outputs; resuming reuses persisted `workflow_checkpoints` with identical SHA-256 output digests (`reused_from_checkpoint: true`); MultiQC HTML, JSON, and CSV exports embed matching SHA-256 provenance; cross-project ACL isolation verified.

## FASTQ QC execution continuation (2026-12-06)

- Baseline `d578864` passed GitHub CI. The DAG integration test reproduced a remaining gap in the project runtime. The original executor reported completed nodes from workflow parameters alone. The earlier `dag-check run-demo` and native checkpoint counts established scheduler behavior.
- `fastq_qc` now calls the streaming FASTQ parser with a project-owned artifact. The `aggregate_report` step sums the measured read, base, GC and canonical base counts from its QC dependencies. The run verifies stored input bytes and cached output digests. An unsupported node or invalid input leaves the existing checkpoint set intact. Historical planning rows are shown as `plan_only` and require execution under the new input digest to produce QC metrics.
- RED → GREEN command `cargo test -p genomeplus-workbench --offline --locked --test ag9_workflow_dag`. The coverage includes persisted resume, cancellation, project isolation, input checksum changes, report consistency, and escaping untrusted report labels.
- The [FigCraft update](../../../design/workflow-studio-fastq.figcraft) uses the existing Workflows panel tokens and was rendered at desktop and 320 px widths. The JSON editor remains available under **Advanced DAG specification**.
- Native acceptance dataset [Galaxy D01](https://training.galaxyproject.org/training-material/topics/sequence-analysis/tutorials/quality-control/tutorial.html) uses `female_oral2.fastq-4143.gz`, SHA-256 `14ac615fdf35d4c63d4f97db4f0f19c1886d89209398a19b6a1df3919d299a21`. The acceptance script asserts 812 reads and 240,352 bases in both the QC and aggregate checkpoint outputs and two reused checkpoints on resume.
- The Windows release build passed the 18-screen WebView2 smoke in an isolated app profile. The DAG report matched both D01 counts and reused both checkpoints. An independent Python gzip read confirmed the counts. The Workflows screenshot was visually inspected. The smoke skipped the optional BrAPI roundtrip and live Ollama inference.
- `cargo test --workspace --offline --locked` passed 69 tests with 3 ignored. `cargo fmt --all -- --check`, strict workspace Clippy, frontend typecheck/build, and 8 Playwright tests passed. The audits reported zero vulnerabilities, with one existing unmaintained Rust dependency advisory for `chrono 0.4.45`.
- Alignment and variant-calling steps remain unavailable through the DAG. Authenticode and clean-VM installer acceptance remain open under AG10.
