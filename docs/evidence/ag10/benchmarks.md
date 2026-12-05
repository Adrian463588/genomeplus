# AG10 Bounded CLI Release Benchmarks (`genomeplus-workbench.exe` MSVC CFG Release)

Measured sequentially via PowerShell `System.Diagnostics.Stopwatch` on Windows 11 x64 (`output\release-ag10\genomeplus-workbench.exe`, `8,371,712` bytes, SHA-256 `5894a9187ccc2794b1b5b636b5c0a502db712073408103c975b19179d834f8f0`):

| Workstream Benchmark | Fixture / Input | Wall-Clock (ms) | Output Payload (bytes) |
|---|---|---:|---:|
| **AG2 Sequence Engine (`fasta-metrics`)** | *S. cerevisiae* R64 CDS (`GCA_000146045.2_R64_cds_from_genomic.fna`) | `457.92` | `13,970` |
| **AG3 HGVS Engine (`inspect`)** | `NG_029146.1:g.6494delG` | `201.04` | `523` |
| **AG6 Orthosnap (`orthosnap`)** | `OG0000005.ampersand_delimiter.{treefile,fa}` (`&`) | `209.28` | `12,676` |
| **AG7 PhyloXML Explorer (`tree`)** | `tol_156.xml` (`1,114` nodes, `573` leaves) | `207.21` | `452,620` |
| **AG7 Evidence Network (`network`)** | `average-graph-links.csv` (`3,200` edges, max dist `6.0`) | `220.70` | `185,557` |
| **AG8 Offline Plant MCP (`mcp-offline`)** | Default egress probe & host allowlist check | `193.37` | `374` |
| **AG9 DAG Resume Engine (`run-demo`)** | `qc -> multiqc` deterministic DAG execution | `313.62` | `1,028` |

> [!NOTE]
> Every timing above includes Windows process startup, SQLite-free CLI JSON serialization, and streaming SHA-256 computation on actual repository/cached public fixtures. No synthetic or extrapolated numbers appear above.
