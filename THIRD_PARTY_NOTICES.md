# Third-Party Notices

GenomePlus incorporates open-source libraries and validates workflows using public reference datasets.

## Software components

See the `v0.2.1` release `SBOM.json` (`430` components in CycloneDX 1.6, stored locally under `output/release-0.2.1/SBOM.json` and attached to the `v0.2.1` GitHub Release) and `apps/desktop/package-lock.json` for exact versions and resolved dependency graphs. Key runtime dependencies include:

- **Tauri** (`tauri`, `tauri-build`, `tauri-plugin-dialog`, `@tauri-apps/api`, `@tauri-apps/cli`) — MIT OR Apache-2.0
- **SeaORM & SeaORM Migration** (`sea-orm`, `sea-orm-migration`) — MIT OR Apache-2.0
- **noodles-bgzf** (`noodles-bgzf`) — MIT
- **flate2**, **sha2**, **serde**, **serde_json**, **reqwest**, **tokio**, **tempfile** — MIT OR Apache-2.0
- **React & React DOM** (`react`, `react-dom`) — MIT
- **TypeScript** — Apache-2.0
- **Vite** — MIT
- **Playwright** (`@playwright/test`) — Apache-2.0

## Scientific validation & reference datasets (not bundled in Git)

- **Galaxy Training Network FASTQ Quality Control subset** — CC BY 4.0 ([Galaxy Training Material](https://training.galaxyproject.org/training-material/topics/sequence-analysis/tutorials/quality-control/tutorial.html))
- **NIST Genome in a Bottle (GIAB) HG002 / GRCh38 chr20 subset** — Public domain / NIST Open Data ([NIST GIAB](https://www.nist.gov/programs-projects/genome-bottle))
- **NCBI ClinVar GRCh38 VCF subset** — Public domain / US Government work ([NCBI ClinVar](https://www.ncbi.nlm.nih.gov/clinvar/))
- **Bioconductor `pasilla` experiment counts** — LGPL ([Bioconductor pasilla](https://bioconductor.org/packages/release/data/experiment/html/pasilla.html))
- **IGV sample S4 GRCh38 VCF subset** — MIT / Broad Institute IGV example data ([igvteam/igv.js](https://github.com/igvteam/igv.js))
- **Soay sheep pedigree & phenotypes (`Zenodo 5004228`)**, **Apple phenology (`Zenodo 4912025`)**, **Mango trait evidence (`Zenodo 24826295`)**, **Rice DBN traits (`Zenodo 21775417`)** — CC0-1.0 / CC-BY-4.0 public research datasets

## Algorithmic reference repositories consulted (`docs/evidence/pb/reference-ingestion.md`)

- **AlphaSimR** (`gaynorr/AlphaSimR`, MIT) — Consulted strictly for additive/dominance Mendelian coding (`(x - 1)*a + x*(2 - x)*d`) re-implemented natively in clean-room Rust (`pb.rs`).
- **AGHmatrix** (`rramadeu/AGHmatrix`, GPL-3) & **sommer** (`covaruber/sommer`, GPL-3) — Consulted for mathematical specification notes only; zero GPL source code copied or linked.
- **Advanced Genomics Reference Pack (`R01..R14`, AG0–AG10)**:
  - Permitted MIT / BSD / Apache-2.0 references (`R01 mona`, `R02 deepvariant`, `R03 plant-genomics-mcp`, `R04 interpretable-regulatory-genomics`, `R06 bwa-mem3`, `R07 ferro-hgvs`, `R08 brisc`, `R11 BioKIT`, `R12 orthosnap`, `R13 orthofisher`, `R14 MicrobeTrace`): consulted strictly for protocol specs, schemas, and reference test fixtures; clean-room Rust implementations authored natively without adding `axum` or third-party HTTP runtimes.
  - **GPL-3 Quarantine (`R05 gpf`, `R09 OwnGenome`, `R10 forester`)**: zero GPL-3.0 source code copied, vendored, or linked (`Cargo.lock` audited clean); cohort genotype-phenotype queries, typed DAG checkpoints, and Newick/PhyloXML topology parsers implemented cleanly in original Rust.

## Optional external scientific tools (invoked locally if installed)

- `samtools` / `bcftools` / `htslib` (MIT/Expat)
- `PyDESeq2` (`pydeseq2`, MIT) & `anndata` / `h5py` (BSD-3-Clause) for HDF5 `.h5ad` sparse extraction
- `Ollama` (MIT)
- `bwa-mem3`, `DeepVariant`, `HMMER` (`hmmsearch`) — probed via local executable gates; disabled with structured prerequisites if absent
