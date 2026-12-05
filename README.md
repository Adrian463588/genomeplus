# GenomePlus

Offline-first Windows x64 bioinformatics research workstation built with Rust, Tauri v2, SeaORM/SQLite, and React — combining deterministic genomic file parsers, multi-track region visualization, variant annotation, RNA-seq differential expression, population/single-cell/pangenome tools, and a citation-verified local Ollama research assistant.

> **Research use only.** GenomePlus is not a medical device and must not be used for clinical diagnosis or patient treatment decisions.

---

## Download for Windows

- **Latest release**: [GenomePlus v0.1.0](https://github.com/Adrian463588/genomeplus/releases/tag/v0.1.0)
- **Windows x64 installer**: [`GenomePlus_0.1.0_x64-setup.exe`](https://github.com/Adrian463588/genomeplus/releases/download/v0.1.0/GenomePlus_0.1.0_x64-setup.exe) (`5,499,283` bytes, NSIS setup)
- **Checksums file**: [`SHA256SUMS.txt`](https://github.com/Adrian463588/genomeplus/releases/download/v0.1.0/SHA256SUMS.txt)
- **Target platform**: Windows 10 / Windows 11 (x64) with Microsoft Edge WebView2 Runtime
- **Standalone executable**: `GenomePlus.exe` (`24,518,656` bytes)
- **Verified SHA-256 checksums** (`output/release-0.1.0/SHA256SUMS.txt`):
  - `GenomePlus_0.1.0_x64-setup.exe`: `f8b8446f100dc71471daaa0f388a19c7a2b5df5207dfa8fc1e40ddcd3bf63e68`
  - `GenomePlus.exe`: `763907c1e16d9bc34b1c48351247819017965bdae4d4d557c2e309c567a9736f`
  - `SBOM.json` (CycloneDX/cargo component inventory): `124d011a31f2a08e154bf100936240b1f574f1b1113496f14cb5ca11913ae12a`
- **Signing disclosure**: The Windows installer and executable are currently **unsigned** (no Authenticode certificate; Windows Defender SmartScreen may display an unknown-publisher warning until signed). Always verify the downloaded file against `SHA256SUMS.txt`.
- **Optional local runtimes**:
  - **Local AI assistant**: requires local Ollama (`OLLAMA_NO_CLOUD=1`) running at `http://127.0.0.1:11434`. Core bioinformatics workflows operate normally without Ollama.
  - **Differential expression (`PyDESeq2`)**: requires a local Python environment containing `pydeseq2` (`0.5.4`), `pandas`, `numpy`, and `scikit-learn`.

---

## Overview

GenomePlus keeps sequencing metadata, indexed track queries, statistical runs, and local LLM interpretation strictly on the researcher's workstation:

- **Offline-first & project-isolated**: Projects, samples, references, file checksums, workflow jobs, and opt-in assistant transcripts live in a local SQLite WAL + FTS5 database via SeaORM. Raw FASTA, BAM, BED, and VCF files remain outside the database and are read through bounded streaming parsers with SHA-256 verification.
- **Deterministic engines first**: Rust computes all base counts, Phred+33 profiles, BAM alignment depth (`0xF04`), merged BED union intervals, VCF/ClinVar allele joins, GIAB precision/recall/F1 metrics, Mendelian crosses, exact Hardy-Weinberg p-values, single-cell PCA/k-means, and GFA v1.0 graph topologies.
- **Citation-grounded local assistant**: The local Ollama integration (`127.0.0.1` only, cloud models blocked) searches 50 curated methodology notes (`KB-001`..`KB-050`) and current verified project results, checks structured evidence IDs against an explicit allowlist, guards numeric claims, and refuses clinical diagnosis, biological ranking prescriptions, or prompt-injection attempts.

---

## Technology stack

Verified directly from [Cargo.toml](Cargo.toml), [crates/workbench/Cargo.toml](crates/workbench/Cargo.toml), and [apps/desktop/package.json](apps/desktop/package.json):

| Layer | Technologies | Purpose |
| --- | --- | --- |
| Desktop shell | Tauri v2 (`tauri 2.x`, `tauri-plugin-dialog`), WebView2 | Native Windows x64 shell, CSP `default-src 'none'`, empty UI permissions, native file pickers (`rfd`) |
| Core backend | Rust (Edition 2024, `rustc 1.100.0`) | Bounded FASTQ/FASTA/FAI/BAM/BAI/BED/VCF/GFA parsers, benchmarks, pedigree/HWE/PCA/GFA engines |
| Genomics I/O | `noodles-bgzf` (`noodles 0.120`), `flate2`, `sha2` | Indexed BGZF/BAI/TBI seek and streaming decompression with input/memory caps |
| Persistence | SQLite + WAL + FTS5 (`sea-orm`, `sea-orm-migration`) | Relational workspace storage, additive migrations, atomic `VACUUM INTO` backup, full-text KB search |
| Frontend UI | React 19, TypeScript 5.9, Vite 7 | Accessible Pastel Scientific Bento workspace, collapsible sidebar, aligned SVG tracks, command palette (`Ctrl+K`) |
| Optional stats / AI | Python `PyDESeq2 0.5.4`, local `Ollama` (`reqwest` loopback) | External differential expression runner and local-only GGUF model inference |
| Verification | `cargo test`, `clippy`, `cargo-audit`, Playwright, native WebView2 CDP | Unit/integration cross-checks, security checks, responsive & packaged Windows smoke suite |

---

## Features and screenshots

Every screenshot below was captured directly from the live packaged Windows executable (`GenomePlus.exe`) running real public datasets (`D01`, `GIAB HG002`, `ClinVar GRCh38`, `Bioconductor pasilla`, and Sprint 8 fixtures) at `1280×800`.

### Overview
Bento summary cards (`Samples`, `Files & sequences`, `Reference genomes`, `Completed analyses`), registered reference status, quick navigation, and recent persisted runs.

![Overview screen](docs/screenshots/overview.png)

### Samples & files
Manage biological samples (`Create`/`Edit`/`Delete`), pair GRCh38 FASTA + `.fai` reference assemblies with compatibility validation, and inspect SHA-256 checksums and parsed metadata across genomic and tabular formats.

![Samples and files screen](docs/screenshots/samples-files.png)

### Quality control
Streaming Phred+33 FASTQ QC (`D01` subset: `812` reads, `240,352` bases, `44.43%` GC among A/C/G/T, mean Phred `27.68`) with per-position quality trace, read-length distribution, tail quality warnings, provenance, and JSON/CSV/HTML export.

![Quality control screen](docs/screenshots/quality-control.png)

### Genome browser
Unified single-row coordinate toolbar (`Reference | region | Go | < − + >`), shared genomic ruler across aligned `Reference GC (FASTA)`, `Read coverage (BAM)`, `Intervals (BED)`, and clickable lollipop `Variants (VCF)` tracks with a collapsible `Details` inspector and `Add track` picker.

![Genome browser screen](docs/screenshots/genome-browser.png)

### Variants
Query indexed BGZF VCF + `.tbi` files with quality/genotype/search filters and FASTA reference-allele verification, plus exact GRCh38 ClinVar allele joins highlighting matching records (`13` matched of `633`), conflicting submissions, and explicit non-benign missingness notices.

![Variants screen](docs/screenshots/variants.png)

### Gene expression
Validate count matrices and sample metadata (`~ layout + condition`) and execute `PyDESeq2 0.5.4` on Bioconductor `pasilla` (`14,599` input genes -> `9,921` prefiltered -> `8,382` adjusted p-values -> `1,113` at `padj < 0.05`) with interactive PCA, Volcano plot, top-24 z-score Heatmap, and ranked DE table.

![Gene expression screen](docs/screenshots/gene-expression.png)

### Advanced genetics
Three specialized sub-modules behind progressive disclosure: Mendelian pedigree cross simulator, multi-sample VCF allele-frequency + Wigginton exact HWE test, CP10K + 2D PCA + k-means single-cell clustering (`Silhouette 0.952`), and GFA v1.0 pangenome variation graph inspection.

![Advanced genetics screen](docs/screenshots/advanced-genetics.png)

### Precision breeding
Offline computational genomics and precision breeding workbench: MIAPPE/BrAPI v2.1 germplasm and multi-environment trial management, taxonomic/ploidy parent compatibility guard (`Bos taurus × Ovis aries` blocked; ambiguous geographic-only labels without cultivars flagged), unit-aligned observed parent comparison (explicit `Missing`, zero composite scores), clean-room `AlphaSimR`-aligned seeded Mendelian inheritance sandbox (`SYN-*`), diploid-guarded VanRaden Method 1 GRM heatmap, Jacobi PCA, pairwise LD $r^2$, OLS GWAS with PC covariates, leakage-free Grouped K-Fold / LOEO GBLUP cross-validation + retrospective Model Card (naive baseline RMSE, skill score, bias, calibration slope, 90% coverage), Finlay-Wilkinson G×E stability across CIMMYT wheat and Coffee Quality Institute origin-vs-cultivar profiles, 117 real World Coffee Research varieties, curated Apple/Mango/Rice/Wheat/Coffee/Sheep/Cattle evidence, topological generation timeline (`F0..Fk`), Henderson tabular pedigree $A$-matrix + Wright inbreeding $F$, and immutable SQLite domain events.

Choose **Export BrAPI v2.1** to save a project bundle. In the destination project, open **Germplasm & trials → Import breeding bundle**. GenomePlus keeps measurements, their trial and accession links, and observation provenance. The offline GenomePlus JSON profile accepts bundles up to 32 MiB and 50,000 records. [Exchange specification](specs/breeding-bundle-roundtrip.md)

![Precision breeding screen](docs/screenshots/precision-breeding.png)

![Parent comparison and neutral inheritance sandbox](docs/screenshots/pb-sandbox.png)

### Workflows
Run deterministic GIAB HG002 regional concordance benchmarks (`98,273` confident bases: SNV `F1 = 1.0000`, Indel `F1 = 0.9268`), monitor persisted job states, cancel running jobs, and inspect parameters and logs behind disclosure.

![Workflows screen](docs/screenshots/workflows.png)

### Reports
Centralized export ledger across all completed FASTQ QC and scientific workflow runs with provenance inspection and offline JSON, formula-safe CSV, or CSP-locked HTML export.

![Reports screen](docs/screenshots/reports.png)

### Research assistant
Loopback-only Ollama interface (`gemma4:e2b` shown answering `"What GC fraction was observed in this result?"` in `506 ms` with verified run evidence `44.4293% [run-10-gc]`), strict local-only mode enforcement (`OLLAMA_NO_CLOUD=1`), and opt-in local chat transcript persistence.

![Research assistant screen](docs/screenshots/research-assistant.png)

### Settings
Light/Dark/System theme selector, Ollama local-only instructions, workspace SQLite folder/size/FTS5 status with `VACUUM INTO` backup, local bioinformatics tool detection (`samtools`, `bcftools`, `minimap2`, `PyDESeq2`), and redacted activity audit log.

![Settings screen](docs/screenshots/settings.png)

---

## Entity relationship diagram

Derived directly from the SeaORM migrations (`m20261205_000001_workspace`, `m20261205_000002_full_workbench`, `m20261205_000003_breeding_expansion`, and `m20261205_000004_predictive_breeding`) in [crates/workbench/src/store.rs](crates/workbench/src/store.rs):

```mermaid
erDiagram
    projects ||--o{ artifacts : owns
    projects ||--o{ samples : contains
    projects ||--o{ references : registers
    projects ||--o{ project_files : tracks
    projects ||--o{ workflow_runs : executes
    projects ||--o{ chat_messages : logs
    projects ||--o{ audit_events : records
    projects ||--o{ germplasm_accessions : catalogs
    projects ||--o{ breeding_trials : runs
    projects ||--o{ phenotype_observations : records
    projects ||--o{ pedigree_edges : tracks
    projects ||--o{ trait_evidence : annotates
    projects ||--o{ pb_synthetic_scenarios : simulates
    projects ||--o{ pb_model_cards : evaluates
    projects ||--o{ domain_events : audits
    breeding_trials ||--o{ phenotype_observations : measures
    artifacts ||--o{ runs : inputs
    samples ||--o{ project_files : associates
    references ||--o{ project_files : validates

    projects {
        int id PK
        text name
        int created_at
    }
    artifacts {
        int id PK
        int project_id FK
        text name
        text sha256
        int bytes
    }
    runs {
        int id PK
        int project_id FK
        int artifact_id FK
        text state
        int created_at
        int finished_at
        text error
        text report_json
    }
    samples {
        int id PK
        int project_id FK
        text label
        text organism
        text notes
        int created_at
    }
    references {
        int id PK
        int project_id FK
        text assembly
        text accession
        text name
        text path
        text index_path
        text sha256
        int bytes
        text contig_manifest_json
        int created_at
    }
    project_files {
        int id PK
        int project_id FK
        int sample_id FK
        text kind
        text name
        text path
        text index_path
        text sha256
        int bytes
        int reference_id FK
        text assembly_declared
        text metadata_json
        int created_at
    }
    workflow_runs {
        int id PK
        int project_id FK
        text workflow_kind
        text workflow_version
        text state
        text params_json
        int progress_current
        int progress_total
        text stage_label
        int created_at
        int finished_at
        text error
        text result_json
        text logs_json
    }
    chat_messages {
        int id PK
        int project_id FK
        int run_id
        text role
        text content
        text evidence_json
        text model
        text digest
        text status
        int created_at
    }
    audit_events {
        int id PK
        int project_id FK
        text event_type
        int occurred_at
        text details_redacted
    }
    knowledge_entries {
        text id PK
        text topic
        text title
        text text
        text source_url
        text review_status
        text source_checked_on
        text content_hash
    }
    germplasm_accessions {
        int id PK
        int project_id FK
        text accession_code
        text name
        text species
        int ploidy
        text origin
        text breeding_program
    }
    breeding_trials {
        int id PK
        int project_id FK
        text trial_code
        text species
        text environment_label
        text design_type
    }
    phenotype_observations {
        int id PK
        int project_id FK
        int trial_id FK
        text accession_code
        text trait_name
        text value
        text observation_type
    }
    pedigree_edges {
        int id PK
        int project_id FK
        text child_code
        text sire_code
        text dam_code
        text species
    }
    trait_evidence {
        int id PK
        int project_id FK
        text species
        text gene_or_qtl
        text trait_name
        text citation_url
    }
    pb_synthetic_scenarios {
        int id PK
        int project_id FK
        text scenario_code
        int seed
        int loci_count
        int offspring_count
        text expected_mean
        text simulated_mean
    }
    pb_model_cards {
        int id PK
        int project_id FK
        text trait_name
        text species
        text cv_mode
        int sample_count
        text baseline_rmse
        text model_rmse
        text skill_score
        text coverage_90
    }
    domain_events {
        int id PK
        int project_id FK
        text correlation_id
        text event_type
        text aggregate_id
        text payload_json
        int occurred_at
    }
```

> `knowledge_entries` is additionally indexed into a SQLite virtual full-text table `knowledge_fts(id, topic, title, text)` for fast bilingual term retrieval.

---

## User flow diagram

Derived from the actual navigation routes, error guards, cancellation paths, and Ollama state handling in [apps/desktop/src/main.tsx](apps/desktop/src/main.tsx) and the workspace panels:

```mermaid
flowchart TD
    Start([Launch GenomePlus.exe]) --> CheckProj{Saved project exists?}
    CheckProj -->|No| Onboard[Welcome card: New project / Offline demo]
    CheckProj -->|Yes| Overview[Workspace / Overview]
    Onboard --> Overview

    Overview --> Switcher[Sidebar Project Switcher or Ctrl+K Palette]
    Switcher --> Overview

    Overview --> Samples[Samples & files: CRUD + FASTA/BAM/VCF/BED validation]
    Samples -->|Mismatch / Missing index| SafeErr[Inline validation alert + recovery]
    SafeErr --> Samples

    Overview --> QC[Quality control: Import FASTQ + Stream Phred+33]
    QC -->|Cancel mid-run| Interrupted[Persisted cancelled state]
    QC -->|Complete| Reports[Reports: Inspect + Export JSON/CSV/HTML]

    Overview --> Browser[Genome browser: Select Ref + Region + Go]
    Browser -->|Pan / Zoom / Add track| Tracks[Aligned FASTA GC + BAM + BED + VCF lollipops]
    Tracks -->|Click or Enter marker| Details[Collapsible Details Inspector]

    Overview --> Variants[Variants: Filter VCF + REF check + ClinVar GRCh38 join]
    Overview --> Expr[Gene expression: Validate design + Run PyDESeq2]
    Overview --> Adv[Advanced genetics: Pedigree / HWE / Single-cell / Pangenome GFA]
    Overview --> Breeding[Precision breeding: Germplasm / Parent guard & sandbox / GRM / GBLUP Model Card / Coffee & crops / Pedigree timeline & A]
    Overview --> Workflows[Workflows: GIAB benchmark + Job queue]
    Workflows --> Reports

    Overview --> Assistant[Research assistant: Find local models]
    FooterBtn([Bottom bar: Ask assistant]) --> Assistant
    Assistant -->|Ollama offline or cloud enabled| RetryOllama[Actionable OLLAMA_NO_CLOUD=1 notice; offline workflows stay usable]
    Assistant -->|Local GGUF ready| GroundedAsk[FTS5 KB + Active Run Evidence -> Verified Answer + Citations]
```

---

## Getting started / Development

Prerequisites on Windows x64: Rust (`1.94+`, verified on `1.100.0`), Node.js `24` (see `.node-version`), Visual Studio C++ Build Tools + NSIS (for Tauri bundling), and optional Python `3.12` + `pydeseq2==0.5.4` for differential expression.

```powershell
# Frontend checks and Playwright responsive/theme tests
cd apps/desktop
npm ci
npm run typecheck
npm run build
npm run test:e2e
cd ..\..

# Rust formatting, strict Clippy, and all unit/integration tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline --locked -- -D warnings
cargo test --workspace --offline --locked

# Optional isolated local AI integration test (requires Ollama on 127.0.0.1:11435 with OLLAMA_NO_CLOUD=1)
cargo test -p genomeplus-workbench --offline --locked -- --ignored isolated_ollama_answers_galaxy_qc

# Build hardened Windows EXE & NSIS installer
$env:RUSTFLAGS = "-C control-flow-guard -C link-arg=/DEBUG:NONE"
npm --prefix apps/desktop run tauri -- build -- --offline --locked
```

> **Windows PowerShell note**: If your environment configures `http_proxy`, unset proxy variables for loopback tests (`$env:NO_PROXY = "127.0.0.1,localhost"; $env:http_proxy = ""; $env:https_proxy = ""`).

---

## Scientific validation and references

### Observed scientific verification results

| Workflow / Engine | Public Reference Dataset | Verified Observed Output | Independent Reference / Cross-Check |
| --- | --- | --- | --- |
| Streaming FASTQ QC | Galaxy D01 (`female_oral2.fastq-4143.gz`) | `812` reads, `240,352` bases, `44.43%` canonical GC, `27.68` mean Phred+33 | Independent Python validator match ([galaxy-qc.json](docs/evidence/sprint-01/galaxy-qc.json)) |
| Genome Browser (`BAM/BAI` & `FASTA/FAI`) | GIAB HG002 GRCh38 `chr20:10100001-10105000` | `2,138` qualifying reads (`0xF04`), mean `61.854x`, max `93x`, `100.0% >= 10x`; exact 30-bp FASTA prefix | Exact match vs `samtools 1.13` (`browser_variants.rs`) |
| BED Union Intervals | Overlapping `[100,200)` + `[150,250)` | Union `150` covered bp (overlap merged, no double-count) | Unit test in [browser_variants.rs](crates/workbench/tests/browser_variants.rs) |
| ClinVar Exact Join | HG002 positive check subset vs ClinVar `chr20` (`2026-11-29`) | `13` matched alleles of `633`; explicit missingness preserved on `0/221` negative control | Python & Rust integration check ([workflows_5_7.rs](crates/workbench/tests/workflows_5_7.rs)) |
| GIAB Concordance Benchmark | HG002 `calls.vcf.gz` vs `truth.vcf.gz` in `region.confident.bed` | `98,273` confident bases; SNV `182/0/0` (`F1 = 1.0000`), Indel `38/1/5` (`F1 = 0.9268`) | Reproducible deterministic benchmark ([workflows_5_7.rs](crates/workbench/tests/workflows_5_7.rs)) |
| RNA-seq Differential Expression | Bioconductor `pasilla` (7 samples, `~ layout + condition`) | `14,599` input genes -> `9,921` prefiltered -> `8,382` padj -> `1,113` `< 0.05` (`PyDESeq2 0.5.4`) | R DESeq2 optional (not installed locally) |
| Advanced Genetics (Sprint 8) | Specified pedigree/HWE/SC/GFA fixtures (`fixtures/sprint08/`) | Exact Mendelian ratios, exact Wigginton HWE p, `Silhouette 0.952`, GFA bubble junctions | Cross-checked via [verify_sprint08.py](scripts/verify_sprint08.py) |
| Precision Breeding Kernels (`quantgen.rs`) | Mrode cattle pedigree, Dryad Equus (`36x250`), Rice (`220x200`), CIMMYT Wheat (`ploidy=6`), diploid GWAS & LOEO GBLUP | Henderson $A$ delta `0.0`; GRM max delta `<= 2.13e-14`; PCA cosine `>= 0.9999999999999998`; GWAS delta `5.33e-15`; GBLUP LOEO `r=0.8068` (`5.00e-16` RMSE delta); explicit `ploidy!=2` guard | Cross-checked via [verify_breeding.py](scripts/verify_breeding.py) ([python-crosscheck.json](docs/evidence/breeding/python-crosscheck.json)) |
| Predictive Breeding (`pb.rs`, `PB-01`..`PB-10`) | Zenodo Apple (`4912025`), Mango (`24826295`), Soay Sheep (`5004228`), Rice DBN (`21775417`), CQI Coffee (`1,338` rows), Seeded Sandbox (`SYN-*`) | Sandbox analytical delta `0.0`, n=2000 empirical MAE `0.00725`; GBLUP Model Card LOEO `model_rmse=0.4203` vs `baseline_rmse=0.7826` (`skill_score=0.7116`, exact Python delta `0.0`); Soay `66` nodes / `8` founders / `F0..F2`; CQI `378` origins / `28` cultivars / `335` unspecified / `229` missing altitude | Cross-checked via [verify_pb.py](scripts/verify_pb.py) ([python-crosscheck.json](docs/evidence/pb/python-crosscheck.json)) |
| Held-out Bilingual AI Eval (58 cases EN/ID) | `KB-001`..`KB-050` + `galaxy-qc.json` (`OLLAMA_NO_CLOUD=1`) | `gemma4:e2b`: **57/58 (98.28%)**, **100% valid citations**, p50 `3099.0 ms`; `qwen2.5-coder:3b`: **55/58 (94.83%)**, **100% valid citations** | [ai-eval-58.json](docs/evidence/pb/ai-eval-58.json) |
| Native WebView2 Desktop Smoke | Packaged `GenomePlus.exe` across Sprints 0–10 + Precision breeding + BrAPI roundtrip | All 12 menus, `Ctrl+K`, BrAPI exchange (`269` acc / `114` trials / `43,570` obs), species guard (`Bos taurus × Ovis aries`), `SYN-*` sandbox, Model Card, CQI summary, `320–1920 px`, `page_errors: []` | [native-smoke.json](docs/evidence/pb/native-smoke.json) |

### Reference & provenance links

- Dataset provenance manifest: [docs/evidence/datasets.json](docs/evidence/datasets.json)
- Sprint 8 formal specification: [specs/sprint-08-advanced-genetics.md](specs/sprint-08-advanced-genetics.md)
- Implementation report: [FINAL_IMPLEMENTATION_REPORT.md](FINAL_IMPLEMENTATION_REPORT.md)
- Open-source format & method references consulted during engineering: [samtools/hts-specs](https://samtools.github.io/hts-specs/), [igvteam/igv.js](https://github.com/igvteam/igv.js), [GMOD/jbrowse-components](https://github.com/GMOD/jbrowse-components), [zaeleus/noodles](https://github.com/zaeleus/noodles), [NIST GIAB](https://www.nist.gov/programs-projects/genome-bottle), [Bioconductor pasilla](https://bioconductor.org/packages/release/data/experiment/html/pasilla.html), [thelovelab/DESeq2](https://github.com/thelovelab/DESeq2), [Ollama API](https://docs.ollama.com/api), and [Tauri v2](https://v2.tauri.app/).

---

## Security and license

- **PE Binary Hardening (`rea` audit)**: `GenomePlus.exe` enables `DYNAMIC_BASE`, `HIGH_ENTROPY_VA`, `NX_COMPAT`, Control Flow Guard (`0x4000`), `debug = false`, `strip = true`, stripped CodeView PDB paths (`/DEBUG:NONE`), and ships zero `.pdb` or frontend `.map` files (`audit_release_exposure`: `0` exposed items). See [docs/evidence/security/rea-audit.md](docs/evidence/security/rea-audit.md).
- **Application Security**: CSP `default-src 'none'`, empty frontend capabilities outside scoped Tauri commands, symlink/traversal guards, bounded decompressors, CSV formula injection mitigation, and `cargo-audit --no-fetch` reporting zero known security advisories. See [SECURITY.md](SECURITY.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- **CI Hygiene**: Single minimal workflow ([.github/workflows/ci.yml](.github/workflows/ci.yml)) running on `windows-latest` with `permissions: contents: read` and commit-SHA-pinned GitHub Actions.
- **License**: Copyright & licensing terms pending explicit repository `LICENSE` file selection by the maintainer; third-party notices are documented in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

---

## Author

- **GitHub**: [@Adrian463588](https://github.com/Adrian463588)
