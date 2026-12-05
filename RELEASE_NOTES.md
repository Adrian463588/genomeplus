# GenomePlus v0.1.0 (Local Windows Release Candidate + Predictive Breeding Expansion)

This **unsigned** Windows x64 installer candidate (`GenomePlus_0.1.0_x64-setup.exe`, `5,499,283` bytes) delivers the redesigned GenomePlus offline research workstation (Sprints 0–10), **Precision breeding** (`GP-RFC-013-BREEDING`), **BrAPI v2.1 Exchange Roundtrip**, and **Predictive Breeding** (`GP-PB`, `PB-01`..`PB-10`): 18-table SeaORM SQLite schema (`m20261205_000001..000004`) + FTS5, BrAPI v2.1 / MIAPPE export-import (`269` accessions, `114` trials, `43,570` observations verified roundtrip), pure-Rust VanRaden Method 1 GRM (strict diploid guard), Jacobi PCA, pairwise LD $r^2$, OLS GWAS, leakage-free Grouped K-Fold / LOEO GBLUP CV + Retrospective Model Card, taxonomic/ploidy guard & observed parent comparison, clean-room `AlphaSimR`-aligned seeded Mendelian sandbox (`SYN-*`), Apple/Mango/Rice/Wheat/Coffee/Sheep/Cattle datasets, topological generation timeline (`F0..Fk`), Henderson pedigree $A$-matrix, 50-entry bilingual SQLite FTS5 assistant (`KB-001`..`KB-050`, `57/58` on `gemma4:e2b`), and live WebView2 verification (`page_errors: []`).

## Checksums (`output/release-0.1.0/SHA256SUMS.txt`)

- `GenomePlus_0.1.0_x64-setup.exe`: `f8b8446f100dc71471daaa0f388a19c7a2b5df5207dfa8fc1e40ddcd3bf63e68`
- `GenomePlus.exe`: `763907c1e16d9bc34b1c48351247819017965bdae4d4d557c2e309c567a9736f`
- `SBOM.json`: `e5bc80c9cad116e1270811697ce4df853aa1dab3e48c1eee885e05134c01ef3d` (CycloneDX 1.6, 430 components)

## Requirements & Transparency

- Windows 10/11 (x64) with Microsoft Edge WebView2 Runtime.
- **Unsigned installer**: Windows Defender SmartScreen may prompt until Authenticode signing is configured; verify SHA-256 checksums before execution.
- RNA-seq differential expression invokes a locally provisioned Python environment (`PyDESeq2 0.5.4`); local AI explanation requires Ollama running locally with `OLLAMA_NO_CLOUD=1`.
- Release verification covers local Windows 11 x64 native WebView2 execution (`no_clean_vm` / no Authenticode signing yet).
