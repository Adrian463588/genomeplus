# ADR-003: Advanced Genomics (AG0–AG10) Integration Architecture

- **Status:** Accepted (AG0 Exit Gate)
- **Date:** 2026-12-05
- **Supersedes / Extends:** Inherits `ADR-001` (`GP-RFC-013-BREEDING`) and `ADR-002` (`GP-PB` Predictive Breeding).

## 1. Context & Identified Baseline Conflicts

The existing GenomePlus v0.1.0 baseline comprises:
- **Backend:** Pure-Rust `crates/workbench` (`22` modules) + Tauri v2 shell (`apps/desktop/src-tauri`, `72` typed IPC commands).
- **Database:** SQLite WAL + FTS5 via SeaORM (`4` additive migrations `m20261205_000001..000004`, `18` domain tables + `knowledge_fts`).
- **Frontend:** Lazy-split React 19 + TypeScript UI (`12` tabs: `overview`, `samples`, `qc`, `browser`, `variants`, `expression`, `advanced`, `breeding`, `workflows`, `reports`, `assistant`, `settings`), Pastel Scientific Bento design tokens (`tokens.css`), and `Ctrl+K` quick command palette.
- **Golden Baseline Regression Lock:** `cargo fmt --check`, `cargo clippy -- -D warnings`, `32/32` non-ignored Rust tests (`+ 3` opt-in `--ignored` tests), and `8/8` Playwright responsive/theme E2E tests.

Inspecting all 14 pinned upstream repositories (`R01`–`R14`) during AG0 revealed four architectural and licensing conflicts with preliminary proposals in the AG harness pack:

1. **Cargo `--offline --locked` & Zero Uncached Dependencies vs. `R07` (`ferro-hgvs`)**: `ferro-hgvs 1.0.0` (MIT) pulls 65 crates including `axum`, `pyo3`, and `dhat`. Importing it blindly violates both the Architecture Lock (*no external Axum HTTP servers*) and offline Cargo repeatability.
2. **GPL-3.0 Quarantine (`R09` `GeiserX/OwnGenome` & `R10` `cmzmasek/forester`)**: Both upstream repos are `GPL-3.0`. Linking their Rust crates (`og-*`) or porting their source directly would contaminate GenomePlus's codebase licensing.
3. **`R01` (`K81ta/mona`) Implementation Language**: Upstream `mona-biodata` is Python, not Rust, whereas `GenomePlus` prohibits mandatory global Python runtimes for core Dataset Hub workflows.
4. **Navigation Continuity vs. Grouped 12-Workspace Naming**: `AG` harness specs name 12 domain views (`Dataset Hub`, `Sequencing Studio`, `Variant Studio`, `Genotype & Phenotype`, `Single-Cell Omics`, `Comparative Genomics`, `Evolutionary Biology`, `Breeding Research`, `Regulatory Genomics`, `Workflow Studio`, `Research Networks`, plus `Scientific Assistant` & `Reports`), while existing tests, screenshots, and bookmarks rely on the 12 existing `Tab` identifiers (`overview`, `samples`, `qc`, `browser`, `variants`, `expression`, `advanced`, `breeding`, `workflows`, `reports`, `assistant`, `settings`).

## 2. Decisions

1. **Strictly Additive Navigation & Dual Route Mapping (`Zero Regression`)**:
   - Preserve all 12 existing `Tab` IDs, URL/state entry points, labels, and Playwright locators unchanged (`Overview`, `Samples & files`, `Quality control`, `Genome browser`, `Variants`, `Gene expression`, `Advanced genetics`, `Precision breeding`, `Workflows`, `Reports`, `Research assistant`, `Settings`).
   - Organize sidebar navigation into collapsible Pastel Scientific Bento groups (`Data`, `Analyze`, `Research`, `Workflows`, `Assistant / Settings`) while adding new AG workspaces (`Dataset Hub`, `Comparative Genomics`, `Evolutionary Biology`, `Research Networks`, `Regulatory Genomics`) cleanly as additive sidebar/command-palette entries and/or additive studio tabs inside `Sequencing`, `Variants`, `Genotype & Phenotype`, `Single-Cell`, `Workflow Studio`, and `Scientific Assistant`.
2. **GPL Quarantine (`Clean-Room Spec-Only`)**:
   - **Zero** source code, Rust crates, or Java/binary artifacts from `R09` (`OwnGenome`, GPL-3.0-or-later) or `R10` (`forester`, GPL-3.0) may enter GenomePlus. AG7 phylogenetic trees (Newick/phyloXML parser + SVG viewer) and AG9 DAG checkpoints are implemented cleanly from open specifications in pure Rust + React.
3. **Pure-Rust First + Honest External Adapters**:
   - Implement AG1 (`Dataset Hub` from `R01` schema v4 / Windows path safety / sensitive query redaction), AG2 Sequence Stats (`R11` BioKIT GC/N50/L50), AG3 Core HGVS parser/normalizer (`R07` grammar spec cleanly in Rust), AG4 Cohort Queries (`R05`), AG5 sparse CSR/H5AD/MTX extensions (`R08` reusing `single_cell.rs`), AG6 Orthology tables (`R12`/`R13`), AG7 Trees/Networks (`R10`/`R14`), AG8 Leakage-safe Regulatory Evaluator (`R04`), and AG9 Checkpointed DAG Orchestrator (`R09`) **natively in `crates/workbench` using existing cached crates (`noodles`, `flate2`, `sha2`, `serde`, `serde_json`, `sea-orm`, `reqwest`, `tokio`)**.
   - External tools (`bwa-mem3`, `DeepVariant`, `HMMER`, optional read-only `plant-genomics-mcp`) use an explicit `AdapterCapability` probe contract (`probe -> validate -> bounded execute -> cancel -> provenance`) and render honest prerequisite guidance when unavailable—never mocked outputs.
4. **Additive SeaORM Schema Policy**:
   - Migrations `m20261205_000001..000004` (`18` tables + `knowledge_fts`) remain untouched. Each future sprint adds strictly forward-only migrations (`000005+`) with `project_id` cascade scoping, `UNIQUE`/FK integrity, and transaction tests.
5. **Hardware & Memory Ceiling (`16 GB RAM, RTX 2060, Windows x64`)**:
   - Enforce streaming parsers, sparse CSR matrices (no unbounded `Vec<Vec<f64>>`), byte/row limits, Windows Job Object / child-process termination, and opt-in-only egress.

## 3. Consequences

- Zero breakage across `GP-01`–`GP-14`, `B0`–`B8`, and `PB0`–`PB8` Golden Baseline tests.
- All 14 upstream repos remain isolated inside gitignored `.research_cache/ag/` for audit traceability without polluting `Cargo.lock` or shipped binaries.
- Rollback per AG sprint: additive migrations (`down()`) and additive React tabs/modules can be disabled cleanly without affecting existing screens.
