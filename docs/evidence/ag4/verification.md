# AG4 Verification Record — Cohort Genotype–Phenotype Explorer (`R05 gpf` Clean-Room Adaptation)

- Date: 2026-12-05
- Status: **VERIFIED_PASS** (`R05` domain adaptation clean-room implemented without GPL Python code)
- Scope:
  - Pure-Rust cohort query & pedigree audit engine (`crates/workbench/src/cohort_query.rs`) reusing existing SeaORM tables (`germplasm_accessions`, `phenotype_observations`, `pedigree_edges`, `project_files`) with zero destructive schema edits.
  - Strictly separates `(trait_name, unit)` groups (`mixed_unit_traits` alerted explicitly), separates `NA`/`missing` records without zero-imputation, detects directed pedigree cycles (3-color DFS) and cross-species/cross-ploidy parentage mismatches, and maps VCF sample genotypes onto project pedigree trios (`child, sire, dam`) preserving `./.` missing calls (`AmbiguousMissing`, never coerced to `0/0`).
  - Workspace handlers (`crates/workbench/src/workspace/cohort.rs`) enforcing project ACL isolation, CLI `cohort-check trio-vcf`, 3 typed Tauri IPCs (`cohort_query_phenotypes`, `cohort_audit_pedigree`, `cohort_query_trio_genotypes`), FigCraft preview (`docs/evidence/ag4/ui-preview.png`), and lazy-loaded `CohortExplorer` (`apps/desktop/src/cohort-explorer.tsx`, `2.79 kB` gzip) under **Research -> Cohort explorer**.

## Scientific & Security Checks
- Heterogeneous units (`Yield` in `g` vs `kg`) strictly partitioned; `NA` records explicitly tallied as missing.
- Pedigree cycle (`A <-> B`) & `4x Coffea arabica x 2x Coffea canephora` parentage mismatch detected cleanly.
- VCF trio scan (`child=0/1, sire=./., dam=0/0`) classifies strictly as `AmbiguousMissing` (`sire_gt: None`) rather than false `DeNovoCandidate`.
- Cross-project ACL isolation rejects querying foreign project germplasm or VCF files.

## Commands Executed
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
- `cargo test -p genomeplus-workbench --test ag4_cohort_query --offline --locked`: 3/3 PASS
- `cargo test --workspace --offline --locked`: 51/51 PASS (`32` Baseline + `6` AG1 + `6` AG2 + `4` AG3 + `3` AG4; `3` ignored preserved)
- `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: 8/8 Playwright responsive/theme tests PASS
