#[tokio::test]
async fn brapi_workspace_roundtrip_preserves_links_and_retries() {
    let dir = tempfile::tempdir().unwrap();
    let ws = Workspace::open(dir.path()).await.unwrap();
    let from = ws.create_project("Source").await.unwrap();
    let to = ws.create_project("Destination").await.unwrap();
    let bundle = serde_json::json!({
        "brapiVersion": "2.1", "metadata": {"pagination": {
            "currentPage": 0, "pageSize": 4, "totalCount": 4, "totalPages": 1
        }, "status": []},
        "germplasm": [{"germplasmDbId": "GP-G-97", "germplasmName": "Wheat line",
            "accessionNumber": "W-1", "species": "Triticum aestivum", "ploidy": 6,
            "countryOfOriginCode": "MX", "breedingMethodDbId": "Research"}],
        "trials": [{"trialDbId": "T-1", "trialName": "Rainfed plot", "commonCropName": "wheat",
                    "trialDescription": "Sonora", "season": "2016",
                    "additionalInfo": {"environmentLabel": "rainfed", "designType": "RCBD"}},
                   {"trialDbId": "T-2", "trialName": "Unmeasured plot", "commonCropName": "wheat",
                    "trialDescription": "Sonora", "season": "2017"}],
        "observations": [{"germplasmDbId": "GP-G-97", "trialDbId": "T-1",
            "observationUnitName": "rainfed", "observationVariableName": "yield",
            "value": "2.501234567", "unit": "t/ha", "observationType": "observed",
            "additionalInfo": {"replicate": "R2", "provenanceNote": "Field sheet 7"}}]
    });
    assert_eq!(
        ws.import_project_brapi(from.id, &bundle.to_string())
            .await
            .unwrap(),
        (1, 1)
    );
    let export = ws.export_project_brapi(from.id).await.unwrap();
    assert_eq!(
        ws.import_project_brapi(to.id, &export).await.unwrap(),
        (1, 1)
    );
    assert_eq!(
        ws.import_project_brapi(to.id, &export).await.unwrap(),
        (0, 0)
    );

    let mut malformed = bundle;
    malformed["germplasm"][0]["accessionNumber"] = "W-2".into();
    let mut conflicting = malformed.clone();
    conflicting["trials"][0]["trialName"] = "Different trial with the same code".into();
    assert!(
        ws.import_project_brapi(to.id, &conflicting.to_string())
            .await
            .is_err()
    );
    malformed["observations"][0]["value"] = "NaN".into();
    assert!(
        ws.import_project_brapi(to.id, &malformed.to_string())
            .await
            .is_err()
    );
    drop(ws);

    let after = Workspace::open(dir.path()).await.unwrap();
    let imported = after.breeding_overview(to.id).await.unwrap();
    assert_eq!(imported.germplasm.len(), 1);
    assert_eq!(imported.trials.len(), 2);
    assert_eq!(imported.trials[0].name, "Rainfed plot");
    assert_eq!(imported.trials[0].season, "2016");
    assert_eq!(imported.trials[0].design_type, "RCBD");
    assert_eq!(imported.phenotype_count, 1);
    let row = &imported.phenotypes_preview[0];
    assert_eq!(row.accession_code, "W-1");
    assert_eq!(row.trial_id, Some(imported.trials[0].id));
    assert_eq!(row.value.as_deref(), Some("2.501234567"));
    assert_eq!(row.unit, "t/ha");
    assert_eq!(row.replicate, "R2");
    assert_eq!(row.provenance_note, "Field sheet 7");
}

