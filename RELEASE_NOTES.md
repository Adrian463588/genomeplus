# GenomePlus v0.1.0 (Local Windows Release Candidate + Precision Breeding Expansion)

This **unsigned** Windows x64 installer candidate (`GenomePlus_0.1.0_x64-setup.exe`, 5,266,945 bytes) delivers the redesigned GenomePlus offline research workstation (Sprints 0–10) plus the **Precision breeding** computational genomics expansion (`GP-RFC-013-BREEDING`): 15-table SeaORM SQLite schema, BrAPI v2.1 / MIAPPE export-import, pure-Rust VanRaden Method 1 GRM (strict diploid guard), Jacobi PCA, pairwise LD $r^2$, OLS GWAS, leakage-free Grouped K-Fold / LOEO GBLUP, Finlay-Wilkinson G×E stability across CIMMYT wheat & Coffee Quality Institute trials, 117 World Coffee Research varieties, Henderson pedigree $A$-matrix, 43-entry bilingual SQLite FTS5 assistant (`KB-001`..`KB-043`), and live WebView2 verification across all 12 screens.

## Checksums (`output/release-0.1.0/SHA256SUMS.txt`)

- `GenomePlus_0.1.0_x64-setup.exe`: `5048dfc2c2190e278941dc122d2a8a46722e87844b50bf9bfb352dad6cc86355`
- `GenomePlus.exe`: `97f0458e92f899b3e9136b7a30b71a538adce4121aacb7915e34dc91b497e27e`
- `SBOM.json`: `ecaf7db78a1845cddb7e9744e72b0e9a7c1134c29c91ea29d782206043d371d1`

## Requirements & Transparency

- Windows 10/11 (x64) with Microsoft Edge WebView2 Runtime.
- **Unsigned installer**: Windows Defender SmartScreen may prompt until Authenticode signing is configured; verify SHA-256 checksums before execution.
- RNA-seq differential expression invokes a locally provisioned Python environment (`PyDESeq2 0.5.4`); local AI explanation requires Ollama running locally with `OLLAMA_NO_CLOUD=1`.
- Release verification covers local Windows 11 x64 native WebView2 execution (`no_clean_vm` / no Authenticode signing yet).
