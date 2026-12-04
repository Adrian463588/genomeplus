# Windows preview verification

Run on Windows x64 on December 5, 2026, using Rust 1.100.0, Node 24.11.0 and WebView2.

| Command or check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed. |
| `cargo test --workspace --locked` | Seven tests passed. The isolated Ollama case ran separately. The workspace integration test verified the loaded SQLite version is 3.54 or newer. |
| Isolated Ollama 0.40.21 on CPU | Passed a grounded QC measurement, actual methodology inference, and injection abstention. Model digest `8648f39daa8fbf5b18c7b4e6a8fb4990c692751d49917417b8842ca5758e7ffc`. |
| `npm run build` | TypeScript and Vite passed. |
| `npm run test:e2e` | Five Microsoft Edge tests passed at 320, 375, 768, 1024 and 1440 px. |
| `npm audit --audit-level=high` | Zero vulnerabilities reported. |
| `cargo audit` | Initial bundled SQLite advisory RUSTSEC-2026-0459. Updated to SeaORM 2.0.4 and SQLx 0.9.1 with `libsqlite3-sys` 0.40.0, which bundles SQLite 3.54.1. The final audit reported zero vulnerabilities and one maintenance advisory for Chrono. |
| Knowledge catalog JSON Schema | Validation passed against the harness schema. |
| PdfCraft render | Two user-guide pages rendered and visually reviewed. |
| Final NSIS installer | Built successfully. The installed executable matched the standalone build after normalizing Tauri's three-byte NSIS bundle marker. SignTool confirmed both executables were unsigned. |
| Installed app | Passed real D01 import, QC, JSON/CSV/HTML exports, prior project preservation, restart, indexed D07 queries and PASS filtering. Responsive checks passed at five widths. |
| Uninstall | Removed the preview executable and preserved the test workspace and its 812-read result. |

Clean-VM installation, end-to-end offline network capture, formal accessibility and DPI inspection, cargo-deny license policy, and production signing remain open.
