# REA Security, Binary Hardening & Database Audit — GenomePlus (`v0.2.1` Final)

Audited against final packaged Windows x64 binaries in `output/release-0.2.1/` (alongside `v0.1.0` and `v0.2.0` records) using local `rea` MCP tools (`inspect_binary_hardening`, `audit_release_exposure`, `inspect_sqlite_database`).

## Binary Hardening & Exposure Verification

| Check / Property | `v0.1.0` `GenomePlus.exe` (`04ae72f6...`, 28,175,872 B) | `v0.2.0` `GenomePlus.exe` (`ffa5a73e...`, 28,432,384 B) | `v0.2.1` `GenomePlus.exe` (`f9b33663...`, 28,444,160 B) |
| --- | --- | --- | --- |
| `dynamic_base` (ASLR) | `enabled` (`0x40`) | `enabled` (`0x40`) | `enabled` (`0x40`) |
| `high_entropy_va` (64-bit ASLR) | `enabled` (`0x20`) | `enabled` (`0x20`) | `enabled` (`0x20`) |
| `nx_compat` (DEP/NX) | `enabled` (`0x100`) | `enabled` (`0x100`) | `enabled` (`0x100`) |
| `guard_cf` (CFG `0x4000`) | `enabled` (`0x4000`) | `enabled` (`0x4000`) | `enabled` (`0x4000`) |
| `cfg_instrumented` | `enabled` | `enabled` | `enabled` |
| `native.pdb_path` | `not_observed` (`0`) | `not_observed` (`0`) | `not_observed` (`0`) |
| `native.debug_companions` | `not_observed` (`0`) | `not_observed` (`0`) | `not_observed` (`0`) |
| `authenticode_present` | `disabled` (unsigned) | `disabled` (unsigned) | `disabled` (unsigned) |

## Observed Evidence Records

- **`inspect_binary_hardening` (`output/release-0.2.1/GenomePlus.exe`)**: `ev_4e5fd54fefacc79a44406f3f329a97f746614308daebd6715e43edfa07de8374` (`28,444,160` bytes, SHA-256 `f9b33663d1973db5af19b54d3d9843f53af455a0f1af19ed19607c08c14b1a19`).
- **`audit_release_exposure` (`output/release-0.2.1/GenomePlus.exe`)**: `ev_4bdeda82c40309059ca40e087e33db37f60dfa71504f51f5dc5a8c10fe466834` (`exposed: 0`, `not_observed: 3`, `unknown: 2`, `not_assessed: 1`, `no_exposure_observed_in_assessed_checks: true`).
- **`inspect_binary_hardening` (`output/release-0.2.0/GenomePlus.exe`)**: `ev_fd766801406db518b57a517c6a799f4a5f9c11b30bf112c7e31a105a0350b8a8` (`28,432,384` bytes, SHA-256 `ffa5a73ee9514dac87f7bdc3897e4c13f341fca8d8da42a6cdc2594ce3a82702`).
- **`audit_release_exposure` (`output/release-0.2.0/GenomePlus.exe`)**: `ev_4bb790143ecda1fdcdc307afe1861e1622565bff874299002c58ca4e1bce6ebc` (`exposed: 0`).
- **`inspect_binary_hardening` (`output/release-0.1.0/GenomePlus.exe`)**: `ev_ba6aa9320f402944c748f7d97432ecbcc94422f92b2f15bef04b2b4c70fd4368` (`28,175,872` bytes, SHA-256 `04ae72f6d8a640ef7ae8e62c54f1b1323b06a6f4b872908100690ec96e38dee1`).
- **`inspect_sqlite_database`**: `ev_2193908bc671d3785c6eefa504ac7bf5f9b7c10e18df2d7e57a1edb16931531d` (`inventory`, `33` tables) & `ev_812295dd5c23439248c8380a9de07ddc533b7481182da8d87739384a208e03cc` (`seaql_migrations`, all `9` migrations `m20261205_000001_workspace` through `m20261205_000009_ag9_workflow_checkpoints` verified).
