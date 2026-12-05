# Sprint 10 Verification, Real-Data UAT & GitHub Release Readiness

- **Date:** 2026-12-05
- **Repository:** `https://github.com/Adrian463588/genomeplus` (`public`, `main`)
- **CI Run (`windows-latest`):** `https://github.com/Adrian463588/genomeplus/actions/runs/47472413681` (`completed` / `success`)
- **Published Release:** `https://github.com/Adrian463588/genomeplus/releases/tag/v0.1.0`
- **Executable:** `output/release-0.1.0/GenomePlus.exe` (`21,216,768` B, SHA-256 `98ca1dfbfe8725750b14271f9a81370de1a034e0978b4f9f6f9d854382ac8800`)
- **Installer:** `output/release-0.1.0/GenomePlus_0.1.0_x64-setup.exe` (`4,910,705` B, SHA-256 `0f92f0fde286a6911acf2a7e805a5cd463f121e5d8f611a10b1443e1f0025b11`, unsigned)
- **Scope note:** Agent-executed technical verification is recorded separately from human UAT signoff and clean-VM validation.

## 1. PRD Next Sprint Requirements (`N01`–`N12`)

| ID | Requirement | Status | Observed Evidence |
| --- | --- | --- | --- |
| N01 | Baseline & regression | PASS | Inventoried routes/IPC/tables; `cargo test --workspace --offline --locked` (`22` passed, `0` failed); `npm run test:e2e` (`8` passed) |
| N02 | Shared design system | PASS | Updated [tokens.css](../../../apps/desktop/src/tokens.css), [style.css](../../../apps/desktop/src/style.css); verified Light/Dark + `320–1920 px` + `150%` DPI (`854×600`) with zero horizontal overflow in [native-smoke.json](native-smoke.json) |
| N03 | Navigation & copy | PASS | Persistent collapsible sidebar, searchable `Current project` switcher popover, quiet breadcrumb, `Ctrl+K` command palette, dedicated `Reports` view, 11 inspected screenshots under [docs/screenshots](../../screenshots) |
| N04 | Genome browser | PASS | Single-row coordinate toolbar (`Go`, `<`, `−`, `+`, `>`), shared genomic axis across FASTA/BAM/BED/VCF lollipops, collapsible `Details` inspector, BED overlap union bug fixed in [browser.rs](../../../crates/workbench/src/browser.rs) (`150` vs `200` test in [browser_variants.rs](../../../crates/workbench/tests/browser_variants.rs)) |
| N05 | Project & file management | PASS | Project CRUD + sample CRUD + assembly mismatch rejection + path traversal rejection in [workspace.rs](../../../crates/workbench/tests/workspace.rs) and `native_smoke.py` |
| N06 | QC and variants | PASS | D01 FASTQ (`812` reads, `44.43%` GC, `27.68` Phred) export round-trip JSON/CSV/HTML; D07 indexed VCF + PASS filter + CSV round-trip (`browser_variants.rs`, `native-smoke.json`) |
| N07 | Expression & advanced genetics | PARTIAL | `PyDESeq2 0.5.4` Pasilla (`14,599` / `9,921` / `8,382` / `1,113`) + ClinVar `13/633` + GIAB `98,273` bp (`workflows_5_7.rs`) + Sprint 8 fixtures (`sprint08.rs`, `verify_sprint08.py`); optional R `DESeq2` cross-check not installed locally |
| N08 | Jobs & reports | PASS | Cancellation (`qc.rs`), restart `interrupted` recovery (`workspace.rs`), and separated `Workflows` + `Reports` views verified in `native_smoke.py` |
| N09 | Local AI | PASS | 33-entry curated KB ([knowledge_base.json](../../../crates/workbench/data/knowledge_base.json)) synced to SQLite FTS5 (`33`/`33` in `workspace.rs`), `OLLAMA_NO_CLOUD=1` guard tested live (`native-smoke.json`), stale request sequence guard on project switch |
| N10 | Evaluation | PASS | 40-case held-out EN/ID suite on isolated `127.0.0.1:11435`: `gemma4:e2b` `39/40` (`97.5%`, `100%` valid citations, p50 `736.5 ms`), `qwen2.5-coder:3b` `38/40` (`95.0%`, `100%` valid citations) in [ai-eval.json](ai-eval.json) |
| N11 | Offline security | PARTIAL | REA PE hardening (`guard_cf=enabled`, `native.pdb_path=not_observed`, `exposed=0` in [rea-audit.md](../security/rea-audit.md)), `cargo-audit` (`0` vulns), `0` secret/PII hits; clean-VM egress packet capture & `npm audit` (proxy TLS block) not run |
| N12 | UAT & portfolio | PARTIAL | All 11 `docs/screenshots/*.png` captured and visually inspected, `README.md` with ERD & flow published at `Adrian463588/genomeplus`, staged release + `430`-component `SBOM.json` published at `v0.1.0`; clean separate Windows VM install not run |

## 2. Real-Data UAT Journeys (`U01`–`U17`)

