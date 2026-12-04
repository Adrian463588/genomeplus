# GenomePlus implementation and acceptance plan

The starting workspace contains the v0.1 harness and no application repository. Put the application in the workspace root and keep the original harness as the specification baseline. Use its native Markdown traceability and versioned application migrations.

| Sprint | Requirements | Acceptance check |
| --- | --- | --- |
| 0 | GP-01, GP-09 | Open a new SQLite workspace, apply migrations, create a project, and reopen it. Launch the packaged frontend through restricted Tauri IPC. |
| 1 | GP-02, GP-03, GP-14 | Import Galaxy D01. Match an independent calculation for counts, GC and quality. Reject malformed and duplicate input. |
| 2 | GP-02, GP-04, GP-05 | Validate reference compatibility, coordinate conversions, indexed region queries and variant filters on reference datasets. |
| 3 | GP-06, GP-08 | Persist QC jobs and results, recover interrupted work, honor cancellation and round-trip scientific exports. |
| 4 | GP-07 | Discover installed local models, test citations and abstention and evaluate with real context. |
| 5 | GP-10 | Compare a separate HG002 callset with matching truth and confidence intervals. |
| 6 | GP-11 | Join documented ClinVar evidence by assembly and allele, preserving conflicts and missingness. |
| 7 | GP-12 | Validate Pasilla sample metadata and compare with a versioned DESeq2 run. |
| 8 | GP-13 | Specify each workflow and verify approved population, single-cell and pangenome datasets independently. |
| 9 | GP-09, GP-14 | Run native install, user journeys, offline and security checks, audits, and package verified artifacts. |

Start with a complete project → FASTQ import → QC → report flow. Use a dense assay workbench with a project rail, instrument-like QC readouts and an accessible per-base quality chart. Keep user data and benchmark assets local.
