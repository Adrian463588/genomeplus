![GenomePlus repository banner](docs/assets/github-banner.png)

# GenomePlus

**Offline-first Windows x64 bioinformatics & predictive breeding research workstation** built with Rust (`Edition 2024`), Tauri v2, SeaORM/SQLite (WAL + FTS5), and React 19 + TypeScript.

[Download v0.2.1](#download-for-windows) · [Overview & Screenshots](#workbench-screens) · [Breeding Modules](#precision--predictive-breeding) · [CLI](#standalone-cli) · [Database ERD](#database-schema-erd) · [User Flow](#application-user-flow) · [Development](#getting-started) · [Evidence](#scientific-validation)

> [!WARNING]
> **Research use only.** GenomePlus is not a medical device and must not be used for clinical diagnosis, treatment guidance, or prescriptive mate ranking. Always verify release checksums (`SHA256SUMS.txt`) and downstream findings independently.

---

## At a Glance

| Pillar | What GenomePlus Provides |
| --- | --- |
| **Core Genomics** | Streaming Phred+33 FASTQ QC, indexed `FASTA`/`BAM`/`BED`/`VCF.gz` Genome Browser tracks, GRCh38 ClinVar joins, GIAB HG002 benchmarks, and local `PyDESeq2` RNA-seq DE analysis. |
| **Advanced Genomics (`AG0–AG10`)** | Offline CAS Dataset Hub (`Schema v4`), streaming FASTA N50/k-mers & SE FASTQ trimming, clean-room g.HGVS + gVCF inspector, unit-safe Cohort explorer, bounded CSR single-cell (`.mtx`/`.h5ad`), Orthosnap single-copy pruning & HMMER `tblout`, Newick/PhyloXML & MicrobeTrace non-causal networks, regulatory split leakage audit + offline MCP cache, and clean-room DAG checkpoints + MultiQC HTML/JSON/CSV. |
| **Precision & Predictive Breeding** | MIAPPE/BrAPI v2.1 roundtrip bundles, cross-species/ploidy/origin guards, unit-aligned parent comparison (`Missing` preserved, zero superiority scores), `AlphaSimR`-aligned neutral sandbox (`SYN-*`), diploid VanRaden GRM, PCA/LD/GWAS, LOEO GBLUP Model Cards, and Henderson $A$-matrix. |
| **Offline Persistence & Audits** | 25-domain-table (`33` total tables across migrations `000001`–`000009`) SeaORM SQLite WAL + FTS5 database with SHA-256 digests, immutable domain event logs, checkpoint recovery, formula-safe exports, and atomic `VACUUM INTO` backups. |
| **Citation-Checked Local AI** | Loopback-only (`127.0.0.1`) Ollama assistant with `OLLAMA_NO_CLOUD=1`, searching 50 bilingual (EN/ID) FTS5 methodology entries (`KB-001`..`KB-050`) and active metrics while blocking invented numbers or clinical/ranking advice. |

---

## Download for Windows

> [!NOTE]
> Runs strictly offline on **Windows 10 / Windows 11 (x64)** with Microsoft Edge WebView2 Runtime. `Ollama` (local AI explanations) and `PyDESeq2` (differential expression) are optional runtimes; all Rust bioinformatics & breeding engines run standalone.

| Release Artifact (`v0.2.1`) | Size (bytes) | SHA-256 Digest (`SHA256SUMS.txt`) |
| --- | --- | --- |
| [`GenomePlus_0.2.1_x64-setup.exe`](https://github.com/Adrian463588/genomeplus/releases/download/v0.2.1/GenomePlus_0.2.1_x64-setup.exe) (NSIS Installer) | `6,235,882` | `cdc871be84f95516ec87104e456fa8c7f2801f8eeaee02dcbe21fc671c86649b` |
| `GenomePlus.exe` (Hardened Standalone PE) | `28,444,160` | `f9b33663d1973db5af19b54d3d9843f53af455a0f1af19ed19607c08c14b1a19` |
| [`SBOM.json`](https://github.com/Adrian463588/genomeplus/releases/download/v0.2.1/SBOM.json) (CycloneDX 1.6, 430 components) | `213,695` | `acdbd6517f3b16d401fd39a793200a38fe8b18e02b1f21333cfcffb0fbacd5c2` |

- **Release page**: [GenomePlus v0.2.1](https://github.com/Adrian463588/genomeplus/releases/tag/v0.2.1) · [Checksums (`SHA256SUMS.txt`)](https://github.com/Adrian463588/genomeplus/releases/download/v0.2.1/SHA256SUMS.txt)
- **Signing notice**: Currently **unsigned** (no Authenticode certificate; Windows SmartScreen may warn until signed, and external clean-VM installer testing has not yet been run). Verify before running:

```powershell
Get-FileHash .\GenomePlus_0.2.1_x64-setup.exe -Algorithm SHA256
```

- **Optional runtimes**: Local Ollama (`OLLAMA_NO_CLOUD=1` on `http://127.0.0.1:11434`) and local Python with `pydeseq2==0.5.4`, `pandas`, `numpy`, `scikit-learn`.

---

## Workbench Screens

All screenshots below were captured directly from the live packaged Windows executable (`GenomePlus.exe`) via WebView2 CDP (`scripts/native_smoke.py`) on public reference datasets at `1280×800`.

### Highlights

**Overview & Project Workspace** — Searchable project switcher, onboarding (`New project` / `Load offline demo project`), `Ctrl+K` quick palette, Bento counts, and recent job history:

![Overview screen](docs/screenshots/overview.png)

**Unified Genome Browser** — Single-row coordinate toolbar (`Reference | region | Go | < − + >`), shared genomic ruler across stacked `Reference GC (FASTA)`, `Read coverage (BAM)`, `Intervals (BED)`, and clickable lollipop `Variants (VCF)` tracks:

![Genome browser screen](docs/screenshots/genome-browser.png)

### Feature Summary Across All 18 Screens

| Group / Screen | Core Capabilities |
| --- | --- |
| **1. Data · Overview** | Project lifecycle (create/rename/delete/switch), offline demo provisioning, quick navigation across all modules, Bento metrics, recent analysis ledger. |
| **2. Data · Samples & files** | Sample CRUD, GRCh38 `FASTA + .fai` check, SHA-256 import across all core & AG5–AG8 formats (`VCF`, `BAM`, `BED`, `SAM`, `.mtx`, `.h5ad`, `newick`, `phyloxml`, `hmmer_tblout`, `network_csv`, `regulatory_tsv`, `GFA`). |
| **3. Data · Dataset Hub** | Offline CAS SHA-256 staging (`genome.toml` / `.json` Schema v4), URL credential/signature redaction, DOS/traversal blocking, deterministic `genome.lock.json` export. |
| **4. Analyze · Quality control** | Streaming Phred+33 FASTQ QC (`D01`: `812` reads, `44.43%` GC, `27.68` mean Phred), cancellation, per-base plots & exports. |
| **5. Analyze · Sequence engine** | Streaming FASTA `N50`/`L50`/`N90`/`L90` & dual GC denominators, canonical k-mer counter, BioKIT-aligned SE FASTQ trimming, index check & `bwa-mem3` gate. |
| **6. Analyze · Genome browser** | Aligned `FASTA`/`BAM`/`BED`/`VCF` tracks, overlap-merged union BED coverage, `Add track` picker, collapsible `Details`. |
| **7. Analyze · Variants** | Indexed BGZF `VCF.gz + .tbi` filtering, `REF` check, ClinVar joins (`13/633`), clean-room g.HGVS parser/3' normalizer, DeepVariant registry & `<*>` gVCF inspector. |
| **8. Research · Gene expression** | Design validation (`~ layout + condition`), `PyDESeq2 0.5.4` runner (`1,113` DE genes on `pasilla`), PCA/Volcano/Heatmap + sparse CSR `.mtx`/`.h5ad` QC & clustering. |
| **9. Research · Advanced genetics** | Progressive tabs for Mendelian crosses, multi-sample VCF HWE exact tests, CP10K + 2D PCA single-cell clustering (`0.952`), GFA v1.0 graphs. |
| **10. Research · Precision breeding** | Lazily loaded 6-tab computational genomics, BrAPI exchange (`269` acc / `114` trials), taxonomic guard, `SYN-*` sandbox, GBLUP Model Card & Henderson $A$-matrix. |
| **11. Research · Cohort explorer** | Unit-separated cohort trait queries, NA/missingness preservation, DFS pedigree cycle/ploidy audit (`72` edges, `ACYCLIC`), trio VCF Mendelian classification. |
| **12. Research · Comparative genomics** | `R12 orthosnap` single-copy subgroup pruning with paralog ambiguity flagging & `R13 orthofisher` HMMER `--tblout` import with SHA-256 sequence provenance. |
| **13. Research · Evolution & networks** | Clean-room Newick↔PhyloXML tree explorer (keyboard arrow navigation), distance-filtered evidence networks, and explicit non-causal transmission disclaimers. |
| **14. Research · Scientific AI** | Held-out chromosome/group split evaluator with `E_SPLIT_LEAKAGE` audit & null control, plus offline-first plant MCP snapshot cache (`E_EGRESS_DISABLED`) + prompt sanitizer. |
| **15. Workflows · Workflows** | GIAB HG002 benchmarks (`F1 = 1.0000` SNV / `0.9268` Indel), job queue, and clean-room Typed DAG Workflow Studio with FASTQ QC & HG002 chr20 templates, live `Cancel workflow`, remount recovery & commit-only BAM/VCF publishing. |
| **16. Workflows · Reports** | Unified export ledger across QC and workflows plus Unified MultiQC HTML/JSON/CSV checkpoint report synthesizer. |
| **17. Assistant · Research assistant** | Local Ollama (`127.0.0.1`, `OLLAMA_NO_CLOUD=1`) grounded in 50 FTS5 KB notes (`KB-001`..`KB-050`) + verified run facts with refusal & citation guards. |
| **18. Utilities · Settings** | `System`/`Light`/`Dark` themes, SQLite WAL/FTS5 info + atomic `VACUUM INTO` backup, local runtime probe, redacted audit log. |

<details>
<summary><strong>Browse all additional desktop screenshots (17 more live views)</strong></summary>

#### Dataset Hub (`Data` — Schema v4 CAS & Lockfile)
![Dataset Hub screen](docs/screenshots/dataset-hub.png)

#### Sequence engine (`Analyze` — FASTA N50, k-mers & bwa-mem3 gate)
![Sequence engine screen](docs/screenshots/seq-engine.png)

#### Cohort explorer (`Research` — Unit-safe traits & Pedigree audit)
![Cohort explorer screen](docs/screenshots/cohort-explorer.png)

#### Comparative genomics (`Research` — Orthosnap & HMMER gate)
![Comparative genomics screen](docs/screenshots/comparative.png)

#### Evolution & networks (`Research` — Newick/PhyloXML & Non-Causal Network)
![Evolution and networks screen](docs/screenshots/evo-networks.png)

#### Scientific AI (`Research` — Leakage audit & Offline Plant MCP cache)
![Scientific AI screen](docs/screenshots/sci-ai.png)

#### Precision breeding (`Quantitative genetics` — VanRaden GRM)
![Precision breeding screen](docs/screenshots/precision-breeding.png)

#### Samples & files
![Samples and files screen](docs/screenshots/samples-files.png)

#### Quality control
![Quality control screen](docs/screenshots/quality-control.png)

#### Variants & ClinVar
![Variants screen](docs/screenshots/variants.png)

#### Gene expression (`PyDESeq2` & Sparse CSR)
![Gene expression screen](docs/screenshots/gene-expression.png)

#### Advanced genetics
![Advanced genetics screen](docs/screenshots/advanced-genetics.png)

#### Workflows (GIAB HG002 + Typed DAG Runtime & Checkpoints)
![Workflows screen](docs/screenshots/workflows.png)

Select a **Workflow template** (`FASTQ QC and summary` or `HG002 chr20 alignment and variant calling`) and choose **Execute / Resume DAG**. Active runs expose attempt-scoped **Cancel workflow** controls (preserving completed checkpoints and restoring active state if you switch views and return), while completed HG002 runs publish aligned BAM, called VCF, and indexes only when the full attempt commits. **Advanced DAG specification** continues to accept custom typed DAG JSON.

#### Reports (Unified Exports + MultiQC Synthesizer)
![Reports screen](docs/screenshots/reports.png)

#### Research assistant (Local Ollama)
![Research assistant screen](docs/screenshots/research-assistant.png)

#### Settings
![Settings screen](docs/screenshots/settings.png)

</details>

---

## Precision & Predictive Breeding

Implemented in pure Rust ([breeding.rs](crates/workbench/src/breeding.rs), [quantgen.rs](crates/workbench/src/quantgen.rs), [pb.rs](crates/workbench/src/pb.rs), [breeding_exchange.rs](crates/workbench/src/workspace/breeding_exchange.rs), [predictive_breeding.rs](crates/workbench/src/workspace/predictive_breeding.rs)) and rendered cleanly across six inner tabs in [breeding.tsx](apps/desktop/src/breeding.tsx):

![Parent comparison and neutral inheritance sandbox](docs/screenshots/pb-sandbox.png)

| Inner Tab | Capabilities & Explicit Scientific Safeguards |
| --- | --- |
| **Germplasm & trials** | MIAPPE CSV & BrAPI v2.1 registry (`269` accessions, `114` trials, `11,915` deduplicated observations in demo); idempotent JSON bundle export/import roundtrip up to `32 MiB` / `50,000` records ([spec](specs/breeding-bundle-roundtrip.md)). |
| **Parent compare & sandbox** | Blocks cross-species crosses (`Bos taurus × Ovis aries`), ploidy mismatches (`4x × 2x`), and ambiguous geographic/shorthand names without cultivars (`Kintamani`, `Gayo`, `IRC45`, `140X`); aligns observed parent traits strictly by `(trait_name, unit)` with `Missing` preserved and zero composite rankings; runs clean-room `AlphaSimR`-aligned `SplitMix64` Mendelian simulations over 1–20 fictional `SYN-LOC-*` loci (`SYN-*` IDs kept disjoint). |
| **Quantitative genetics** | Bounded dosage QC & 2-bit/`i8`/`f64` memory sizing, VanRaden (2008) Method 1 GRM (rejecting `ploidy != 2`), cyclic Jacobi PCA, pairwise LD $r^2$, and OLS GWAS with PC covariates + BH FDR + $\lambda_{\text{GC}}$. |
| **Prediction & G×E** | Leakage-free Grouped K-Fold & LOEO GBLUP CV, Finlay-Wilkinson G×E environment stability, and **Retrospective Model Cards** benchmarking GBLUP against fold-wise training-mean naive baselines (RMSE/MAE, skill score, mean bias, OLS calibration slope, empirical 90% coverage). |
| **Coffee & crops** | Coffee Quality Institute (`1,338` cupping records) separation of geographic origin (`378`) vs registered cultivar (`28`) with explicit missing-altitude (`229`) and missing-processing flags; `117` World Coffee Research (`4x`/`2x`) cultivars; curated Rice/Wheat/Coffee/Apple/Mango/Sheep/Cattle QTL registry. |
| **Livestock pedigree** | Acyclic pedigree verification rejecting `SYN-*` IDs, topological generation timeline (`F0` founders → `F1` → `F2`), Henderson (1976) tabular $A$-matrix & Wright inbreeding $F$, plus immutable SQLite `domain_events`. |

---

## Architecture & Bounded Guardrails

```text
GenomePlus/
├── crates/workbench/            # Pure-Rust engines, SeaORM SQLite WAL+FTS5, CLI binary
│   ├── src/                     # qc, browser, variants, annotation, benchmark, rnaseq, genetics,
│   │                            # single_cell, pangenome, breeding, quantgen, pb, assistant, store,
│   │                            # dataset_hub, seq_engine, hgvs, deepvariant, cohort_query, sc_sparse,
│   │                            # comparative, phylo, network, regulatory, mcp_cache, dag_workflow, process_util
│   ├── src/workspace/           # project, breeding_exchange, predictive_breeding & AG1-AG9 stores + dag_hg002
│   ├── data/knowledge_base.json # 50 EN/ID FTS5 methodology entries (KB-001..KB-050)
│   └── tests/                   # Unit & integration suites (qc, breeding, predictive_breeding, process_lifecycle, ag1..ag9)
├── apps/desktop/                # React 19 + TypeScript 5.9 + Vite 7 UI & Playwright tests
│   └── src-tauri/               # Tauri v2 IPC, strict CSP ('default-src none'), NSIS bundle
├── fixtures/                    # Checked-in compact verification fixtures
├── design/                      # FigCraft specs (workbench, breeding-bundle, predictive-breeding, workflow-runtime, github-banner)
├── specs/ & docs/adr/           # Formal specs & Architecture Decision Records (ADR-001..ADR-003)
├── docs/evidence/               # Python oracles, AI evals, REA binary/DB audits, live smoke logs
└── scripts/                     # Dataset provisioners, differential cross-checks, HG002 DAG worker & WebView2 smoke
```

See [ADR-001](docs/adr/ADR-001-breeding-expansion-architecture.md), [ADR-002](docs/adr/ADR-002-predictive-breeding-architecture.md), and [ADR-003](docs/adr/ADR-003-advanced-genomics-architecture.md).

<details>
<summary><strong>Technology stack & enforced safety limits (Rust, Tauri, SQLite, UI)</strong></summary>

| Layer | Technologies (`Cargo.toml`, `package.json`, `tauri.conf.json`) |
| --- | --- |
| Desktop shell | Tauri v2 (`org.genomeplus.workbench`), locked CSP (`default-src 'none'; connect-src ipc: http://ipc.localhost`), native pickers |
| Computational core | Rust (`Edition 2024`), `noodles 0.120` (`bgzf`, `core`, `tabix`, `vcf`), `flate2`, `sha2` |
| Persistence | SQLite WAL + FTS5 via `sea-orm 2.0.4` & `sea-orm-migration` (`25` domain / `33` total tables across `000001`–`000009`) |
| Frontend UI | React `19.0.0`, TypeScript `~5.9.0`, Vite `7.x`, Pastel Scientific Bento theme |
| Verification | `cargo test`, `clippy`, `cargo-audit`, Playwright `1.56`, Python NumPy/SciPy oracles, `rea` |

| Reader / Kernel | Hard Coded Ceiling |
| --- | --- |
| File import & SHA-256 guard | `2 GB` (`MAX_IMPORT_BYTES`), symlink & path-traversal rejection |
| Streaming FASTQ QC | `25,000,000` records, `2,000,000,000` bases, `100,000` B line max |
| Genome browser & variants | `250 kb` browser window, `1 Mb` FASTA/VCF region, `10,000` contigs, `50,000` records |
| Single-cell & RNA-seq | `5,000 × 5,000` single-cell matrix (`500` HVGs); `50,000` RNA-seq genes |
| Breeding CSV, BrAPI JSON & genotypes | `32 MiB` / `50,000` rows per CSV/JSON; `64 MiB` / `10,000` samples × `50,000` markers |

</details>

---

## Standalone CLI

Headless verification engines are exposed via `genomeplus-workbench` ([crates/workbench/src/main.rs](crates/workbench/src/main.rs)):

```powershell
genomeplus-workbench qc .\data\D01\female_oral2.fastq-4143.gz
genomeplus-workbench variants .\calls.vcf.gz .\calls.vcf.gz.tbi "chr20:10100001-10105000"
genomeplus-workbench ask http://127.0.0.1:11435 gemma4:e2b "What GC fraction was observed?" .\qc.json
genomeplus-workbench breeding-check grm .\fixtures\breeding\diploid_genotypes.csv 2 0.05
genomeplus-workbench breeding-check gblup .\fixtures\breeding\diploid_genotypes.csv 2 .\fixtures\breeding\diploid_phenotypes.csv grain_yield_std loeo 3 1.0 0.05
genomeplus-workbench breeding-check pedigree .\fixtures\breeding\mrode_pedigree.csv
genomeplus-workbench pb-check sandbox 42 2000 0.25
genomeplus-workbench pb-check model-card .\fixtures\breeding\diploid_genotypes.csv .\fixtures\breeding\diploid_phenotypes.csv grain_yield_std loeo
genomeplus-workbench pb-check timeline .\fixtures\breeding\mrode_pedigree.csv
genomeplus-workbench pb-check coffee-origin .\data\breeding\coffee_cqi_trials.csv
genomeplus-workbench dataset-check verify-manifest <manifest.json>
genomeplus-workbench seq-engine fasta-metrics <assembly.fna> 500
genomeplus-workbench hgvs-check inspect "NG_029146.1:g.6494delG"
genomeplus-workbench comparative-check orthosnap <treefile> <fasta> "&"
genomeplus-workbench evo-check tree <tol_156.xml>
genomeplus-workbench sci-ai-check mcp-offline
genomeplus-workbench dag-check run-demo
```

---

## Database Schema (ERD)

Derived directly from all 9 SeaORM migrations (`m20261205_000001..000009`) in [store.rs](crates/workbench/src/store.rs) and independently confirmed via `rea::inspect_sqlite_database` (**25 domain tables**, **33 tables total** incl. `knowledge_fts` shadow tables and `seaql_migrations`):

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

    projects { int id PK
        text name }
    artifacts { int id PK
        int project_id FK
        text sha256
        int bytes }
    runs { int id PK
        int project_id FK
        int artifact_id FK
        text state }
    samples { int id PK
        int project_id FK
        text label
        text organism }
    references { int id PK
        int project_id FK
        text assembly
        text sha256 }
    project_files { int id PK
        int project_id FK
        int sample_id FK
        int reference_id FK
        text kind }
    workflow_runs { int id PK
        int project_id FK
        text workflow_kind
        text state }
    chat_messages { int id PK
        int project_id FK
        int run_id
        text status }
    audit_events { int id PK
        int project_id FK
        text event_type
        int occurred_at }
    knowledge_entries { text id PK
        text topic
        text content_hash }
    knowledge_fts { text id
        text title
        text text }
    germplasm_accessions { int id PK
        int project_id FK
        text accession_code
        text species
        int ploidy }
    breeding_trials { int id PK
        int project_id FK
        text trial_code
        text environment_label }
    phenotype_observations { int id PK
        int project_id FK
        int trial_id FK
        text accession_code
        text trait_name
        text unit
        text observation_type }
    pedigree_edges { int id PK
        int project_id FK
        text child_code
        text sire_code
        text dam_code }
    trait_evidence { int id PK
        int project_id FK
        text species
        text gene_or_qtl
        text trait_name }
    pb_synthetic_scenarios { int id PK
        int project_id FK
        text scenario_code
        int seed
        int offspring_count }
    pb_model_cards { int id PK
        int project_id FK
        text trait_name
        text baseline_rmse
        text model_rmse
        text coverage_90 }
    domain_events { int id PK
        int project_id FK
        text correlation_id
        text event_type
        text aggregate_id }
```

<details>
<summary><strong>Full migration column inventory (migrations 000001–000009)</strong></summary>

- `000001_workspace`: `projects(id, name, created_at)`, `artifacts(id, project_id, name, sha256, bytes)`, `runs(id, project_id, artifact_id, state, created_at, finished_at, error, report_json)`.
- `000002_full_workbench`: `samples(..., notes, created_at)`, `references(..., accession, name, path, index_path, sha256, bytes, contig_manifest_json, created_at)`, `project_files(..., name, path, index_path, sha256, bytes, assembly_declared, metadata_json, created_at)`, `workflow_runs(..., workflow_version, params_json, progress_current, progress_total, stage_label, created_at, finished_at, error, result_json, logs_json)`, `chat_messages(..., role, content, evidence_json, model, digest, status, created_at)`, `audit_events(..., details_redacted)`, `knowledge_entries(..., title, text, source_url, review_status, source_checked_on, content_hash)` + `knowledge_fts(id UNINDEXED, topic, title, text)`.
- `000003_breeding_expansion`: `germplasm_accessions(..., name, origin, breeding_program, catalog_source, metadata_json, created_at)`, `breeding_trials(..., name, species, location, season, environment_label, altitude_m, temp_c, rainfall_mm, soil_type, design_type, miappe_json, created_at)`, `phenotype_observations(..., trial_code, environment_label, value, unit, replicate, observation_type, provenance_note, created_at)`, `pedigree_edges(..., species, sex, notes, created_at)`, `trait_evidence(..., assembly, locus, effect_summary, method, population, citation_url, limitations, created_at)`.
- `000004_predictive_breeding`: `pb_synthetic_scenarios(..., loci_count, expected_mean, expected_std, simulated_mean, simulated_std, summary_json, created_at)`, `pb_model_cards(..., species, cv_mode, sample_count, skill_score, bias, card_json, created_at)`, `domain_events(..., correlation_id, event_type, aggregate_id, payload_json, occurred_at)`.
- `000005_ag1_dataset_hub`: `dataset_releases(id, project_id, name, version, accession, source_uri, license, sha256, size_bytes, state, lock_json, created_at)`, `dataset_files(id, release_id, project_id, artifact_id, relative_path, sha256, size_bytes, cached_path, status, created_at)`.
- `000006_ag6_comparative`: `ortholog_groups(id, project_id, group_code, source_tree_sha256, source_fasta_sha256, min_occupancy, support_threshold, status, paralog_ambiguity_count, created_at)`, `ortholog_members(id, group_id, project_id, taxon, gene_id, sequence_sha256, bitscore, evalue, status, created_at)`.
- `000007_ag7_networks`: `graph_edges(id, project_id, graph_name, source_node, target_node, distance, evidence_id, relation, source_sha256, created_at)`.
- `000008_ag8_mcp_evidence`: `evidence_snapshots(id, project_id, source, query_key, content_json, content_hash, license, retrieved_at)`.
- `000009_ag9_workflow_checkpoints`: `workflow_checkpoints(id, project_id, dag_run_id, node_id, status, input_digest, output_json, output_digest, created_at)`.

</details>

---

## Application User Flow

Derived directly from [main.tsx](apps/desktop/src/main.tsx), [breeding.tsx](apps/desktop/src/breeding.tsx), and workspace guards across all 18 screens (`Data`, `Analyze`, `Research`, `Workflows`, and `Utilities`):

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
        Workflows["Workflows: GIAB HG002 benchmark + Typed DAG checkpoints (No Docker)"]
        Reports["Reports: QC/WF exports + Unified MultiQC HTML/JSON/CSV"]
        Assistant["Research assistant: 127.0.0.1 OLLAMA_NO_CLOUD=1 + FTS5 KB (50)"]
        Settings["Settings: Theme, VACUUM INTO backup, tool probe, audit log"]
    end

    Overview --> Workflows --> Reports
    QC -->|"Complete"| Reports
    Overview --> Assistant
    Overview --> Settings
```

---

## Getting Started

Prerequisites on Windows x64: Rust (`1.94+`, verified on `1.100.0`, [rust-toolchain.toml](rust-toolchain.toml)), Node.js `24` ([.node-version](.node-version)), Visual Studio C++ Build Tools + NSIS, and optional Python `3.12` + `pydeseq2==0.5.4`.

```powershell
# 1. Frontend typecheck, production build & Playwright responsive/theme tests
cd apps/desktop
npm ci
npm run typecheck
npm run build
npm run test:e2e
cd ..\..

# 2. Rust format, strict Clippy & offline workspace tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline --locked -- -D warnings
cargo test --workspace --offline --locked

# 3. Optional real-dataset & isolated local Ollama tests
python .\scripts\provision_pb_data.py
cargo test -p genomeplus-workbench --offline --locked -- --ignored --skip isolated_ollama_answers_galaxy_qc
cargo test -p genomeplus-workbench --offline --locked -- --ignored isolated_ollama_answers_galaxy_qc

# 4. Build hardened Windows x64 EXE & NSIS installer
$env:RUSTFLAGS = "-C control-flow-guard -C link-arg=/DEBUG:NONE"
npm --prefix apps/desktop run tauri -- build -- --offline --locked
```

> [!TIP]
> Behind an HTTP proxy on Windows, unset proxy variables before loopback Ollama, Playwright, or WebView2 CDP checks:
> `$env:NO_PROXY = "127.0.0.1,localhost"; $env:http_proxy = ""; $env:https_proxy = ""`

---

## Scientific Validation

| Engine / Workflow | Public Reference Dataset | Key Verified Result | Evidence |
| --- | --- | --- | --- |
| Streaming FASTQ QC | Galaxy D01 (`female_oral2.fastq-4143.gz`) | `812` reads, `240,352` bp, `44.43%` GC, `27.68` mean Phred | [galaxy-qc.json](docs/evidence/sprint-01/galaxy-qc.json) |
| Genome Browser | GIAB HG002 `chr20:10100001-10105000` | `2,138` reads, `61.854x` mean depth; exact match vs `samtools 1.13` | [browser_variants.rs](crates/workbench/tests/browser_variants.rs) |
| ClinVar & GIAB Benchmark | HG002 VCFs + ClinVar `chr20` (`2026-11-29`) | `13/633` exact ClinVar hits; SNV `F1 = 1.0000`, Indel `F1 = 0.9268` | [workflows_5_7.rs](crates/workbench/tests/workflows_5_7.rs) |
| RNA-seq DE Analysis | Bioconductor `pasilla` (`PyDESeq2 0.5.4`) | `14,599` genes -> `1,113` DE (`padj < 0.05`); R DESeq2 optional | [workflows_5_7.rs](crates/workbench/tests/workflows_5_7.rs) |
| Advanced Genetics | `fixtures/sprint08/` | Exact HWE & Mendelian ratios, `Silhouette 0.952`, GFA bubbles | [python-crosscheck.json](docs/evidence/sprint-08/python-crosscheck.json) |
| Precision Breeding | Mrode, Dryad Equus, Rice, CIMMYT Wheat (`6x`) | Henderson $A$ delta `0.0`; GRM/GWAS/GBLUP `<= 2.13e-14`; `ploidy != 2` block | [python-crosscheck.json](docs/evidence/breeding/python-crosscheck.json) |
| Predictive Breeding (`GP-PB`) | Zenodo Apple (`4912025`), Mango (`24826295`), Soay Sheep (`5004228`), Rice (`21775417`), CQI (`1,338`) | Sandbox diff `0.0`, Model Card LOEO `model_rmse=0.4203` vs `baseline_rmse=0.7826` (`skill=0.7116`), Soay `F0..F2`, CQI `378` origins / `28` cultivars | [python-crosscheck.json](docs/evidence/pb/python-crosscheck.json) · [verification.md](docs/evidence/pb/verification.md) |
| Grounded Bilingual AI (`58` cases) | `KB-001`..`KB-050` (`OLLAMA_NO_CLOUD=1`) | `gemma4:e2b` **57/58 (98.28%)**, `qwen2.5-coder:3b` **55/58 (94.83%)**, **100%** valid citations | [ai-eval-58.json](docs/evidence/pb/ai-eval-58.json) |
| Live Packaged WebView2 Smoke (`v0.2.1`) | `GenomePlus.exe` (`28,444,160` B) across all 18 screens | All 18 menus, BrAPI (`269` acc / `114` trials / `11,915` obs), `SYN-*` sandbox, Dataset Hub, Sequence engine, Cohort explorer, Comparative, Evo networks, SciAI MCP, DAG + live `hg002_chr20` remount/cancel + MultiQC, isolated Ollama (`127.0.0.1:11435`), `320–1920 px`, `terminal_windows_spawned: 0`, `page_errors: []` | [native-smoke-v0.2.1.json](docs/evidence/ag10/native-smoke-v0.2.1.json) |
| Advanced Genomics & Process Lifecycle (`v0.2.1`) | `R01–R14`, `tol_156.xml`, `OG0000005`, *S. cerevisiae* R64, HG002 chr20 (`WSL2`) | **74/74** Rust unit/integration (incl. `process_lifecycle` 3/3) + **4/4** ignored real-dataset/HG002/Ollama + **8/8** Playwright PASS; CFG hardened MSVC binaries verified via `rea` (`guard_cf: enabled`, `exposed: 0`) | [ag9/verification.md](docs/evidence/ag9/verification.md) · [windows-process-lifecycle.md](docs/evidence/security/windows-process-lifecycle.md) |

<details>
<summary><strong>Governance, dataset manifests & upstream references</strong></summary>

- **State & Reports**: [docs/SPRINT_STATE.md](docs/SPRINT_STATE.md) · [docs/agentic/STATE.md](docs/agentic/STATE.md) · [FINAL_IMPLEMENTATION_REPORT.md](FINAL_IMPLEMENTATION_REPORT.md)
- **Specs & Manifests**: [breeding-bundle-roundtrip.md](specs/breeding-bundle-roundtrip.md) · [sprint-08-advanced-genetics.md](specs/sprint-08-advanced-genetics.md) · [GP-RFC-013-BREEDING.md](docs/rfc/GP-RFC-013-BREEDING.md) · [datasets.json](docs/evidence/datasets.json) · [pb/datasets.json](docs/evidence/pb/datasets.json) · [pb/reference-ingestion.md](docs/evidence/pb/reference-ingestion.md)
- **Upstream References**: [samtools/hts-specs](https://samtools.github.io/hts-specs/), [igvteam/igv.js](https://github.com/igvteam/igv.js), [GMOD/jbrowse-components](https://github.com/GMOD/jbrowse-components), [zaeleus/noodles](https://github.com/zaeleus/noodles), [NIST GIAB](https://www.nist.gov/programs-projects/genome-bottle), [Bioconductor pasilla](https://bioconductor.org/packages/release/data/experiment/html/pasilla.html), [thelovelab/DESeq2](https://github.com/thelovelab/DESeq2), [gaynorr/AlphaSimR](https://github.com/gaynorr/AlphaSimR), [BrAPI v2.1](https://brapi.org/), [MIAPPE](https://www.miappe.org/), [Ollama API](https://docs.ollama.com/api), and [Tauri v2](https://v2.tauri.app/).

</details>

---

## Security, Licensing & Maintainer

- **PE Binary & DB Hardening (`rea`)**: ASLR (`DYNAMIC_BASE`, `HIGH_ENTROPY_VA`), `NX_COMPAT`, Control Flow Guard (`guard_cf: enabled`, `cfg_instrumented`), stripped CodeView PDB paths (`/DEBUG:NONE`), `0` debug/map companions (`audit_release_exposure exposed: 0`), `GenomePlus.exe` (`v0.2.1`) SHA-256 `f9b33663d1973db5af19b54d3d9843f53af455a0f1af19ed19607c08c14b1a19`, `CREATE_NO_WINDOW` subprocess lifecycle ([windows-process-lifecycle.md](docs/evidence/security/windows-process-lifecycle.md)), and verified `25` domain tables (`33` total tables across `000001..000009`). See [rea-audit.md](docs/evidence/security/rea-audit.md).
- **App & Supply-Chain Security**: CSP `default-src 'none'`, empty UI permissions outside scoped IPC, symlink/traversal guards, CSV formula neutralization, `cargo-audit --no-fetch` with `0` vulnerabilities (1 transitive `chrono` unmaintained advisory), and single minimal CI workflow ([.github/workflows/ci.yml](.github/workflows/ci.yml)). See [SECURITY.md](SECURITY.md) & [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- **Licensing**: Explicit repository `LICENSE` pending maintainer selection; third-party notices and clean-room algorithmic notes (`AlphaSimR` MIT; `AGHmatrix`/`sommer` specification-only notes) are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- **Maintainer**: [@Adrian463588](https://github.com/Adrian463588) · [CITATION.cff](CITATION.cff) · [CONTRIBUTING.md](CONTRIBUTING.md)
