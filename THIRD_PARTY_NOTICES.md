# Third-Party Notices

GenomePlus incorporates open-source libraries and validates workflows using public reference datasets.

## Software components

See `output/release-0.1.0/SBOM.json` (generated via `cargo metadata` for CycloneDX/component inventory) and `apps/desktop/package-lock.json` for exact versions and resolved dependency graphs. Key runtime dependencies include:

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

## Optional external scientific tools (invoked locally if installed)

- `samtools` / `bcftools` / `htslib` (MIT/Expat)
- `PyDESeq2` (`pydeseq2`, MIT)
- `Ollama` (MIT)
