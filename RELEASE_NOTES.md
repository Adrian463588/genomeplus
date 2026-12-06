# GenomePlus v0.2.0 (Core Genomics + Precision/Predictive Breeding + AG0–AG10 Runtime)

This **unsigned** Windows x64 NSIS installer release (`GenomePlus_0.2.0_x64-setup.exe`, `6,230,397` bytes) packages the offline-first Windows bioinformatics workstation across Core Genomics (`GP-01..14`), Precision & Predictive Breeding (`B0..B8`, `PB0..PB10`), and **Advanced Genomics (`AG0..AG10`)** including AG9 live attempt cancellation, remount recovery, and local WSL2 HG002 GRCh38 chr20 alignment & small-variant calling over a **25-domain-table / 33-total-table** SeaORM SQLite WAL + FTS5 schema (`m20261205_000001..000009`).

## Release Artifacts (`SHA256SUMS.txt`)

- `GenomePlus_0.2.0_x64-setup.exe` (`6,230,397` bytes): `df6813dc17acf7d5f2825c32c9e23cbe84f4422876a6ffaa322360c128ff0ad7`
- `GenomePlus.exe` (`28,432,384` bytes): `ffa5a73ee9514dac87f7bdc3897e4c13f341fca8d8da42a6cdc2594ce3a82702`
- `SBOM.json` (`213,695` bytes, CycloneDX 1.6, `430` components): `572e88db61b8cc2dfcee6dc627f0eb49de075923dfec9dcb3140d622f3aea9d7`

## What's New in `v0.2.0`

- **AG9 Runtime Acceptance (`PRD_AG9.md`):** Server-issued `attempt_id` tracking (`dag_active_run`), project-scoped live cancellation (`dag_cancel_run`) that preserves prior checkpoints, commit-only publishing of `hg002-aligned.bam` + `hg002-called.vcf.gz` (and `.bai`/`.tbi`), local WSL `Ubuntu-22.04` `minimap2`/`samtools`/`bcftools` execution matching GIAB chr20 concordance (`98,273` bases, `182` SNV TP, `38` Indel TP, `1` Indel FP, `5` Indel FN), and WebView2 remount/recovery UI.
- **Breeding Demo Idempotency:** `provision_breeding_demo` and `seed_pb_datasets` check existing `breeding_trial` codes before importing demo phenotype files, preventing duplicate rows across repeated provisioning.
- **UI & Report Polish:** Syncs active `Workflow template` state when remounting `Workflows` mid-run, expands MultiQC JSON preview cap to 32 KiB, and replaces raw Markdown backticks in JSX prose with semantic `<code>` spans.

## Highlights & Verification

- **All 18 Live Desktop Screens Verified (`scripts/native_smoke.py`):** Zero page errors (`page_errors: []`) and zero responsive overflow (`320px..1920px`) across Core Genomics, Dataset Hub, Sequence engine, Variants/g.HGVS/gVCF, Cohort explorer, Comparative genomics, Evolution & networks, Scientific AI, Typed DAG Workflow Studio (FASTQ QC + checkpoint reuse + live `hg002_chr20` remount/cancel/recovery), Unified MultiQC Reports, Precision/Predictive Breeding (`269` acc / `114` trials / `11,915` obs BrAPI v2.1 roundtrip), and isolated local Ollama (`127.0.0.1:11435`, `OLLAMA_NO_CLOUD=1`).
- **Rust & Web Tests:** **71/71** workspace Rust unit/integration + **4/4** `--ignored` (real WSL HG002 DAG concordance `94.43s`, real breeding datasets, isolated Ollama) + **8/8** Playwright responsive/theme tests passing (`cargo-audit --no-fetch`: `0` vulnerabilities across `560` crates; `1` transitive unmaintained `chrono 0.4.45` warning).
- **Binary Hardening (`rea`):** ASLR (`dynamic_base`, `high_entropy_va`), `nx_compat`, `guard_cf: enabled`, `cfg_instrumented: enabled`, `native.debug_companions: 0`, `native.pdb_path: 0`, `audit_release_exposure exposed: 0` (`ev_fd766801...`, `ev_4bb79014...`).

## Requirements & Transparency

- Windows 10/11 (x64) with Microsoft Edge WebView2 Runtime. Local WSL `Ubuntu-22.04` + pinned HTS tools + provisioned `output/hg002-region-verified` are required to execute the `hg002_chr20` DAG template.
- **Unsigned installer (`authenticode_present: disabled`) & local verification (`no_clean_vm`)**: Windows SmartScreen may warn until Authenticode code signing is added; verify SHA-256 digests against `SHA256SUMS.txt` before execution. External clean-VM installer testing was not run in this environment.
- Optional third-party binaries (`bwa-mem3`, `deepvariant`, `hmmsearch`) are probed dynamically and reported as `unavailable` when absent; offline `PyDESeq2 0.5.4`, `anndata 0.13.5`, and loopback `Ollama` (`OLLAMA_NO_CLOUD=1`) work when locally provisioned.
