![GenomePlus repository banner](docs/assets/github-banner.png)

# GenomePlus

**Offline-first Windows x64 workbench for bioinformatics, sequencing quality control, and quantitative breeding.** Built with Rust (`Edition 2024`), Tauri v2, SeaORM/SQLite (`WAL` + `FTS5`), and React 19 + TypeScript.

[Introduction](#1-project-introduction) · [Features](#2-key-features) · [Screenshots](#3-screenshots-and-demonstrations) · [Architecture](#4-architecture) · [Tech Stack](#5-technology-stack) · [Install](#6-installation) · [Run](#7-running-the-application) · [First-Time Guide](#8-first-time-user-guide) · [Methodology](#9-research-methodology-and-reproducibility) · [Database](#10-database-and-data-management) · [Testing](#11-testing-and-quality-assurance) · [Troubleshooting](#12-troubleshooting) · [Roadmap](#13-project-roadmap) · [Contributing](#14-contributing) · [License](#15-license-and-acknowledgments)

> [!WARNING]
> **Research use only.** GenomePlus is not a medical device. Do not use it for clinical diagnosis, treatment guidance, or prescriptive mate ranking. Always verify release checksums (`SHA256SUMS.txt`) and check downstream results independently.

---

## 1. Project Introduction

Genomic and breeding analysis often forces a team into two awkward choices: upload sensitive sequence files and pedigree records to a remote server, or stitch together fragile shell scripts across mismatched environments. GenomePlus keeps both the compute and the data on one local Windows workstation.

You can run sequencing quality control, inspect indexed chromosomes and variants, explore sparse single-cell counts, compute relationship matrices and genomic breeding values, and log every checksummed file inside one local SQLite database. External runtimes (`Ollama`, `PyDESeq2`, `anndata`/`h5py`, and local WSL2 alignment/calling tools) stay optional and isolated on the same machine.

Who uses GenomePlus:

- **Students learning genomics or quantitative genetics:** Start with an offline demo project or a single FASTQ file, explore tracks in the Genome Browser, test taxonomic and ploidy checks in Precision breeding, and read bilingual (`EN`/`ID`) methodology notes directly beside active results.
- **Doctoral and academic researchers:** Inspect exact parsers, bounded memory limits, `SHA-256` file digests, independent Python/tool numerical cross-checks, unit-aligned trait summaries, and retrospective model validation cards with explicit limitations.
- **Software and bioinformatics engineers:** Maintain a modular Rust core (`crates/workbench`), 14 standalone CLI commands (`genomeplus-workbench`), 117 typed Tauri IPC handlers, 9 additive SeaORM migrations, and a React 19 + TypeScript interface tested on live Windows builds.

---

## 2. Key Features

Built-in Rust engines work standalone out of the box. Optional integrations connect only to local runtimes installed on your computer.

### Built-In Bioinformatics & Breeding Engines (Standalone Rust)

- **Core Genomics:** Streaming `Phred+33` FASTQ quality control, indexed `FASTA`/`BAM`/`BED`/`VCF.gz` Genome Browser tracks, GRCh38 ClinVar annotation joins, and GIAB HG002 precision/recall benchmarking.
- **Advanced Genomics (`AG1`–`AG9`):**
  - **Offline Dataset Hub:** Content-addressed `SHA-256` staging from `genome.toml` / `genome.json` (`Schema v4`), credential/presigned-URL redaction, path-traversal/DOS device guards, and deterministic `genome.lock.json` lockfiles.
  - **Sequence Engine:** Streaming `FASTA` `N50`/`L50`/`N90`/`L90` and dual `GC` denominators (`all bases` vs `ACGT`), canonical k-mer counting (`1 <= k <= 15`), atomic single-end FASTQ trimming, and `bwa-mem3` index inspection.
  - **Variant Intelligence:** Pure-Rust `g.HGVS` parser and 3' normalizer, DeepVariant release catalog with non-human species guards, and `<*>` gVCF block inspector.
  - **Cohort Explorer:** Trait queries grouped strictly by `(trait_name, unit)`, explicit `Missing` preservation, 3-color DFS pedigree cycle/ploidy checks, and missing-genotype-safe (`./.`) Mendelian trio classification.
  - **Single-Cell Sparse Omics:** Memory-bounded CSR loader (`.mtx` / `.mtx.gz` up to `5,000,000` non-zero entries), `CP10K` normalization, highly variable gene selection, seeded PCA, k-means clustering, and pseudobulk aggregation.
  - **Comparative Genomics:** Clean-room `Orthosnap` single-copy subgroup pruning with paralog ambiguity flags, plus `HMMER --tblout` threshold import with sequence `SHA-256` provenance.
  - **Evolution & Networks:** Clean-room Newick ↔ PhyloXML tree explorer with keyboard arrow navigation, distance-filtered evidence graphs, and explicit warnings that graph links do not establish transmission direction or causality.
  - **Scientific AI Guardrails:** Chromosome/group held-out split evaluator (`E_SPLIT_LEAKAGE`) with seeded null controls, offline-first plant MCP snapshot cache (`E_EGRESS_DISABLED` by default), and prompt-injection sanitization.
  - **Workflow Studio & Unified MultiQC:** Typed DAG engine (`Kahn` cycle check `E_DAG_CYCLE`), transitive descendant cancellation, `SHA-256` checkpoint resume, and synchronized `HTML`, `JSON`, and `CSV` MultiQC report exports.
- **Precision & Predictive Breeding (`B0`–`B8`, `PB0`–`PB10`):**
  - **Germplasm & MIAPPE / BrAPI v2.1 Exchange:** Idempotent bundle export/import roundtrip (`up to 32 MiB / 50,000 rows`), tracking accessions, trials, and unit-tagged trait observations.
  - **Taxonomic, Ploidy & Origin Guards:** Blocks cross-species crosses (`Bos taurus × Ovis aries`), rejects ploidy mismatches (`4x × 2x`), and flags ambiguous geographic names without verified cultivars (`Kintamani`, `Gayo`, `IRC45`, `140X`).
  - **Neutral Inheritance Sandbox (`SYN-*`):** `AlphaSimR`-aligned `SplitMix64` deterministic Mendelian cross simulator across `1`–`20` fictional loci (`SYN-LOC-*`), keeping synthetic IDs disjoint from breeding records.
  - **Quantitative Genetics & Model Cards:** Bounded genotype dosage QC, diploid VanRaden Method 1 Genomic Relationship Matrix (`GRM`), cyclic Jacobi PCA, pairwise linkage disequilibrium (`r^2`), OLS GWAS with PC covariates and Benjamini–Hochberg FDR, Henderson (`1976`) tabular `A`-matrix + Wright inbreeding (`F`), Finlay–Wilkinson G×E stability, and retrospective LOEO / Grouped K-Fold `GBLUP` Model Cards.
  - **Crop & Coffee Registries:** Coffee Quality Institute (`CQI`, `1,338` cupping records separating `378` geographic origins from `28` verified cultivars) plus World Coffee Research (`117` varieties) and curated Rice, Wheat, Coffee, Apple, Mango, Sheep, and Cattle QTL evidence.
- **Data Management, Visualization & Security:**
  - Single-file SQLite database (`WAL` + `FTS5`), immutable `domain_events`, redacted `audit_events`, formula-safe CSV/HTML exports, and atomic `VACUUM INTO` backups.
  - Stacked SVG genomic tracks, interactive heatmaps, Manhattan/scatter/volcano plots, `System` / `Light` / `Dark` themes, and `Ctrl+K` quick navigation across all 18 workbench screens.

### Optional Local Runtimes & Explicitly Gated Features

| Component | Default Status in Standalone App | When Enabled / Scope |
| --- | --- | --- |
| **Local AI (`Ollama`)** | Optional local service (`127.0.0.1:11434`) | Answers methodology/result questions using `50` FTS5 notes (`KB-001`..`KB-050`) with `OLLAMA_NO_CLOUD=1`, citation checks, and clinical/ranking refusals. |
| **Differential Expression (`PyDESeq2`)** | Optional local Python (`pydeseq2==0.5.4`) | Runs design-validated RNA-seq differential expression (`~ layout + condition`) locally and plots PCA, volcano, and heatmap summaries. |
| **HDF5 Single-Cell (`.h5ad`)** | Optional local Python (`anndata`, `h5py`) | Converts sparse `.h5ad` matrices under `5M NNZ` bounds before Rust PCA/clustering. Plain `.mtx`/`.mtx.gz` runs without Python. |
| **HG002 `chr20` DAG Worker (`WSL2`)** | Optional local `Ubuntu-22.04` toolchain | Executes real `minimap2`, `samtools`, and `bcftools` alignment + small-variant calling on GIAB HG002 `chr20` with hidden consoles (`CREATE_NO_WINDOW`) and commit-only BAM/VCF publishing. |
| **External CLI Gates** | Explicitly gated (`unavailable` unless installed) | `bwa-mem3`, `DeepVariant`, and `hmmsearch` are probed locally with zero fabricated output when absent. |
| **Deferred / Post-Release Scope** | Not claimed in `v0.2.1` | Authenticode certificate signing, external clean-VM installer verification, and dedicated polyploid allelic-ratio GRM models (currently blocked with clear validation messages when `ploidy != 2`). |

---

## 3. Screenshots and Demonstrations

All 19 screenshots below were captured directly from the live packaged Windows executable (`GenomePlus.exe`) via WebView2 CDP (`scripts/native_smoke.py`) on public reference datasets at `1280 × 800`.

### Primary Workbench Views

**Overview & Project Workspace** — Searchable project switcher, onboarding (`New project` / `Load offline demo project`), `Ctrl+K` command palette, summary counts, and recent job history:

![Overview screen](docs/screenshots/overview.png)

**Unified Genome Browser** — Coordinate toolbar (`Reference | region | Go | < − + >`), shared genomic ruler across stacked `Reference GC (FASTA)`, `Read coverage (BAM)`, `Intervals (BED)`, and clickable lollipop `Variants (VCF)` tracks:

![Genome browser screen](docs/screenshots/genome-browser.png)

**Precision Breeding — Parent Compare & Neutral Sandbox** — Unit-aligned trait table with explicit `Missing` handling, taxonomic/ploidy guards, and `AlphaSimR`-aligned `SYN-*` Mendelian simulation:

![Parent comparison and neutral inheritance sandbox](docs/screenshots/pb-sandbox.png)

### All 18 Workbench Screens

| Group / Screen | Capabilities Shown |
| --- | --- |
| **1. Data · Overview** | Project CRUD, offline demo provisioning, Bento workspace counts, recent analysis runs. |
| **2. Data · Samples & files** | Sample management, GRCh38 `FASTA + .fai` checks, SHA-256 import across FASTQ/BAM/BED/VCF/SAM/single-cell/phylogeny/network/GFA inputs. |
| **3. Data · Dataset Hub** | Offline `Schema v4` CAS cache staging, URL credential redaction, traversal/DOS checks, and `genome.lock.json` export. |
| **4. Analyze · Quality control** | Streaming `Phred+33` FASTQ QC (`D01`: `812` reads, `44.43%` GC, `27.68` mean Phred), cancellation, per-base charts, and exports. |
| **5. Analyze · Sequence engine** | Streaming FASTA `N50`/`L50`/`N90`/`L90`, dual GC ratios, canonical k-mers, SE FASTQ trimming, index check, and `bwa-mem3` probe. |
| **6. Analyze · Genome browser** | Aligned `FASTA`/`BAM`/`BED`/`VCF` tracks, overlap-merged union BED coverage, `Add track` picker, collapsible `Details`. |
| **7. Analyze · Variants** | Indexed BGZF `VCF.gz + .tbi` filtering, `REF` verification, ClinVar joins (`13/633`), `g.HGVS` normalizer, DeepVariant registry, and gVCF `<*>` inspector. |
| **8. Research · Gene expression** | Design matrix validation, local `PyDESeq2 0.5.4` DE runner (`1,113` DE genes on `pasilla`), PCA/Volcano/Heatmap, plus sparse CSR single-cell clustering. |
| **9. Research · Advanced genetics** | Mendelian crosses, multi-sample VCF exact HWE tests, single-cell PCA/k-means (`Silhouette 0.952`), and GFA v1.0 pangenome graphs. |
| **10. Research · Precision breeding** | Lazy 6-tab quantitative genomics workbench: BrAPI exchange, parent sandbox, VanRaden GRM, PCA/LD/GWAS, GBLUP Model Card, coffee/crop catalogs, and Henderson `A`-matrix. |
| **11. Research · Cohort explorer** | Unit-separated cohort trait queries, `Missing` counts, DFS pedigree cycle/ploidy audit (`72` edges, `ACYCLIC`), and trio VCF Mendelian checks. |
| **12. Research · Comparative genomics** | `Orthosnap` single-copy subgroup pruning with paralog ambiguity flags and `HMMER --tblout` import with SHA-256 provenance. |
| **13. Research · Evolution & networks** | Keyboard-navigable Newick/PhyloXML tree explorer, distance-filtered evidence graphs, and explicit non-causal notices. |
| **14. Research · Scientific AI** | Held-out chromosome/group split evaluator (`E_SPLIT_LEAKAGE`) with null control, plus offline plant MCP snapshot cache (`E_EGRESS_DISABLED`). |
| **15. Workflows · Workflows** | GIAB HG002 benchmarks (`F1 = 1.0000` SNV / `0.9268` Indel), job history, and Typed DAG Studio with live `Cancel workflow`, remount recovery, and commit-only HG002 publishing. |
| **16. Workflows · Reports** | Export ledger across QC/workflows plus Unified MultiQC HTML/JSON/CSV synthesizer. |
| **17. Assistant · Research assistant** | Local loopback Ollama (`127.0.0.1`, `OLLAMA_NO_CLOUD=1`) grounded in `50` FTS5 entries (`KB-001`..`KB-050`) and active run facts. |
| **18. Utilities · Settings** | `System`/`Light`/`Dark` theme, SQLite WAL/FTS5 info + atomic `VACUUM INTO` backup, local runtime probes, and redacted audit log. |

<details>
<summary><strong>Expand gallery: 16 additional live desktop screenshots</strong></summary>

#### Dataset Hub (`Data`)
![Dataset Hub screen](docs/screenshots/dataset-hub.png)

#### Samples & files (`Data`)
![Samples and files screen](docs/screenshots/samples-files.png)

#### Quality control (`Analyze`)
![Quality control screen](docs/screenshots/quality-control.png)

#### Sequence engine (`Analyze`)
![Sequence engine screen](docs/screenshots/seq-engine.png)

#### Variants & ClinVar (`Analyze`)
![Variants screen](docs/screenshots/variants.png)

#### Gene expression (`Research`)
![Gene expression screen](docs/screenshots/gene-expression.png)

#### Advanced genetics (`Research`)
![Advanced genetics screen](docs/screenshots/advanced-genetics.png)

#### Precision breeding — Quantitative genetics (`Research`)
![Precision breeding screen](docs/screenshots/precision-breeding.png)

#### Cohort explorer (`Research`)
![Cohort explorer screen](docs/screenshots/cohort-explorer.png)

#### Comparative genomics (`Research`)
![Comparative genomics screen](docs/screenshots/comparative.png)

#### Evolution & networks (`Research`)
![Evolution and networks screen](docs/screenshots/evo-networks.png)

#### Scientific AI (`Research`)
![Scientific AI screen](docs/screenshots/sci-ai.png)

#### Workflows (`Workflows`)
![Workflows screen](docs/screenshots/workflows.png)

#### Reports & MultiQC (`Workflows`)
![Reports screen](docs/screenshots/reports.png)

#### Research assistant (`Assistant`)
![Research assistant screen](docs/screenshots/research-assistant.png)

#### Settings (`Utilities`)
![Settings screen](docs/screenshots/settings.png)

</details>

---

## 4. Architecture

GenomePlus runs as a single modular monolith packaged inside a locked-down Tauri v2 desktop window:

1. **Desktop Shell (`apps/desktop/src-tauri`):** Compiles with MSVC Control Flow Guard (`-C control-flow-guard`), locks static assets under `default-src 'none'; connect-src ipc: http://ipc.localhost`, disables ambient webview shell/filesystem privileges, and exposes `117` typed `#[tauri::command]` endpoints plus native OS pickers (`rfd`).
2. **Frontend UI (`apps/desktop/src`):** React 19 + TypeScript UI using the Pastel Scientific Bento design tokens, lazy code-split bundles for heavy research views, stale-response request cancellation, and accessible keyboard controls.
3. **Core Computational Crate (`crates/workbench/src`):** Pure-Rust modules for bioinformatics, breeding math, workflow DAG scheduling, provenance hashing, and bounded process management (`process_util.rs` spawns all child tools with `CREATE_NO_WINDOW = 0x0800_0000`, `Stdio::null()`, `%SystemRoot%\System32\wsl.exe`, bounded concurrent pipe readers, and Win32 `JobGuard` job objects so child trees terminate cleanly without popping console windows). Also builds the 14-command standalone CLI (`genomeplus-workbench`).
4. **Persistence Layer (`crates/workbench/src/store.rs`):** SeaORM + SQLite (`WAL` + `FTS5`) across `9` additive migrations (`m20261205_000001`..`000009`).
5. **Optional Local Tools:** Invoked only on localhost or local child handles when present (`Ollama`, local Python `pydeseq2`/`anndata`, or WSL2 `Ubuntu-22.04` alignment/calling binaries).

### Application User Flow

```mermaid
flowchart TD
    Start(["Launch GenomePlus.exe"]) --> CheckProj{"Saved project exists?"}
    CheckProj -->|No| Onboard["Welcome card: New project / Offline demo"]
    CheckProj -->|Yes| Overview["Data / Overview"]
    Onboard --> Overview

    subgraph DataAnalyze["Data & Analyze Groups"]
        Samples["Samples & files: CRUD + FASTA/BAM/BED/VCF/H5AD/Tree import"]
        Hub["Dataset Hub: Schema v4 CAS cache, redaction & genome.lock.json"]
        QC["Quality control: Stream Phred+33 FASTQ"]
        SeqEng["Sequence engine: N50/GC, k-mers, SE trim & bwa-mem3 gate"]
        Browser["Genome browser: Region + Add track -> Aligned SVG tracks + Details"]
        Variants["Variants: VCF + ClinVar + g.HGVS + DeepVariant/gVCF"]
    end

    Overview --> Samples
    Overview --> Hub
    Overview --> QC
    Overview --> SeqEng
    Overview --> Browser
    Overview --> Variants

    subgraph ResearchAG["Research Modules (AG4–AG8 & Breeding)"]
        Expr["Gene expression: PyDESeq2 DE + Bounded Sparse CSR (.mtx/.h5ad)"]
        Adv["Advanced genetics: Mendelian / HWE / PCA / Pangenome GFA"]
        Breeding["Precision breeding: GRM / GWAS / GBLUP / Pedigree / SYN-* sandbox"]
        Cohort["Cohort explorer: Unit-safe traits + DFS pedigree + trio VCF"]
        Comp["Comparative genomics: Orthosnap single-copy + HMMER tblout"]
        Evo["Evolution & networks: Newick/PhyloXML + non-causal MicrobeTrace graph"]
        SciAI["Scientific AI: Regulatory split leakage audit + offline MCP cache"]
    end

    Overview --> Expr
    Overview --> Adv
    Overview --> Breeding
    Overview --> Cohort
    Overview --> Comp
    Overview --> Evo
    Overview --> SciAI

    Samples -->|"Assembly mismatch or missing index"| SafeErr["Inline alert banner + recovery"]
    SciAI -->|"Train/test chrom overlap or missing offline key"| SafeErr
    Breeding -->|"Bos taurus x Ovis aries / ploidy != 2"| GuardAlert["Explicit incompatibility / non-fertility guard"]

    subgraph WorkflowsReports["Workflows, Reports & Local AI"]
        Workflows["Workflows: GIAB HG002 benchmark + Typed DAG checkpoints"]
        Reports["Reports: QC/WF exports + Unified MultiQC HTML/JSON/CSV"]
        Assistant["Research assistant: 127.0.0.1 OLLAMA_NO_CLOUD=1 + FTS5 KB (50)"]
        Settings["Settings: Theme, VACUUM INTO backup, tool probe, audit log"]
    end

    Overview --> Workflows --> Reports
    QC -->|"Complete"| Reports
    Overview --> Assistant
    Overview --> Settings
```

### Repository Structure

```text
GenomePlus/
├── crates/workbench/            # Pure-Rust engines, SeaORM SQLite store, 14-command CLI
│   ├── src/                     # qc, browser, variants, annotation, benchmark, rnaseq, genetics,
│   │                            # single_cell, pangenome, breeding, quantgen, pb, assistant, store,
│   │                            # dataset_hub, seq_engine, hgvs, deepvariant, cohort_query, sc_sparse,
│   │                            # comparative, phylo, network, regulatory, mcp_cache, dag_workflow, process_util
│   ├── src/workspace/           # Project, breeding exchange, PB, AG1–AG9 stores + dag_hg002 worker
│   ├── data/knowledge_base.json # 50 EN/ID FTS5 methodology entries (KB-001..KB-050)
│   └── tests/                   # Library + 16 integration suites (incl. process_lifecycle, ag1..ag9)
├── apps/desktop/                # React 19 + TypeScript 5.9 + Vite 7 UI & Playwright E2E tests
│   └── src-tauri/               # Tauri v2 shell, 117 IPC commands, strict CSP, NSIS installer config
├── fixtures/                    # Checked-in compact verification fixtures
├── design/                      # FigCraft specs (workbench, breeding, workflow-runtime, banner)
├── specs/ & docs/adr/           # Formal specifications and ADR-001..ADR-003
├── docs/evidence/               # Python oracles, AI evals, REA binary/DB audits, smoke logs
└── scripts/                     # Dataset provisioners, cross-checks, HG002 DAG worker & smoke runner
```

Architecture notes: [ADR-001 (Breeding)](docs/adr/ADR-001-breeding-expansion-architecture.md), [ADR-002 (Predictive Breeding)](docs/adr/ADR-002-predictive-breeding-architecture.md), and [ADR-003 (Advanced Genomics)](docs/adr/ADR-003-advanced-genomics-architecture.md).

---

## 5. Technology Stack

Exact versions verified against [Cargo.toml](Cargo.toml), [crates/workbench/Cargo.toml](crates/workbench/Cargo.toml), [apps/desktop/src-tauri/Cargo.toml](apps/desktop/src-tauri/Cargo.toml), [apps/desktop/package.json](apps/desktop/package.json), [apps/desktop/src-tauri/tauri.conf.json](apps/desktop/src-tauri/tauri.conf.json), [rust-toolchain.toml](rust-toolchain.toml), and [.node-version](.node-version):

| Layer | Technologies & Verified Versions |
| --- | --- |
| **Desktop Shell** | Tauri `2` (`org.genomeplus.workbench`, `tauri-plugin-dialog 2`), locked CSP (`default-src 'none'`), native pickers, NSIS `currentUser` installer |
| **Computational Core** | Rust `Edition 2024` (`stable` channel, verified on `rustc 1.100.0`), `noodles 0.120` (`bgzf`, `core`, `tabix`, `vcf`), `flate2 1`, `sha2 0.10`, `reqwest 0.13`, `tokio 1`, `serde 1`, `thiserror 2` |
| **Persistence** | SQLite `WAL` + `FTS5` via `sea-orm 2.0.4` & `sea-orm-migration 2.0.4` (`25` domain tables / `33` total SQLite tables across `000001`–`000009`) |
| **Frontend UI** | React `19.0.0`, React DOM `19.0.0`, TypeScript `~5.9.0`, Vite `7.0.0`, Node.js `24` (`v24.11.0`) |
| **Testing & Audits** | `cargo fmt`, `clippy`, `cargo test`, `cargo-audit`, Playwright `1.56.0`, Python NumPy/SciPy differential oracles, `rea` binary/SQLite inspector |
| **Optional Local Runtimes** | `Ollama` (`127.0.0.1:11434`, `OLLAMA_NO_CLOUD=1`), Python (`pydeseq2==0.5.4`, `anndata`, `h5py`), WSL2 `Ubuntu-22.04` (`minimap2`, `samtools`, `bcftools`) |

---

## 6. Installation

### Option A: Windows x64 Installer (`v0.2.1`)

Runs offline on **Windows 10 / Windows 11 (64-bit)** with Microsoft Edge WebView2 Runtime installed (standard on updated Windows 10 and Windows 11).

| Release Artifact (`v0.2.1`) | Size (bytes) | SHA-256 Digest (`SHA256SUMS.txt`) |
| --- | --- | --- |
| [`GenomePlus_0.2.1_x64-setup.exe`](https://github.com/Adrian463588/genomeplus/releases/download/v0.2.1/GenomePlus_0.2.1_x64-setup.exe) (NSIS Installer) | `6,235,882` | `cdc871be84f95516ec87104e456fa8c7f2801f8eeaee02dcbe21fc671c86649b` |
| `GenomePlus.exe` (Hardened Standalone PE) | `28,444,160` | `f9b33663d1973db5af19b54d3d9843f53af455a0f1af19ed19607c08c14b1a19` |
| [`SBOM.json`](https://github.com/Adrian463588/genomeplus/releases/download/v0.2.1/SBOM.json) (CycloneDX 1.6, 430 components) | `213,695` | `acdbd6517f3b16d401fd39a793200a38fe8b18e02b1f21333cfcffb0fbacd5c2` |

- **Release page:** [GenomePlus v0.2.1](https://github.com/Adrian463588/genomeplus/releases/tag/v0.2.1) · [SHA256SUMS.txt](https://github.com/Adrian463588/genomeplus/releases/download/v0.2.1/SHA256SUMS.txt)
- **Signing status:** The `v0.2.1` binaries are currently **unsigned** (no Authenticode code-signing certificate yet; external clean-VM installer testing has also not yet been run). Always check the download hash before opening the installer:

```powershell
Get-FileHash .\GenomePlus_0.2.1_x64-setup.exe -Algorithm SHA256
```

Confirm the printed hash equals `cdc871be84f95516ec87104e456fa8c7f2801f8eeaee02dcbe21fc671c86649b`, then double-click `GenomePlus_0.2.1_x64-setup.exe` to install for your user account (`currentUser` mode; no admin elevation required).

### Option B: Build from Source on Windows x64

Each prerequisite plays one specific role in the build:

1. **Git:** Clones the repository and tracks commits.
2. **Rust (`stable` toolchain, `1.94+`, verified on `1.100.0`) via `rustup`:** Compiles the computational crate, SeaORM migrations, and Tauri backend.
3. **Visual Studio C++ Build Tools (Desktop development with C++ + Windows SDK):** Supplies the MSVC linker (`link.exe`) and Control Flow Guard support needed to compile native Windows binaries and Tauri WebView2 bindings.
4. **Node.js `24` (with `npm`):** Installs React/TypeScript packages and builds the `apps/desktop` bundle with Vite.
5. **NSIS (bundled automatically by Tauri CLI on first bundle, or preinstalled):** Packages `GenomePlus_0.2.1_x64-setup.exe`.
6. **Optional extras (install only if needed):** Python `3.12+` with `pydeseq2==0.5.4`, `pandas`, `numpy`, `scikit-learn`, `anndata`, `h5py` for differential expression and `.h5ad` conversion; `Ollama` for local explanations; `WSL2 Ubuntu-22.04` with `minimap2`, `samtools`, `bcftools` for the live HG002 `chr20` workflow template.

```powershell
git clone https://github.com/Adrian463588/genomeplus.git
cd genomeplus

# Install locked frontend packages
npm --prefix apps/desktop ci

# Fetch Rust crates (offline cache works once fetched) and build CLI binary
cargo build -p genomeplus-workbench --locked --release
```

---

## 7. Running the Application

Ensure Rust (`%USERPROFILE%\.cargo\bin`) is on `PATH` and local loopback traffic bypasses any corporate HTTP proxy before launching tests or dev mode:

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$env:NO_PROXY = "127.0.0.1,localhost"; $env:http_proxy = ""; $env:https_proxy = ""
```

### Desktop Development Mode

Starts the Vite hot-reload UI (`http://127.0.0.1:1420`) alongside the Tauri debug shell:

```powershell
npm --prefix apps/desktop run tauri -- dev
```

### Hardened Production Build & Installer

Matches the exact security flags used for the `v0.2.1` release (`Control Flow Guard` enabled, debug info stripped, `/DEBUG:NONE` removing local PDB paths):

```powershell
$env:RUSTFLAGS = "-C control-flow-guard -C link-arg=/DEBUG:NONE"
npm --prefix apps/desktop run tauri -- build -- --offline --locked
```

Built artifacts appear under `target\release\GenomePlus.exe` and `target\release\bundle\nsis\`.

### Database Migrations

You do not run a separate migration CLI command. Opening any project workspace automatically executes SeaORM migrations `m20261205_000001` through `m20261205_000009` inside SQLite transactions while leaving existing data intact.

### Standalone CLI (`genomeplus-workbench`)

The pure-Rust engine binary ([crates/workbench/src/main.rs](crates/workbench/src/main.rs)) exposes `14` headless subcommands so scripts and verification runs work without launching the GUI:

```powershell
# Sequencing QC, variant slices & loopback AI query
cargo run -p genomeplus-workbench --offline --locked -- qc .\data\D01\female_oral2.fastq-4143.gz
cargo run -p genomeplus-workbench --offline --locked -- variants .\calls.vcf.gz .\calls.vcf.gz.tbi "chr20:10100001-10105000"
cargo run -p genomeplus-workbench --offline --locked -- ask http://127.0.0.1:11434 gemma4:e2b "What GC fraction was observed?" .\qc.json

# Precision & Predictive Breeding checks
cargo run -p genomeplus-workbench --offline --locked -- breeding-check grm .\fixtures\breeding\diploid_genotypes.csv 2 0.05
cargo run -p genomeplus-workbench --offline --locked -- breeding-check gblup .\fixtures\breeding\diploid_genotypes.csv 2 .\fixtures\breeding\diploid_phenotypes.csv grain_yield_std loeo 3 1.0 0.05
cargo run -p genomeplus-workbench --offline --locked -- breeding-check pedigree .\fixtures\breeding\mrode_pedigree.csv
cargo run -p genomeplus-workbench --offline --locked -- pb-check sandbox 42 2000 0.25
cargo run -p genomeplus-workbench --offline --locked -- pb-check model-card .\fixtures\breeding\diploid_genotypes.csv .\fixtures\breeding\diploid_phenotypes.csv grain_yield_std loeo
cargo run -p genomeplus-workbench --offline --locked -- pb-check timeline .\fixtures\breeding\mrode_pedigree.csv

# Advanced Genomics CLI commands (AG1–AG9)
cargo run -p genomeplus-workbench --offline --locked -- dataset-check verify-manifest .\fixtures\ag1\dataset.toml
cargo run -p genomeplus-workbench --offline --locked -- seq-engine fasta-metrics .\fixtures\ag2\tiny.fasta 500
cargo run -p genomeplus-workbench --offline --locked -- hgvs-check inspect "NG_029146.1:g.6494delG"
cargo run -p genomeplus-workbench --offline --locked -- cohort-check query .\fixtures\ag4\cohort.json
cargo run -p genomeplus-workbench --offline --locked -- sc-check inspect .\fixtures\ag5\matrix.mtx 10
cargo run -p genomeplus-workbench --offline --locked -- comparative-check orthosnap <treefile> <fasta> "&"
cargo run -p genomeplus-workbench --offline --locked -- evo-check tree <tol_156.xml>
cargo run -p genomeplus-workbench --offline --locked -- sci-ai-check mcp-offline
cargo run -p genomeplus-workbench --offline --locked -- dag-check run-demo
```

---

## 8. First-Time User Guide

If you are opening a genomics or breeding tool for the first time, these quick definitions cover the terms you will see in the interface:

| Term | Plain Meaning |
| --- | --- |
| **FASTQ** | A text file (often compressed as `.fastq.gz`) holding raw DNA reads from a sequencer plus one quality character per base. |
| **Phred quality score** | A logarithmic confidence score for each DNA base. `Phred 20` means roughly a 1-in-100 chance of a base-calling error; `Phred 30` means roughly 1-in-1,000. |
| **VCF (Variant Call Format)** | A standard table recording positions where a sample's DNA differs from a reference genome (SNPs and short insertions/deletions). |
| **GRCh38** | The human reference genome assembly used to keep chromosome names (`chr1`..`chr22`, `chr20`) and coordinates consistent across datasets. |
| **GRM (Genomic Relationship Matrix)** | A square table estimating how genetically similar every pair of individuals is across thousands of DNA markers (`VanRaden Method 1`). |
| **GBLUP (Genomic BLUP)** | A statistical model using the GRM and measured traits to predict genetic merit on unseen relatives during cross-validation. |
| **DAG (Directed Acyclic Graph)** | A step-by-step analysis pipeline where tasks run in dependency order without circular loops, allowing completed steps to be cached by `SHA-256` digest. |
| **SQLite WAL + FTS5** | A single local database file using Write-Ahead Logging (`WAL`) for safe crash recovery and Full-Text Search (`FTS5`) for fast offline keyword lookup. |

### Walkthrough: Your First Analysis Session

1. **Open GenomePlus (`GenomePlus.exe`):** On the welcome card in **Overview**, choose **Load offline demo project** if you want ready-to-explore samples, trials, and breeding records, or choose **New project** to start an empty workspace folder.
2. **Import your first sequence file (`Data -> Samples & files`):** Create a sample record, select **Import file**, and pick a local `.fastq` or `.fastq.gz` file. GenomePlus verifies it is a regular file, copies it into your local workspace folder, and computes its `SHA-256` fingerprint so provenance stays intact.
3. **Inspect sequence quality (`Analyze -> Quality control`):** Select the imported FASTQ file and run QC. You get read counts, total bases, `GC%`, mean Phred score, and per-base quality plots without sending data off your computer.
4. **Browse aligned tracks (`Analyze -> Genome browser`):** Use the toolbar (`chr20:10100001-10105000` in the demo) to inspect stacked `Reference GC (FASTA)`, `Read coverage (BAM)`, `Intervals (BED)`, and `Variants (VCF)` tracks aligned along one ruler. Click any lollipop marker to inspect variant alleles and ClinVar annotations in the `Details` drawer.
5. **Explore breeding safeguards (`Research -> Precision breeding`):** Open the `Parent compare & sandbox` tab. Try pairing incompatible species or ambiguous geographic names to see explicit guard banners, then test the neutral `SYN-*` Mendelian cross simulator. Move to `Quantitative genetics` or `Prediction & G×E` to inspect the VanRaden GRM heatmap and LOEO Model Card.
6. **Run a checkpointed workflow & export reports (`Workflows -> Workflows` & `Reports`):** Pick `FASTQ QC and summary` (or `HG002 chr20 alignment and variant calling` if WSL2 `Ubuntu-22.04` tools are installed) and click **Execute / Resume DAG**. Completed runs generate MultiQC `HTML`, `JSON`, and `CSV` summaries under **Reports**.
7. **Ask about results offline (`Assistant -> Research assistant`) & back up (`Utilities -> Settings`):** If local Ollama is running (`OLLAMA_NO_CLOUD=1`), ask plain questions about your latest QC metrics or statistical definitions (`KB-001`..`KB-050`). In **Settings**, trigger an atomic `VACUUM INTO` database backup before archiving a project.

---

## 9. Research Methodology and Reproducibility

### Supported Data Formats

- **Sequencing & Assemblies:** `FASTQ` / `FASTQ.GZ` (`Phred+33`), `FASTA` + `.fai` (`N50`/`N90`/windowed GC), `SAM` summaries, indexed `BAM + .bai`, `GFA v1.0` graphs.
- **Intervals & Variants:** `BED` (with overlap-merged interval union length calculations), BGZF-indexed `VCF + .tbi`, `<*>` gVCF blocks, `g.HGVS` variants.
- **Expression & Single-Cell:** Gene count matrices + metadata CSV (`PyDESeq2`), sparse MatrixMarket `.mtx`/`.mtx.gz`, `.h5ad` (via local `anndata`/`h5py`).
- **Breeding, Pedigree & Phylogeny:** `MIAPPE` CSV / `BrAPI v2.1` JSON bundles, diploid dosage CSVs, phenotype trial CSVs, pedigree CSVs, Newick, PhyloXML, `HMMER --tblout`, evidence edge CSVs, and `Schema v4` (`genome.toml`/`genome.json`) manifests.

### Hard-Coded Resource & Input Ceilings

Every reader enforces upper limits before allocating buffers so corrupted or oversized inputs fail cleanly instead of exhausting workstation RAM:

| Reader / Kernel | Enforced Ceiling |
| --- | --- |
| **File import & `SHA-256` copy** | `2 GB` (`MAX_IMPORT_BYTES`), symlink & path-traversal rejection, Windows DOS reserved-name blocking |
| **Streaming FASTQ QC** | `25,000,000` records, `2,000,000,000` bases, `100,000` bytes max per line |
| **Genome browser & Variants** | `250 kb` browser window, `1 Mb` FASTA/VCF region, `10,000` contigs, `50,000` records |
| **Single-cell & RNA-seq** | `5,000 × 5,000` dense single-cell (`500` HVGs); `5,000,000` sparse CSR non-zero entries; `50,000` RNA-seq genes |
| **Breeding & Genotypes** | `32 MiB` / `50,000` rows per CSV or BrAPI JSON bundle; `64 MiB` / `10,000` samples × `50,000` markers |

### Independent Numerical Validation & Reproducibility

Every calculation fixes deterministic seeds where sampling is used (`SplitMix64` for `SYN-*` sandboxes and null controls; fixed PCA seed), hashes inputs/outputs with `SHA-256`, and records evidence in [docs/evidence/](docs/evidence/datasets.json):

| Engine / Workflow | Public Reference Dataset | Verified Result | Evidence |
| --- | --- | --- | --- |
| **Streaming FASTQ QC** | Galaxy D01 (`female_oral2.fastq-4143.gz`) | `812` reads, `240,352` bp, `44.43%` GC, `27.68` mean Phred | [galaxy-qc.json](docs/evidence/sprint-01/galaxy-qc.json) |
| **Genome Browser** | GIAB HG002 `chr20:10100001-10105000` | `2,138` reads, `61.854x` mean depth; exact match vs `samtools 1.13` | [browser_variants.rs](crates/workbench/tests/browser_variants.rs) |
| **ClinVar & GIAB Benchmark** | HG002 VCFs + ClinVar `chr20` (`2026-11-29`) | `13/633` exact ClinVar hits; SNV `F1 = 1.0000`, Indel `F1 = 0.9268` | [workflows_5_7.rs](crates/workbench/tests/workflows_5_7.rs) |
| **RNA-seq DE Analysis** | Bioconductor `pasilla` (`PyDESeq2 0.5.4`) | `14,599` genes → `1,113` DE (`padj < 0.05`) | [workflows_5_7.rs](crates/workbench/tests/workflows_5_7.rs) |
| **Advanced Genetics** | `fixtures/sprint08/` | Exact HWE & Mendelian ratios, `Silhouette 0.952`, GFA bubbles | [python-crosscheck.json](docs/evidence/sprint-08/python-crosscheck.json) |
| **Precision Breeding** | Mrode, Dryad Equus, Rice, CIMMYT Wheat (`6x`) | Henderson `A` delta `0.0`; GRM/GWAS/GBLUP `<= 2.13e-14`; `ploidy != 2` rejected | [python-crosscheck.json](docs/evidence/breeding/python-crosscheck.json) |
| **Predictive Breeding (`GP-PB`)** | Zenodo Apple (`4912025`), Mango (`24826295`), Soay (`5004228`), Rice (`21775417`), CQI (`1,338`) | Sandbox diff `0.0`; LOEO `model_rmse = 0.4203` vs `baseline_rmse = 0.7826` (`skill = 0.7116`); CQI `378` origins / `28` cultivars | [python-crosscheck.json](docs/evidence/pb/python-crosscheck.json) · [verification.md](docs/evidence/pb/verification.md) |
| **Grounded Bilingual AI** | `58` EN/ID cases over `KB-001`..`KB-050` (`OLLAMA_NO_CLOUD=1`) | `gemma4:e2b` **57/58 (98.28%)**, `qwen2.5-coder:3b` **55/58 (94.83%)**, `100%` citation validity | [ai-eval-58.json](docs/evidence/pb/ai-eval-58.json) |
| **Live WebView2 Smoke (`v0.2.1`)** | Packaged `GenomePlus.exe` (`28,444,160` B) across all 18 screens | All 18 screens, `269` acc / `114` trials / `11,915` obs roundtrip, live `hg002_chr20` DAG remount/cancel, `terminal_windows_spawned: 0`, `page_errors: []` | [native-smoke-v0.2.1.json](docs/evidence/ag10/native-smoke-v0.2.1.json) |

### Known Scientific Limitations

- **Diploid GRM Assumption:** VanRaden Method 1 dosage coding strictly requires `ploidy = 2`. Polyploid datasets (`4x`, `6x`, e.g., tetraploid coffee or hexaploid wheat) are blocked cleanly rather than mis-scaled.
- **No Causal Claim in Networks:** MicrobeTrace-style distance-filtered graphs display pairwise sequence/trait link proximity only; arrows or edges never claim epidemiological transmission or directionality.
- **No Synthetic-to-Real Mixing:** `SYN-*` neutral simulation cohorts cannot be entered into real pedigree `A`-matrices or breeding selection tables.
- **External CLI Availability:** If `bwa-mem3`, `DeepVariant`, `hmmsearch`, `PyDESeq2`, or `Ollama` are absent on the host, the UI marks those adapters `unavailable` with concrete prerequisites instead of generating placeholder outputs.

---

## 10. Database and Data Management

GenomePlus persists all project state in one local SQLite file configured with **Write-Ahead Logging (`WAL`)** and **FTS5 full-text search** via SeaORM (`2.0.4`). Inspecting [store.rs](crates/workbench/src/store.rs) and running `rea::inspect_sqlite_database` confirms **25 domain tables** plus the `knowledge_fts` FTS5 index, its 5 internal FTS5 shadow tables, `seaql_migrations`, and `sqlite_sequence` (**33 SQLite tables total** across migrations `m20261205_000001` through `m20261205_000009`).

### Database Entity-Relationship Diagram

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
    projects ||--o{ dataset_releases : "publishes"
    dataset_releases ||--o{ dataset_files : "locks"
    projects ||--o{ ortholog_groups : "prunes"
    ortholog_groups ||--o{ ortholog_members : "contains"
    projects ||--o{ graph_edges : "links"
    projects ||--o{ evidence_snapshots : "caches"
    projects ||--o{ workflow_checkpoints : "checkpoints"
    knowledge_entries ||--|| knowledge_fts : "indexes"
```

<details>
<summary><strong>Full migration and table inventory (migrations 000001–000009)</strong></summary>

- **`000001_workspace`:** `projects(id, name, created_at)`, `artifacts(id, project_id, name, sha256, bytes)`, `runs(id, project_id, artifact_id, state, created_at, finished_at, error, report_json)`.
- **`000002_full_workbench`:** `samples(..., notes, created_at)`, `references(..., accession, name, path, index_path, sha256, bytes, contig_manifest_json, created_at)`, `project_files(..., name, path, index_path, sha256, bytes, assembly_declared, metadata_json, created_at)`, `workflow_runs(..., workflow_version, params_json, progress_current, progress_total, stage_label, created_at, finished_at, error, result_json, logs_json)`, `chat_messages(..., role, content, evidence_json, model, digest, status, created_at)`, `audit_events(..., details_redacted)`, `knowledge_entries(..., title, text, source_url, review_status, source_checked_on, content_hash)` + `knowledge_fts(id UNINDEXED, topic, title, text)`.
- **`000003_breeding_expansion`:** `germplasm_accessions(..., name, origin, breeding_program, catalog_source, metadata_json, created_at)`, `breeding_trials(..., name, species, location, season, environment_label, altitude_m, temp_c, rainfall_mm, soil_type, design_type, miappe_json, created_at)`, `phenotype_observations(..., trial_code, environment_label, value, unit, replicate, observation_type, provenance_note, created_at)`, `pedigree_edges(..., species, sex, notes, created_at)`, `trait_evidence(..., assembly, locus, effect_summary, method, population, citation_url, limitations, created_at)`.
- **`000004_predictive_breeding`:** `pb_synthetic_scenarios(..., loci_count, expected_mean, expected_std, simulated_mean, simulated_std, summary_json, created_at)`, `pb_model_cards(..., species, cv_mode, sample_count, skill_score, bias, card_json, created_at)`, `domain_events(..., correlation_id, event_type, aggregate_id, payload_json, occurred_at)`.
- **`000005_ag1_dataset_hub`:** `dataset_releases(id, project_id, name, version, accession, source_uri, license, sha256, size_bytes, state, lock_json, created_at)`, `dataset_files(id, release_id, project_id, artifact_id, relative_path, sha256, size_bytes, cached_path, status, created_at)`.
- **`000006_ag6_comparative`:** `ortholog_groups(id, project_id, group_code, source_tree_sha256, source_fasta_sha256, min_occupancy, support_threshold, status, paralog_ambiguity_count, created_at)`, `ortholog_members(id, group_id, project_id, taxon, gene_id, sequence_sha256, bitscore, evalue, status, created_at)`.
- **`000007_ag7_networks`:** `graph_edges(id, project_id, graph_name, source_node, target_node, distance, evidence_id, relation, source_sha256, created_at)`.
- **`000008_ag8_mcp_evidence`:** `evidence_snapshots(id, project_id, source, query_key, content_json, content_hash, license, retrieved_at)`.
- **`000009_ag9_workflow_checkpoints`:** `workflow_checkpoints(id, project_id, dag_run_id, node_id, status, input_digest, output_json, output_digest, created_at)`.

</details>

### Local Storage, Backups & Sensitive Data Hygiene

- Imported FASTQ files are copied into local content-addressed storage (`data/<sha256>/`) and checked before execution so moving an external source file does not silently mutate history.
- Backups from **Settings** execute SQLite `VACUUM INTO` into a temporary file followed by atomic rename, producing a consistent single-file snapshot even while `WAL` is active.
- Keep raw human sequence files, proprietary breeding lines, local databases (`data/`, `output/`), and model caches out of version control (`.gitignore` excludes `data/`, `output/`, `.research_cache/`, and local harness drops).

---

## 11. Testing and Quality Assurance

Run the full local quality suite on Windows PowerShell after code or documentation changes:

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$env:NO_PROXY = "127.0.0.1,localhost"; $env:http_proxy = ""; $env:https_proxy = ""

# 1. Frontend types, production bundle & responsive Playwright E2E (320px..1920px, Light/Dark)
npm --prefix apps/desktop run typecheck
npm --prefix apps/desktop run build
npm --prefix apps/desktop run test:e2e
npm --prefix apps/desktop audit --omit=dev

# 2. Rust formatting, strict Clippy lint & offline test suite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline --locked -- -D warnings
cargo test --workspace --offline --locked
cargo test --doc --workspace --offline --locked

# 3. Real-dataset, WSL2 host probe & local Ollama tests (after provisioning fixtures)
python .\scripts\provision_pb_data.py
cargo test -p genomeplus-workbench --offline --locked --test process_lifecycle -- --ignored
cargo test -p genomeplus-workbench --offline --locked -- --ignored --skip isolated_ollama_answers_galaxy_qc
cargo test -p genomeplus-workbench --offline --locked -- --ignored isolated_ollama_answers_galaxy_qc

# 4. Dependency vulnerability audit (offline advisory database)
.\output\audit-tools\bin\cargo-audit.exe audit --no-fetch
```

- **Continuous Integration ([.github/workflows/ci.yml](.github/workflows/ci.yml)):** Runs on `windows-latest` with least-privilege `contents: read` permissions and commit-SHA-pinned actions, executing `npm run typecheck`, `build`, Playwright E2E, `cargo fmt --check`, `cargo clippy -- -D warnings`, and all Rust unit + fixture integration suites (including CI-portable `process_lifecycle` checks while skipping host-downloaded external dataset tests).
- **Latest Verified Baseline (`2026-12-07`):** **74** non-ignored Rust unit/integration tests across library + 16 integration suites + **5** `--ignored` real-data / WSL2 host / isolated Ollama tests (**0** doctest failures), **8/8** Playwright E2E tests, `cargo fmt` (`0` diffs), `clippy -D warnings` (`0` warnings), `cargo-audit` (`0` CVEs across 560 crates; 1 unmaintained advisory on transitive `chrono 0.4.45`), `npm audit --omit=dev` (`0` vulnerabilities), MSVC CFG binary audit (`guard_cf: enabled`, `exposed: 0` in [rea-audit.md](docs/evidence/security/rea-audit.md)), and live 18-screen WebView2 smoke (`terminal_windows_spawned: 0`, `page_errors: []` in [native-smoke-v0.2.1.json](docs/evidence/ag10/native-smoke-v0.2.1.json)).

---

## 12. Troubleshooting

- **Windows SmartScreen warns on `GenomePlus_0.2.1_x64-setup.exe`:** Current binaries do not carry an Authenticode certificate. Always verify `Get-FileHash .\GenomePlus_0.2.1_x64-setup.exe -Algorithm SHA256` against `SHA256SUMS.txt` before bypassing SmartScreen (`More info` → `Run anyway`).
- **App fails to open because WebView2 is missing:** Install the official Microsoft Edge WebView2 Evergreen Standalone Installer (x64) from Microsoft.
- **Ollama, Playwright, or WebView2 CDP fails behind an HTTP proxy:** Clear proxy environment variables for loopback addresses before running tests or connecting local AI:
  ```powershell
  $env:NO_PROXY = "127.0.0.1,localhost"; $env:http_proxy = ""; $env:https_proxy = ""
  ```
- **DAG `HG002 chr20 alignment and variant calling` reports missing WSL2 tools:** Ensure WSL2 `Ubuntu-22.04` is installed with `minimap2`, `samtools`, and `bcftools`, plus the GIAB HG002 reference/reads under local `data/`. Since `v0.2.1`, background probes invoke `%SystemRoot%\System32\wsl.exe` with `CREATE_NO_WINDOW`, preventing popup terminal floods and `0x800700e8` console pipe failures ([windows-process-lifecycle.md](docs/evidence/security/windows-process-lifecycle.md)).
- **`PyDESeq2` or `.h5ad` loader reports unavailable:** Install Python `3.12+` with `pydeseq2==0.5.4`, `pandas`, `numpy`, `scikit-learn`, `anndata`, and `h5py` in the active environment and verify it under **Settings**.
- **Research assistant refuses cloud models or times out:** GenomePlus enforces loopback-only (`127.0.0.1`/`localhost`) requests with `OLLAMA_NO_CLOUD=1`. Start `ollama serve` locally and pull a local model such as `gemma4:e2b` or `qwen2.5-coder:3b`.

---

## 13. Project Roadmap

### Completed & Verified on `main`

- **Core Genomics (`GP-01`–`GP-14`, `N01`–`N12`):** SQLite WAL+FTS5 store, streaming FASTQ QC, indexed Genome Browser, Variant Explorer + ClinVar, GIAB HG002 benchmark, `PyDESeq2` DE, Sprint 8 population/single-cell/pangenome modules, Bento UI, CFG binary hardening.
- **Precision & Predictive Breeding (`B0`–`B8`, `PB0`–`PB10`, B1 Exchange):** MIAPPE/BrAPI v2.1 roundtrip, VanRaden GRM, PCA/LD/GWAS, LOEO/Grouped K-Fold GBLUP Model Cards, Finlay–Wilkinson G×E, Henderson `A`-matrix, taxonomic/ploidy/origin guards, neutral `SYN-*` simulator, CQI/WCR coffee & crop QTL views, and `KB-001`..`KB-050`.
- **Advanced Genomics (`AG0`–`AG10`) & Live Runtime (`v0.2.0` / `v0.2.1`):** Dataset Hub (`Schema v4`), Sequence Engine, Variant Intelligence (`g.HGVS`/gVCF), Cohort Explorer, Sparse Single-Cell CSR, Comparative Genomics, Phylo/MicrobeTrace Networks, Scientific AI split-leakage & MCP cache, Typed DAG Workflow Studio with live attempt cancellation + WSL2 `hg002_chr20` pipeline + MultiQC exports, hidden Windows subprocess lifecycle (`CREATE_NO_WINDOW` / `JobGuard`), and CI-portable `process_lifecycle` checks.

### Remaining Optional / Future Gates

- Authenticode code signing for Windows installers and binaries.
- External clean-VM Windows installer and uninstall verification (`no_clean_vm`).
- Dedicated polyploid (`4x`, `6x`) allelic-ratio GRM statistical models (currently blocked cleanly when `ploidy != 2`).
- Optional host adapters (`bwa-mem3`, `DeepVariant`, `hmmsearch`) when external binaries are packaged/installed on user systems.

Detailed sprint tracking lives in [docs/SPRINT_STATE.md](docs/SPRINT_STATE.md), [docs/SPRINT_EXECUTION_LEDGER.md](docs/SPRINT_EXECUTION_LEDGER.md), and [docs/workstreams/GenomePlus_Advanced_Genomics/ROADMAP.md](docs/workstreams/GenomePlus_Advanced_Genomics/ROADMAP.md).

---

## 14. Contributing

1. Review [CONTRIBUTING.md](CONTRIBUTING.md), [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md), and [SECURITY.md](SECURITY.md) before modifying code.
2. Branch cleanly from `main` using descriptive names (`feat/...`, `fix/...`, `docs/...`) and commit using Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `chore:`).
3. Keep all changes local-first, bounded against large files, and backed by tests (failing test or reproduction first, minimal patch, green full verification suite).
4. Any change affecting scientific calculations must state the requirement ID, mathematical method, input `SHA-256` checksum, and an independent numerical cross-check (e.g., Python/SciPy or reference CLI output) without introducing fabricated data or copy-pasted GPL source code.
5. Run every check listed in [Section 11](#11-testing-and-quality-assurance) locally before opening a pull request.

---

## 15. License and Acknowledgments

- **Repository License Status:** An explicit top-level `LICENSE` file has **not yet been selected or committed** by the maintainer (`@Adrian463588`). Until a root `LICENSE` file is published, do not assume blanket open-source reuse rights beyond what is explicitly permitted by law and upstream component notices.
- **Third-Party Software & Clean-Room Notices:** See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for resolved dependency licenses (`MIT`, `Apache-2.0`, `BSD-3-Clause`), release `SBOM.json` references, and clean-room algorithmic isolation notes (zero GPL-3 source code is vendored or linked in `Cargo.lock` across `AGHmatrix`, `sommer`, `gpf`, `OwnGenome`, or `forester`).
- **Security & Citation:** Report vulnerabilities privately via GitHub Private Vulnerability Reporting ([SECURITY.md](SECURITY.md)). Cite the preview release via [CITATION.cff](CITATION.cff).
- **Dataset & Upstream Credits:** Validated with public open datasets and reference formats from Galaxy Training Network (`CC BY 4.0`), NIST GIAB HG002, NCBI ClinVar, Bioconductor `pasilla`, Broad IGV examples, Zenodo (`4912025`, `24826295`, `5004228`, `21775417`), CQI / WCR registries, `noodles`, `samtools`/`bcftools`, `PyDESeq2`, `AlphaSimR`, `BrAPI v2.1`, `MIAPPE`, `Ollama`, and `Tauri v2`.
- **Maintainer:** [@Adrian463588](https://github.com/Adrian463588)
