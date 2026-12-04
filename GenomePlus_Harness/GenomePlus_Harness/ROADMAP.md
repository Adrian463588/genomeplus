# Delivery roadmap and acceptance gates
| Sprint | Scope | Exit evidence |
|---|---|---|
| 0 | Repo/harness, UI tokens, Tauri shell, SeaORM migrations, threat model | Windows dev build, CRUD/migration tests, design screenshots, no broad permissions |
| 1 | Import/reference management, Rust FASTQ QC | Real D01 and synthetic tests, malformed inputs, bounded memory, report |
| 2 | Indexed genome browser and variant explorer | Local FASTA/BAM/VCF, correct coordinates, no remote tracks, actual filters |
| 3 | Jobs/workflow, provenance and reports | Cancellation/recovery, hashes, export roundtrip, genuine demo |
| 4 | Ollama assistant and KB | Local-only network test, bilingual eval, no fabricated metrics, missing model fallback |
| 5 | Validated alignment/calling adapters and GIAB | Matching region truth benchmark, documented prerequisites and limits |
| 6 | Annotation/predictive evidence | Versioned ClinVar and optional licensed scores, conflicts, no clinical claims |
| 7 | RNA-seq | Pasilla comparison, sample design checks, real charts |
| 8 | Optional population/single-cell/pangenome | Separate specifications, independent validation, otherwise deferred |
| 9 | Hardening, installer, demo, documentation | Clean Windows VM install, offline demo, performance, security and release evidence |
MVP: 0–4 plus installer/hardening subset of sprint 9. Do not claim GATK-equivalent variant calling before sprint 5. Deliver increments with traceability GP IDs. Each sprint: audit current code, spec, plan, implement/test, review, evidence, update docs, commit only actual changes. No arbitrary deadlines. Prioritize correctness over feature count.
