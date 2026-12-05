# AG6 Verification Evidence — Comparative Genomics (`R12 orthosnap` + `R13 orthofisher`)

- **Date:** 2026-12-05
- **Commit Scope:** `crates/workbench/src/{comparative.rs,store.rs,workspace.rs,workspace/comparative.rs,main.rs,lib.rs}`, `crates/workbench/tests/ag6_comparative.rs`, `apps/desktop/src-tauri/src/main.rs`, `apps/desktop/src/{api.ts,comparative.tsx,main.tsx}`, `design/{render_comparative.py,comparative.figcraft}`, `docs/evidence/ag6/ui-preview.png`, `.github/workflows/ci.yml`.
- **Commands Executed & Observed Output:**
  - `cargo fmt --all -- --check`: PASS
  - `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
  - `cargo test --workspace --offline --locked`: **58 passed, 0 failed, 3 ignored** (`ag6_comparative` 3/3 + all prior suites)
  - `cargo run -p genomeplus-workbench --offline --locked -- comparative-check hmmer-probe`: `{"available":false,"runtime":"unavailable",...}` (honest gate; pre-computed `--tblout` import active)
  - `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: **PASS** (`comparative` chunk `2.19 kB` gzip; `8/8` Playwright tests PASS)
- **Visual Spec:** [comparative.figcraft](../../../design/comparative.figcraft), rendered & visually inspected at [ui-preview.png](ui-preview.png).
- **Upstream Cross-Checks:** R12 `OG0000005.ampersand_delimiter.{treefile,fa}` single-copy subgroups verified with explicit `paralog_ambiguity_count > 0` and SHA-256 member digests; R13 HMMER `--tblout` E-value/bitscore threshold filtering + SeaORM migration `m20261205_000006_ag6_comparative` + cross-project ACL isolation verified.
