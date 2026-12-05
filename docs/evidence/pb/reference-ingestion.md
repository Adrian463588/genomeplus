# Reference Repository Ingestion & REA Analysis (`GP-PB`, Workstream PB0)

All reference source repositories were shallow-cloned (`git clone --depth 1`) into gitignored `.research_cache/` and inspected read-only for algorithmic equations, data schemas, and licensing before clean-room Rust implementation.

## 1. Pinned Upstream Repositories & Licensing Matrix

| Reference | Repository / URL | Pinned Commit / Version | License | Ingestion Rule & Extracted Contract |
| --- | --- | --- | --- | --- |
| **AlphaSimR** | `gaynorr/AlphaSimR` | `0c924c10c9b5b6a0fcaaf3f074f57466cf0b1e0e` (`3.0.1`) | **MIT** | Audited `src/getGv.cpp` lines 33–71 (`xa = (i - ploidy/4)*(4/ploidy)`, `xd = i*(ploidy-i)*(2/ploidy)^2`), `src/meiosis.cpp` (independent chromosome/gamete draws, seeded `dqrng` reproducibility). Implemented clean-room neutral diploid inheritance simulator in `pb.rs`. |
| **AGHmatrix** | `rramadeu/AGHmatrix` | `a6f563dcbf64b725e862a3d9639c2e285891c4fa` (`3.0.3`) | **GPL-3** | Clean-room math audit ONLY (`R/Gmatrix.R`, `R/Amatrix.R`): VanRaden diploid scaling `2*p*(1-p)` vs autopolyploid scaling `ploidy*p*(1-p)`. Reinforces blocking diploid-only kernels on polyploids until validated autopolyploid GRM is enabled. |
| **sommer** | `covaruber/sommer` | `0eab386bdcb776fa639124bae601e2f2adb6fd48` (`4.5.32`) | **GPL-3** | Clean-room mixed-model interface audit (`R/FUN_mme_solve.R`, `FUN_mme_capabilities.R`): explicit residual error structure & covariance matrix boundary separation. Used to design retrospective CV baseline & interval coverage card (`PB-07`). |
| **BrAPI** | `plantbreeding/BrAPI` | `0a562640f44be23437f2f2b7416f8aa90b541840` (`brapi-V2.1`) | **MIT** | Field naming (`germplasmDbId`, `accessionNumber`, `trialDbId`, `observationUnitName`, `observationVariableName`, `additionalInfo`) preserved across lossless transaction exchange (`breeding_exchange.rs`). |
| **MIAPPE** | `MIAPPE/MIAPPE` | `a08f91e768c166037a8bb30764a025f313e4110e` (`master`) | **CC-BY-SA-4.0** | Minimum trial metadata attributes (`environment_label`, `location`, `season`, `altitude_m`, `temp_c`, `rainfall_mm`, `soil_type`, `design_type`, `provenance_note`). |

## 2. REA Static Inspection Summary

- **Packaged Executable (`output/release-0.1.0/GenomePlus.exe`)**:
  - `rea::inspect_binary_hardening` (`97f0458e92f899b3e9136b7a30b71a538adce4121aacb7915e34dc91b497e27e`): `dynamic_base=enabled`, `high_entropy_va=enabled`, `nx_compat=enabled`, `guard_cf=enabled`, `cfg_instrumented=enabled`.
  - `rea::inspect_pe_imports`: verified standard Windows IAT / delay-load boundaries (`pefile imphash: c9dd0020fb4d30383d8a0f6aafd5cfaa`, >256 win32/CRT/WebView2 bindings) with zero unintended cloud SDK or Python DLL embedding.
  - `rea::audit_release_exposure`: `exposed=0`, zero leaked `.pdb` paths or frontend `.map` bundles.
  - `rea::inspect_sqlite_database`: verified all 15 domain tables + `knowledge_fts` virtual tables before adding additive migration `000004`.
