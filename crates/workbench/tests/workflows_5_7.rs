use genomeplus_workbench::{annotation, benchmark, rnaseq};
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn giab_hg002_benchmark_matches_recorded_summary() {
    let root = repo_root();
    let dir = root.join("output/hg002-region-verified");
    let res = benchmark::run_giab_concordance(
        &dir.join("calls.vcf.gz"),
        &dir.join("truth.vcf.gz"),
        &dir.join("region.confident.bed"),
        "chr20:10100001-10200000",
        "GRCh38 chr20",
    )
    .unwrap();
    assert_eq!(res.confident_bases, 98_273);
    assert_eq!(res.snv.tp, 182);
    assert_eq!(res.snv.fp, 0);
    assert_eq!(res.snv.fn_count, 0);
    assert_eq!(res.snv.f1, Some(1.0));
    assert_eq!(res.indel.tp, 38);
    assert_eq!(res.indel.fp, 1);
    assert_eq!(res.indel.fn_count, 5);
    assert!((res.indel.f1.unwrap() - (76.0 / 82.0)).abs() < 1e-6);

    // Reject self-comparison
    assert!(
        benchmark::run_giab_concordance(
            &dir.join("truth.vcf.gz"),
            &dir.join("truth.vcf.gz"),
            &dir.join("region.confident.bed"),
            "chr20:10100001-10200000",
            "GRCh38 chr20",
        )
        .is_err()
    );
}

#[test]
fn clinvar_annotation_preserves_missingness_and_positive_matches() {
    let root = repo_root();
    let hg_calls = root.join("output/hg002-region-verified/calls.vcf.gz");
    let regional_clinvar = root.join("data/D04/clinvar_20261129_chr20.vcf.gz");
    let neg = annotation::annotate_with_clinvar(&hg_calls, &regional_clinvar, None).unwrap();
    assert_eq!(neg.total_calls, 221);
    assert_eq!(neg.annotated_calls, 0);
    assert!(neg.records.iter().all(|r| r.missing_notice.is_some()));

    let pos_calls = root.join("data/D02/HG002_GRCh38_v5.0q_chr20_positive_check.vcf.gz");
    let pos_clinvar = root.join("data/D04/clinvar_20261129_chr20_positive_check.vcf.gz");
    let pos = annotation::annotate_with_clinvar(&pos_calls, &pos_clinvar, None).unwrap();
    assert_eq!(pos.total_calls, 633);
    assert_eq!(pos.annotated_calls, 13);
}

#[test]
fn pasilla_rnaseq_validates_and_runs_pydeseq2() {
    let root = repo_root();
    let counts = root.join("data/D05/pasilla_gene_counts.tsv.gz");
    let meta = root.join("data/D05/pasilla_sample_annotation.csv");
    let validation = rnaseq::validate_rnaseq_inputs(&counts, &meta).unwrap();
    assert!(validation.valid);
    assert_eq!(validation.total_genes, 14_599);

    let res = rnaseq::run_pydeseq2(&root, &counts, &meta).unwrap();
    assert_eq!(res.engine, "PyDESeq2");
    assert_eq!(res.engine_version, "0.5.4");
    assert_eq!(res.input_genes, 14_599);
    assert_eq!(res.genes_after_prefilter, 9_921);
    assert_eq!(res.adjusted_p_values, 8_382);
    assert_eq!(res.adjusted_p_below_alpha, 1_113);
    assert_eq!(res.pca_points.len(), 7);
    assert_eq!(res.heatmap_rows.len(), 24);
    assert!(!res.top_genes.is_empty());
}
