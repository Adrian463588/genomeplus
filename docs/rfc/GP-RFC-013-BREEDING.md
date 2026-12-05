# GP-RFC-013-BREEDING — Computational Genomics & Precision Breeding Architecture RFC

- **Status:** Accepted for implementation (2026-12-05)
- **Baseline:** Preserves GP-01 through GP-14, existing Tauri v2 + React + TypeScript + Vite shell, SeaORM SQLite (`m20261205_000001_workspace`, `m20261205_000002_full_workbench`), and Pastel Scientific Bento design tokens.

## 1. Architecture Boundaries

```mermaid
flowchart TD
    UI[React UI: Precision Breeding Workspace] --> IPC[Typed Tauri v2 Commands]
    CLI[genomeplus-workbench CLI] --> LIB[crates/workbench]
    IPC --> LIB
    LIB --> BREED[breeding.rs: Germplasm, Trials, Phenotypes, BrAPI v2.1, MIAPPE, WCR]
    LIB --> QG[quantgen.rs: Genotype QC, VanRaden GRM, Jacobi PCA, LD, OLS GWAS, GBLUP CV, Henderson A]
    LIB --> STORE[store.rs: Additive Migration m20261205_000003_breeding_expansion]
    BREED --> REPORT[Offline HTML / JSON / Formula-Safe CSV Reports]
    QG --> REPORT
    STORE --> AI[Loopback Ollama Assistant + 43-entry SQLite FTS5 KB]
```

## 2. Core Principles

1. **Authoritative Rust Scientific Computing Layer**: All matrix algebra, genotype quality checks, relationship matrices, association tests, cross-validation, and pedigree recursions execute deterministically in safe Rust inside `crates/workbench`. React renders results and provenance without recalculating statistics.
2. **Additive Persistence**: Migration `m20261205_000003_breeding_expansion` adds five project-scoped tables (`germplasm_accessions`, `breeding_trials`, `phenotype_observations`, `pedigree_edges`, `trait_evidence`) without altering existing workspace migrations. Raw large files remain on local disk outside SQLite.
3. **Scientific Correctness & Ploidy Discipline**:
   - Diploid-only routines (such as VanRaden Method 1 GRM) reject `ploidy != 2` with an explicit error instead of silently treating hexaploid wheat (`ploidy=6`) or tetraploid lines as diploid.
   - Multi-allelic / missing dosages (`NA` / `.`) are tracked distinctly from reference homozygotes (`0`).
   - Model evaluations report held-out accuracy (`Pearson r`, `RMSE`, `MAE`, `R²`) using strict grouped accession K-fold and Leave-One-Environment-Out (LOEO) validation with explicit seed and uncertainty bounds.
   - Provenance distinguishes `observed`, `catalog`, `inferred`, and `simulated` evidence.
4. **Offline-First & Restricted IPC**: Project ownership is checked on every command; CSV/BrAPI parsers bound input size and reject cycles/path traversal.
