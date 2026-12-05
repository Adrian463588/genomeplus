use genomeplus_workbench::{
    Workspace,
    cohort_query::{
        CohortPhenotypeFilter, TrioInheritanceClass, audit_pedigree_graph, query_cohort_phenotypes,
        query_cohort_trio_genotypes,
    },
    store::{germplasm_accession, pedigree_edge, phenotype_observation},
};
use std::fs;
use tempfile::tempdir;

fn make_acc(code: &str, species: &str, ploidy: i64, origin: &str) -> germplasm_accession::Model {
    germplasm_accession::Model {
        id: 1,
        project_id: 1,
        accession_code: code.into(),
        name: code.into(),
        species: species.into(),
        ploidy,
        origin: origin.into(),
        breeding_program: "Test".into(),
        catalog_source: "WCR".into(),
        metadata_json: "{}".into(),
        created_at: 0,
    }
}

fn make_obs(
    code: &str,
    trait_name: &str,
    val: Option<&str>,
    unit: &str,
    env: &str,
) -> phenotype_observation::Model {
    phenotype_observation::Model {
        id: 1,
        project_id: 1,
        trial_id: None,
        accession_code: code.into(),
        trial_code: "T1".into(),
        environment_label: env.into(),
        trait_name: trait_name.into(),
        value: val.map(str::to_owned),
        unit: unit.into(),
        replicate: "1".into(),
        observation_type: "observed".into(),
        provenance_note: "trial sheet".into(),
        created_at: 0,
    }
}

fn make_edge(child: &str, sire: &str, dam: &str) -> pedigree_edge::Model {
    pedigree_edge::Model {
        id: 1,
        project_id: 1,
        child_code: child.into(),
        sire_code: sire.into(),
        dam_code: dam.into(),
        species: "Coffea arabica".into(),
        sex: "H".into(),
        notes: "".into(),
        created_at: 0,
    }
}

#[test]
fn ag4_unit_separation_missingness_and_pedigree_cycles_and_taxon_guards() {
    let accs = vec![
        make_acc("C1", "Coffea arabica", 4, "Ethiopia"),
        make_acc("C2", "Coffea arabica", 4, "Ethiopia"),
        make_acc("C3", "Coffea canephora", 2, "Uganda"),
    ];
    let obs = vec![
        make_obs("C1", "CupScore", Some("85.0"), "pts", "Highland"),
        make_obs("C2", "CupScore", Some("NA"), "pts", "Highland"),
        make_obs("C1", "Yield", Some("1200"), "g", "Highland"),
        make_obs("C2", "Yield", Some("1.5"), "kg", "Highland"),
    ];
    let rep = query_cohort_phenotypes(
        &accs,
        &obs,
        &CohortPhenotypeFilter {
            species: Some("Coffea arabica".into()),
            ..Default::default()
        },
    );
    assert_eq!(rep.matched_accessions, 2);
    assert_eq!(rep.mixed_unit_traits, vec!["Yield".to_string()]);
    assert_eq!(rep.groups.len(), 3); // CupScore(pts), Yield(g), Yield(kg) separated cleanly
    let cup = rep
        .groups
        .iter()
        .find(|g| g.trait_name == "CupScore")
        .unwrap();
    assert_eq!(cup.observed_count, 1);
    assert_eq!(cup.missing_count, 1);
    assert_eq!(cup.mean_value, Some(85.0));

    // Pedigree cycle + taxon/ploidy mismatch checks
    let edges = vec![
        make_edge("A", "B", "0"),
        make_edge("B", "A", "0"),    // directed cycle A <-> B
        make_edge("C1", "C3", "C2"), // C1(4x arabica) x C3(2x canephora) mismatch
    ];
    let audit = audit_pedigree_graph(&accs, &edges);
    assert!(audit.has_cycle);
    assert!(audit.cycle_nodes.contains(&"A".to_string()));
    assert!(audit.cycle_nodes.contains(&"B".to_string()));
    assert!(!audit.mismatch_warnings.is_empty());
}

