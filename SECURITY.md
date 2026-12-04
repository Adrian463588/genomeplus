# GenomePlus security

GenomePlus is a single-user research application. It stores its SQLite database and imported FASTQ copies locally. Use a Windows account and encrypted drive appropriate for the data. Keep sensitive inputs outside source control and public releases.

## Implemented controls

- The Tauri webview loads packaged assets under a restrictive content security policy. Only the main window receives application commands. The UI has no direct shell, SQL, filesystem or network permission.
- Rust opens native file pickers. FASTQ inputs are checked for regular files and linked paths, copied to a local content-addressed directory, and verified by SHA-256 before analysis. FASTQ limits cover compressed size, expanded record lengths, records and total bases. Project and job lookups are checked before returning results.
- Regional VCF queries require a local BGZF file and Tabix index. The parser checks index structure and input limits before querying. File selections are session-scoped. A declared assembly comes from the header.
- Reports use atomic file writes. HTML escapes dataset text. CSV includes controlled scientific fields and excludes user-entered names to prevent spreadsheet formulas.
- The assistant talks to a fixed loopback address, rejects redirects and proxies, checks the Ollama local-only state, and limits responses to known evidence IDs. It sends aggregate metrics and questions. The local running process is inside the workstation trust boundary.

## Release gates

See the [implementation report](FINAL_IMPLEMENTATION_REPORT.md) for the checks performed. A production release requires a broader parser and installer review, a clean Windows VM, offline network observation, and signing. Report a security issue to the workspace owner through a private channel.
