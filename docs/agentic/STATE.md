# GenomePlus Agentic Continuation State

- **Active Phase:** **Sprints 0–10 + `GP-RFC-013-BREEDING` + B1 Exchange + `GP-PB` (`PB-01`..`PB-10`) + `AG0`–`AG10` + AG9 Live Runtime (`v0.2.0`) + Hidden Windows Subprocess Lifecycle (`v0.2.1`) complete and released; humanized `README.md` rewrite & full QA pass verified (`2026-12-07`).**
- **Repository / Branch:** `https://github.com/Adrian463588/genomeplus` · `main` (release tag `v0.2.1`)
- **Hardened Release (`output/release-0.2.1/`):**
  - `GenomePlus.exe` (`28,444,160` bytes, `sha256: f9b33663d1973db5af19b54d3d9843f53af455a0f1af19ed19607c08c14b1a19`)
  - `GenomePlus_0.2.1_x64-setup.exe` (`6,235,882` bytes, `sha256: cdc871be84f95516ec87104e456fa8c7f2801f8eeaee02dcbe21fc671c86649b`)
  - `SBOM.json` (`213,695` bytes, CycloneDX 1.6 `430` components, `sha256: acdbd6517f3b16d401fd39a793200a38fe8b18e02b1f21333cfcffb0fbacd5c2`)
  - `rea`: `guard_cf=enabled`, `cfg_instrumented=enabled`, `native.pdb_path=not_observed`, `audit_release_exposure exposed=0`, all 25 domain tables (`33` total tables across `000001..000009`) verified via `inspect_sqlite_database`.

## Latest Verification Snapshot (`v0.2.1`)
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (`0` warnings)
- `cargo test --workspace --offline --locked`: PASS (`74` non-ignored tests across lib + 16 integration suites including `process_lifecycle`; `5` `--ignored` host tests verified independently on Windows)
- `cargo test -p genomeplus-workbench --offline --locked -- --ignored`: PASS (`hg002_real_dag_matches_recorded_concordance`, `wheat_cattle_rice_real_datasets`, `pb08_real_apple_mango_sheep_rice_and_coffee_origin_distinction`, `isolated_ollama_answers_galaxy_qc`, `wsl_host_ubuntu_is_available_hidden`)
- `.\output\audit-tools\bin\cargo-audit.exe audit --no-fetch`: `0` vulnerabilities (`1` unmaintained advisory on transitive `chrono 0.4.45`)
- `npm run typecheck && npm run build && npm run test:e2e`: PASS (`8/8` Playwright responsive/theme tests)
- `scripts/native_smoke.py --breeding-roundtrip --ollama-url http://127.0.0.1:11435`: PASS across all 18 screens (`terminal_windows_spawned: 0`, `page_errors: []`, `269` acc / `114` trials / `11,915` deduplicated obs roundtrip, AG9 live `hg002_chr20` remount & keyboard cancel; [native-smoke-v0.2.1.json](../evidence/ag10/native-smoke-v0.2.1.json))

## Remaining Optional Release Gates
1. Authenticode code signing (`authenticode_present: disabled`) and external clean-VM installer verification (`no_clean_vm`).
2. Dedicated polyploid allelic-ratio GRM models (currently blocked cleanly with explicit user-facing errors when `ploidy != 2`).
