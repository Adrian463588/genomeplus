# AG5 Verification Record — Single-Cell Omics Sparse Engine (`R08 brisc` Adaptation)

- Date: 2026-12-05
- Status: **VERIFIED_PASS** (`R08` bounded CSR HVG + PCA + k-means + pseudobulk VERIFIED; `.h5ad` sparse extractor active via `anndata 0.13.5` / `h5py 3.14.0` while `brisc` native package cleanly flagged `false`)
- Scope:
  - Pure-Rust bounded sparse CSR engine (`crates/workbench/src/sc_sparse.rs`, preserving existing `single_cell.rs` & `sprint08` tests 100% untouched): streaming MatrixMarket `.mtx`/`.mtx.gz` reader with strict workstation memory guards (`MAX_NNZ = 5,000,000`, `MAX_CELLS_SPARSE = 50,000`, `MAX_GENES_SPARSE = 30,000`), HDF5 magic-byte `.h5ad` validation + bounded local `anndata`/`h5py` CSR extractor, MT% & min-genes QC, log1p-CP10K normalization, streaming CSR HVG mean/variance (`R08 hvg.pyx`), deterministic seeded PCA (`seed` configurable), k-means clustering, and pseudobulk marker summaries.
  - Additive `formats::inspect_file` support (`single_cell_mtx`, `h5ad`, `newick`, `phyloxml`, `hmmer_tblout`, `network_csv`, `regulatory_tsv`) + workspace wrappers (`workspace/single_cell_ag5.rs`), CLI `sc-check <probe|sparse-mtx>`, 2 typed Tauri IPCs (`sc_probe_h5ad_runtime`, `sc_run_sparse_pipeline`), FigCraft preview (`docs/evidence/ag5/ui-preview.png`), and `SparseSingleCellPanel` (`apps/desktop/src/sc-sparse-panel.tsx`) integrated inside `Expression`.

## Scientific & Security Checks
- **Deterministic Repeatability:** Seed `2026` run twice over 30 retained cells across 3 synthetic populations yielded bit-for-bit identical PCA scatter points and `[10, 10, 10]` clusters after filtering out 1 high-MT (`80% MT-ND1`) cell.
- **Real HDF5 `.h5ad` Roundtrip:** `ag5_real_h5ad_extraction_when_venv_anndata_present` built a genuine AnnData `.h5ad` file via `output/rna-venv` and extracted CSR into `run_sparse_sc_pipeline` (`6` retained cells, `input_format = "h5ad"`).
- **Guardrails:** Corrupt HDF5 signatures, missing `%%MatrixMarket` headers, oversized `100,000 x 100,000` matrices, and cross-project `sc_run_sparse_pipeline` requests are rejected cleanly.

## Commands Executed
- `cargo fmt --all -- --check`: PASS
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS (0 warnings)
- `cargo test -p genomeplus-workbench --test ag5_single_cell_sparse --offline --locked`: 4/4 PASS
- `cargo test --workspace --offline --locked`: 55/55 PASS (`32` Baseline + `6` AG1 + `6` AG2 + `4` AG3 + `3` AG4 + `4` AG5; `3` ignored preserved)
- `genomeplus-workbench sc-check probe`: `{"available":true,"anndata_version":"0.13.5","h5py_version":"3.14.0","brisc_installed":false,...}`
- `apps/desktop`: `npm run typecheck && npm run build && npm run test:e2e`: 8/8 Playwright responsive/theme tests PASS
