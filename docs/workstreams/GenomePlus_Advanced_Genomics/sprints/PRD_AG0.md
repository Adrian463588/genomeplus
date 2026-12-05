# AG0 — Reference engineering
Status: PASSED (2026-12-05). Dependencies: none.

## Objective
Audit baseline GP-01–14, B0–B8, PB0–PB8; pin upstream and licenses; map symbols and tests.

## References
R01 K81ta/mona; R02 google/deepvariant; R03 musharna/plant-genomics-mcp; R04 PxA-Labs/interpretable-regulatory-genomics; R05 iossifovlab/gpf; R06 fg-labs/bwa-mem3; R07 fulcrumgenomics/ferro-hgvs; R08 briscverse/brisc; R09 GeiserX/OwnGenome; R10 cmzmasek/forester; R11 JLSteenwyk/BioKIT; R12 JLSteenwyk/orthosnap; R13 JLSteenwyk/orthofisher; R14 CDCgov/MicrobeTrace

## Acceptance criteria
Approved ADR, source inventory, actual regression output.
All 14 upstream commits pinned with SHA-256 verified licenses, AST/structural symbol maps, dependency graphs, integration decisions (`ADR-003`), and verified Golden Baseline pass.

## Delivery tasks
- [x] Audit current implementation and dependencies (`22` workbench Rust files, `72` IPC commands, `12` UI tabs, `4` SeaORM migrations); write `docs/adr/ADR-003-advanced-genomics-architecture.md`.
- [x] Pin all 14 GitHub repositories (`R01`–`R14`) in `.research_cache/ag/` (gitignored), verify SPDX licenses & quarantine `GPL-3.0` (`R09`, `R10`).
- [x] Populate all 11 source-verified worksheets under `reference-engineering/` (`PINNED_COMMITS.md`, `LICENSE_MATRIX.md`, `SOURCE_INVENTORY.md`, `ARCHITECTURE_MAP.md`, `AST_ANALYSIS.md`, `FEATURE_MAPPING.md`, `DEPENDENCY_GRAPH.md`, `RUST_REWRITE_DECISIONS.md`, `SCIENTIFIC_VALIDATION.md`, `BENCHMARK_BASELINE.md`, `repositories.json`).
- [x] Execute & lock Golden Baseline regression suite (`cargo fmt --check`, `cargo clippy`, `cargo test` `32/32`, `npm run typecheck && npm run build && npm run test:e2e` `8/8`).

## Exit gate
PASSED — Golden Baseline green; ADR-003 authored; R01–R14 source inventory, commits, licenses, and AST symbols documented from actual shallow checkouts. Existing functionality unchanged.

## Risks & Toolchain Notes
- `R09 OwnGenome` (`GPL-3.0-or-later`) and `R10 forester` (`GPL-3.0`) strictly quarantined: spec-only clean-room rewrites permitted, zero code reuse.
- `R05 iossifovlab/gpf` deep parquet fixture paths exceed Win32 `MAX_PATH`; license and `426` Python source ASTs extracted safely from Git tree blobs.
- Standalone `tree-sitter`, `ast-grep`, `codeql`, `joern`, and `cargo-modules` are not installed on host PATH; structural analysis performed using Git, Python `ast`, `cargo metadata`, and Rust/Java/TS structural inspection. Upstream runtime benchmarks remain `NOT_RUN_UPSTREAM` until sprint adapter/oracle execution.
