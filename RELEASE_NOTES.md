# GenomePlus v0.1.0 (Local Windows Release Candidate)

This **unsigned** Windows x64 installer candidate (`GenomePlus_0.1.0_x64-setup.exe`, 4,910,705 bytes) delivers the redesigned GenomePlus offline research workstation across Sprints 0–10: collapsible project workspace shell with command palette (`Ctrl+K`), project and sample CRUD, multi-format genomic validators, streaming FASTQ QC, unified shared-axis Genome Browser (`FASTA/FAI`, `BAM/BAI` via `noodles::bgzf`, `BED` union intervals, clickable `VCF/TBI` lollipop markers), Variant Explorer with ClinVar GRCh38 exact joins, GIAB HG002 concordance benchmark, RNA-seq differential expression (`PyDESeq2 0.5.4`), Sprint 8 advanced genetics modules, dedicated offline Reports screen, and a loopback-only Ollama assistant (`OLLAMA_NO_CLOUD=1`) synced with 33 SQLite FTS5 knowledge records.

## Checksums (`output/release-0.1.0/SHA256SUMS.txt`)

- `GenomePlus_0.1.0_x64-setup.exe`: `0f92f0fde286a6911acf2a7e805a5cd463f121e5d8f611a10b1443e1f0025b11`
- `GenomePlus.exe`: `98ca1dfbfe8725750b14271f9a81370de1a034e0978b4f9f6f9d854382ac8800`
- `SBOM.json`: `e5bc80c9cad116e1270811697ce4df853aa1dab3e48c1eee885e05134c01ef3d`

## Requirements & Transparency

- Windows 10/11 (x64) with Microsoft Edge WebView2 Runtime.
- **Unsigned installer**: Windows Defender SmartScreen may prompt until Authenticode signing is configured; verify SHA-256 checksums before execution.
- RNA-seq differential expression invokes a locally provisioned Python environment (`PyDESeq2 0.5.4`); local AI explanation requires Ollama running locally with `OLLAMA_NO_CLOUD=1`.
- Remote GitHub publication awaits maintainer `gh auth refresh` authorization (no clean-VM install test performed outside this Windows workstation).
