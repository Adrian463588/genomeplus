use genomeplus_workbench::{genetics, pangenome, single_cell};
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn pedigree_and_population_hwe_exact_match() {
    let sim = genetics::simulate_pedigree("autosomal_recessive", "Aa", "Aa").unwrap();
    assert!((sim.affected_probability - 0.25).abs() < 1e-12);
    assert!((sim.carrier_probability - 0.50).abs() < 1e-12);
    assert!((sim.unaffected_probability - 0.25).abs() < 1e-12);

    let x_sim = genetics::simulate_pedigree("x_linked_recessive", "XAXa", "XAY").unwrap();
    assert!((x_sim.affected_probability - 0.25).abs() < 1e-12);
    assert!((x_sim.carrier_probability - 0.25).abs() < 1e-12);

    let pop =
        genetics::analyze_vcf_population(&repo_root().join("fixtures/sprint08/pop_sample.vcf"))
            .unwrap();
    assert_eq!(pop.sample_count, 12);
    assert_eq!(pop.variants_analyzed, 4);
    assert_eq!(pop.loci[0].id, "rs_hwe_ok");
    assert_eq!(pop.loci[0].af, Some(0.5));
    assert_eq!(pop.loci[0].ho, Some(0.5));
    assert!((pop.loci[0].hwe_exact_p.unwrap() - 1.0).abs() < 1e-9);
    // All 12 samples 0/1 -> excess heterozygotes -> exact Wigginton HWE p = 0.0018564018
    assert!((pop.loci[1].hwe_exact_p.unwrap() - 0.0018564017756372046).abs() < 1e-9);
    assert_eq!(pop.loci[2].n_missing, 2);
    assert!((pop.loci[2].hwe_exact_p.unwrap() - 0.573231721838533).abs() < 1e-9);
    assert_eq!(pop.loci[3].af, Some(1.0));
}

#[test]
fn single_cell_clusters_three_populations_cleanly() {
    let sc = single_cell::analyze_single_cell(
        &repo_root().join("fixtures/sprint08/single_cell_3clusters.csv"),
        3,
    )
    .unwrap();
    assert_eq!(sc.total_cells, 30);
    assert_eq!(sc.retained_cells, 30);
    assert_eq!(sc.k_clusters, 3);
    assert!(sc.silhouette_score.unwrap() > 0.8);
    assert_eq!(sc.clusters.iter().map(|c| c.cell_count).sum::<usize>(), 30);
    assert!(sc.clusters.iter().all(|c| c.cell_count == 10));
}

#[test]
fn pangenome_gfa_detects_bubbles_and_paths() {
    let pg = pangenome::inspect_gfa(&repo_root().join("fixtures/sprint08/hla_bubble.gfa")).unwrap();
    assert_eq!(pg.segment_count, 7);
    assert_eq!(pg.link_count, 8);
    assert_eq!(pg.path_count, 3);
    assert!(!pg.has_cycles);
    assert_eq!(pg.bubble_junction_count, 3);
    assert_eq!(pg.paths[0].name, "H1_ref");
    assert_eq!(pg.paths[0].total_bases, 39);
}
