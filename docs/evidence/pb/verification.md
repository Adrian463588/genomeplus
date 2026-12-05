# Predictive Breeding (`GP-PB`, `PB-01`..`PB-10`) Verification Summary

## Requirement Traceability Matrix (RTM)

| Requirement | Implementation | Tests & Evidence | Status |
| --- | --- | --- | --- |
| **PB-01 / PB-02** Taxonomic, ploidy & identity guard | `crates/workbench/src/pb.rs` (`check_compatibility`, `is_ambiguous_or_geographic_only`) | `predictive_breeding.rs::pb01_pb02_compatibility_blocks_cross_species_ambiguous_and_ploidy_mismatch` | PASS |
| **PB-03 / PB-08** Apple, Mango, Sheep, Rice & Coffee origin/cultivar distinction | `scripts/provision_pb_data.py`, `crates/workbench/src/pb.rs::summarize_coffee_origin_vs_cultivar`, `workspace/predictive_breeding.rs` | `predictive_breeding.rs::pb08_real_apple_mango_sheep_rice_and_coffee_origin_distinction`, `verify_pb.py` | PASS |
| **PB-04** Unit-aligned observed parent comparison (zero superiority score) | `crates/workbench/src/pb.rs::compare_parents`, `apps/desktop/src/breeding.tsx` | `predictive_breeding.rs::pb04_parent_comparison_aligns_units_preserves_missingness_and_never_ranks` | PASS |
| **PB-05** Clean-room `AlphaSimR`-aligned seeded neutral sandbox (`SYN-*`) | `crates/workbench/src/pb.rs::run_neutral_inheritance_sandbox` (`SplitMix64`, `SYN-LOC-*`) | `predictive_breeding.rs::pb05_neutral_sandbox_matches_exact_mendelian_expectations_and_reproducibility`, `verify_pb.py` (`0.0` analytical diff, n=2000 MAE `0.00725`) | PASS |
| **PB-06** Topological observed pedigree generation timeline | `crates/workbench/src/pb.rs::compute_pedigree_timeline` (rejects cycles & `SYN-*`) | `predictive_breeding.rs::pb06_observed_pedigree_timeline_generations_and_synthetic_guard`, `verify_pb.py` (Soay 66 nodes, `F0..F2`) | PASS |
| **PB-07** Retrospective GBLUP Model Card + fold-wise naive baseline | `crates/workbench/src/pb.rs::evaluate_model_card` (`baseline_rmse`, `skill_score`, `mean_bias`, `calibration_slope`, `coverage_90`) | `predictive_breeding.rs::pb07_retrospective_model_card_computes_baseline_bias_and_coverage90`, `verify_pb.py` (`0.0` oracle delta) | PASS |
| **PB-09** Grounded bilingual KB (`KB-044`..`KB-050`) + isolated Ollama eval | `crates/workbench/data/knowledge_base.json` (50 entries), `crates/workbench/src/assistant.rs`, `scripts/eval_assistant.py` | `ai-eval-58.json`: `gemma4:e2b` `57/58` (98.28%), `qwen2.5-coder:3b` `55/58` (94.83%), `100%` valid citations | PASS |
| **PB-10** Additive schema `000004`, immutable domain events, FigCraft preview, UI, CI, hardened EXE & live WebView2 | `store.rs` (`m20261205_000004`), `design/predictive-breeding.figcraft`, `breeding.tsx`, `.github/workflows/ci.yml`, `native-smoke.json` | `migration_000004_pb_scenarios_cards_and_domain_events_persist`, `cargo-audit` (`0` vuln), `rea` (`guard_cf: enabled`, `exposed: 0`, `26` SQLite tables), Playwright `8/8`, `native_smoke.py --breeding-roundtrip` (`page_errors: []`) | PASS |

## Scientific & Scope Limitations

- All parent comparisons report historical observed trait summaries (`min`, `mean`, `max`, `n`, explicit `Missing`) strictly per `(trait_name, unit)` and never compute mate rankings or fertility probabilities.
- Neutral inheritance sandbox outputs simulate idealized unlinked diploid Mendelian segregation across fictional `SYN-LOC-*` loci only; linkage disequilibrium blocks, epistasis, maternal effects, and real G×E variances are explicitly excluded.
- GBLUP Model Cards evaluate retrospective cross-validation accuracy and calibration strictly against a fold-wise training-mean baseline without claiming prospective breeding gain.
- Authenticode code signing and clean-VM installer installation remain unexecuted (`no_clean_vm`).