#[tokio::test]
async fn brapi_workspace_accepts_legacy_accession_keys_and_preserves_duplicate_measurements() {
    let dir = tempfile::tempdir().unwrap();
    let ws = Workspace::open(dir.path()).await.unwrap();
    let project = ws.create_project("Previous export").await.unwrap();
    let observation = serde_json::json!({
        "germplasmDbId": "W-1", "trialDbId": "T-1", "observationUnitName": "rainfed",
        "observationVariableName": "yield", "value": null, "unit": "t/ha",
        "observationType": "observed"
    });
    let bundle = serde_json::json!({
        "brapiVersion": "2.1", "metadata": {"pagination": {
            "currentPage": 0, "pageSize": 4, "totalCount": 4, "totalPages": 1
        }, "status": []},
        "germplasm": [{"germplasmDbId": "GP-G-97", "germplasmName": "Wheat line",
            "accessionNumber": "W-1", "species": "Triticum aestivum", "ploidy": 6,
            "countryOfOriginCode": "MX", "breedingMethodDbId": "Research"}],
        "trials": [{"trialDbId": "T-1", "trialName": "Rainfed plot", "commonCropName": "wheat",
                    "trialDescription": "Sonora", "season": "2016"}],
        "observations": [observation.clone(), observation]
    })
    .to_string();
    assert_eq!(
        ws.import_project_brapi(project.id, &bundle).await.unwrap(),
        (1, 2)
    );
    assert_eq!(
        ws.import_project_brapi(project.id, &bundle).await.unwrap(),
        (0, 0)
    );
    let imported = ws.breeding_overview(project.id).await.unwrap();
    assert_eq!(imported.phenotype_count, 2);
    assert!(
        imported
            .phenotypes_preview
            .iter()
            .all(|row| row.accession_code == "W-1" && row.value.is_none())
    );
}
use genomeplus_workbench::{
    Workspace, breeding, quantgen, report::Format, store::germplasm_accession,
};
use sea_orm::EntityTrait;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn fixture(name: &str) -> PathBuf {
    repo_root().join("fixtures/breeding").join(name)
}

fn real_data(name: &str) -> PathBuf {
    repo_root().join("data/breeding").join(name)
}

#[tokio::test]
async fn migration_000003_and_breeding_entities_persist() {
    let dir = tempfile::tempdir().unwrap();
    let ws = Workspace::open(dir.path()).await.unwrap();
    let project = ws
        .create_project("Breeding Schema Verification")
        .await
        .unwrap();

    // Verify Workspace breeding CRUD + demo seeding persist across reopen via SeaORM
    let ped_count = ws
        .import_pedigree_csv(project.id, &fixture("mrode_pedigree.csv"))
        .await
        .unwrap();
    assert_eq!(ped_count, 6);
    let pheno_count = ws
        .import_phenotypes_csv(
            project.id,
            &fixture("diploid_phenotypes.csv"),
            "Diploid Test",
        )
        .await
        .unwrap();
    assert_eq!(pheno_count, 24);
    let overview = ws
        .provision_breeding_demo(project.id, &repo_root())
        .await
        .unwrap();
    let overview_again = ws
        .provision_breeding_demo(project.id, &repo_root())
        .await
        .unwrap();
    assert_eq!(overview.phenotype_count, overview_again.phenotype_count);
    assert!(!overview.trait_evidence.is_empty());
    assert!(!overview.pedigree_edges.is_empty());

    let ped_a = ws.compute_project_pedigree_a(project.id).await.unwrap();
    let ind_5 = ped_a
        .individual_stats
        .iter()
        .find(|s| s.accession_code == "5")
        .expect("animal 5 present");
    assert!((ind_5.inbreeding_f - 0.125).abs() < 1e-12);

    drop(ws);
    let reopened = Workspace::open(dir.path()).await.unwrap();
    let count = germplasm_accession::Entity::find()
        .all(reopened.db())
        .await
        .unwrap()
        .len();
    assert_eq!(count, overview.germplasm.len());
}

#[test]
fn pedigree_cycle_detection_and_mrode_exactness() {
    let (edges, _) = breeding::parse_pedigree_csv(&fixture("mrode_pedigree.csv")).unwrap();
    assert_eq!(edges.len(), 6);
    let a = quantgen::compute_pedigree_a_matrix(&edges).unwrap();
    assert_eq!(a.individuals, vec!["1", "2", "3", "4", "5", "6"]);
    assert_eq!(a.founder_count, 2);
    // Exact Mrode (2005) Chapter 2 values: A[5,5] = 1.125 (idx 4), A[6,6] = 1.125 (idx 5)
    assert!((a.matrix[4][4] - 1.125).abs() < 1e-12);
    assert!((a.individual_stats[4].inbreeding_f - 0.125).abs() < 1e-12);
    assert!((a.matrix[5][5] - 1.125).abs() < 1e-12);
    assert!((a.matrix[4][2] - 0.625).abs() < 1e-12);

    // Cycle detection must reject cyclic pedigree
    let mut cyclic = edges;
    cyclic[0].sire_code = "6".to_owned();
    assert!(breeding::validate_pedigree_acyclic(&cyclic).is_err());
    assert!(quantgen::compute_pedigree_a_matrix(&cyclic).is_err());
}

