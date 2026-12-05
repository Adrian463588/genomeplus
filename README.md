![GenomePlus repository banner](docs/assets/github-banner.png)

# GenomePlus

**Offline-first Windows x64 bioinformatics & predictive breeding research workstation** built with Rust (`Edition 2024`), Tauri v2, SeaORM/SQLite (WAL + FTS5), and React 19 + TypeScript. Combines deterministic streaming genomic parsers, multi-track region visualization, variant annotation, RNA-seq differential expression, population/single-cell/pangenome tools, computational genomics & precision breeding with safety guards, and a citation-verified local Ollama research assistant.

> [!WARNING]
> **Research use only.** GenomePlus is not a medical device and must not be used for clinical diagnosis, patient treatment decisions, or prescriptive mate ranking. Always cross-check outputs and checksums (`SHA256SUMS.txt`) prior to downstream scientific use.

---

## Contents

- [Download for Windows](#download-for-windows)
- [Architecture & Workspace Map](#architecture--workspace-map)
- [Technology Stack & Bounded Limits](#technology-stack--bounded-limits)
- [Features & Live Screenshots](#features--live-screenshots)
- [Standalone CLI (`genomeplus-workbench`)](#standalone-cli-genomeplus-workbench)
- [Database Schema (ERD)](#database-schema-erd)
- [Application User Flow](#application-user-flow)
- [Getting Started (Development)](#getting-started-development)
- [Scientific Validation & Evidence](#scientific-validation--evidence)
- [Security, Licensing & Maintainer](#security-licensing--maintainer)

---

## Download for Windows

> [!NOTE]
> GenomePlus runs completely offline on Windows 10/11 (x64) with Microsoft Edge WebView2 Runtime. External tools (`Ollama` and `PyDESeq2`) are strictly optional; all core genomics, quantitative genetics, and breeding modules operate without internet access.

| Artifact | Size (bytes) | SHA-256 Digest (`output/release-0.1.0/SHA256SUMS.txt`) |
| --- | --- | --- |
| [`GenomePlus_0.1.0_x64-setup.exe`](https://github.com/Adrian463588/genomeplus/releases/download/v0.1.0/GenomePlus_0.1.0_x64-setup.exe) (NSIS Installer) | `5,499,283` | `f8b8446f100dc71471daaa0f388a19c7a2b5df5207dfa8fc1e40ddcd3bf63e68` |
| `GenomePlus.exe` (Hardened Standalone PE) | `24,518,656` | `763907c1e16d9bc34b1c48351247819017965bdae4d4d557c2e309c567a9736f` |
| `SBOM.json` (Component Inventory) | `2,252,094` | `124d011a31f2a08e154bf100936240b1f574f1b1113496f14cb5ca11913ae12a` |

- **Latest release tag**: [GenomePlus v0.1.0](https://github.com/Adrian463588/genomeplus/releases/tag/v0.1.0) · [Checksums (`SHA256SUMS.txt`)](https://github.com/Adrian463588/genomeplus/releases/download/v0.1.0/SHA256SUMS.txt)
- **Signing status**: The installer and executable are currently **unsigned** (no Authenticode certificate; Windows Defender SmartScreen may prompt until signed, and external clean-VM installation verification is not yet executed). Verify downloads before execution:

```powershell
Get-FileHash .\GenomePlus_0.1.0_x64-setup.exe -Algorithm SHA256
```

- **Optional local runtimes**:
  - **Local AI assistant**: local Ollama (`OLLAMA_NO_CLOUD=1`) listening strictly on `http://127.0.0.1:11434`.
  - **RNA-seq (`PyDESeq2`)**: local Python environment containing `pydeseq2` (`0.5.4`), `pandas`, `numpy`, and `scikit-learn`.

---

## Architecture & Workspace Map

GenomePlus keeps raw sequence files (`FASTQ`, `FASTA`, `BAM`, `VCF`, `BED`, `GFA`, dosage CSVs) outside the database on disk with SHA-256 integrity verification, while Rust (`crates/workbench`) acts as the authoritative computational engine behind Tauri v2 IPC (`apps/desktop/src-tauri`) and a lazy-loaded React 19 UI (`apps/desktop/src`).

```text
GenomePlus/
├── crates/workbench/          # Pure-Rust computational engines, SeaORM SQLite WAL + FTS5, CLI
│   ├── src/                   # qc, browser, variants, annotation, benchmark, rnaseq, genetics,
│   │                          # single_cell, pangenome, breeding, quantgen, pb, assistant, store
│   ├── src/workspace/         # Breeding BrAPI/JSON bundle exchange & PB domain-event store
│   ├── data/knowledge_base.json # 50 bilingual (EN/ID) FTS5 methodology entries (KB-001..KB-050)
│   └── tests/                 # Unit & integration suites (qc, breeding, predictive_breeding, etc.)
├── apps/desktop/              # React 19 + TypeScript 5.9 + Vite 7 + Playwright E2E tests
│   └── src-tauri/             # Tauri v2 native shell, hardened CSP, scoped IPC commands, NSIS bundler
├── fixtures/                  # Compact checked-in unit fixtures (multi-species, pedigree, Sprint 08)
├── design/                    # FigCraft specs (workbench, breeding-bundle, predictive-breeding, github-banner) & tokens.json
├── specs/ & docs/adr/         # Formal specs & Architecture Decision Records (ADR-001, ADR-002)
├── docs/evidence/             # Cross-checks, AI evals, REA security/DB audits, native smoke JSONs
└── scripts/                   # Python dataset provisioning, differential verifiers & live smoke runner
```

See [ADR-001](docs/adr/ADR-001-breeding-expansion-architecture.md) and [ADR-002](docs/adr/ADR-002-predictive-breeding-architecture.md) for architectural boundary decisions.

---

## Technology Stack & Bounded Limits

### Core Technologies

Verified directly from [Cargo.toml](Cargo.toml), [crates/workbench/Cargo.toml](crates/workbench/Cargo.toml), [apps/desktop/package.json](apps/desktop/package.json), and [tauri.conf.json](apps/desktop/src-tauri/tauri.conf.json):

| Layer | Technologies | Responsibility |
| --- | --- | --- |
| Desktop shell | Tauri v2, WebView2 (`org.genomeplus.workbench`) | Windows x64 host, locked CSP (`default-src 'none'; connect-src ipc: http://ipc.localhost`), native pickers |
| Core backend | Rust (`Edition 2024`), pure-Rust kernels | Bounded streaming FASTQ/FASTA/BAM/BED/VCF/GFA parsers, GWAS/GRM/GBLUP, compatibility & Mendelian sandbox |
| Bioinformatics I/O | `noodles 0.120` (`bgzf`, `core`, `tabix`, `vcf`), `flate2`, `sha2` | Indexed BGZF/BAI/TBI region seeks, decompression caps, SHA-256 file verification |
| Persistence | SQLite WAL + FTS5 via `sea-orm 2.0.4` & `sea-orm-migration` | 18 domain tables (`000001`–`000004`), `knowledge_fts` search, atomic `VACUUM INTO` backups |
| Frontend UI | React `19.0.0`, TypeScript `~5.9.0`, Vite `7.x` | Pastel Scientific Bento workspace, `Ctrl+K` command palette, SVG tracks/plots, lazy breeding split |
| Optional runtimes | `PyDESeq2 0.5.4`, local `Ollama` (`reqwest 0.13`) | External DE modeling and loopback-only GGUF citation-checked explanations |
| QA & Verification | `cargo test`, `clippy`, `cargo-audit`, Playwright `1.56`, `rea` | Python numerical differential oracles, responsive WebView2 CDP smoke, PE/SQLite static audits |

### Bounded Input & Processing Guardrails

All local file readers and matrix kernels enforce explicit upper bounds in Rust (`local_file.rs`, `qc.rs`, `formats.rs`, `browser.rs`, `variants.rs`, `rnaseq.rs`, `single_cell.rs`, `breeding.rs`, `quantgen.rs`, `pb.rs`) to keep memory bounded and prevent zip/decompression bombs:

| Domain | Enforced Ceiling |
| --- | --- |
| General sequence/file import | `2 GB` max file size (`MAX_IMPORT_BYTES`), symlink & path-traversal rejection |
| FASTQ streaming QC | `25,000,000` records max, `2,000,000,000` bases max, `100,000` B max line length |
| Genome browser & variants | `250 kb` max browser window (`1 Mb` max FASTA/VCF region), `10,000` contigs, `250,000` inspected lines, `50,000` records cap |
| Single-cell & RNA-seq | `5,000 × 5,000` max cell/gene matrix (`500` HVGs); `50,000` max RNA-seq count matrix genes |
| Breeding CSV, BrAPI JSON & genotypes | `32 MiB` / `50,000` rows per CSV or BrAPI JSON bundle; `64 MiB` / `10,000` samples × `50,000` markers for dosage CSVs |

---

## Features & Live Screenshots

Every screenshot below was captured directly from the compiled, hardened Windows binary (`GenomePlus.exe`) via WebView2 CDP (`scripts/native_smoke.py`) using public reference datasets at `1280×800`.

### 1. Overview & Project Management
Searchable **Current project** switcher, `Welcome` onboarding (`New project` / `Load offline demo project`), collapsible navigation rail, `Ctrl+K` quick jump palette across screens and projects, Bento summary metrics, registered reference status, and recent analysis activity.

![Overview screen](docs/screenshots/overview.png)

### 2. Samples & files
Create, edit, and delete biological samples; register indexed GRCh38 `FASTA` + `.fai` assemblies with contig compatibility checks; and inspect verified SHA-256 digests and bounded header metadata across `FASTQ`, `BAM/BAI`, `BED`, `VCF/TBI`, and count matrices.

![Samples and files screen](docs/screenshots/samples-files.png)

### 3. Quality control
Streaming Phred+33 FASTQ QC (`D01` subset: `812` reads, `240,352` bases, `44.43%` canonical GC, mean Phred `27.68`) with cancellable background jobs, per-position quality trace, read-length histogram, low-quality tail warnings, provenance ledger, and JSON / formula-safe CSV / CSP-locked HTML export.

![Quality control screen](docs/screenshots/quality-control.png)

### 4. Genome browser
Unified single-row coordinate toolbar (`Reference | region | Go | < − + >`), shared genomic ruler across stacked `Reference GC (FASTA)`, `Read coverage (BAM)`, `Intervals (BED)`, and clickable lollipop `Variants (VCF)` tracks with a collapsible `Details` inspector and `Add track` picker.

![Genome browser screen](docs/screenshots/genome-browser.png)

### 5. Variants & ClinVar Annotation
Query indexed BGZF `VCF.gz` + `.tbi` intervals with quality, genotype, and search filters plus FASTA `REF` allele verification and exact GRCh38 ClinVar joins (`13` matched of `633` records on HG002 positive check; explicit non-benign missingness notices on empty negative controls).

![Variants screen](docs/screenshots/variants.png)

### 6. Gene expression
Validate count matrices and experimental design (`~ layout + condition`) prior to running local `PyDESeq2 0.5.4` on Bioconductor `pasilla` (`14,599` input genes -> `9,921` prefiltered -> `8,382` adjusted p-values -> `1,113` at `padj < 0.05`), rendering interactive PCA, Volcano plot, top-24 z-score Heatmap, and ranked DE table.

![Gene expression screen](docs/screenshots/gene-expression.png)

### 7. Advanced genetics
Four progressive-disclosure modules: Mendelian pedigree cross simulator, multi-sample VCF allele-frequency + Wigginton exact HWE test, CP10K + 2D PCA + k-means single-cell clustering (`Silhouette 0.952`), and GFA v1.0 pangenome variation graph topology inspection.

![Advanced genetics screen](docs/screenshots/advanced-genetics.png)

### 8. Computational Genomics & Precision / Predictive Breeding (`GP-RFC-013` + `GP-PB`)

Organized cleanly across six specialized inner modules (`apps/desktop/src/breeding.tsx`, loaded lazily at `11.19 kB` gzip):

| Sub-module | Implemented Capabilities & Safety Guards |
| --- | --- |
| **Germplasm & trials** | MIAPPE CSV & BrAPI v2.1 germplasm/trial/phenotype registries (`269` accessions, `114` trials, `43,570` observations in demo); idempotent JSON bundle export & import roundtrip (`specs/breeding-bundle-roundtrip.md`). |
| **Parent compare & sandbox** | Taxonomic, ploidy (`4x × 2x`), & ambiguous geographic-only origin (`Kintamani`, `Gayo`, `IRC45`, `140X`) compatibility guard (`Bos taurus × Ovis aries` blocked); unit-aligned observed trait comparison with explicit `Missing` and zero composite scores; clean-room `AlphaSimR`-aligned `SplitMix64` neutral inheritance sandbox (`SYN-LOC-*`, 1–20 fictional loci, analytical vs empirical summary). |
| **Quantitative genetics** | Bounded dosage QC & 2-bit/i8/f64 memory estimator; VanRaden (2008) Method 1 GRM with strict diploid guard (`ploidy != 2` blocked); cyclic Jacobi PCA; pairwise LD $r^2$; OLS GWAS + PC covariates + BH FDR + $\lambda_{\text{GC}}$. |
| **Prediction & G×E** | Leakage-free Grouped K-Fold & Leave-One-Environment-Out (LOEO) GBLUP CV; **Retrospective Model Card** comparing GBLUP against fold-wise naive training-mean baseline RMSE/MAE, skill score, mean bias, calibration slope, and empirical 90% coverage; Finlay-Wilkinson G×E environment stability. |
| **Coffee & crops** | Coffee Quality Institute (`1,338` cupping records) geographic origin (`378`) vs registered cultivar (`28`) breakdown with explicit missing-altitude (`229`) and missing-processing indicators; `117` World Coffee Research (Arabica `4x` / Robusta `2x`) varieties; curated Rice/Wheat/Coffee/Apple/Mango/Sheep/Cattle QTL registry. |
| **Livestock pedigree** | Acyclic pedigree validation rejecting `SYN-*` IDs; topological generation timeline (`F0` founders → `F1` → `F2`); Henderson (1976) tabular $A$-matrix & Wright inbreeding $F$; immutable SQLite `domain_events` audit drawer. |

![Precision breeding screen](docs/screenshots/precision-breeding.png)

![Parent comparison and neutral inheritance sandbox](docs/screenshots/pb-sandbox.png)

### 9. Workflows
Execute deterministic GIAB HG002 regional concordance benchmarks (`98,273` confident bases: SNV `F1 = 1.0000`, Indel `F1 = 0.9268`), monitor persisted job states across restarts (`queued`, `running`, `completed`, `cancelled`, `interrupted`), and inspect stage logs.

![Workflows screen](docs/screenshots/workflows.png)

### 10. Reports
Unified ledger of completed FASTQ QC and scientific workflow runs with provenance hashes, sample counts, and offline JSON, CSV (formula-injection hardened), or CSP-locked HTML export.

![Reports screen](docs/screenshots/reports.png)

### 11. Research assistant
Loopback-only local Ollama interface enforcing `OLLAMA_NO_CLOUD=1`, querying 50 bilingual EN/ID methodology notes (`KB-001`..`KB-050`) + verified active run metrics via SQLite FTS5, checking citation IDs and numeric claims against an explicit allowlist, and refusing clinical diagnosis, treatment advice, composite breeding prescriptions, and prompt injections.

![Research assistant screen](docs/screenshots/research-assistant.png)

### 12. Settings
`System` / `Light (Pastel Scientific)` / `Dark` theme selector, Ollama `127.0.0.1` + `OLLAMA_NO_CLOUD=1` guidance, SQLite workspace status (`FTS5 active`) with atomic `VACUUM INTO` backup, local runtime probe (`PyDESeq2`, WSL `samtools`/`bcftools`/`minimap2`), and redacted audit log.

![Settings screen](docs/screenshots/settings.png)

---

## Standalone CLI (`genomeplus-workbench`)

Core verification engines can also run headlessly via the `genomeplus-workbench` Rust binary (`crates/workbench/src/main.rs`):

```powershell
# Streaming FASTQ QC
genomeplus-workbench qc .\data\D01\female_oral2.fastq-4143.gz

# Indexed BGZF VCF region query
genomeplus-workbench variants .\calls.vcf.gz .\calls.vcf.gz.tbi "chr20:10100001-10105000"

# Citation-checked local Ollama query (OLLAMA_NO_CLOUD=1)
genomeplus-workbench ask http://127.0.0.1:11435 gemma4:e2b "What GC fraction was observed?" .\qc.json

# Quantitative genetics kernels
genomeplus-workbench breeding-check grm .\fixtures\breeding\diploid_genotypes.csv 2 0.05
genomeplus-workbench breeding-check gblup .\fixtures\breeding\diploid_genotypes.csv 2 .\fixtures\breeding\diploid_phenotypes.csv grain_yield_std loeo 3 1.0 0.05
genomeplus-workbench breeding-check pedigree .\fixtures\breeding\mrode_pedigree.csv

# Predictive Breeding (PB-05..PB-08) checks
genomeplus-workbench pb-check sandbox 42 2000 0.25
genomeplus-workbench pb-check model-card .\fixtures\breeding\diploid_genotypes.csv .\fixtures\breeding\diploid_phenotypes.csv grain_yield_std loeo
genomeplus-workbench pb-check timeline .\fixtures\breeding\mrode_pedigree.csv
genomeplus-workbench pb-check coffee-origin .\data\breeding\coffee_cqi_trials.csv
```

---

## Database Schema (ERD)

Derived directly from the 4 SeaORM migrations (`m20261205_000001_workspace`, `m20261205_000002_full_workbench`, `m20261205_000003_breeding_expansion`, `m20261205_000004_predictive_breeding`) in [store.rs](crates/workbench/src/store.rs) and independently confirmed via `rea::inspect_sqlite_database` (**18 domain tables** + `knowledge_fts` virtual FTS5 table):

```mermaid
erDiagram
    projects ||--o{ artifacts : "owns"
    projects ||--o{ runs : "scopes"
    artifacts ||--o{ runs : "inputs"
    projects ||--o{ samples : "contains"
    projects ||--o{ references : "registers"
    projects ||--o{ project_files : "tracks"
    samples |o--o{ project_files : "associates"
    references |o--o{ project_files : "validates"
    projects ||--o{ workflow_runs : "executes"
    projects ||--o{ chat_messages : "logs"
    projects |o--o{ audit_events : "records"
    projects ||--o{ germplasm_accessions : "catalogs"
    projects ||--o{ breeding_trials : "runs"
    projects ||--o{ phenotype_observations : "collects"
    breeding_trials |o--o{ phenotype_observations : "measures"
    projects ||--o{ pedigree_edges : "traces"
    projects ||--o{ trait_evidence : "annotates"
    projects ||--o{ pb_synthetic_scenarios : "simulates"
    projects ||--o{ pb_model_cards : "evaluates"
    projects ||--o{ domain_events : "emits"
    knowledge_entries ||--|| knowledge_fts : "indexes"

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
    knowledge_fts {
        text id
        text topic
        text title
        text text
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
        text catalog_source
        text metadata_json
        int created_at
    }
    breeding_trials {
        int id PK
        int project_id FK
        text trial_code
        text name
        text species
        text location
        text season
        text environment_label
        text altitude_m
        text temp_c
        text rainfall_mm
        text soil_type
        text design_type
        text miappe_json
        int created_at
    }
    phenotype_observations {
        int id PK
        int project_id FK
        int trial_id FK
        text accession_code
        text trial_code
        text environment_label
        text trait_name
        text value
        text unit
        text replicate
        text observation_type
        text provenance_note
        int created_at
    }
    pedigree_edges {
        int id PK
        int project_id FK
        text child_code
        text sire_code
        text dam_code
        text species
        text sex
        text notes
        int created_at
    }
    trait_evidence {
        int id PK
        int project_id FK
        text species
        text assembly
        text locus
        text gene_or_qtl
        text trait_name
        text effect_summary
        text method
        text population
        text citation_url
        text limitations
        int created_at
    }
    pb_synthetic_scenarios {
        int id PK
        int project_id FK
        text scenario_code
        int seed
        int loci_count
        int offspring_count
        text expected_mean
        text expected_std
        text simulated_mean
        text simulated_std
        text summary_json
        int created_at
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
        text bias
        text coverage_90
        text card_json
        int created_at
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

---

## Application User Flow

Derived directly from [main.tsx](apps/desktop/src/main.tsx), [breeding.tsx](apps/desktop/src/breeding.tsx), and workspace guards across all 12 screens:

```mermaid
flowchart TD
    Start(["Launch GenomePlus.exe"]) --> CheckProj{"Saved project exists?"}
    CheckProj -->|No| Onboard["Welcome card: New project / Offline demo"]
    CheckProj -->|Yes| Overview["Workspace / Overview"]
    Onboard --> Overview

    Overview --> Switcher["Project switcher popover or Ctrl+K Palette (switch, rename, delete, collapse sidebar)"]
    Switcher --> Overview

    Overview --> Samples["Samples & files: Sample CRUD + FASTA/BAM/BED/VCF/CSV validation"]
    Samples -->|"Assembly mismatch or missing index"| SafeErr["Inline alert banner + recovery"]
    SafeErr --> Samples

    Overview --> QC["Quality control: Import FASTQ + Stream Phred+33"]
    QC -->|"Cancel mid-run"| Cancelled["Persisted cancelled / interrupted state"]
    QC -->|"Complete"| Reports["Reports: Inspect provenance + Export JSON / CSV / HTML"]

    Overview --> Browser["Genome browser: Reference + Region + Go / Pan / Zoom + Add track"]
    Browser --> Tracks["Aligned FASTA GC + BAM + BED union + VCF lollipops"]
    Tracks -->|"Select marker"| Details["Collapsible Details Inspector"]

    Overview --> Variants["Variants: Quality/GT filter + FASTA REF check + ClinVar GRCh38 join"]
    Overview --> Expr["Gene expression: Validate design ~ layout + condition -> PyDESeq2"]
    Expr -->|"Invalid design or missing venv"| SafeErr
    Overview --> Adv["Advanced genetics: Mendelian / HWE exact / Single-cell PCA / Pangenome GFA"]
    Overview --> Workflows["Workflows: GIAB HG002 benchmark + Job queue"]
    Workflows --> Reports

    Overview --> Breeding["Precision breeding (lazy module)"]
    Breeding --> BrGerm["Germplasm & trials: Load demo, MIAPPE CSV, Export BrAPI v2.1 / Import bundle"]
    BrGerm -->|"Malformed bundle or re-import"| SafeErr
    Breeding --> BrParents["Parent compare & sandbox: Species/ploidy/origin guard + Compare observed (Missing) + Seeded SYN-* sandbox"]
    BrParents -->|"Cross-species / 4x x 2x / Ambiguous origin"| GuardAlert["Explicit incompatibility block (non-fertility disclaimer)"]
    Breeding --> BrQuant["Quantitative genetics: Dosage QC -> VanRaden GRM / PCA / LD / OLS GWAS"]
    BrQuant -->|"ploidy != 2"| GuardAlert
    Breeding --> BrPred["Prediction & GxE: GBLUP LOEO/K-Fold CV + Retrospective Model Card + Finlay-Wilkinson"]
    Breeding --> BrCrops["Coffee & crops: CQI Origin vs Cultivar (1,338) + WCR (117) + QTL evidence"]
    Breeding --> BrPed["Livestock pedigree: Generation timeline F0..Fk (rejects SYN-*) + Henderson A-matrix + Domain events"]

    Overview --> Assistant["Research assistant (or Footer Ask assistant pill)"]
    Assistant -->|"Ollama offline or cloud enabled"| RetryOllama["Actionable 127.0.0.1 + OLLAMA_NO_CLOUD=1 notice; offline workflows stay usable"]
    Assistant -->|"Local GGUF ready"| GroundedAsk["FTS5 KB (50 entries) + Verified run evidence -> Citation/numeric guard + clinical/ranking refusal"]

    Overview --> Settings["Settings: Theme (System/Light/Dark), VACUUM INTO backup, tool probe, redacted audit log"]
```

---

## Getting Started (Development)

Prerequisites on Windows x64: Rust (`1.94+`, verified on `1.100.0`, see [rust-toolchain.toml](rust-toolchain.toml)), Node.js `24` (see [.node-version](.node-version)), Visual Studio C++ Build Tools + NSIS (for Tauri bundling), and optional Python `3.12` + `pydeseq2==0.5.4`.

```powershell
# 1. Frontend typecheck, build & Playwright responsive/theme E2E suite
cd apps/desktop
npm ci
npm run typecheck
npm run build
npm run test:e2e
cd ..\..

# 2. Rust formatting, strict Clippy, & workspace tests (offline, locked)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline --locked -- -D warnings
cargo test --workspace --offline --locked

# 3. Optional real-dataset & isolated local AI tests
# Provision public Zenodo PB datasets (requires internet once) -> data/breeding/
python .\scripts\provision_pb_data.py
# Run real-dataset integration tests
cargo test -p genomeplus-workbench --offline --locked -- --ignored --skip isolated_ollama_answers_galaxy_qc
# Run isolated Ollama test (requires Ollama on 127.0.0.1:11435 with OLLAMA_NO_CLOUD=1)
cargo test -p genomeplus-workbench --offline --locked -- --ignored isolated_ollama_answers_galaxy_qc

# 4. Build hardened Windows x64 EXE & NSIS installer
$env:RUSTFLAGS = "-C control-flow-guard -C link-arg=/DEBUG:NONE"
npm --prefix apps/desktop run tauri -- build -- --offline --locked
```

> [!TIP]
> On Windows machines using an HTTP proxy, unset proxy variables before running loopback Ollama, Playwright, or WebView2 CDP checks:
> `$env:NO_PROXY = "127.0.0.1,localhost"; $env:http_proxy = ""; $env:https_proxy = ""`

---

## Scientific Validation & Evidence

| Workflow / Engine | Public Reference Dataset | Verified Observed Output | Independent Reference / Evidence |
| --- | --- | --- | --- |
| Streaming FASTQ QC | Galaxy D01 (`female_oral2.fastq-4143.gz`) | `812` reads, `240,352` bases, `44.43%` canonical GC, `27.68` mean Phred+33 | Python validator ([galaxy-qc.json](docs/evidence/sprint-01/galaxy-qc.json)) |
| Genome Browser (`BAM/BAI` & `FASTA/FAI`) | GIAB HG002 GRCh38 `chr20:10100001-10105000` | `2,138` qualifying reads (`0xF04`), mean `61.854x`, max `93x`, `100.0% >= 10x`; exact 30-bp FASTA prefix | Exact match vs `samtools 1.13` ([browser_variants.rs](crates/workbench/tests/browser_variants.rs)) |
| BED Union Intervals | Overlapping `[100,200)` + `[150,250)` | Union `150` covered bp (overlap merged cleanly, zero double-count) | Unit test in [browser_variants.rs](crates/workbench/tests/browser_variants.rs) |
| ClinVar Exact Join | HG002 positive check vs ClinVar `chr20` (`2026-11-29`) | `13` matched alleles of `633`; explicit missingness preserved on `0/221` negative control | Python & Rust integration check ([workflows_5_7.rs](crates/workbench/tests/workflows_5_7.rs)) |
| GIAB Concordance Benchmark | HG002 `calls.vcf.gz` vs `truth.vcf.gz` in `region.confident.bed` | `98,273` confident bases; SNV `182/0/0` (`F1 = 1.0000`), Indel `38/1/5` (`F1 = 0.9268`) | Reproducible deterministic benchmark ([workflows_5_7.rs](crates/workbench/tests/workflows_5_7.rs)) |
| RNA-seq DE Analysis | Bioconductor `pasilla` (7 samples, `~ layout + condition`) | `14,599` input genes -> `9,921` prefiltered -> `8,382` padj -> `1,113` `< 0.05` (`PyDESeq2 0.5.4`) | R DESeq2 optional (not installed locally) |
| Advanced Genetics (Sprint 8) | Specified pedigree/HWE/SC/GFA fixtures (`fixtures/sprint08/`) | Exact Mendelian ratios, Wigginton HWE p, `Silhouette 0.952`, GFA bubble junctions | [verify_sprint08.py](scripts/verify_sprint08.py) ([python-crosscheck.json](docs/evidence/sprint-08/python-crosscheck.json)) |
| Precision Breeding (`quantgen.rs`) | Mrode cattle pedigree, Dryad Equus (`36x250`), Rice (`220x200`), CIMMYT Wheat (`ploidy=6`), diploid GWAS & LOEO GBLUP | Henderson $A$ delta `0.0`; GRM max delta `<= 2.13e-14`; PCA cosine `>= 0.9999999999999998`; GWAS delta `5.33e-15`; GBLUP LOEO `r=0.8068` (`5.00e-16` RMSE delta); explicit `ploidy!=2` guard | [verify_breeding.py](scripts/verify_breeding.py) ([python-crosscheck.json](docs/evidence/breeding/python-crosscheck.json)) |
| Predictive Breeding (`pb.rs`, `PB-01`..`PB-10`) | Zenodo Apple (`4912025`), Mango (`24826295`), Soay Sheep (`5004228`), Rice DBN (`21775417`), CQI Coffee (`1,338`), Seeded Sandbox (`SYN-*`) | Sandbox analytical diff `0.0`, `n=2000` MAE `0.00725`; Model Card LOEO `model_rmse=0.4203` vs `baseline_rmse=0.7826` (`skill=0.7116`, exact diff `0.0`); Soay `66` nodes / `8` founders / `F0..F2`; CQI `378` origins / `28` cultivars / `335` unspecified / `229` missing alt | [verify_pb.py](scripts/verify_pb.py) ([python-crosscheck.json](docs/evidence/pb/python-crosscheck.json)) |
| Held-out Bilingual AI Eval (`58` cases) | `KB-001`..`KB-050` + `galaxy-qc.json` (`OLLAMA_NO_CLOUD=1`) | `gemma4:e2b`: **57/58 (98.28%)**, **100% valid citations**, p50 `3099.0 ms`; `qwen2.5-coder:3b`: **55/58 (94.83%)**, **100% valid citations** | [ai-eval-58.json](docs/evidence/pb/ai-eval-58.json) |
| Live Packaged WebView2 Smoke | Hardened `GenomePlus.exe` across Sprints 0–10 + BrAPI exchange + PB | All 12 screens, `Ctrl+K`, BrAPI exchange (`269` acc / `114` trials / `43,570` obs), cross-species guard, `SYN-*` sandbox, Model Card, CQI summary, `320–1920 px`, `page_errors: []` | [native-smoke.json](docs/evidence/pb/native-smoke.json) |

### Reference & Governance Documents

- **Project Ledger & State**: [docs/SPRINT_STATE.md](docs/SPRINT_STATE.md) · [docs/agentic/STATE.md](docs/agentic/STATE.md) · [FINAL_IMPLEMENTATION_REPORT.md](FINAL_IMPLEMENTATION_REPORT.md)
- **Specifications & ADRs**: [breeding-bundle-roundtrip.md](specs/breeding-bundle-roundtrip.md) · [sprint-08-advanced-genetics.md](specs/sprint-08-advanced-genetics.md) · [GP-RFC-013-BREEDING.md](docs/rfc/GP-RFC-013-BREEDING.md)
- **Dataset & Reference Manifests**: [datasets.json](docs/evidence/datasets.json) · [pb/datasets.json](docs/evidence/pb/datasets.json) · [pb/reference-ingestion.md](docs/evidence/pb/reference-ingestion.md) · [pb/verification.md](docs/evidence/pb/verification.md)
- **Upstream References Consulted**: [samtools/hts-specs](https://samtools.github.io/hts-specs/), [igvteam/igv.js](https://github.com/igvteam/igv.js), [GMOD/jbrowse-components](https://github.com/GMOD/jbrowse-components), [zaeleus/noodles](https://github.com/zaeleus/noodles), [NIST GIAB](https://www.nist.gov/programs-projects/genome-bottle), [Bioconductor pasilla](https://bioconductor.org/packages/release/data/experiment/html/pasilla.html), [thelovelab/DESeq2](https://github.com/thelovelab/DESeq2), [gaynorr/AlphaSimR](https://github.com/gaynorr/AlphaSimR), [BrAPI v2.1](https://brapi.org/), [MIAPPE](https://www.miappe.org/), [Ollama API](https://docs.ollama.com/api), and [Tauri v2](https://v2.tauri.app/).

---

## Security, Licensing & Maintainer

- **PE Binary Hardening (`rea` audit)**: `GenomePlus.exe` enables `DYNAMIC_BASE`, `HIGH_ENTROPY_VA`, `NX_COMPAT`, Control Flow Guard (`0x4000`, `cfg_instrumented`), `debug = false`, `strip = true`, stripped CodeView PDB paths (`/DEBUG:NONE`), zero debug/map companions (`audit_release_exposure`: `0` exposed items), and `rea::inspect_sqlite_database` confirmed all 18 domain tables + `knowledge_fts`. See [rea-audit.md](docs/evidence/security/rea-audit.md).
- **Application Security**: CSP `default-src 'none'`, empty UI permissions outside scoped Tauri commands, symlink/traversal guards, bounded decompressors, CSV formula-injection neutralization, single minimal CI workflow ([.github/workflows/ci.yml](.github/workflows/ci.yml), `windows-latest`, commit-SHA-pinned actions, `permissions: contents: read`), and `cargo-audit --no-fetch` reporting zero known vulnerabilities across 560 dependencies (1 transitive `chrono` unmaintained notice). See [SECURITY.md](SECURITY.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- **Licensing**: Repository `LICENSE` selection pending explicit maintainer choice; third-party crates, clean-room algorithmic notes (`AlphaSimR` MIT; `AGHmatrix`/`sommer` specification-only notes with zero GPL source reused), and public datasets are attributed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- **Author & Citation**: [@Adrian463588](https://github.com/Adrian463588) · See [CITATION.cff](CITATION.cff) and [CONTRIBUTING.md](CONTRIBUTING.md).
