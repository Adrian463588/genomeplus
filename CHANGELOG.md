# Changelog

## 0.1.0 (Sprint 10 — UI/UX Overhaul, Hardening & Release Readiness)

- Redesigned the desktop shell to a persistent collapsible left workspace sidebar, searchable Current Project switcher popover, quiet breadcrumbs, `Ctrl+K` command palette, dedicated **Reports** screen, and bottom `Research use only` / `Ask assistant` bar matching the Pastel Scientific Bento design system.
- Rebuilt the **Genome browser** around a single-row coordinate toolbar (`Reference | region | Go | < - + >`), a shared genomic coordinate ruler across stacked `Reference GC (FASTA)`, `Read coverage (BAM)`, `Intervals (BED)`, and clickable lollipop `Variants (VCF)` tracks, stale-response request cancellation, and a collapsible `Details` inspector.
- Fixed an overlapping BED interval double-counting bug caught by unit testing (`covered_bases_in_window` now computes exact merged interval union lengths).
- Merged deduplicated scientific methodology notes into a 33-entry curated SQLite FTS5 catalog (`KB-001`..`KB-033`) with 40-case held-out bilingual English/Indonesian evaluation (`gemma4:e2b`: 39/40 pass, 100% citation validity, p50 736.5 ms; `qwen2.5-coder:3b`: 38/40 pass, 100% citation validity).
- Hardened the Windows x64 executable with MSVC Control Flow Guard (`-C control-flow-guard`), `debug = false`, stripped CodeView PDB paths (`/DEBUG:NONE`), and zero PDB companions, verified with `rea` (`guard_cf: enabled`, `exposed: 0`).
- Added single least-privilege CI workflow (`.github/workflows/ci.yml` with commit-SHA-pinned actions), `.node-version`, `rust-toolchain.toml`, `.github/dependabot.yml`, `THIRD_PARTY_NOTICES.md`, updated `SECURITY.md`, regenerated 430-component `SBOM.json`, and captured live native screenshots for all 11 screens in `docs/screenshots/`.

## 0.1.0-candidate (Sprints 0–9)

- Implemented additive SeaORM SQLite schema (`samples`, `references`, `project_files`, `workflow_runs`, `chat_messages`, `audit_events`, `knowledge_entries`, `knowledge_fts`), streaming FASTQ QC, pure-Rust `BAM/BAI` (`noodles::bgzf`) browser, Variant Explorer + ClinVar join, GIAB HG002 benchmark, `PyDESeq2 0.5.4` RNA-seq runner, and Sprint 8 Mendelian/HWE/single-cell/pangenome modules.