#[test]
fn diploid_quantgen_pipeline_and_polyploid_guard() {
    let mat_d = quantgen::load_dosage_csv(&fixture("diploid_genotypes.csv"), 2).unwrap();
    let summary = quantgen::summarize_genotype_matrix(&mat_d);
    assert_eq!(summary.sample_count, 12);
    assert_eq!(summary.marker_count, 6);
    assert_eq!(summary.memory_bytes_2bit, (12 * 6usize).div_ceil(4));

    let grm = quantgen::compute_vanraden_grm(&mat_d, 0.05).unwrap();
    assert_eq!(grm.matrix.len(), 12);
    assert!((grm.matrix[0][1] - grm.matrix[1][0]).abs() < 1e-12);

    let pca = quantgen::compute_population_pca(&mat_d, 0.05, 3).unwrap();
    assert_eq!(pca.components_computed, 3);
    let ld = quantgen::compute_ld_r2(&mat_d, 6, 0.05).unwrap();
    assert!(ld.pair_count > 0);

    let (phenos, _) = breeding::parse_phenotype_csv(&fixture("diploid_phenotypes.csv")).unwrap();
    let gwas = quantgen::run_gwas_ols(&mat_d, &phenos, "grain_yield", None, 2, 0.05).unwrap();
    assert_eq!(gwas.markers_tested, 6);
    assert!(gwas.hits[0].p_value <= 1.0 && gwas.hits[0].p_value > 0.0);

    let cv_loeo = quantgen::evaluate_gblup_cv(
        &mat_d,
        &phenos,
        "grain_yield",
        quantgen::CvMode::LeaveOneEnvironmentOut,
        2,
        1.0,
        0.05,
    )
    .unwrap();
    assert_eq!(cv_loeo.folds.len(), 2);
    assert!(cv_loeo.overall_pearson_r.unwrap() > 0.5);

    let env_cmp = breeding::compare_trial_environments(&phenos, "grain_yield").unwrap();
    assert_eq!(env_cmp.environments.len(), 2);

    // Polyploid guard: VanRaden Method 1 & diploid GBLUP MUST reject ploidy=6
    let mat_poly = quantgen::load_dosage_csv(&fixture("diploid_genotypes.csv"), 6).unwrap();
    assert!(quantgen::compute_vanraden_grm(&mat_poly, 0.05).is_err());
    assert!(
        quantgen::evaluate_gblup_cv(
            &mat_poly,
            &phenos,
            "grain_yield",
            quantgen::CvMode::GroupedKFold,
            3,
            1.0,
            0.05,
        )
        .is_err()
    );
}

#[test]
fn brapi_roundtrip_and_safe_breeding_report() {
    let germ = vec![breeding::BrapiGermplasm {
        germplasm_db_id: "GP-1".into(),
        accession_number: "=FORMULA_RISK".into(),
        germplasm_name: "Geisha <T2722>".into(),
        species: "Coffea arabica".into(),
        ploidy: 4,
        origin: "Ethiopia".into(),
        breeding_program: "WCR".into(),
    }];
    let trials = vec![breeding::BrapiTrial {
        trial_db_id: "TR-1".into(),
        trial_name: "Highland CQI".into(),
        species: "Coffea arabica".into(),
        location: "Boquete".into(),
        season: "2024".into(),
    }];
    let obs = vec![breeding::BrapiObservation {
        germplasm_db_id: "GP-1".into(),
        trial_db_id: "TR-1".into(),
        environment_label: "1600m".into(),
        trait_name: "cup_score".into(),
        value: Some("88.5".into()),
        unit: "points".into(),
        observation_type: "observed".into(),
    }];
    let json = breeding::export_brapi_v21(&germ, &trials, &obs).unwrap();
    let parsed = breeding::import_brapi_v21(&json).unwrap();
    assert_eq!(parsed.germplasm, germ);
    assert_eq!(parsed.trials, trials);
    assert_eq!(parsed.observations, obs);

    let rows = vec![("FormulaRisk", "=CMD|'/C calc'!A0".to_owned())];
    let csv =
        breeding::render_breeding_report("Coffee <Proj>", "Trial Report", &rows, &[], Format::Csv)
            .unwrap();
    assert!(csv.contains("'=CMD"));
    let html =
        breeding::render_breeding_report("Coffee <Proj>", "Trial Report", &rows, &[], Format::Html)
            .unwrap();
    assert!(html.contains("&lt;Proj&gt;"));
    assert!(html.contains("default-src 'none'"));
}

