# AG1 Verification Record — Offline Dataset Hub (`R01 K81ta/mona` Clean-Room)

- Date: 2026-12-05
- Status: **VERIFIED_PASS**
- Scope: Clean-room pure-Rust Schema v4 manifest/lockfile parser, Windows DOS device & path traversal defense, query token redaction (`token`, `sig`, `sas`, `apikey`, `x_amz_*`, `x_goog_*`, `x_ms_*`), SeaORM SQLite migration `m20261205_000005_ag1_dataset_hub` (`dataset_releases`, `dataset_files`), atomic/cancellable CAS staging (`objects/hub/<xx>/<sha256>`), `dataset-check` CLI subcommands, 8 typed Tauri IPC handlers, FigCraft design (`design/dataset-hub.figcraft`), visually inspected preview (`docs/evidence/ag1/ui-preview.png`), grouped collapsible sidebar (`Data / Analyze / Research / Workflows`), and lazy-loaded `DatasetHub` UI (`3.07 kB` gzip).

## Clean Design & Accessibility Review
- Pastel Scientific Bento tokens verified (`#F7F5EF`/`#FFFFFF`/`#67569A` Light; `#20242D`/`#292F39`/`#C4B5FD` Dark).
- Visual review of `docs/evidence/ag1/ui-preview.png` caught dark-mode button foreground contrast (`#FFFFFF` on `#C4B5FD`); real React implementation uses `--on-primary` CSS variable so contrast >= 4.5:1 holds in both themes.
- Data-first layout: table rows show release version, accession, redacted URI, SHA-256 prefix, byte count, integrity badge (`verified` / `tampered` / `missing` / `cancelled`), and actionable `Verify SHA-256` / `Export lock` controls. Export is disabled with tooltip guidance whenever tampering is detected.
- Grouped sidebar uses accessible native `<details open>` disclosure groups with `Data`, `Analyze`, `Research`, `Workflows` while keeping all 12 pre-existing navigation labels intact.

## Commands Executed
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
- `cargo test -p genomeplus-workbench --test ag1_dataset_hub --offline --locked`: 6/6 PASS
- `genomeplus-workbench dataset-check sanitize-uri "https://example.org/genome.fa?X-Amz-Signature=secret123&part=1"`: `"https://example.org/genome.fa?X-Amz-Signature=REDACTED&part=1"`
- `cargo test --workspace --offline --locked`: 38/38 PASS (32 Golden Baseline + 6 AG1; 3 ignored preserved)
- `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: 8/8 Playwright responsive/theme tests PASS
