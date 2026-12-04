# GenomePlus implementation report

## Status

**Preview verified. Full Sprint 0–9 acceptance remains open.** The workspace began with specifications and a synthetic parser fixture. GenomePlus now has a Rust and React Windows application, an NSIS installer, a local workspace, and measured experiments using cited public data. Raw datasets live under the Git-ignored `data/` directory. No public release was created.

## Desktop and design

- The Rust workbench owns file handling, input validation, hashing, report generation, context retrieval, and the analysis job lifecycle. SeaORM manages SQLite migrations and persists projects, inputs and QC results across restart.
- React renders typed Tauri command results. Native dialogs choose input and output files. The user interface includes project navigation, FASTQ QC, run history, report export, indexed VCF queries, and local evidence lookup.
- FigCraft 0.19.0 produced and rendered five editable frames through its headless MCP connection. The application uses the harness palette and a project rail. See [the editable design](design/workbench.figcraft), [rendered design](docs/evidence/sprint-01/workbench-design.png), [native light QC](docs/evidence/sprint-09/native-qc-light.png), [native dark QC](docs/evidence/sprint-09/native-qc-dark.png), and [native variant results](docs/evidence/sprint-09/native-variants-dark.png).

## Scientific validation

| Dataset | Executed check | Actual result | Evidence |
| --- | --- | --- | --- |
| D01 Galaxy FASTQE | Rust streaming QC against an independent Python calculation | 812 reads, 240,352 bases, 31 ambiguous bases, 44.4293% GC among A/C/G/T, mean Phred 27.6814. All 296 per-base means and observation counts matched. | [QC result](docs/evidence/sprint-01/galaxy-qc.json) |
| D07 IGV S4 | Tabix query versus a direct VCF scan | Four records at three positions in `chr6:151944357-151944400`. The file declares a GRCh38 reference. | [Indexed query check](docs/evidence/sprint-02/igv-query-summary.json) |
| D02 and D03 HG002 | Independent calling from real preselected reads, compared with HG002 v5.0q draft truth | 98,273 confident bases in `chr20:10100001-10200000`. SNV TP/FP/FN 182/0/0, F1 1.000. Indel TP/FP/FN 38/1/5, F1 0.927. | [Benchmark](docs/evidence/sprint-05/hg002-summary.json) |
| D04 ClinVar GRCh38 | Exact allele lookup using the 2026-11-29 regional snapshot | Zero exact matches among 221 regional calls. A separate region had 13 exact matches among 633 HG002 truth alleles. | [Missing-evidence check](docs/evidence/sprint-06/clinvar-summary.json), [positive lookup](docs/evidence/sprint-06/clinvar-positive-summary.json) |
| D05 Pasilla | PyDESeq2 0.5.4 with sequencing layout and treatment in the design | Four untreated and three treated samples. 14,599 input genes, 9,921 after prefiltering, 8,382 adjusted p-values, 1,113 below 0.05. PCA, heatmap and volcano data were generated. | [Expression summary](docs/evidence/sprint-07/pasilla-summary.json) |

The HG002 result measures exact normalized allele concordance, excludes complex and symbolic records, and uses preselected reads remapped to one chromosome. The result applies to that window. The executed HG002 pipeline completed in 27.26 seconds on WSL, and Minimap2 2.24-r1122 reported 4.487 seconds and 0.518 GB peak RSS for alignment. The Pasilla PCA and heatmap use log-transformed normalized counts. Four numerical output files reproduced byte for byte on a second run. The independent R DESeq2 check needs a provisioned runtime. The available WSL package plan would add 103 packages and download 144 MB.

The [dataset manifest](docs/evidence/datasets.json) records upstream sources, bytes and SHA-256 hashes. The standalone scripts preserve regional and method limits.

## Traceability and sprint gates

