# AG7 Verification Evidence — Evolution & Networks (`R10 forester` + `R14 MicrobeTrace` Clean-Room)

- **Date:** 2026-12-05
- **Clean-Room Scope:** Zero GPL-3.0 code copied from `R10`; authored clean-room Newick & PhyloXML parser/roundtripper (`crates/workbench/src/phylo.rs`) and evidence-linked similarity network builder (`crates/workbench/src/network.rs`) with SeaORM migration `m20261205_000007_ag7_networks` (`graph_edges`), `workspace/evo_network.rs`, CLI `evo-check`, 4 typed Tauri IPCs (`evo_*`), and lazy React view `apps/desktop/src/evo-networks.tsx` (`2.90 kB` gzip).
- **Commands Executed & Observed Output:**
  - `cargo fmt --all -- --check`: PASS
  - `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
  - `cargo test --workspace --offline --locked`: **61 passed, 0 failed, 3 ignored** (`ag7_evo_networks` 3/3 + all prior suites)
  - `cargo run -p genomeplus-workbench --offline --locked -- evo-check tree .research_cache/ag/R10_forester/forester/data/tol_156.xml`: `format=phyloxml nodes=1114 leaves=573`
  - `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: **PASS** (`evo-networks` `2.90 kB` gzip; `8/8` Playwright tests PASS)
- **Visual Spec:** [evo-networks.figcraft](../../../design/evo-networks.figcraft), rendered & visually inspected at [ui-preview.png](ui-preview.png).
- **Verification Highlights:** Newick<->PhyloXML topology & branch length roundtrip within `1e-9`; `tol_156.xml` parsed clean; MicrobeTrace `average-graph-links.csv` filtered with explicit non-causal warning notice; arrow/Enter keyboard navigation on SVG tree and network nodes; cross-project ACL isolation enforced.
