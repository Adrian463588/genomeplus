# AG3 Verification Record — Variant Intelligence (`R07 ferro-hgvs` Clean-Room + `R02 DeepVariant` Registry)

- Date: 2026-12-05
- Status: **VERIFIED_PASS** (`R07` clean-room parser/normalizer VERIFIED; `R02` model registry, species guard, and gVCF `<*>` inspector VERIFIED; Docker/WSL `run_deepvariant` cleanly gated `unavailable` on host)
- Scope:
  - Pure-Rust clean-room HGVS parser, validator, 3'-shifter, and VCF-to-g.HGVS converter (`crates/workbench/src/hgvs.rs`, zero `axum` / web-service deps): RefSeq/Ensembl/LRG/Assembly accessions, `g.`/`c.`/`n.`/`r.`/`p.`/`m.` coordinates, intronic/UTR/unknown/identity syntax, actionable error codes (`E1001..E1008`, `E3001`, `E3002`), SPDI/IVS rejection, self-revcomp `delins -> inv` canonicalization, repeat-tract `ins -> dup`, and exact HGVS 3'-shift rotation invariant against FASTA windows.
  - Pure-Rust DeepVariant 1.10.0 release profile registry, honest Docker/WSL2 runtime detector, strict non-human species guard (`E_SPECIES_MODEL_UNSUPPORTED` unless `custom_checkpoint` supplied), and gVCF `<*>` / `INFO/END` block inspector (`crates/workbench/src/deepvariant.rs`).
  - Workspace handlers (`crates/workbench/src/workspace/variant_intel.rs`) reusing indexed `.fai` `formats::fetch_fasta_region` + CLI `hgvs-check <inspect|dv-probe|gvcf-stats>` + 6 typed Tauri IPCs (`hgvs_inspect`, `hgvs_from_vcf`, `variant_probe_deepvariant`, `variant_list_deepvariant_models`, `variant_validate_deepvariant_preflight`, `variant_inspect_gvcf`) + FigCraft spec/preview (`docs/evidence/ag3/ui-preview.png`) + `apps/desktop/src/hgvs-panel.tsx` wired inside existing `Variants` explorer alongside a `Derive g.HGVS` detail action.

## Scientific & Security Checks
- **`R07 ferro-hgvs` / `biocommons-normalize` Parity:** `NG_029146.1:g.6494delG` on `GCTGGGGTAAG` shifted `+2 bp 3'` to `NG_029146.1:g.6496del` (`shifted_steps: 2`, `reference_checked: true`); `c.1_3delATGinsCAT` canonicalized to `c.1_3inv`; SPDI & retracted `IVS` rejected with diagnostic error codes; mismatch (`E3002`) & bounds (`E3001`) enforced.
- **`R02 DeepVariant` Species Guard & gVCF Integrity:** `Coffea arabica` blocked on built-in `WGS` model (`E_SPECIES_MODEL_UNSUPPORTED`) unless custom checkpoint provided; gVCF `<*>` blocks track `INFO/END` bp span and `./.` missingness without coercing to `0/0`; GIAB HG002 concordant benchmark (`182 SNV TP`, `38 INDEL TP`) preserved.

## Commands Executed
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
- `cargo test -p genomeplus-workbench --test ag3_variant_intel --offline --locked`: 4/4 PASS
- `cargo test --workspace --offline --locked`: 48/48 PASS (`32` Baseline + `6` AG1 + `6` AG2 + `4` AG3; `3` ignored preserved)
- `genomeplus-workbench hgvs-check inspect "NG_029146.1:g.6494delG" "GCTGGGGTAAG" 6490`: `"normalized":"NG_029146.1:g.6496del","shifted_steps":2`
- `genomeplus-workbench hgvs-check dv-probe`: PASS (honest `available: false` when Docker `google/deepvariant` & WSL2 `run_deepvariant` absent)
- `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: 8/8 Playwright responsive/theme tests PASS
