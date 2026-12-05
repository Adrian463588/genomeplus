# Windows Verification — Sprint 0–9 Local Candidate

Run on Windows x64 on December 5, 2026, using Rust 1.100.0, Node 24.11.0, Python 3.12.10 (`PyDESeq2 0.5.4`), and WebView2.

| Command or check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed (0 formatting diffs). |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | Passed (0 warnings). |
| `cargo test --workspace --offline --locked` | 20 passed, 0 failed across unit, `qc`, `workspace`, `browser_variants`, `workflows_5_7`, and `sprint08` suites (1 ignored isolated Ollama test run separately). |
| `cargo test --doc --workspace --offline --locked` | Passed (0 failed). |
| `cargo test -p genomeplus-workbench --offline --locked -- --ignored isolated_ollama_answers_galaxy_qc` | Passed in 6.33s against isolated `OLLAMA_NO_CLOUD=1` Ollama 0.40.21 on `127.0.0.1:11435`. |
| 32-case bilingual EN/ID assistant eval (`scripts/eval_assistant.py`) | `gemma4:e2b`: 31/32 passed, 100% valid citations, 707.5 ms mean latency. `qwen2.5-coder:3b`: 31/32 passed, 100% valid citations, 705.2 ms mean latency. `gemma3:1b`: 22/32 passed, 100% valid citations, 749.4 ms mean latency. |
| `.\output\audit-tools\bin\cargo-audit.exe audit --no-fetch` | Passed: 0 vulnerabilities (1 pre-existing unmaintained warning for `chrono` 0.4.45). |
| `npm run typecheck` & `npm run build` | Passed (TypeScript strict check + Vite production bundle of 41 modules, zero remote URLs). |
| `npm run test:e2e` | 8 Playwright tests passed across 320, 375, 768, 1024, 1280, 1440, and 1920 px and Light/Dark schemes. |
| `npm audit --audit-level=high` | Blocked offline by sandbox proxy TLS certificate (`unable to get local issuer certificate`); lockfile unchanged from baseline 0-vulnerability check. |
| `npm run tauri -- build -- --offline --locked` | Built `target/release/genomeplus.exe` and `target/release/bundle/nsis/GenomePlus_0.1.0_x64-setup.exe` (4.65 MiB), staged to `output/release-0.1.0/`. |
| `scripts/native_smoke.py` on packaged `genomeplus.exe` | Passed all Sprints 0–9 native journeys (`native_import`, `qc`, JSON/CSV/HTML exports, `indexed_variants`, `offline_demo`, `samples_crud`, `genome_browser` matching samtools 2,138 reads & 61.85x, `clinvar_positive_13`, `giab_hg002_benchmark` 98,273 bases & 182 SNV TP, `pasilla_rnaseq` 1,113 DE genes, `advanced_genetics`, `restart_persistence`, `ollama_cloud_guard`, `page_errors: []`). |
| Multi-viewport / DPI / Theme visual inspection | Inspected Light/Dark screenshots at `1024x768`, `1280x800`, `1920x1080`, and `854x600` (150% DPI effective viewport on 1280px display) under `docs/evidence/sprint-09/screenshots/` — zero horizontal overflow, clean contrast, zero jargon/AI slop. |

Open external items for production distribution: clean separate Windows VM install + OS network packet capture, `cargo-deny` installation, optional R + `DESeq2` cross-check, and code-signing certificate.
