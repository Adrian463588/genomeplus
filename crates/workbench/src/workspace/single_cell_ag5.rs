//! Workspace-scoped wrappers for AG5 Single-Cell Sparse Engine (`sc_sparse.rs`).

use crate::{Error, Workspace, sc_sparse};
use std::path::PathBuf;

impl Workspace {
    pub async fn sc_probe_h5ad_runtime(&self) -> sc_sparse::H5adRuntimeCapability {
        let root = self.0.root.clone();
        tokio::task::spawn_blocking(move || sc_sparse::detect_h5ad_runtime(&root))
            .await
            .unwrap_or_else(|_| sc_sparse::detect_h5ad_runtime(std::path::Path::new(".")))
    }

    pub async fn sc_run_sparse_pipeline(
        &self,
        project_id: i64,
        matrix_file_id: i64,
        barcodes_file_id: Option<i64>,
        features_file_id: Option<i64>,
        config: sc_sparse::SparseScConfig,
    ) -> Result<sc_sparse::SparseSingleCellResult, Error> {
        let pf = self.project_file(project_id, matrix_file_id).await?;
        let bc_path = match barcodes_file_id {
            Some(id) => Some(PathBuf::from(self.project_file(project_id, id).await?.path)),
            None => None,
        };
        let ft_path = match features_file_id {
            Some(id) => Some(PathBuf::from(self.project_file(project_id, id).await?.path)),
            None => None,
        };

        let mat_path = PathBuf::from(&pf.path);
        let is_h5ad = pf.name.to_ascii_lowercase().ends_with(".h5ad");
        let root = self.0.root.clone();

        let res = tokio::task::spawn_blocking(
            move || -> Result<sc_sparse::SparseSingleCellResult, Error> {
                let (csr, fmt) = if is_h5ad {
                    (sc_sparse::load_h5ad_csr(&root, &mat_path)?, "h5ad")
                } else {
                    (
                        sc_sparse::load_mtx_csr(
                            &mat_path,
                            bc_path.as_deref(),
                            ft_path.as_deref(),
                            config.genes_as_rows,
                        )?,
                        "mtx",
                    )
                };
                sc_sparse::run_sparse_sc_pipeline(&csr, &config, fmt)
            },
        )
        .await
        .map_err(|_| Error::Invalid("Sparse single-cell task interrupted."))??;

        self.record_audit(
            Some(project_id),
            "sc_sparse_completed",
            &format!(
                "fmt={} retained={}/{} k={}",
                res.input_format, res.n_cells_retained, res.n_cells_raw, res.k_clusters
            ),
        )
        .await;
        Ok(res)
    }
}
