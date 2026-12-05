# Product requirements — AG workstream
Status: proposed | Owner roles: product owner, senior system analyst, scientific reviewer, engineering lead, QA/security, design lead (assign in repository).
## Problem and outcomes
Researchers need one local reproducible workspace rather than fragmented utilities. Primary users: bioinformatics researchers, molecular biology students and comparative genomics analysts. Success: verified dataset → analysis → inspect → report with reproducible evidence, without loss of existing functions. Research-only; no clinical diagnosis, targeted biological intervention, or real-parent optimization prescriptions.
## Scope and constraints
Inherit GP-01–14, B0–B8, PB0–PB8, next-sprint AI and UI specs. Windows 11 x64, Tauri 2, React TS, Rust, SeaORM SQLite default; optional local PostgreSQL; no mandatory cloud/WSL/Python. External engines optional and explicitly provisioned. Baseline source inspection must establish actual readiness.
## Requirements and traceability
| Ref | Upstream | Sprint | Strategy | Observed public scope | Proposed GenomePlus feature | Acceptance candidate |
|---|---|---|---|---|---|---|
| R01 | [K81ta/mona](https://github.com/K81ta/mona) | AG1 | native | dataset package management | manifest, lock, integrity, offline cache | tampered file rejected; repeat resolve identical hashes |
| R02 | [google/deepvariant](https://github.com/google/deepvariant) | AG3 | adapter | neural variant calling | model registry, BAM-to-VCF/gVCF | GIAB matched truth and confidence intervals; unsupported organism blocked |
| R03 | [musharna/plant-genomics-mcp](https://github.com/musharna/plant-genomics-mcp) | AG8 | optional MCP | plant database tools | typed read-only tools, evidence cache | offline cache works; egress denied by default |
| R04 | [PxA-Labs/interpretable-regulatory-genomics](https://github.com/PxA-Labs/interpretable-regulatory-genomics) | AG8 | methodology | interpretable regulatory DNA ML | controlled evaluation, baseline, explanations | held-out chromosome/group split; leakage audit |
| R05 | [iossifovlab/gpf](https://github.com/iossifovlab/gpf) | AG4 | domain adaptation | family genotype phenotype | query and pedigree links | missing genotype not reference; project isolation |
| R06 | [fg-labs/bwa-mem3](https://github.com/fg-labs/bwa-mem3) | AG2 | adapter | short-read alignment | index lifecycle, worker limits | matched reference; compare flags and alignment metrics |
| R07 | [fulcrumgenomics/ferro-hgvs](https://github.com/fulcrumgenomics/ferro-hgvs) | AG3 | Rust dependency candidate | HGVS parsing and normalization | typed warnings and transcript reference | known examples and mismatched reference rejection |
| R08 | [briscverse/brisc](https://github.com/briscverse/brisc) | AG5 | reference adapter | single-cell toolkit | QC, sparse matrix, PCA, clusters | compare reference counts and numerical invariants |
| R09 | [GeiserX/OwnGenome](https://github.com/GeiserX/OwnGenome) | AG9 | architecture | local WGS pipeline | DAG, checkpoint, reports | interrupt resume with same hashes; no mandatory Docker |
| R10 | [cmzmasek/forester](https://github.com/cmzmasek/forester) | AG7 | domain adaptation | evolutionary tools and tree viewer | Newick/phyloXML, clades, annotation | topology roundtrip; branch lengths retained |
| R11 | [JLSteenwyk/BioKIT](https://github.com/JLSteenwyk/BioKIT) | AG2 | native incremental | sequence utilities | FASTA stats, filters, validation | exact counts and documented GC denominator |
| R12 | [JLSteenwyk/orthosnap](https://github.com/JLSteenwyk/orthosnap) | AG6 | reference adapter | single-copy ortholog extraction | tree pruning, ortholog groups | published fixtures and ambiguous paralog handling |
| R13 | [JLSteenwyk/orthofisher](https://github.com/JLSteenwyk/orthofisher) | AG6 | reference adapter | automated gene retrieval | gene evidence and search result import | thresholds and sequence provenance retained |
| R14 | [CDCgov/MicrobeTrace](https://github.com/CDCgov/MicrobeTrace) | AG7 | visualization reference | scientific network visualization | graph filters, labels, export | node/edge identity roundtrip; no causal inference |

## Delivery gates
| Sprint | Scope | Dependencies | Deliverables | Exit gate |
|---|---|---|---|---|
| AG0 | Reference engineering | none | Audit baseline GP-01–14, B0–B8, PB0–PB8; pin upstream and licenses; map symbols and tests | Approved ADR, source inventory, actual regression output |
| AG1 | Dataset Hub | AG0 | Manifest resolution, hash verification, immutable cache and dataset provenance | Tampering, offline install from cache, interrupted import and lockfile roundtrip |
| AG2 | Sequence engine | AG1 | Streaming FASTA/FASTQ utilities, reference index manager, alignment adapter | Exact QC counts, malformed input, bounded RSS, alignment oracle |
| AG3 | Variant intelligence | AG2 | VCF/gVCF explorer, HGVS parser, caller adapter and model registry | Reference-matched GIAB evaluation and HGVS fixtures; explicit capability gates |
| AG4 | Genotype–phenotype | AG1 | Reuse existing accession, observation, pedigree entities; typed cohort queries | Missingness, taxon/ploidy, graph cycles, ACL, observation provenance |
| AG5 | Single-cell omics | AG1 | H5AD sparse importer, QC, PCA, clustering, annotated results | Matrix dimensions, sparse counts, reference numerical checks, seeded repeatability |
| AG6 | Comparative genomics | AG2 | Orthology import, gene search result explorer, ortholog reference adapter | Published examples, paralog ambiguity, source sequence hashes |
| AG7 | Evolution and networks | AG6 | Newick/phyloXML tree explorer, interactive graph with evidence-linked edges | Roundtrip topology, branch lengths, node identity, keyboard navigation |
| AG8 | Scientific AI | AG3, AG4 | Regulatory model evaluation and optional read-only plant MCP tools; local evidence assistant | No leakage, baseline metrics, citation validity, offline and injection tests |
| AG9 | Workflow studio | AG2–AG8 as enabled | Typed DAG, checkpoint/recovery, unified scientific reports | Cycle rejection, cancel descendants, resume hashes, export consistency |
| AG10 | Production hardening | AG9 | Windows native E2E, installer, accessibility, security and documentation | Clean VM, offline UAT, regression suite, SBOM, actual benchmark evidence |

## Nonfunctional requirements
CPU-only small real-data demo on 16 GB RAM; target app+small QC working memory <2 GB excluding external engines/model, inherited unmeasured target. Propose p95 UI IPC <200 ms for bounded metadata requests, measure on documented machine; revise only via ADR. Virtualize large tables; avoid densifying sparse matrices. No network after provisioning in offline mode. WCAG 2.2 AA target, 100/150% DPI, keyboard, accessible chart summaries. Every result includes hashes, versions, parameters, units, limitations and observed/inferred/synthetic status.
## Business rules
Unknown assembly, taxon, reference or model compatibility blocks dependent operation. Missing is not zero; no fabricated results. Import immutable source records; derived data versioned. Explicit opt-in to external services, no private genomes uploaded.
## Risks and decisions
Licensing (AG0 legal review), Linux-only dependencies (capability detection), scientific validity (independent oracle), resource limits (bounded jobs), scope creep (reuse existing modules), privacy (offline default). P0 AG0–3 and existing regression; P1 AG4–8; AG9–10 integration/release mandatory for enabled scope. Priorities are proposed, not approval.
## Change control and signoff
Record ADR with owner, alternatives, impact, migration and rollback. QA signs actual regression evidence; scientific reviewer signs method and tolerances; product owner approves scope. No release if critical gate blocked.
