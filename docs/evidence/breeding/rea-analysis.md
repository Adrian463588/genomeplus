# REA Reference Binary & Storage Analysis (Workstream B0)

Executed using the authorized local `rea` MCP toolchain on provisioned bioinformatics CLI binaries and workspace storage.

## 1. Reference Binary Dependency & Hardening Inspection (`samtools` & `bcftools`)

| Artifact | SHA-256 | Bytes | Format | Observed Hardening & Dependencies (`rea`) |
| --- | --- | --- | --- | --- |
| `output/hts-tools/root/usr/bin/samtools` | `177099a8b62346f59e4394fcbd9143746822cedaa42e1a1e902e3e1f298c3f18` | `547,104` | ELF64 (`amd64`, `/lib64/ld-linux-x86-64.so.2`) | `pie=enabled`, `nx=enabled`, `relro=enabled` (`BIND_NOW`), `stack_protector=enabled` (`__stack_chk_fail`), `fortify=enabled` (`__strncpy_chk`), `cet_ibt_shstk=enabled` (`0x3`), `stripped=enabled`; `6` `DT_NEEDED` libraries, `330` dynamic imports |
| `output/hts-tools/root/usr/bin/bcftools` | `d006ee249f30301d9c58ff453d886591769e1ae6d93557c9d04ffd008f7dcba6` | `1,024,752` | ELF64 (`amd64`, `/lib64/ld-linux-x86-64.so.2`) | `BIND_NOW`, `NOW`, `PIE`; `4` `DT_NEEDED` libraries, `285` dynamic imports |

## 2. Engineering Findings Applied to Breeding Expansion

1. Native HTS binaries use strict stack-protector + fortified bounded operations + stripped symbols (`BIND_NOW`/`PIE`). GenomePlus's Rust binary mirrors equivalent Windows PE hardening (`DYNAMIC_BASE`, `HIGH_ENTROPY_VA`, `NX_COMPAT`, `guard_cf=enabled`, `native.pdb_path=not_observed`).
2. External `samtools` / `bcftools` binaries rely on system dynamic ELF loaders in WSL (`6` / `4` shared libs), whereas GenomePlus's breeding computational modules (`quantgen.rs` and `breeding.rs`) run as zero-dependency pure-Rust code compiled directly into the Windows x64 desktop binary with bounded streaming readers and no external runtime prerequisite.

## 3. Final Release Binary & SQLite Verification (`GenomePlus.exe`)

- **Hardening (`inspect_binary_hardening`)**: `output/release-0.1.0/GenomePlus.exe` (`sha256: 97f0458e92f899b3e9136b7a30b71a538adce4121aacb7915e34dc91b497e27e`, `23,291,904` bytes) confirmed `dynamic_base=enabled`, `high_entropy_va=enabled`, `nx_compat=enabled`, `guard_cf=enabled` (`0x4000`), `cfg_instrumented=enabled`.
- **Exposure (`audit_release_exposure`)**: `exposed=0`, `native.debug_companions=not_observed`, `native.pdb_path=not_observed`, `no_exposure_observed_in_assessed_checks=true`.
- **Live SQLite Schema (`inspect_sqlite_database`)**: Verified live tables `seaql_migrations`, `projects`, `artifacts`, `runs`, `samples`, `references`, `project_files`, `workflow_runs`, `chat_messages`, `audit_events`, `knowledge_entries`, `knowledge_fts*`, `germplasm_accessions`, `breeding_trials`, `phenotype_observations`, `pedigree_edges`, and `trait_evidence`.
