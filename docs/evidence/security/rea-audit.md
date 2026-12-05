# REA Security, Binary Hardening & Database Audit — GenomePlus (`v0.1.0` AG10 Final)

Audited against final packaged Windows x64 binaries in `output/release-0.1.0/` and `output/release-ag10/` using local `rea` MCP tools (`inspect_binary_hardening`, `audit_release_exposure`, `inspect_sqlite_database`).

## Binary Hardening & Exposure Verification

| Check / Property | Prior `v0.1.0` (`763907c1...`) | Final Packaged `GenomePlus.exe` (`04ae72f6...`, 28,175,872 B) | Hardened `genomeplus-workbench.exe` (`5894a918...`, 8,371,712 B) |
| --- | --- | --- | --- |
| `dynamic_base` (ASLR) | `enabled` | `enabled` (`0x40`) | `enabled` (`0x40`) |
| `high_entropy_va` (64-bit ASLR) | `enabled` | `enabled` (`0x20`) | `enabled` (`0x20`) |
| `nx_compat` (DEP/NX) | `enabled` | `enabled` (`0x100`) | `enabled` (`0x100`) |
| `guard_cf` (CFG `0x4000`) | `enabled` | `enabled` (`0x4000`) | `enabled` (`0x4000`) |
| `cfg_instrumented` | `enabled` | `enabled` | `enabled` |
| `native.pdb_path` | `not_observed` | `not_observed` (`0`) | — |
| `native.debug_companions` | `not_observed` | `not_observed` (`0`) | — |
| `authenticode_present` | `disabled` (unsigned) | `disabled` (unsigned) | `disabled` (unsigned) |

## Observed Evidence Records

- **`inspect_binary_hardening` (`output/release-0.1.0/GenomePlus.exe`)**: `ev_ba6aa9320f402944c748f7d97432ecbcc94422f92b2f15bef04b2b4c70fd4368` (`28,175,872` bytes, SHA-256 `04ae72f6d8a640ef7ae8e62c54f1b1323b06a6f4b872908100690ec96e38dee1`).
- **`audit_release_exposure` (`output/release-0.1.0/GenomePlus.exe`)**: `ev_b360f229a25f25fe31c2484b04951f96e88400bab88ef2d569d78b6145bed762` (`exposed: 0`, `not_observed: 3`, `unknown: 2`, `not_assessed: 1`, `no_exposure_observed_in_assessed_checks: true`).
- **`inspect_binary_hardening` (`output/release-ag10/genomeplus-workbench.exe`)**: `ev_02c057e3f298810e824a8a4feeeecfd0cf06bb25c45d1134d67f72cf53ac09ef` (`8,371,712` bytes, SHA-256 `5894a9187ccc2794b1b5b636b5c0a502db712073408103c975b19179d834f8f0`).
- **`inspect_sqlite_database`**: `ev_2193908bc671d3785c6eefa504ac7bf5f9b7c10e18df2d7e57a1edb16931531d` (`inventory`, `33` tables) & `ev_812295dd5c23439248c8380a9de07ddc533b7481182da8d87739384a208e03cc` (`seaql_migrations`, all `9` migrations `m20261205_000001_workspace` through `m20261205_000009_ag9_workflow_checkpoints` verified).
