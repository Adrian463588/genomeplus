use genomeplus_workbench::{Workspace, network, phylo};
use std::path::PathBuf;
use tempfile::tempdir;

#[test]
fn ag7_newick_and_phyloxml_roundtrip_preserve_topology_lengths_and_ids() {
    let nwk = "((TaxA:0.125000000,TaxB:0.250000000)CladeAB:0.050000000,TaxC:0.375000000)Root;";
    let insp = phylo::inspect_tree_str(nwk, Some("newick")).unwrap();
    assert_eq!(insp.format, "newick");
    assert_eq!(insp.leaf_count, 3);
    assert_eq!(insp.node_count, 5);
    assert!((insp.total_branch_length - 0.80).abs() < 1e-9);

    // Roundtrip PhyloXML -> parse -> Newick must match topology & branch lengths
    let xml_roundtrip =
        phylo::inspect_tree_str(&insp.canonical_phyloxml, Some("phyloxml")).unwrap();
    assert_eq!(xml_roundtrip.leaf_count, insp.leaf_count);
    assert_eq!(xml_roundtrip.node_count, insp.node_count);
    assert!((xml_roundtrip.total_branch_length - insp.total_branch_length).abs() < 1e-9);
    assert_eq!(xml_roundtrip.canonical_newick, insp.canonical_newick);

    // Conditional cross-check against R10 forester tol_156.xml if cached
    let tol_xml = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.research_cache/ag/R10_forester/forester/data/tol_156.xml");
    if let Ok(canon) = std::fs::canonicalize(&tol_xml) {
        let tol = phylo::inspect_tree_file(&canon).unwrap();
        assert_eq!(tol.format, "phyloxml");
        assert!(tol.leaf_count >= 150, "Expected 156+ leaves in tol_156.xml");
    }

    assert!(phylo::inspect_tree_str("(A,B;", Some("newick")).is_err());
    assert!(phylo::inspect_tree_str("<clade><name>X</name>", Some("phyloxml")).is_err());
}

#[test]
fn ag7_microbetrace_network_filters_edges_preserves_ids_and_states_non_causal() {
    let dir = tempdir().unwrap();
    let net_path = dir.path().join("edges.csv");
    std::fs::write(
        &net_path,
        "source,target,distance,evidence_id,relation\nS1,S2,1.5,EV-1,snp_dist\nS2,S3,4.0,EV-2,snp_dist\nS4,S5,12.5,EV-3,snp_dist\n",
    )
    .unwrap();
    let canon = std::fs::canonicalize(&net_path).unwrap();
    let g = network::build_evidence_network(&canon, 5.0, "cluster-test").unwrap();
    assert_eq!(g.total_raw_edges, 3);
    assert_eq!(g.filtered_edge_count, 2);
    assert_eq!(g.node_count, 3);
    assert_eq!(g.component_count, 1);
    assert!(g.non_causal_notice.contains("do not establish"));

    let exported = network::format_network_csv(&g.edges);
    assert!(exported.contains("S1,S2,1.5,EV-1,snp_dist"));
    assert!(!exported.contains("S4,S5"));

    // Conditional cross-check against R14 MicrobeTrace fixture
    let mt = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.research_cache/ag/R14_MicrobeTrace/cypress/fixtures/performance/average-graph-links.csv");
    if let Ok(c) = std::fs::canonicalize(&mt) {
        let mres = network::build_evidence_network(&c, 6.0, "microbetrace-avg").unwrap();
        assert!(mres.total_raw_edges >= 3000);
        assert!(mres.filtered_edge_count > 0);
        assert!(mres.filtered_edge_count < mres.total_raw_edges);
    }
}

#[tokio::test]
async fn ag7_workspace_migration_000007_persistence_and_acl() {
    let dir = tempdir().unwrap();
    let ws = Workspace::open(dir.path()).await.unwrap();
    let p1 = ws.create_project("EvoProj").await.unwrap();
    let p2 = ws.create_project("ForeignProj").await.unwrap();

    let tree_path = dir.path().join("sample.phyloxml");
    std::fs::write(
        &tree_path,
        "<?xml version=\"1.0\"?><phyloxml><phylogeny><clade><name>Root</name><clade><name>Tip1</name><branch_length>0.1</branch_length></clade><clade><name>Tip2</name><branch_length>0.2</branch_length></clade></clade></phylogeny></phyloxml>",
    )
    .unwrap();
    let net_path = dir.path().join("links.csv");
    std::fs::write(
        &net_path,
        "source,target,distance,evidence_id,relation\nTip1,Tip2,0.3,EV-10,patristic\n",
    )
    .unwrap();

    let tree_pf = ws
        .register_project_file(p1.id, None, None, "phyloxml", &tree_path, None)
        .await
        .unwrap();
    let net_pf = ws
        .register_project_file(p1.id, None, None, "network_csv", &net_path, None)
        .await
        .unwrap();

    let t = ws.evo_inspect_tree(p1.id, tree_pf.id).await.unwrap();
    assert_eq!(t.leaf_count, 2);
    let g = ws
        .evo_build_network(p1.id, net_pf.id, 1.0, "phylo-links".into())
        .await
        .unwrap();
    assert_eq!(g.filtered_edge_count, 1);

    let saved = ws.evo_list_graph_edges(p1.id).await.unwrap();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].evidence_id, "EV-10");

    let csv_out = ws.evo_export_network(p1.id, "csv".into()).await.unwrap();
    assert!(csv_out.content.contains("Tip1,Tip2,0.3,EV-10,patristic"));
    assert!(csv_out.non_causal_notice.contains("do not establish"));

    assert!(ws.evo_inspect_tree(p2.id, tree_pf.id).await.is_err());
    assert!(ws.evo_list_graph_edges(p2.id).await.unwrap().is_empty());
}
