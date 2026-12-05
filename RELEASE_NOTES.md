# GenomePlus v0.1.0 (Core Genomics + Precision/Predictive Breeding + AG0–AG10 Release)

This **unsigned** Windows x64 NSIS installer release (`GenomePlus_0.1.0_x64-setup.exe`, `6,145,238` bytes) packages the complete offline-first Windows bioinformatics workstation across Core Genomics (`GP-01..14`), Precision & Predictive Breeding (`B0..B8`, `PB0..PB10`), and **Advanced Genomics (`AG0..AG10`)** over a **25-domain-table / 33-total-table** SeaORM SQLite WAL + FTS5 schema (`m20261205_000001..000009`).

## Release Artifacts (`SHA256SUMS.txt`)

- `GenomePlus_0.1.0_x64-setup.exe` (`6,145,238` bytes): `bbf3c139071d5d3bdba274a2b41739570a855f476df7316aeecd9f438610d165`
- `GenomePlus.exe` (`28,175,872` bytes): `04ae72f6d8a640ef7ae8e62c54f1b1323b06a6f4b872908100690ec96e38dee1`
- `SBOM.json` (`164,896` bytes, CycloneDX 1.6, `513` components): `d4a54cd1c703aac8e0b94b81add4a7b16895f02e8fff17f17beda3a96a667c4e`

## Highlights & Verification

- **All 18 Live Desktop Screens Verified (`native_smoke.py`):** Zero page errors (`page_errors: []`) and zero responsive overflow (`320px..1920px`) across Core Genomics, Dataset Hub, Sequence engine, Variants/g.HGVS/gVCF, Cohort explorer, Comparative genomics, Evolution & networks, Scientific AI, Typed DAG Workflow Studio, Unified MultiQC Reports, Precision/Predictive Breeding (`269` acc / `114` trials / `11,915` obs roundtrip), and isolated local Ollama (`127.0.0.1`, `OLLAMA_NO_CLOUD=1`).
- **Rust & Web Tests:** `65/65` workspace Rust unit/integration + `3/3` `--ignored` (real breeding datasets + isolated Ollama) + `8/8` Playwright responsive/theme tests passing (`cargo-audit --no-fetch`: `0` vulnerabilities across `560` crates; `1` transitive unmaintained `chrono` warning).
- **Binary Hardening (`rea`):** ASLR (`dynamic_base`, `high_entropy_va`), `nx_compat`, `guard_cf: enabled`, `cfg_instrumented: enabled`, `native.debug_companions: 0`, `native.pdb_path: 0`, `audit_release_exposure exposed: 0`.

## Requirements & Transparency

- Windows 10/11 (x64) with Microsoft Edge WebView2 Runtime.
- **Unsigned installer (`authenticode_present: disabled`) & local verification (`no_clean_vm`)**: Windows SmartScreen may warn until Authenticode code signing is added; verify SHA-256 digests against `SHA256SUMS.txt` before execution. External clean-VM installer testing was not run in this environment.
- Optional third-party binaries (`bwa-mem3`, `deepvariant`, `hmmsearch`) are probed dynamically and reported as `unavailable` when absent; offline `PyDESeq2 0.5.4`, `anndata 0.13.5`, and loopback `Ollama` (`OLLAMA_NO_CLOUD=1`) work when locally provisioned.