| Requirement | Implementation | Actual test result | Evidence | Status |
| --- | --- | --- | --- | --- |
| GP-01 | SQLite projects, datasets and runs | Persistence, workspace exclusivity and project isolation exercised | [Workspace tests](crates/workbench/tests/workspace.rs) | PARTIAL. Sample CRUD, project deletion and backup recovery remain open. |
| GP-02 | FASTQ/gzip validation and BGZF VCF/Tabix | Real imports and malformed FASTQ checks exercised | [Rust core](crates/workbench/src) | PARTIAL. Other harness formats and reference pairing remain open. |
| GP-03 | FASTQ QC | Synthetic exact fixture and independent D01 comparison passed | [QC evidence](docs/evidence/sprint-01/galaxy-qc.json) | PASS for supported FASTQ. |
| GP-04 | Local indexed VCF view | Real indexed queries passed | [Variant result](docs/evidence/sprint-02/igv-query-summary.json) | PARTIAL. Indexed reference, alignment coverage and additional track formats remain open. |
| GP-05 | Region search, pagination, PASS filtering and source genotype display | Real regional query compared with a direct scan | [Variant query](crates/workbench/src/variants.rs) | PARTIAL. Reference-allele validation, normalization and GUI export remain open. |
| GP-06 | QC jobs, interruption state, cancellation and history | Cancellation at record boundary and restart recovery tested | [Workspace tests](crates/workbench/tests/workspace.rs) | PARTIAL. Multi-stage DAG and direct native cancellation checks remain open. |
| GP-07 | Local-only Ollama evidence selection with deterministic reported measurements | Isolated Gemma 3 1B check passed methodology selection, measured result and injection abstention. Installed app exercised the cloud-enabled guard. | [Assistant tests](crates/workbench/src/assistant.rs) | PARTIAL. Full bilingual and model comparison suites remain open. |
| GP-08 | JSON, CSV and HTML QC reports | All three exports passed through the installed app. HTML escaping passed in the workspace suite. | [Native evidence](docs/evidence/sprint-09) | PARTIAL. Broader formats remain open. |
| GP-09 | Restricted IPC, CSP, resource limits and local-only enforcement | Native smoke and dependency review executed | [Security notes](SECURITY.md) | PARTIAL. Clean-VM network capture and broader parser security review remain open. |
| GP-10 | Regional Minimap2/SAMtools/BCFtools script | Completed on independent HG002 query and truth inputs | [Benchmark](docs/evidence/sprint-05/hg002-summary.json) | PARTIAL. Desktop adapter, haplotype-aware and genotype benchmarks remain open. |
| GP-11 | Exact regional ClinVar evidence join | Positive and missing-evidence cases on real GRCh38 files passed | [Positive lookup](docs/evidence/sprint-06/clinvar-positive-summary.json) | PARTIAL. Licensed prediction data and desktop integration remain open. |
| GP-12 | Standalone PyDESeq2 and plots | Real Pasilla analysis completed | [Pasilla output](docs/evidence/sprint-07/pasilla-summary.json) | PARTIAL. Independent R DESeq2 comparison and desktop integration remain open. |
| GP-13 | Separate advanced genetics requirements | Population, single-cell and pangenome acceptance evidence unavailable | [Harness](GenomePlus_Harness/GenomePlus_Harness/PRD.md) | BLOCKED by pending method specs and reference datasets for the advanced workflows. |
| GP-14 | Local public demo assets and Windows installer | Galaxy and IGV desktop journeys exercised | [Manifest](docs/evidence/datasets.json) | PARTIAL. Isolated offline workstation demo and clean VM remain open. |

## Required journeys

- **A. First-time researcher** Installed the preview, created a project, imported the real Galaxy file, ran QC, inspected the result and exported JSON, CSV and HTML.
- **B. Genome analysis** Queried the indexed IGV VCF in the desktop. Ran alignment and variant calling through the standalone regional script. Desktop reference and calling integration remain open.
- **C. Predictive genomics** Executed a regional ClinVar exact lookup. Prediction inputs and the complete research journey remain open.
- **D. Transcriptomics** Executed the Pasilla analysis and generated three plots through the standalone script. The desktop route and independent DESeq2 validation remain open.
- **E. Local research assistant** Tested the installed app's local-only guard. Tested actual Ollama responses through an isolated CPU-only endpoint. Model evaluation and the installed app's positive path have separate acceptance gaps.
- **F. Recovery** Reopened the same native project and verified exact stored QC results. The Rust tests cover interrupted-job recovery and record-boundary cancellation.
- **G. Offline workstation** Packaged the application and reports for offline use. The mandatory disconnected Windows VM journey and network capture remain open.
- **H. Advanced genetics** Pending population, single-cell and pangenome method specs and reference inputs.
- **I. Security** Exercised malformed FASTQ, duplicate input, project isolation, escaped HTML, and Ollama evidence allowlisting. Broader malicious-file and network tests remain open.

## Release

This is an unsigned local preview. Build artifacts are staged under `output/preview-0.1.0/` with the source commit and SHA-256 checksums. The patched installer preserved a prior project on the development workstation, and uninstall preserved its SQLite data. The guide was rendered page by page through PdfCraft and visually inspected. See the [native smoke result](docs/evidence/sprint-09/native-smoke.json), [uninstall result](docs/evidence/sprint-09/uninstall.json) and [Windows verification](docs/evidence/sprint-09/verification.md). Clean VM installation, full accessibility and DPI review, production signing, license review and remaining scientific gates block production release.
