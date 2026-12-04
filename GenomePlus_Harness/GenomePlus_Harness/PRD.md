# GenomePlus product requirements — v0.1 planning baseline
## Vision and scope
Windows x64 offline-first research workstation for molecular biology students, researchers and bioinformatics engineers. Research use only; not clinical diagnosis. One integrated app, no mandatory account/cloud. Deliver signed installer when signing infrastructure exists; unsigned dev builds clearly labeled.
## Personas and journeys
Student: open sample project → learn QC → inspect a variant → export report. Researcher: import local files → verify assembly → run validated workflow → compare samples → reproduce report. Recruiter: launch demo offline → inspect genuine data → see benchmark and provenance → ask assistant grounded question.
## Requirements and acceptance
| ID | Requirement | Acceptance |
|---|---|---|
| GP-01 P0 | Workspace/project/sample CRUD via SeaORM | Persist across restart; transactional edits; migrations and recovery tested |
| GP-02 P0 | Import FASTA FASTQ SAM BAM VCF BED; compressed/indexed variants where supported | Detect malformed files, assembly mismatch, duplicate imports and index issues; never silently coerce |
| GP-03 P0 | FASTQ QC | Streaming read count, length, GC (explicit denominator), per-base Phred and N content match hand fixtures and reference tool on real fixture |
| GP-04 P0 | Genome browser | Local indexed tracks, region selection and actual coverage; no remote URLs; cross-check coordinates |
| GP-05 P0 | Variant explorer | Paginated filters, reference allele check, genotype/missing handling; multiallelic normalization via validated adapter; export round trip |
| GP-06 P0 | Workflow jobs | Queued/running/completed/failed/cancelled/interrupted; real progress when measurable; restart recovery and artifact manifests |
| GP-07 P0 | Research assistant | Detect Ollama, select installed model, cite actual result IDs and KB; abstain on missing context; app works without model |
| GP-08 P0 | Reporting | Offline HTML/CSV/JSON; PDF via print if verified; exact input hashes, methods, versions, reference and limitations |
| GP-09 P0 | Security and privacy | No app egress in offline mode; least privilege; malicious imports and injection tests pass |
| GP-10 P1 | Alignment/variant calling | Validated local tool adapter, explicit prerequisites; GIAB region benchmark against matching truth/confidence intervals |
| GP-11 P1 | Annotation/predictive genomics | Local ClinVar snapshot and optional licensed precomputed model scores; distinguish scores from diagnoses; preserve versions and conflicts |
| GP-12 P1 | RNA-seq | Count matrix + sample metadata, PCA/heatmap; DESeq2 adapter with valid design, normalization and multiple testing; compare reference |
| GP-13 P2 | Genetics, single-cell, pangenome | Separate specs and validation before enabling; pedigree simulation, population analysis, expression clusters and graph viewing |
| GP-14 P0 | Demo mode | Real public subset and clearly labeled synthetic fixtures; offline after provisioning; no fabricated values |
## Nonfunctional targets (not measured)
Windows 11 x64, 16 GB RAM baseline, CPU-only scientific demo; UI responsive during jobs; bounded queues; aim <2 GB app+QC working memory on small demo excluding Ollama and external tools; record actual peak RSS, throughput and p95 IPC latency. Keyboard navigation, WCAG 2.2 AA contrast, reduced motion, 100–150% DPI. Installer clean VM test, uninstall preserves user data unless explicit deletion.
## Out of scope
Clinical classification/diagnosis, wet-lab protocols, arbitrary AI shell execution, cloud services, full genome foundation-model training, mandatory PostgreSQL service. Do not label planned features as delivered.
