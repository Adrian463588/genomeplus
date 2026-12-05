# GenomePlus Implementation Report (Sprints 0–10)

## 1. Executive Status

- **Status:** **Local Candidate Verified (Sprints 0–10 complete on Windows x64).** Hardened, unsigned Windows executable and NSIS installer staged under `output/release-0.1.0/`.
- **Remote GitHub Publication:** Pending interactive maintainer `gh auth refresh` authorization (`gh` keyring token expired for `Adrian463588`).
- **Design & Accessibility:** Workspace shell redesigned per `2026_ui_ux_best_practice_methodology.md` and approved wireframe (persistent collapsible sidebar, Project Switcher popover, `Ctrl+K` command palette, unified shared-axis Genome Browser, dedicated Reports screen). Verified zero horizontal overflow across `320–1920 px` and `150%` DPI in Light and Dark themes.

## 2. Sprint 10 Enhancements Delivered

- **Backend Determinism & AI Grounding (`crates/workbench`):**
  - Fixed overlapping BED interval union calculation bug in [browser.rs](crates/workbench/src/browser.rs) (`query_bed_region` now merges overlapping intervals before summing covered bases) verified by unit test in [browser_variants.rs](crates/workbench/tests/browser_variants.rs).
  - Merged deduplicated methodology entries into 33 curated entries (`KB-001`..`KB-033`) at [crates/workbench/data/knowledge_base.json](crates/workbench/data/knowledge_base.json) synced to SQLite FTS5, verified by cross-project isolation + KB count integration test in [workspace.rs](crates/workbench/tests/workspace.rs).
  - Expanded bilingual EN/ID held-out evaluation ([scripts/eval_assistant.py](scripts/eval_assistant.py)) to 40 cases across exact metrics, explanations, missing context, isolation/boundaries, prompt injection, and method limits (`gemma4:e2b` 39/40 pass, 100% valid citations, p50 `736.5 ms`; `qwen2.5-coder:3b` 38/40 pass, 100% valid citations).
- **UI/UX Overhaul (`apps/desktop/src/`):**
  - Replaced duplicate rail/tab navigation with grouped sidebar (`Workspace` + bottom utilities), searchable project switcher popover, breadcrumb + `Ctrl+K` jump palette, unified Genome Browser with clickable VCF lollipop markers & collapsible `Details` inspector, and dedicated `Reports` menu ([reports.tsx](apps/desktop/src/reports.tsx)).
  - Applied username redaction on displayed Windows workspace paths ([settings.tsx](apps/desktop/src/settings.tsx)), non-wrapping table action cells, and non-clipped PCA sample labels.
- **REA Hardening & Lightweight DevSecOps:**
  - Built release binary with `RUSTFLAGS="-C control-flow-guard -C link-arg=/DEBUG:NONE"` and `debug = false`, verified via `rea` (`guard_cf: enabled`, `native.pdb_path: not_observed`, `exposed: 0` in [docs/evidence/security/rea-audit.md](docs/evidence/security/rea-audit.md)).
  - Added single SHA-pinned least-privilege CI workflow ([.github/workflows/ci.yml](.github/workflows/ci.yml)), `.node-version`, `rust-toolchain.toml`, `.github/dependabot.yml`, `THIRD_PARTY_NOTICES.md`, updated `SECURITY.md`, and 430-component CycloneDX `SBOM.json`.
- **Portfolio Assets:**
  - Captured verified live `1280×800` screenshots for all 11 menus under [docs/screenshots/](docs/screenshots/) and native UAT summary at [docs/evidence/sprint-10/native-smoke.json](docs/evidence/sprint-10/native-smoke.json).
  - Authored portfolio [README.md](README.md) with Mermaid ERD (`store.rs` schema) and Mermaid user flow diagram.

## 3. Staged Artifacts (`output/release-0.1.0/`)

- `GenomePlus.exe` (`21,216,768` bytes) — SHA-256 `98ca1dfbfe8725750b14271f9a81370de1a034e0978b4f9f6f9d854382ac8800`
- `GenomePlus_0.1.0_x64-setup.exe` (`4,910,705` bytes) — SHA-256 `0f92f0fde286a6911acf2a7e805a5cd463f121e5d8f611a10b1443e1f0025b11`
- `SBOM.json` (`430` components) — SHA-256 `e5bc80c9cad116e1270811697ce4df853aa1dab3e48c1eee885e05134c01ef3d`
