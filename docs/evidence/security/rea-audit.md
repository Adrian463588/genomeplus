# REA Security, Binary Hardening & Database Audit — GenomePlus.exe

Audited against `output/release-0.1.0/GenomePlus.exe` (`24,518,656` bytes) using the local `rea` MCP toolchain (`inspect_binary_hardening`, `audit_release_exposure`, `inspect_pe_imports`, `inspect_sqlite_database`).

## Binary Hardening & Exposure Verification

| Check / Property | Baseline (`5aeab529...`, 21,112,832 B) | Latest Hardened Release (`763907c1...`, 24,518,656 B) | Control / Remediation |
| --- | --- | --- | --- |
| `dynamic_base` (ASLR) | `enabled` (`0x40`) | `enabled` (`0x40`) | MSVC default ASLR |
| `high_entropy_va` (64-bit ASLR) | `enabled` (`0x20`) | `enabled` (`0x20`) | 64-bit PE header |
| `nx_compat` (DEP/NX) | `enabled` (`0x100`) | `enabled` (`0x100`) | MSVC DEP |
| `guard_cf` (Control Flow Guard `0x4000`) | `disabled` | **`enabled`** (`0x4000`) | `RUSTFLAGS="-C control-flow-guard -C link-arg=/DEBUG:NONE"` |
| `cfg_instrumented` (`IMAGE_GUARD_CF_INSTRUMENTED`) | `enabled` | `enabled` | Verified in PE GuardFlags |
| `native.pdb_path` | `exposed` (`genomeplus.pdb`) | **`not_observed`** | `[profile.release] debug = false`, `strip = true`, `/DEBUG:NONE` |
| `native.debug_companions` in `output/release-0.1.0/` | `not_observed` | **`not_observed`** (`0` companions) | Only `.exe`, NSIS setup, CycloneDX SBOM, checksums staged |
| `authenticode_present` | `disabled` | `disabled` | Unsigned local release; SHA-256 published in `SHA256SUMS.txt` |

## Additional Static & Runtime Artifact Checks

- **SHA-256 (`GenomePlus.exe`)**: `763907c1e16d9bc34b1c48351247819017965bdae4d4d557c2e309c567a9736f`
- **Release Exposure (`audit_release_exposure`)**: `exposed: 0`, `not_observed: 3` (`packaging.extractable_payload`, `native.debug_companions`, `native.pdb_path`), `no_exposure_observed_in_assessed_checks: true`.
- **PE Import Table (`inspect_pe_imports`)**: 30 standard DLL import descriptors (`0` delay-load imports); `imphash` (pefile md5): `1d82975e4ffd0ff1f88da54379151848`.
- **SQLite Database (`inspect_sqlite_database`)**: Verified live `workspace.sqlite` schema inventory (`18` domain tables across `000001`–`000004` + `knowledge_fts` virtual FTS5 + `seaql_migrations`, `26` tables and `25` indexes total).
- **Frontend Production Bundle (`apps/desktop/dist/`)**: `index.html`, `index-C7S1FXio.css`, `index-rrYPSYGe.js`, and lazy `breeding-BasQBxhr.js` chunk (`11.19 kB` gzip) with zero `.map` source-map artifacts.
