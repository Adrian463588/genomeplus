# AG2 Verification Record — Sequence Engine (`R11 BioKIT` Clean-Room + `R06 bwa-mem3` Adapter)

- Date: 2026-12-05
- Status: **VERIFIED_PASS** (`R11` native parity VERIFIED; `R06` adapter/index/SAM oracle VERIFIED, external `bwa-mem3` runtime cleanly gated `unavailable` on host)
- Scope:
  - Pure-Rust streaming sequence engine (`crates/workbench/src/seq_engine.rs`): plain/gzip FASTA continuity (`N50`/`L50`/`N90`/`L90`, bounded curve, dual explicit strict `A+C+G+T` vs BioKIT total-base GC denominators), canonical/forward k-mer frequency (`1 <= k <= 15`, 500k unique k-mer memory guard), atomic streaming single-end FASTQ trimmer (`FirstLowQualityBase` + `TailWindow`, Welford mean/stdev, `.gp-trim-*` temp cleanup on cancel/error), `bwa-mem3` companion index inspector (`.bwt.2bit.64`, `.pac`, `.ann`, `.amb`, `.0123`), argv-only `bwa-mem3 mem` adapter, and pure-Rust SAM flag/MAPQ summary oracle.
  - Project-scoped workspace handlers (`crates/workbench/src/workspace/seq_engine.rs`) including auto-import of trimmed FASTQs into project `datasets`.
  - CLI (`genomeplus-workbench seq-engine <fasta-metrics|kmer-freq|trim-fastq|sam-stats|bwa-probe>`), 7 typed Tauri IPC commands (`seq_analyze_fasta`, `seq_kmer_frequency`, `seq_trim_fastq`, `seq_inspect_reference_index`, `seq_probe_bwa_mem3`, `seq_summarize_sam`, `seq_run_bwa_mem3_align`), FigCraft spec (`design/seq-engine.figcraft`) & rendered preview (`docs/evidence/ag2/ui-preview.png`), and lazy-loaded React view (`apps/desktop/src/seq-engine.tsx`, `4.36 kB` gzip) under **Analyze -> Sequence engine**.

## Scientific & Reference Oracle Checks
- **S. cerevisiae R64 (`GCF_000146045.2_R64_genomic.fna`, 12,157,105 bp, 17 scaffolds):** `genomeplus-workbench seq-engine fasta-metrics` and `ag2_biokit_r64_published_reference_crosscheck_when_present` matched published BioKIT metrics exactly (`N50=924,431`, `L50=6`, `N90=439,888`, `L90=13`, `longest=1,531,933`, `gc_total=0.381479`).
- **BioKIT Single-End Trimmer (`DRR284700_1_subset.fastq` -> `DRR284700_1_subset_trimmed.fq`):** byte-for-byte trimmed read/sequence/quality parity (LF normalized).
- **All-N Safeguard & Cancellation:** All-`N` FASTA returns `gc_fraction_canonical = None` cleanly; cancelled/malformed FASTQ trims leave zero output or `.gp-trim-*` temp files.

## Clean Design & Accessibility Review
- Pastel Scientific Bento Light/Dark preview (`docs/evidence/ag2/ui-preview.png`) fixed dark-mode `--on-primary` contrast (`#20242D` on `#C4B5FD`) and aligned desktop markup to `.form-grid`, `.readouts`, `.table-region`, and `.warn`/`.notice` tokens.
- Analysis screen renders data tables, continuity SVG curve, dual GC transparency note, and honest unavailable gate for `bwa-mem3` without fabricated alignments or bento clutter.

## Commands Executed
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
- `cargo test -p genomeplus-workbench --test ag2_seq_engine --offline --locked`: 6/6 PASS
- `cargo test --workspace --offline --locked`: 44/44 PASS (`32` Golden Baseline + `6` AG1 + `6` AG2; `3` ignored preserved)
- `genomeplus-workbench seq-engine bwa-probe`: PASS (honest `available: false` on host without Linux/WSL2 `bwa-mem3`)
- `genomeplus-workbench seq-engine fasta-metrics ...GCF_000146045.2_R64_genomic.fna 500`: PASS (`N50=924431`, `assembly_size=12157105`)
- `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: 8/8 Playwright responsive/theme tests PASS
