# GenomePlus Security Policy

GenomePlus is a single-user offline research workstation. It stores its local SQLite database (`SQLite` with WAL + FTS5) and imported FASTQ copies strictly inside the local Windows workspace directory. Keep sensitive inputs outside source control and public releases, and run GenomePlus on an encrypted workstation volume appropriate for your research governance requirements.

## Implemented Controls

- **Restricted WebView & IPC Surface**: The Tauri webview loads packaged static assets under `default-src 'none'` CSP (`apps/desktop/src-tauri/tauri.conf.json`) with empty capability permissions outside typed Rust commands. The UI has zero direct shell, arbitrary SQL, raw filesystem, or outbound network access.
- **PE Binary Hardening (Verified via REA)**: Windows x64 release binaries are compiled with ASLR (`DYNAMIC_BASE`), 64-bit high-entropy ASLR (`HIGH_ENTROPY_VA`), DEP/NX (`NX_COMPAT`), Control Flow Guard (`-C control-flow-guard`), `debug = false`, `strip = true`, and stripped CodeView PDB paths (`/DEBUG:NONE`) with zero `.pdb` companion artifacts staged. See [`docs/evidence/security/rea-audit.md`](docs/evidence/security/rea-audit.md).
- **Bounded File & Index Parsers**: Rust opens native file pickers (`rfd`) on explicit user action. FASTQ inputs are checked for regular files, copied into content-addressed local storage, verified by SHA-256, and bounded against decompression/record/base limits. Indexed FASTA/FAI, BAM/BAI, BED, and VCF/TBI queries enforce path, index, region-width, and memory budgets before scanning.
- **Formula-Safe Exports**: Atomic file writes prevent torn output files; HTML reports escape dataset and sample identifiers; CSV exports emit controlled scientific fields and exclude free-form project/sample names from formula-injectable cells.
- **Loopback-Only Local AI**: The assistant connects strictly to a configured loopback endpoint (`127.0.0.1` or `localhost`, default `http://127.0.0.1:11434`), rejects HTTP redirects and proxy overrides, requires Ollama local-only mode (`OLLAMA_NO_CLOUD=1`), disables cloud-tagged models, validates returned evidence IDs against an explicit allowlist, rejects ungrounded numeric extrapolations, and refuses clinical diagnosis or instruction-override prompts.

## Release & Supply-Chain Posture

- GitHub Actions verification (`.github/workflows/ci.yml`) runs under least-privilege `permissions: contents: read` with full commit-SHA-pinned actions.
- Windows release binaries are currently **unsigned** (no Authenticode signature); verify downloaded installers against `SHA256SUMS.txt` before execution.
- See [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) and release SBOM artifacts for third-party dependencies.

## Reporting a Vulnerability

Please do not disclose unpatched vulnerabilities in public GitHub issues. Report security concerns privately via GitHub Private Vulnerability Reporting (Security tab -> Advisories) or direct maintainer contact in the repository profile.
