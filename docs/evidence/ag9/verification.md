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
