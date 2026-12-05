# REA Security, Binary Hardening & Database Audit — GenomePlus (`AG10`)

Audited against hardened Windows x64 binaries in `output/release-ag10/` using local `rea` MCP tools (`inspect_binary_hardening`, `audit_release_exposure`, `inspect_sqlite_database`).

## Binary Hardening & Exposure Verification

| Check / Property | Baseline (`v0.1.0`, `763907c1...`) | AG10 Hardened `genomeplus.exe` (`859db2f3...`, 28,047,872 B) | AG10 Hardened `genomeplus-workbench.exe` (`5894a918...`, 8,371,712 B) |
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

- **`inspect_binary_hardening` (`genomeplus.exe`)**: `ev_bcb7d66ae86b7cd38636b12455514d6a4fe73794be53f46b1679c418ce85e582` (`28,047,872` bytes, SHA-256 `859db2f3f2c071e9532fe94be0587d821095748dc356bdce4383c8a2ad848916`).
- **`audit_release_exposure` (`genomeplus.exe`)**: `ev_f5b64b7a8d54e15fee9c5fcbb039989ab5b8741ce5d5fa40e38277c3b7e962e8` (`exposed: 0`, `not_observed: 3`, `unknown: 2`, `not_assessed: 1`, `no_exposure_observed_in_assessed_checks: true`).
- **`inspect_binary_hardening` (`genomeplus-workbench.exe`)**: `ev_02c057e3f298810e824a8a4feeeecfd0cf06bb25c45d1134d67f72cf53ac09ef` (`8,371,712` bytes, SHA-256 `5894a9187ccc2794b1b5b636b5c0a502db712073408103c975b19179d834f8f0`).
- **`inspect_sqlite_database`**: `ev_2193908bc671d3785c6eefa504ac7bf5f9b7c10e18df2d7e57a1edb16931531d` (`inventory`, `33` tables) & `ev_812295dd5c23439248c8380a9de07ddc533b7481182da8d87739384a208e03cc` (`seaql_migrations`, all `9` migrations `m20261205_000001_workspace` through `m20261205_000009_ag9_workflow_checkpoints` verified).
