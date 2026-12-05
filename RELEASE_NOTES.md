# GenomePlus v0.1.0-ag10 (Local Hardened Windows Release Candidate)

Hardened offline-first Windows x64 research workstation covering Core Genomics (`GP-01..14`), Precision & Predictive Breeding (`B0..B8`, `PB0..PB10`), and Advanced Genomics (`AG0..AG10`) across **25 domain tables** (`m20261205_000001..000009` + SQLite FTS5).

## Staged Hardened Artifacts (`output/release-ag10/SHA256SUMS.txt`)

- `genomeplus.exe` (`28,047,872` bytes): SHA-256 `859db2f3f2c071e9532fe94be0587d821095748dc356bdce4383c8a2ad848916`
- `genomeplus-workbench.exe` (`8,371,712` bytes): SHA-256 `5894a9187ccc2794b1b5b636b5c0a502db712073408103c975b19179d834f8f0`
- `SBOM.json` (CycloneDX 1.6, `513` components): SHA-256 `d4a54cd1c703aac8e0b94b81add4a7b16895f02e8fff17f17beda3a96a667c4e`

## Hardening, Security & Verification

- **MSVC CFG & Zero PDB Exposure (`rea`):** ASLR (`dynamic_base`, `high_entropy_va`), `nx_compat`, `guard_cf: enabled`, `cfg_instrumented: enabled`, `native.debug_companions: 0`, `native.pdb_path: 0`, `audit_release_exposure exposed: 0`.
- **Test Suites:** `65/65` Rust unit & integration + `3/3` `--ignored` (real breeding datasets + isolated loopback Ollama) + `8/8` Playwright responsive/theme tests passing (`cargo-audit --no-fetch`: `0` vulnerabilities).

## Requirements & Transparency

- Windows 10/11 (x64) with Microsoft Edge WebView2 Runtime.
- **Unsigned build (`authenticode_present: disabled`) & local verification (`no_clean_vm`)**: verify SHA-256 digests against `SHA256SUMS.txt` before execution; no clean-VM external installer run or Authenticode code signing performed in this environment.
- Optional third-party binaries (`bwa-mem3`, `deepvariant`, `hmmsearch`) are probed at runtime and reported as `unavailable` when absent; offline `PyDESeq2 0.5.4`, `anndata 0.13.5`, and loopback `Ollama` (`OLLAMA_NO_CLOUD=1`) are supported when locally provisioned.
