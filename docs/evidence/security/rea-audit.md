# REA Security & Binary Hardening Audit — GenomePlus.exe

Audited using the authorized local `rea` MCP toolchain (`inspect_binary_hardening`, `audit_release_exposure`, `inspect_pe_imports`).

## Before vs. After Hardening

| Check / Property | Baseline (`5aeab529...`, 21,112,832 B) | Hardened Release (`98ca1dfb...`, 21,216,768 B) | Remediation Applied |
|---|---|---|---|
| `dynamic_base` (ASLR) | `enabled` (`0x40`) | `enabled` (`0x40`) | Maintained |
| `high_entropy_va` (64-bit ASLR) | `enabled` (`0x20`) | `enabled` (`0x20`) | Maintained |
| `nx_compat` (DEP/NX) | `enabled` (`0x100`) | `enabled` (`0x100`) | Maintained |
| `guard_cf` (Control Flow Guard `0x4000`) | `disabled` | **`enabled`** (`DllCharacteristics 0x4000`) | Built with `RUSTFLAGS="-C control-flow-guard -C link-arg=/DEBUG:NONE"` |
| `cfg_instrumented` (`IMAGE_GUARD_CF_INSTRUMENTED`) | `enabled` | `enabled` | Verified |
| `native.pdb_path` (CodeView PDB exposure) | `exposed` (`genomeplus.pdb`, low) | **`not_observed`** | `debug = false` in `Cargo.toml` + `/DEBUG:NONE` |
| `native.debug_companions` in `output/release-0.1.0/` | `not_observed` | **`not_observed`** (0 companions) | Only `.exe`, NSIS setup, SBOM, checksums staged |
| `authenticode_present` | `disabled` | `disabled` | Unsigned portfolio release; SHA-256 documented |

## Summary of Hardened Artifact (`output/release-0.1.0/GenomePlus.exe`)

- **SHA-256**: `98ca1dfbfe8725750b14271f9a81370de1a034e0978b4f9f6f9d854382ac8800`
- **Release Exposure Summary (`audit_release_exposure`)**: `exposed: 0`, `not_observed: 3` (`packaging.extractable_payload`, `native.debug_companions`, `native.pdb_path`), `no_exposure_observed_in_assessed_checks: true`.
- **PE Import Table (`inspect_pe_imports`)**: 30 standard Windows system & UCRT DLL descriptors (`kernel32.dll`, `ole32.dll`, `shlwapi.dll`, `comctl32.dll`, `combase.dll`, `shell32.dll`, `bcryptprimitives.dll`, `advapi32.dll`, `ntdll.dll`, `user32.dll`, `gdi32.dll`, `dwmapi.dll`, `imm32.dll`, `msimg32.dll`, `oleaut32.dll`, `ws2_32.dll`, API sets), 0 delay-load imports; `imphash` (pefile md5): `869b1fe8210e2998d40c015c02feab3d`.
- **Frontend Bundle (`apps/desktop/dist/`)**: Verified production Vite build contains `index.html`, single CSS chunk, and single JS chunk with zero `.map` source-map artifacts.
