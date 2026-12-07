# Roadmap AG0–AG10
Proposed identifiers, not actual repository sprint status. Reconcile with Git and existing GP/B/PB specs. Dependencies refer to approved and passing capabilities; optional blocked adapters need explicit scope decision, never silent removal.

| Sprint | Scope | Dependencies | Deliverables | Exit gate | Status |
|---|---|---|---|---|---|
| AG0 | Reference engineering | none | Audit baseline GP-01–14, B0–B8, PB0–PB8; pin upstream and licenses; map symbols and tests | Approved ADR-003, source inventory, actual regression output | **PASSED (2026-12-05)** |
| AG1 | Dataset Hub | AG0 | Manifest resolution, hash verification, immutable cache and dataset provenance | Tampering, offline install from cache, interrupted import and lockfile roundtrip | **PASSED (2026-12-05)** |
| AG2 | Sequence engine | AG1 | Streaming FASTA/FASTQ utilities, reference index manager, alignment adapter | Exact QC counts, malformed input, bounded RSS, alignment oracle | **PASSED (2026-12-05)** |
| AG3 | Variant intelligence | AG2 | VCF/gVCF explorer, HGVS parser, caller adapter and model registry | Reference-matched GIAB evaluation and HGVS fixtures; explicit capability gates | **PASSED (2026-12-05)** |
| AG4 | Genotype–phenotype | AG1 | Reuse existing accession, observation, pedigree entities; typed cohort queries | Missingness, taxon/ploidy, graph cycles, ACL, observation provenance | **PASSED (2026-12-05)** |
| AG5 | Single-cell omics | AG1 | H5AD sparse importer, QC, PCA, clustering, annotated results | Matrix dimensions, sparse counts, reference numerical checks, seeded repeatability | **PASSED (2026-12-05)** |
| AG6 | Comparative genomics | AG2 | Orthology import, gene search result explorer, ortholog reference adapter | Published examples, paralog ambiguity, source sequence hashes | **PASSED (2026-12-05)** |
| AG7 | Evolution and networks | AG6 | Newick/phyloXML tree explorer, interactive graph with evidence-linked edges | Roundtrip topology, branch lengths, node identity, keyboard navigation | **PASSED (2026-12-05)** |
| AG8 | Scientific AI | AG3, AG4 | Regulatory model evaluation and optional read-only plant MCP tools; local evidence assistant | No leakage, baseline metrics, citation validity, offline and injection tests | **PASSED (2026-12-05)** |
| AG9 | Workflow studio | AG2–AG8 as enabled | Typed DAG, checkpoint/recovery, unified scientific reports | Cycle rejection, cancel descendants, resume hashes, export consistency | **PASSED (2026-12-06, `v0.2.0`/`v0.2.1`)** (live attempt cancel, remount recovery, WSL2 HG002 chr20 alignment/calling & MultiQC) |
| AG10 | Production hardening | AG9 | Windows native E2E, installer, accessibility, security and documentation | Clean VM, offline UAT, regression suite, SBOM, actual benchmark evidence | **PASSED LOCAL HARDENING (`2026-12-06`, `v0.2.1`; `no_clean_vm` / unsigned noted)** |

Release only after mandatory gates pass. No date or completion claims without evidence.
