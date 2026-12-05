use flate2::{Compression, write::GzEncoder};
use genomeplus_workbench::{
    Workspace,
    sc_sparse::{
        SparseScConfig, detect_h5ad_runtime, load_h5ad_csr, load_mtx_csr, run_sparse_sc_pipeline,
    },
};
use std::{fs, io::Write, path::PathBuf, process::Command};
use tempfile::tempdir;

#[test]
fn ag5_mtx_and_gz_sparse_csr_qc_seed_determinism_and_3cluster_parity() {
    let dir = tempdir().expect("tempdir");
    // Build a 30-cell x 6-gene MatrixMarket dataset (genes as rows: 6 rows x 30 cols)
    // Cluster 0: cells 1..10 high on genes 1,2
    // Cluster 1: cells 11..20 high on genes 3,4
    // Cluster 2: cells 21..30 high on genes 5,6 (MT-ND1 high only on an extra filtered cell 31)
    let mut triplets: Vec<(usize, usize, f64)> = Vec::new();
    for c in 1..=10 {
        triplets.push((1, c, 80.0 + (c as f64)));
        triplets.push((2, c, 70.0));
        triplets.push((3, c, 1.0));
    }
    for c in 11..=20 {
        triplets.push((3, c, 90.0 + ((c - 10) as f64)));
        triplets.push((4, c, 75.0));
        triplets.push((5, c, 1.0));
    }
    for c in 21..=30 {
        triplets.push((5, c, 95.0 + ((c - 20) as f64)));
        triplets.push((2, c, 1.0));
    }
    // Cell 31 has 80% mitochondrial MT-ND1 counts -> filtered cleanly by max_mito_pct=50%
    triplets.push((6, 31, 80.0));
    triplets.push((1, 31, 20.0));

    let mtx = dir.path().join("matrix.mtx");
    let mut text = format!(
        "%%MatrixMarket matrix coordinate real general\n6 31 {}\n",
        triplets.len()
    );
    for (r, c, v) in &triplets {
        text.push_str(&format!("{r} {c} {v}\n"));
    }
    fs::write(&mtx, &text).expect("write mtx");

    let feats = dir.path().join("features.tsv");
    fs::write(
        &feats,
        "G1\tGENE1\tGene\nG2\tGENE2\tGene\nG3\tGENE3\tGene\nG4\tGENE4\tGene\nG5\tGENE5\tGene\nMT1\tMT-ND1\tGene\n",
    )
    .expect("write features");

    let mtx_gz = dir.path().join("matrix.mtx.gz");
    {
        let mut gz = GzEncoder::new(fs::File::create(&mtx_gz).unwrap(), Compression::default());
        gz.write_all(text.as_bytes()).unwrap();
        gz.finish().unwrap();
    }

    let csr = load_mtx_csr(&mtx, None, Some(&feats), true).expect("load mtx");
    let csr_gz = load_mtx_csr(&mtx_gz, None, Some(&feats), true).expect("load mtx.gz");
    assert_eq!(csr.n_cells, 31);
    assert_eq!(csr.n_genes, 6);
    assert_eq!(csr.data.len(), triplets.len());
    assert_eq!(csr.data, csr_gz.data);

    let cfg = SparseScConfig {
        k_clusters: 3,
        n_pcs: 3,
        top_hvgs: 6,
        min_genes: 2,
        min_counts: 10.0,
        max_mito_pct: 50.0,
        seed: 2026,
        genes_as_rows: true,
    };
    let r1 = run_sparse_sc_pipeline(&csr, &cfg, "mtx").expect("run 1");
    let r2 = run_sparse_sc_pipeline(&csr, &cfg, "mtx").expect("run 2");

    // Seed repeatability must be bit-for-bit identical
    assert_eq!(r1.points_preview, r2.points_preview);
    assert_eq!(r1.clusters, r2.clusters);
    assert_eq!(r1.n_cells_raw, 31);
    assert_eq!(r1.n_cells_retained, 30); // MT cell 31 filtered cleanly!
    let mut counts: Vec<usize> = r1.clusters.iter().map(|c| c.cell_count).collect();
    counts.sort_unstable();
    assert_eq!(counts, vec![10, 10, 10]);
}

