# Rust Rewrite vs Adapter Decisions — AG0 Source-Verified
Generated directly from shallow-cloned upstream trees in `.research_cache/ag/` (gitignored).

| Ref | SHA | Strategy | Rationale & Boundaries | Status |
|---|---|---|---|---|
| R01 mona | `1fca6a35ca87` | native_clean_room | Pure-Rust manifest/lockfile/SHA-256 dataset hub (`dataset_hub.rs`); reuse `R01` schema v4 rules, `_DOS_DEVICES` Windows path checks, and `_SENSITIVE_QUERY` URL redaction without Python runtime. | PASS |
| R02 deepvariant | `45f2627504c5` | external_adapter | BSD-3-Clause external CLI/Docker/WSL adapter (`deepvariant_adapter`) with species/model compatibility gate and GIAB comparison; never fake native Windows TF inference. | PASS |
| R03 plant-genomics-mcp | `ec36a73a29b6` | optional_mcp_adapter | MIT optional opt-in read-only MCP bridge + SQLite local cache (`evidence_snapshot`) with offline-first default & strict egress deny when offline. | PASS |
| R04 interpretable-regulatory-genomics | `30e17e762a02` | methodology_clean_room | MIT regulatory ML evaluation methodology: chromosome/group leakage-safe splits, shuffle controls, naive baseline, AUROC/AUPRC & calibration uncertainty in Rust. | PASS |
| R05 gpf | `53a48cdf5893` | domain_adaptation_clean_room | MIT cohort genotype-phenotype query & pedigree model adapted cleanly into existing GenomePlus `breeding` + `pb` + `variants` SQLite schema (preserving `.` / `./.` missingness). | PASS |
| R06 bwa-mem3 | `522b21899595` | external_adapter | MIT validated external short-read alignment adapter with index lifecycle manifest, bounded memory budget & thread cap; graceful prerequisite check when binary absent. | PASS |
| R07 ferro-hgvs | `a553d5ce5bfc` | clean_room_and_selective_rust | MIT HGVS grammar (`g./c./n./r./p./m.`) & reference-mismatch validation implemented in bounded Rust without importing upstream `axum` HTTP server or build-script bloat (`--offline --locked`). | PASS |
| R08 brisc | `557ffc0d2d65` | hybrid_rust_adapter | MIT CSR sparse matrix & pseudobulk/QC architecture adapted natively into existing `single_cell.rs` + H5AD/MTX sparse importer; optional verified Python oracle. | PASS |
| R09 OwnGenome | `726474076e97` | clean_room_arch_only | GPL-3.0-or-later: STRICT ZERO CODE REUSE. Architecture reference only for typed DAG pipeline, input-hash checkpoints, and resumable cancellation states in pure Rust. | PASS |
| R10 forester | `5c75ceed179f` | clean_room_arch_only | GPL-3.0: STRICT ZERO CODE REUSE. Clean-room native Rust Newick/phyloXML parser & interactive React SVG tree viewer designed purely from open format specs. | PASS |
| R11 BioKIT | `d2bc55b128c8` | native_clean_room | MIT streaming FASTA/FASTQ sequence & assembly utilities (N50/L50/N90/L90, documented A+C+G+T vs total GC denominator, sliding-window filter) natively in Rust. | PASS |
| R12 orthosnap | `887930877433` | hybrid_clean_room | MIT single-copy ortholog extraction rules & paralog ambiguity reporting natively in Rust over parsed Newick trees + FASTA groups, cross-checked vs upstream samples. | PASS |
| R13 orthofisher | `4028d6f78474` | hybrid_clean_room | MIT gene search evidence importer, bitscore/e-value threshold tracking, and provenance metadata in Rust; HMMER remains optional external adapter. | PASS |
| R14 MicrobeTrace | `72dc963e4e27` | ui_arch_clean_room | CC0-1.0 Public Domain US Gov visualization architecture adapted into React/SVG interactive relationship graph explorer (`petgraph`/clean adjacency + CSV/JSON roundtrip). | PASS |
