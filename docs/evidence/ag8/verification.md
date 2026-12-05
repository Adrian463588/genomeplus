# AG8 Verification Evidence — Scientific AI (`R04` Regulatory + `R03` Offline-First MCP Cache)

- **Date:** 2026-12-05
- **Clean-Room Scope:** Added clean-room regulatory split evaluator & leakage detector (`crates/workbench/src/regulatory.rs`), opt-in read-only plant genomics MCP evidence cache & prompt-injection sanitizer (`crates/workbench/src/mcp_cache.rs`), SeaORM migration `m20261205_000008_ag8_mcp_evidence` (`evidence_snapshots`, preserving exact `50` KB catalog entries), `workspace/sci_ai.rs`, CLI `sci-ai-check`, 5 typed Tauri IPCs (`sci_*`), FigCraft preview `docs/evidence/ag8/ui-preview.png`, and lazy React view `apps/desktop/src/sci-ai.tsx` (`2.23 kB` gzip).
- **Commands Executed & Observed Output:**
  - `cargo fmt --all -- --check`: PASS
  - `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
  - `cargo test --workspace --offline --locked`: **63 passed, 0 failed, 3 ignored** (`ag8_scientific_ai` 2/2 + all prior suites)
  - `cargo run -p genomeplus-workbench --offline --locked -- sci-ai-check mcp-offline`: `{"default_network_egress":false,"mode":"offline_cache_only",...}`
  - `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: **PASS** (`sci-ai` `2.23 kB` gzip; `8/8` Playwright tests PASS)
- **Visual Spec:** [sci-ai.figcraft](../../../design/sci-ai.figcraft), rendered & visually inspected at [ui-preview.png](ui-preview.png).
- **Verification Highlights:** Overlapping chromosome/group train-test leakage rejected with `E_SPLIT_LEAKAGE`; held-out metrics computed alongside naive baseline & seeded shuffled null control; `E_EGRESS_DISABLED` enforced by default; prompt-injection payloads stripped & hashed before persistence; cross-project ACL isolation verified.