#[test]
fn ag5_rejects_malformed_mtx_and_oversized_dimensions_and_corrupt_h5ad() {
    let dir = tempdir().expect("tempdir");
    let bad_mtx = dir.path().join("bad.mtx");
    fs::write(&bad_mtx, "NOT_MTX\n1 1 1\n").unwrap();
    assert!(load_mtx_csr(&bad_mtx, None, None, true).is_err());

    let huge = dir.path().join("huge.mtx");
    fs::write(
        &huge,
        "%%MatrixMarket matrix coordinate real general\n100000 100000 1\n1 1 1.0\n",
    )
    .unwrap();
    assert!(load_mtx_csr(&huge, None, None, true).is_err());

    let corrupt_h5ad = dir.path().join("bad.h5ad");
    fs::write(&corrupt_h5ad, b"NOT_HDF5_SIGNATURE").unwrap();
    assert!(load_h5ad_csr(dir.path(), &corrupt_h5ad).is_err());
}

#[test]
fn ag5_real_h5ad_extraction_when_venv_anndata_present() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cap = detect_h5ad_runtime(&root);
    if !cap.available {
        return;
    }
    let dir = tempdir().expect("tempdir");
    let h5ad_path = dir.path().join("tiny.h5ad");
    let py = cap.python_path.as_deref().unwrap();
    let py_code = "import sys, numpy as np, scipy.sparse as sp, anndata as ad; \
        X=sp.csr_matrix(np.array([[50,1,0,0],[48,2,0,0],[1,55,0,0],[0,60,1,0],[0,0,70,1],[0,0,65,2]],dtype=np.float32)); \
        a=ad.AnnData(X=X); a.obs_names=[f'C{i}' for i in range(6)]; a.var_names=['G1','G2','G3','MT-CO1']; a.write_h5ad(sys.argv[1])";
    let status = Command::new(py)
        .args(["-c", py_code, h5ad_path.to_string_lossy().as_ref()])
        .status()
        .expect("run py");
    assert!(status.success());

    let csr = load_h5ad_csr(&root, &h5ad_path).expect("load real h5ad");
    assert_eq!(csr.n_cells, 6);
    assert_eq!(csr.n_genes, 4);
    let res = run_sparse_sc_pipeline(
        &csr,
        &SparseScConfig {
            k_clusters: 3,
            n_pcs: 2,
            top_hvgs: 4,
            min_genes: 1,
            min_counts: 1.0,
            max_mito_pct: 50.0,
            seed: 7,
            genes_as_rows: false,
        },
        "h5ad",
    )
    .expect("run h5ad sc");
    assert_eq!(res.n_cells_retained, 6);
    assert_eq!(res.input_format, "h5ad");
}

#[tokio::test]
async fn ag5_workspace_sparse_sc_and_cross_project_acl() {
    let dir = tempdir().expect("tempdir");
    let ws = Workspace::open(dir.path()).await.expect("open");
    let p1 = ws.create_project("AG5 SC P1").await.expect("p1");
    let p2 = ws.create_project("AG5 SC P2").await.expect("p2");

    let mtx = dir.path().join("sc.mtx");
    fs::write(
        &mtx,
        concat!(
            "%%MatrixMarket matrix coordinate real general\n",
            "4 6 8\n",
            "1 1 50\n2 1 10\n",
            "1 2 48\n2 2 12\n",
            "3 3 60\n4 3 15\n",
            "3 4 58\n4 4 12\n",
        ),
    )
    .unwrap();
    // Wait: cols 5 & 6 have zero counts (filtered out cleanly, retaining 4 cells across k=2 clusters)
    let pf = ws
        .register_project_file(p1.id, None, None, "single_cell_mtx", &mtx, None)
        .await
        .expect("reg mtx");

    let res = ws
        .sc_run_sparse_pipeline(
            p1.id,
            pf.id,
            None,
            None,
            SparseScConfig {
                k_clusters: 2,
                n_pcs: 2,
                top_hvgs: 4,
                min_genes: 1,
                min_counts: 1.0,
                max_mito_pct: 50.0,
                seed: 1,
                genes_as_rows: true,
            },
        )
        .await
        .expect("run workspace sparse sc");
    assert_eq!(res.n_cells_raw, 6);
    assert_eq!(res.n_cells_retained, 4);

    assert!(
        ws.sc_run_sparse_pipeline(p2.id, pf.id, None, None, SparseScConfig::default())
            .await
            .is_err()
    );
}
