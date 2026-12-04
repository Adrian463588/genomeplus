# GenomePlus

GenomePlus is a local Windows research workbench for FASTQ quality control and indexed VCF inspection. Research use only.

## Use the workstation

1. Open GenomePlus and create a project.
2. Import a four-line FASTQ or gzip-compressed FASTQ file. Run QC and inspect the chart, read lengths and input checksum.
3. Export the completed run as JSON, CSV or HTML. Projects and QC history use a local SQLite workspace.
4. Open **Variants** to select a BGZF VCF and its matching `.tbi` file. Query a one-based inclusive interval. The tab shows source calls and retains selected files for the current session.
5. To use **Research assistant**, enable Ollama local-only mode and run the local service at `127.0.0.1:11434`. Select an installed GGUF model. The model selects references from the QC summary and methods notes. The application displays the underlying evidence.

The workstation supports Phred+33. GC excludes ambiguous bases. An ambiguous-only file has an undefined GC fraction. This version checks structural FASTQ validity, preserves original compressed bytes and records the source SHA-256.

## Referenced datasets

The [provisioning manifest](docs/evidence/datasets.json) records source URLs, sizes and checksums. Raw data is stored outside Git under `data/`.

- D01 Galaxy FASTQE. Import `data/D01/female_oral2.fastq-4143.gz` for the QC example.
- D07 IGV S4. Open the VCF/index pair and query `chr6:151944357-151944400`.
- D05 Pasilla. Use the standalone script with PyDESeq2 0.5.4. It reads the supplied count matrix and sample design and creates CSV data and PNG plots.
- D02 and D03 HG002. Run `scripts/hg002_region.sh` in WSL with SAMtools 1.13, BCFtools 1.13, Minimap2 2.24 and Python 3. Pass the four provisioned inputs listed in the script usage and a new output directory. The script uses network access for indexed provisioning and writes a regional benchmark.
- D04 ClinVar. Run `scripts/clinvar_region.py` with the HG002 callset, the regional ClinVar snapshot, the benchmark summary and an output JSON path.

```powershell
python scripts/pasilla.py data/D05/pasilla_gene_counts.tsv.gz data/D05/pasilla_sample_annotation.csv output/pasilla-run
```

## Build and verify

Use Windows x64 with MSVC build tools, Rust 1.94 or later, Node.js 24 and a locally installed WebView2 runtime. Local verification used Rust 1.100.0.

```powershell
npm --prefix apps/desktop ci
cargo test --workspace
npm --prefix apps/desktop run build
npm --prefix apps/desktop run test:e2e
npm --prefix apps/desktop run tauri build -- --bundles nsis
```

- [Implementation plan](IMPLEMENTATION_PLAN.md)
- [Implementation report](FINAL_IMPLEMENTATION_REPORT.md)
- [Original harness](GenomePlus_Harness/GenomePlus_Harness/README.md)

Tauri runs React in the WebView, Rust handles pickers and analysis, and SeaORM manages SQLite. No cloud account is required. See the implementation report for release status and acceptance gaps.
