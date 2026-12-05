# ADR-002: Predictive Breeding Extension (`GP-PB` over `GP-RFC-013`) & Event-Driven Boundaries

- **Status:** Accepted
- **Date:** 2026-12-05
- **Supersedes / Extends:** [ADR-001-breeding-expansion-architecture.md](ADR-001-breeding-expansion-architecture.md)

## Context

`GP-RFC-013-BREEDING` (B0–B8) delivered core breeding schema (`migration 000003`), BrAPI v2.1 / MIAPPE interoperability, and pure-Rust quantitative genetics (`quantgen.rs`: VanRaden GRM, Jacobi PCA, LD $r^2$, OLS GWAS, GBLUP CV, Henderson pedigree $A$-matrix).

The **`GP-PB` (`GenomePlus_Predictive_Breeding`, `PB-01`..`PB-10`)** specification pack adds:
1. Strict taxonomic & ploidy parental compatibility validation (`Bos taurus` × `Ovis aries` blocked; ambiguous geographic/trade names like `Kintamani` or `IRC45` rejected; same-species disclaimer displayed).
2. Side-by-side observed **Parent Comparison Workbench** (unit-aligned traits, explicit missingness, zero invented scores, no biological mate-ranking prescriptions).
3. Multi-generation **Observed Pedigree Timeline** (`F0`, `F1`, `F2`, ... generation depth) separated cleanly from synthetic scenarios.
4. Seeded neutral Mendelian & quantitative **Inheritance Research Sandbox** (`SYN-*` IDs, exact analytical vs `SplitMix64` empirical comparison matching `AlphaSimR` equations).
5. Retrospective **Model Evaluation Card** (naive fold-mean baseline, RMSE/MAE skill score, bias, empirical 90% interval coverage, explicit non-prospective warning).
6. Expanded real multi-species profiles (`Malus domestica` apple, `Mangifera indica` mango, `Ovis aries` sheep, `Oryza sativa` field phenotypes, Coffee cultivar vs geographic origin separation).

## Decision

1. **Preserve & Extend (`migration 000004`)**: Retain `000001`–`000003` untouched. Add additive SeaORM migration `m20261205_000004_predictive_breeding` introducing three tables:
   - `pb_synthetic_scenarios`: stores immutable `SYN-*` fictional locus scenarios strictly separate from `germplasm_accessions`.
   - `pb_model_cards`: persists retrospective CV calibration & baseline skill metrics.
   - `domain_events`: appends correlation-ID-linked immutable domain events (`BundleExchanged`, `AccessionCompatibilityChecked`, `ParentComparisonBuilt`, `PedigreeTimelineBuilt`, `SyntheticScenarioCompleted`, `ModelEvaluationCompleted`, `BreedingReportExported`) alongside `audit_events`.
2. **Hexagonal Pure-Domain Separation (`pb.rs`)**: All PB mathematical and validation rules (`check_compatibility`, `compare_parents`, `compute_pedigree_timeline`, `run_neutral_inheritance_sandbox`, `evaluate_model_card`, `analyze_coffee_origin_vs_cultivar`) live in pure Rust (`crates/workbench/src/pb.rs`) with zero I/O or UI coupling.
3. **Safety Invariants**:
   - Observed (`germplasm_accessions`, `phenotype_observations`) and simulated (`SYN-*`) records remain disjoint at schema and IPC levels.
   - Never generate automated mating pair rankings or guaranteed offspring claims.
   - Retain all existing UI tabs, IPC handlers, and test suites identically.
