# Windows Subprocess Lifecycle & Terminal Popup Elimination (`0x800700e8`)

- **Date:** 2026-12-06 (`v0.2.1`)
- **Symptom:** Running the GUI-subsystem Windows executable (`GenomePlus.exe`) caused excessive Windows Terminal / Console host windows to flash and occasionally stall with `[error 2147942632 (0x800700e8) when launching '"wsl" --status']`.

## Root Cause Analysis
1. `GenomePlus.exe` is compiled with `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` and has no attached console.
2. When a Windows GUI process invokes a console subsystem child (`wsl.exe`, `python.exe`, `docker.exe`, `hmmsearch`, `bwa-mem3`) via bare `std::process::Command::new(...)` without `CREATE_NO_WINDOW` (`0x08000000`), Windows allocates a console host session (Windows Terminal `wt.exe` on Windows 11).
3. Win32 error `0x800700e8` (`2147942632`, `ERROR_NO_DATA` / "The pipe is being closed") triggers when fast-exiting CLI probes close ConPTY / redirected standard pipes before the host terminal finishes attaching, leaving orphaned error tabs open on the desktop.
4. Bare `Command::output()` calls also lacked timeouts and process-tree termination on Windows (e.g., grandchild processes inheriting stdout/stderr pipe handles after parent termination).

## Fix Implemented ([process_util.rs](../../../crates/workbench/src/process_util.rs))
- Added `process_util::hidden_command(program)` setting `Stdio::null()` stdin and `CREATE_NO_WINDOW` (`0x0800_0000`) on Windows (`#[cfg(windows)]`).
- Resolved `wsl.exe` canonically via `%SystemRoot%\System32\wsl.exe` (`process_util::wsl_executable()`).
- Added `process_util::run_output_with_timeout(cmd, timeout, max_capture_bytes)` draining stdout and stderr concurrently up to bounded byte caps and attaching a Win32 Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`) on Windows so timed-out subtrees (`cmd` / `wsl` + grandchildren) terminate cleanly without orphans or pipe deadlocks.
- Added `process_util::wsl_is_available()` using `hidden_command(wsl_executable()).arg("--status")` with a 5s timeout and 15s TTL cache to prevent repeated probe storms across UI panels.
- Migrated all 17 Rust `Command::new(...)` sites (`benchmark.rs`, `comparative.rs`, `deepvariant.rs`, `rnaseq.rs`, `sc_sparse.rs`, `seq_engine.rs`, `workspace/dag_hg002.rs`) and updated Python test/verification runners (`eval_assistant.py`, `verify_breeding.py`, `verify_pb.py`) to pass `subprocess.CREATE_NO_WINDOW`.

## Verification Evidence
- `cargo test -p genomeplus-workbench --offline --locked --test process_lifecycle`: **3/3 PASS (`0.44s`)** (`hidden_command_captures_output_and_enforces_timeout`, `bounded_capture_drains_large_streams_without_deadlock`, `wsl_probe_uses_system32_executable_and_runs_hidden`).
- Live 18-screen WebView2 smoke (`scripts/native_smoke.py`, [native-smoke-v0.2.1.json](../../evidence/ag10/native-smoke-v0.2.1.json)) verified `win32gui.EnumWindows` visible `CASCADIA_HOSTING_WINDOW_CLASS` and `ConsoleWindowClass` count delta across all menus: **`"terminal_windows_spawned": 0`**, `"page_errors": []`.
