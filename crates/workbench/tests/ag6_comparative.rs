use genomeplus_workbench::{
    Workspace,
    comparative::{detect_hmmer, extract_ortholog_subgroups, import_orthofisher_hits},
};
use std::{collections::HashSet, fs, path::Path};
use tempfile::tempdir;

#[test]
fn ag6_orthosnap_r12_published_sample_and_paralog_ambiguity() {
    // Conditional cross-check against R12 OG0000005 published tree & FASTA when present
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tree_rel = manifest.join(
        "../../.research_cache/ag/R12_orthosnap/samples/OG0000005.ampersand_delimiter.treefile",
    );
    let fa_rel = manifest
        .join("../../.research_cache/ag/R12_orthosnap/samples/OG0000005.ampersand_delimiter.fa");
    if tree_rel.is_file() && fa_rel.is_file() {
        let tree_abs = fs::canonicalize(&tree_rel).unwrap();
        let fa_abs = fs::canonicalize(&fa_rel).unwrap();
        let res = extract_ortholog_subgroups(&tree_abs, &fa_abs, "&", 3, 70.0)
            .expect("orthosnap OG0000005");
        assert!(!res.subgroups.is_empty());
        assert!(res.paralog_ambiguity_count > 0);
        for sg in &res.subgroups {
            let taxa: HashSet<&str> = sg.members.iter().map(|m| m.taxon.as_str()).collect();
            assert_eq!(
                taxa.len(),
                sg.members.len(),
                "Subgroup must be strictly single-copy"
            );
            assert!(sg.members.iter().all(|m| !m.sequence_sha256.is_empty()));
        }
    }

    // Synthetic paralog ambiguity & SHA provenance verification
    let dir = tempdir().expect("tempdir");
    let tree = dir.path().join("og.tree");
    fs::write(
        &tree,
        "(((SpA|g1:0.1,SpB|g1:0.1,SpC|g1:0.1)95:0.2,(SpA|g2:0.1,SpA|g3:0.1)99:0.2)100:0.1);",
    )
    .unwrap();
    let fa = dir.path().join("og.fa");
    fs::write(
        &fa,
        ">SpA|g1\nMKTLL\n>SpB|g1\nMKTLL\n>SpC|g1\nMKTAA\n>SpA|g2\nMGGGG\n>SpA|g3\nMTTTT\n",
    )
    .unwrap();

    let syn = extract_ortholog_subgroups(&tree, &fa, "|", 3, 80.0).expect("extract");
    assert_eq!(syn.subgroups.len(), 1);
    assert_eq!(syn.subgroups[0].taxa_count, 3);
    assert_eq!(syn.paralog_ambiguity_count, 2);
}

#[test]
fn ag6_orthofisher_hmmer_tblout_thresholds_and_sha_provenance() {
    let _cap = detect_hmmer();
    let dir = tempdir().expect("tempdir");
    let tbl = dir.path().join("hits.tblout");
    fs::write(
        &tbl,
        concat!(
            "# target name accession query name accession E-value score bias\n",
            "SpA_gene1 - HMM_BUSCO_1 - 1.2e-40 155.0 0.1\n",
            "SpB_gene1 - HMM_BUSCO_2 - 2.0e-30 120.0 0.0\n",
            "SpB_gene2 - HMM_BUSCO_2 - 3.0e-25 110.0 0.0\n",
            "Noise_gene - HMM_BUSCO_1 - 0.5 18.0 0.0\n"
        ),
    )
    .unwrap();
    let fa = dir.path().join("prot.fa");
    fs::write(
        &fa,
        ">SpA_gene1\nMAAA\n>SpB_gene1\nMCCC\n>SpB_gene2\nMDDD\n>Noise_gene\nMZZZ\n",
    )
    .unwrap();

    let rep = import_orthofisher_hits(&tbl, &fa, 1e-5, 50.0).expect("import tblout");
    assert_eq!(rep.total_raw_hits, 4);
    assert_eq!(rep.passed_hits, 3);
    assert_eq!(rep.hits[0].status, "single_copy");
    assert!(!rep.hits[0].sequence_sha256.is_empty());
    assert_eq!(rep.hits[1].status, "paralog_ambiguous");
    assert_eq!(rep.hits[3].status, "below_threshold");
}

#[tokio::test]
async fn ag6_workspace_migration_000006_persistence_and_acl() {
    let dir = tempdir().expect("tempdir");
    let ws = Workspace::open(dir.path()).await.expect("open");
    let p1 = ws.create_project("AG6 Comp P1").await.expect("p1");
    let p2 = ws.create_project("AG6 Comp P2").await.expect("p2");

    let tree = dir.path().join("t.nwk");
    fs::write(&tree, "(SpA|a1:0.1,SpB|b1:0.1)100:0.1;").unwrap();
    let fa = dir.path().join("s.fa");
    fs::write(&fa, ">SpA|a1\nACGT\n>SpB|b1\nACGA\n").unwrap();

    let pf_t = ws
        .register_project_file(p1.id, None, None, "newick", &tree, None)
        .await
        .expect("reg nwk");
    let pf_f = ws
        .register_project_file(p1.id, None, None, "fasta", &fa, None)
        .await
        .expect("reg fa");

    let out = ws
        .comparative_run_orthosnap(p1.id, pf_t.id, pf_f.id, "|".into(), 2, 70.0)
        .await
        .expect("run orthosnap");
    assert_eq!(out.subgroups.len(), 1);

    let saved = ws.comparative_list_groups(p1.id).await.expect("list");
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].members.len(), 2);
    assert!(ws.comparative_list_groups(p2.id).await.unwrap().is_empty());
    assert!(
        ws.comparative_run_orthosnap(p2.id, pf_t.id, pf_f.id, "|".into(), 2, 70.0)
            .await
            .is_err()
    );
}