#[test]
#[ignore = "Requires locally provisioned real research datasets under data/breeding/"]
fn wheat_cattle_rice_real_datasets() {
    // 1. Mrode cattle pedigree
    let (ped_edges, _) =
        breeding::parse_pedigree_csv(&real_data("cattle_pedigree_mrode.csv")).unwrap();
    let a = quantgen::compute_pedigree_a_matrix(&ped_edges).unwrap();
    assert_eq!(a.individuals.len(), 6);
    assert!((a.individual_stats[4].inbreeding_f - 0.125).abs() < 1e-12);

    // 2. Dryad Equus diploid genotypes (pl=2) -> GRM + PCA + LD
    let eq = quantgen::load_dosage_csv(&real_data("dryad_equus_diploid_genotypes.csv"), 2).unwrap();
    assert_eq!(eq.n_samples(), 36);
    let grm_eq = quantgen::compute_vanraden_grm(&eq, 0.05).unwrap();
    assert_eq!(grm_eq.matrix.len(), 36);
    let pca_eq = quantgen::compute_population_pca(&eq, 0.05, 4).unwrap();
    assert_eq!(pca_eq.components_computed, 4);
    let ld_eq = quantgen::compute_ld_r2(&eq, 60, 0.05).unwrap();
    assert!(ld_eq.pair_count > 100);

    // 3. Rice Oryza sativa 220x200 SNPs (pl=2) -> GRM + PCA + QC
    let rice =
        quantgen::load_dosage_csv(&real_data("rice_sanchez_genotypes_220x200.csv"), 2).unwrap();
    assert_eq!(rice.n_samples(), 220);
    let grm_rice = quantgen::compute_vanraden_grm(&rice, 0.05).unwrap();
    assert_eq!(grm_rice.matrix.len(), 220);

    // 4. CIMMYT Hexaploid Wheat (ploidy=6) -> VanRaden blocked, GxE stability & PCA succeed
    let wheat_g =
        quantgen::load_dosage_csv(&real_data("cimmyt_wheat_genotypes_120x400.csv"), 6).unwrap();
    assert!(quantgen::compute_vanraden_grm(&wheat_g, 0.05).is_err());
    let wheat_pca = quantgen::compute_population_pca(&wheat_g, 0.05, 3).unwrap();
    assert_eq!(wheat_pca.components_computed, 3);
    let (wheat_p, _) =
        breeding::parse_phenotype_csv(&real_data("cimmyt_wheat_phenotypes.csv")).unwrap();
    let wheat_env = breeding::compare_trial_environments(&wheat_p, "grain_yield_std").unwrap();
    assert_eq!(wheat_env.environments.len(), 4);

    // 5. Real World Coffee Research catalog + CQI trials
    let wcr = breeding::load_wcr_catalog(&real_data("wcr_coffee_catalog.json")).unwrap();
    assert!(wcr.entries.len() >= 100);
    let (cqi, _) = breeding::parse_phenotype_csv(&real_data("coffee_cqi_trials.csv")).unwrap();
    let cqi_env = breeding::compare_trial_environments(&cqi, "total_cup_points").unwrap();
    assert!(cqi_env.environments.len() >= 5);
}
