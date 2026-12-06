# GenomePlus v0.2.1 (Windows Subprocess Lifecycle Hardening + Full Genomics, Breeding & AG0–AG10 Suite)

This **unsigned** Windows x64 NSIS installer release (`GenomePlus_0.2.1_x64-setup.exe`, `6,235,882` bytes) eliminates all background Windows Terminal / Console host window spawning and `[error 2147942632 (0x800700e8) when launching '"wsl" --status']` from GUI probes while packaging all Core Genomics (`GP-01..14`), Precision & Predictive Breeding (`B0..B8`, `PB0..PB10`), and **Advanced Genomics (`AG0..AG10` + AG9 Runtime)** modules.

## Release Artifacts (`SHA256SUMS.txt`)

- `GenomePlus_0.2.1_x64-setup.exe` (`6,235,882` bytes): `cdc871be84f95516ec87104e456fa8c7f2801f8eeaee02dcbe21fc671c86649b`
- `GenomePlus.exe` (`28,444,160` bytes): `f9b33663d1973db5af19b54d3d9843f53af455a0f1af19ed19607c08c14b1a19`
- `SBOM.json` (`213,695` bytes, CycloneDX 1.6, `430` components): `acdbd6517f3b16d401fd39a793200a38fe8b18e02b1f21333cfcffb0fbacd5c2`

## What's New in `v0.2.1`

- **Zero-Popup Subprocess Lifecycle (`process_util.rs`):** Routes all 17 backend child spawns (`wsl.exe`, `python.exe`, `docker`, `hmmsearch`, `bwa-mem3`, and HG002 DAG worker) through `hidden_command` (`CREATE_NO_WINDOW = 0x08000000`, `Stdio::null()` stdin, canonical `%SystemRoot%\System32\wsl.exe`), bounded concurrent pipe draining, Win32 `JobGuard` process-tree cleanup on timeout (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`), and a 15-second `wsl_is_available` probe cache.
- **Clean Diagnostic & UI Copy:** Removed literal Markdown backticks from user-facing Rust capability and validation strings across `comparative.rs`, `deepvariant.rs`, `seq_engine.rs`, `dag_workflow.rs`, `hgvs.rs`, `network.rs`, `regulatory.rs`, and `evo_network.rs`.
- **Zero-Popup Live Verification:** `scripts/native_smoke.py` asserts live Win32 `CASCADIA_HOSTING_WINDOW_CLASS` and `ConsoleWindowClass` window counts remain unchanged across all 18 screens (`terminal_windows_spawned: 0`).

## Verification & Hardening

- **Rust & Web Tests:** **74/74** workspace unit/integration tests (including 3/3 `process_lifecycle` timeout/tree-kill/WSL tests) + **4/4** `--ignored` (real WSL HG002 DAG concordance `41.86s`, real breeding datasets, isolated Ollama) + **8/8** Playwright tests passing (`cargo-audit --no-fetch`: `0` vulnerabilities across `560` crates; `1` allowed unmaintained `chrono 0.4.45` warning).
- **All 18 Live Desktop Screens (`docs/evidence/ag10/native-smoke-v0.2.1.json`):** Zero page errors (`page_errors: []`), `terminal_windows_spawned: 0`, `320–1920 px`, BrAPI v2.1 roundtrip (`269` acc / `114` trials / `11,915` obs), AG9 live `hg002_chr20` remount & keyboard cancel, and isolated `OLLAMA_NO_CLOUD=1` inference.
- **Binary Hardening (`rea`):** ASLR (`dynamic_base`, `high_entropy_va`), `nx_compat`, `guard_cf: enabled`, `cfg_instrumented: enabled`, `native.debug_companions: 0`, `native.pdb_path: 0`, `audit_release_exposure exposed: 0` (`ev_4e5fd54f...`, `ev_4bdeda82...`).

## Requirements & Transparency

- Windows 10/11 (x64) with Microsoft Edge WebView2 Runtime. Local WSL `Ubuntu-22.04` + pinned HTS tools + provisioned `output/hg002-region-verified` are required to execute `hg002_chr20`.
- **Unsigned installer (`authenticode_present: disabled`) & local verification (`no_clean_vm`)**: Windows SmartScreen may warn until Authenticode code signing is added; verify SHA-256 digests against `SHA256SUMS.txt` before execution.
- Optional third-party binaries (`bwa-mem3`, `deepvariant`, `hmmsearch`) are probed silently without popping terminal windows and reported as `unavailable` when absent.