| Case | Journey Summary | Status | Evidence / Notes |
| --- | --- | --- | --- |
| U01 | Launch packaged `GenomePlus.exe` | PARTIAL | Native packaged EXE launched & verified via CDP on dev Windows 11 host (`native-smoke.json`); clean separate Windows VM not available |
| U02 | Project create/switch/restart | PASS | `native_smoke.py` project creation + switcher + `Ctrl+K` switch; `workspace.rs` restart persistence |
| U03 | Import D01 FASTQ & run QC | PASS | Native Windows `#32770` file picker import + `812` reads / `240,352` bases / `44.43%` GC / `27.68` Phred |
| U04 | Browse matched FASTA/BAM/BED/VCF | PASS | GRCh38 `chr20:10100001-10105000` (`61.85×`, `2,138` reads, lollipop click -> `Details` inspector) |
| U05 | Filter/export variants & ClinVar | PASS | D07 5-row query + PASS filter + CSV round-trip (`browser_variants.rs`) + ClinVar `13/633` join |
| U06 | Expression workflow on Pasilla | PASS | Design validation (`14,599` genes) + `PyDESeq2 0.5.4` (`1,113` DE genes, PCA/Volcano/Heatmap rendered) |
| U07 | Advanced genetics modules | PASS | Pedigree `50.0%`, population HWE `rs_hwe_ok`, single-cell `0.952` Silhouette, pangenome GFA |
| U08 | Job cancel & restart recovery | PASS | `cancellation_stops_before_next_record` & `reopening_marks_persisted_running_jobs_interrupted` |
| U09 | Export report & verify contents | PASS | Native JSON (`reads: 812`), formula-safe CSV, CSP-locked HTML exports verified; dedicated `Reports` screen inspected |
| U10 | Ask assistant about live results | PASS | Live `gemma4:e2b` query on `QC Run 10` returned `44.4293% [run-10-gc]` (`research-assistant.png`) |
| U11 | Switch projects & boundary cases | PASS | `Ctrl+K` project switch + `E19`–`E35` missing/isolation/injection held-out eval cases (`ai-eval.json`) |
| U12 | Cloud guard / Ollama error state | PASS | Confirmed `Enable Ollama local-only mode (set OLLAMA_NO_CLOUD=1)` alert when default Ollama allowed cloud (`native-smoke.json`) |
| U13 | Offline isolated operation | PARTIAL | Tested against local `127.0.0.1:11435` with proxy disabled & `OLLAMA_NO_CLOUD=1`; full firewall-blocked VM reboot not performed |
| U14 | Malformed/missing index & assembly errors | PASS | `rejects_path_traversal_and_malformed_inputs`, `rejects_truncated_and_invalid_records`, GRCh37 vs GRCh38 mismatch rejection |
| U15 | All menus, keyboard, DPI & themes | PASS | All 11 menus captured at `1280×800`, Light/Dark + `320–1920 px` + `150%` DPI (`854×600`) checked, `page_errors: []` |
| U16 | Native dialog & upgrade/uninstall | PARTIAL | Native file open/save dialogs automated in `native_smoke.py`; NSIS uninstall/upgrade in clean VM not executed |
| U17 | Portfolio end-to-end walkthrough | PASS (Agent) / NOT RUN (Human) | Full agent-executed native smoke + 11 portfolio screenshots complete; human reviewer signoff separate |

## 3. GitHub DevSecOps Release Checklist (`GH-01`–`GH-06`)

| ID | Deliverable | Status | Notes / Evidence |
| --- | --- | --- | --- |
| GH-01 | Repo audit & GitHub creation | PASS | Created `https://github.com/Adrian463588/genomeplus` (`public`), set 9 topics, configured `origin`, pushed `main` and `v0.1.0` cleanly with zero secrets |
| GH-02 | Reference-driven improvements & REA | PASS | Fixed BED overlap union calculation, merged 33-entry KB, 40-case eval, UI overhaul, and REA PE hardening |
| GH-03 | Lightweight DevSecOps hygiene | PASS | Single SHA-pinned workflow `.github/workflows/ci.yml` (`permissions: contents: read`), `.node-version`, `rust-toolchain.toml`, `dependabot.yml`, `SECURITY.md`, `THIRD_PARTY_NOTICES.md`, `cargo-audit` `0` vulns, `0` secret/PII hits |
| GH-04 | Portfolio README, ERD, flow, shots | PASS | [README.md](../../../README.md) ordered per specification with all 11 live screenshots verified on remote `main`, Mermaid ERD, and Mermaid user flow |
| GH-05 | Windows NSIS release packaging | PASS | Hardened `GenomePlus_0.1.0_x64-setup.exe` (`4,910,705` B), `SHA256SUMS.txt` (`254` B), and `SBOM.json` (`213,695` B) uploaded and published at `https://github.com/Adrian463588/genomeplus/releases/tag/v0.1.0` |
| GH-06 | Remote GitHub verification | PASS | Verified public repo metadata, all 11 screenshots in `docs/screenshots/`, published release assets (`draft: false`), and passing CI run `https://github.com/Adrian463588/genomeplus/actions/runs/47472413681` |