#[test]
fn ag4_vcf_trio_queries_preserve_missing_genotypes_never_coerce_to_ref() {
    let dir = tempdir().expect("tempdir");
    let vcf = dir.path().join("trio.vcf");
    fs::write(
        &vcf,
        concat!(
            "##fileformat=VCFv4.2\n",
            "#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tp1\td1\tm1\n",
            "chr1\t10\t.\tA\tG\t99\tPASS\t.\tGT\t0/1\t0/0\t0/0\n",
            "chr1\t20\t.\tC\tT\t99\tPASS\t.\tGT\t0/1\t0/1\t0/0\n",
            "chr1\t30\t.\tG\tA\t99\tPASS\t.\tGT\t0/1\t./.\t0/0\n",
            "chr1\t40\t.\tT\tC\t99\tPASS\t.\tGT\t./.\t0/0\t0/0\n"
        ),
    )
    .expect("write vcf");

    let edges = vec![make_edge("p1", "d1", "m1")];
    let rep = query_cohort_trio_genotypes(&vcf, &edges, None, 100).expect("trio query");
    assert_eq!(rep.matched_trios, 1);
    assert_eq!(rep.scanned_loci, 4);
    assert_eq!(rep.missing_child_calls, 1);
    assert_eq!(rep.missing_parent_calls, 1);
    assert_eq!(
        rep.rows[0].classification,
        TrioInheritanceClass::DeNovoCandidate
    );
    assert_eq!(
        rep.rows[1].classification,
        TrioInheritanceClass::TransmittedSire
    );
    // Crucial GPF invariant: child=0/1, sire=./., dam=0/0 MUST be AmbiguousMissing, NEVER DeNovoCandidate!
    assert_eq!(
        rep.rows[2].classification,
        TrioInheritanceClass::AmbiguousMissing
    );
    assert_eq!(rep.rows[2].sire_gt, None);
    assert_eq!(
        rep.rows[3].classification,
        TrioInheritanceClass::AmbiguousMissing
    );
}

#[tokio::test]
async fn ag4_workspace_cohort_reuse_and_cross_project_acl_guard() {
    let dir = tempdir().expect("tempdir");
    let ws = Workspace::open(dir.path()).await.expect("open");
    let p1 = ws.create_project("AG4 Cohort P1").await.expect("p1");
    let p2 = ws.create_project("AG4 Cohort P2").await.expect("p2");

    let bundle = serde_json::json!({
        "brapiVersion": "2.1",
        "metadata": {"pagination": {"currentPage": 0, "pageSize": 4, "totalCount": 3, "totalPages": 1}, "status": []},
        "germplasm": [
            {"germplasmDbId": "G1", "germplasmName": "Bourbon", "accessionNumber": "C1", "species": "Coffea arabica", "ploidy": 4, "countryOfOriginCode": "ET", "breedingMethodDbId": "Selection"},
            {"germplasmDbId": "G2", "germplasmName": "Typica", "accessionNumber": "C2", "species": "Coffea arabica", "ploidy": 4, "countryOfOriginCode": "ET", "breedingMethodDbId": "Selection"}
        ],
        "trials": [
            {"trialDbId": "T1", "trialName": "Highland Plot", "commonCropName": "coffee", "trialDescription": "Sidama", "season": "2026", "additionalInfo": {"environmentLabel": "highland", "designType": "RCBD"}}
        ],
        "observations": [
            {"germplasmDbId": "G1", "trialDbId": "T1", "observationUnitName": "highland", "observationVariableName": "CupScore", "value": "86.5", "unit": "pts", "observationType": "observed", "additionalInfo": {"replicate": "1", "provenanceNote": "field"}},
            {"germplasmDbId": "G2", "trialDbId": "T1", "observationUnitName": "highland", "observationVariableName": "CupScore", "value": "85.5", "unit": "pts", "observationType": "observed", "additionalInfo": {"replicate": "1", "provenanceNote": "field"}}
        ]
    });
    ws.import_project_brapi(p1.id, &bundle.to_string())
        .await
        .expect("import brapi");

    let ped_csv = dir.path().join("ped.csv");
    fs::write(
        &ped_csv,
        "child_code,sire_code,dam_code,species,sex,notes\nC2,C1,0,Coffea arabica,H,F1\n",
    )
    .unwrap();
    ws.import_pedigree_csv(p1.id, &ped_csv)
        .await
        .expect("import ped");

    let pheno = ws
        .cohort_query_phenotypes(p1.id, CohortPhenotypeFilter::default())
        .await
        .expect("query pheno");
    assert_eq!(pheno.matched_accessions, 2);
    assert_eq!(pheno.distinct_trait_unit_groups, 1);
    assert_eq!(pheno.groups[0].mean_value, Some(86.0));

    let ped = ws.cohort_audit_pedigree(p1.id).await.expect("audit ped");
    assert!(!ped.has_cycle);
    assert_eq!(ped.total_edges, 1);

    // Cross-project ACL check: p2 owns 0 germplasm or VCFs from p1
    let vcf = dir.path().join("f.vcf");
    fs::write(
        &vcf,
        "##fileformat=VCFv4.2\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tC2\tC1\tM0\nchr1\t1\t.\tA\tG\t50\tPASS\t.\tGT\t0/1\t0/1\t0/0\n",
    )
    .unwrap();
    let pf = ws
        .register_project_file(p1.id, None, None, "vcf", &vcf, None)
        .await
        .expect("reg vcf");
    assert!(
        ws.cohort_query_trio_genotypes(p2.id, pf.id, None, 10)
            .await
            .is_err()
    );
}
