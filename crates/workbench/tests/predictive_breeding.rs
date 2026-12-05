use genomeplus_workbench::{
    Workspace, breeding,
    pb::{
        self, AccessionProfile, CompatibilityStatus, SandboxRequest, check_compatibility,
        compare_parents, compute_pedigree_timeline, evaluate_model_card,
        run_neutral_inheritance_sandbox, summarize_coffee_origin_vs_cultivar,
    },
    quantgen,
};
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

#[test]
fn pb01_pb02_compatibility_blocks_cross_species_ambiguous_and_ploidy_mismatch() {
    let brahman = AccessionProfile {
        accession_code: "BRAHMAN-01".into(),
        name: "Brahman Sire A".into(),
        species: "Bos taurus".into(),
        ploidy: 2,
        origin: "Tropical Beef".into(),
        cultivar_or_breed: "Brahman".into(),
        aliases: vec!["Bos indicus Brahman".into()],
    };
    let belgian = AccessionProfile {
        accession_code: "BELG-02".into(),
        name: "Belgian Blue Cow B".into(),
        species: "Bos taurus".into(),
        ploidy: 2,
        origin: "Belgium".into(),
        cultivar_or_breed: "Belgian Blue".into(),
        aliases: vec![],
    };
    let merino = AccessionProfile {
        accession_code: "MERINO-01".into(),
        name: "Blue Merino Ram".into(),
        species: "Ovis aries".into(),
        ploidy: 2,
        origin: "Australia".into(),
        cultivar_or_breed: "Merino".into(),
        aliases: vec![],
    };
    let arabica = AccessionProfile {
        accession_code: "WCR-GESHA".into(),
        name: "Gesha".into(),
        species: "Coffea arabica".into(),
        ploidy: 4,
        origin: "Ethiopia".into(),
        cultivar_or_breed: "Gesha".into(),
        aliases: vec!["Geisha".into()],
    };
    let robusta = AccessionProfile {
        accession_code: "WCR-ROBUSTA".into(),
        name: "Conilon Robusta".into(),
        species: "Coffea canephora".into(),
        ploidy: 2,
        origin: "Brazil".into(),
        cultivar_or_breed: "Conilon".into(),
        aliases: vec![],
    };
    let kintamani_only = AccessionProfile {
        accession_code: "KINTAMANI".into(),
        name: "Kintamani".into(),
        species: "Coffea arabica".into(),
        ploidy: 4,
        origin: "Bali, Indonesia".into(),
        cultivar_or_breed: String::new(),
        aliases: vec![],
    };

    // 1. Cattle x Sheep mismatch MUST be rejected
    let cattle_sheep = check_compatibility(&brahman, &merino);
    assert!(!cattle_sheep.compatible);
    assert_eq!(cattle_sheep.status, CompatibilityStatus::SpeciesMismatch);

    // 2. Ambiguous geographic-only or unresolved code MUST be flagged
    let geo_check = check_compatibility(&arabica, &kintamani_only);
    assert!(!geo_check.compatible);
    assert_eq!(geo_check.status, CompatibilityStatus::AmbiguousIdentity);
    assert!(pb::is_ambiguous_or_geographic_only("IRC45", ""));
    assert!(pb::is_ambiguous_or_geographic_only("140X", ""));
    assert!(pb::is_ambiguous_or_geographic_only("Gayo", ""));

    // 3. Arabica (4x) x Robusta (2x) ploidy/species mismatch blocked
    let ploidy_diff = check_compatibility(&arabica, &robusta);
    assert!(!ploidy_diff.compatible);

    // 4. Compatible same-species pair includes explicit non-fertility/non-superiority caveat
    let same = check_compatibility(&brahman, &belgian);
    assert!(same.compatible);
    assert_eq!(same.status, CompatibilityStatus::CompatibleSpecies);
    assert!(same.disclaimer.to_lowercase().contains("fertility"));
}

#[test]
fn pb04_parent_comparison_aligns_units_preserves_missingness_and_never_ranks() {
    let (_, _, phenos) = (
        (),
        (),
        breeding::parse_phenotype_csv(&fixture("multi_species_phenotypes.csv"))
            .unwrap()
            .0,
    );
    let brahman = AccessionProfile {
        accession_code: "BRAHMAN-01".into(),
        name: "Brahman Sire A".into(),
        species: "Bos taurus".into(),
        ploidy: 2,
        origin: "Tropical Beef".into(),
        cultivar_or_breed: "Brahman".into(),
        aliases: vec![],
    };
    let belgian = AccessionProfile {
        accession_code: "BELG-02".into(),
        name: "Belgian Blue Cow B".into(),
        species: "Bos taurus".into(),
        ploidy: 2,
        origin: "Belgium".into(),
        cultivar_or_breed: "Belgian Blue".into(),
        aliases: vec![],
    };
    let cmp = compare_parents(&brahman, &belgian, &phenos).unwrap();
    assert!(cmp.compatibility.compatible);
    let wt = cmp
        .trait_rows
        .iter()
        .find(|r| r.trait_name == "weaning_weight")
        .unwrap();
    assert_eq!(wt.unit, "kg");
    assert!((wt.parent_a_mean.unwrap() - 242.5).abs() < 1e-9);
    assert!((wt.parent_b_mean.unwrap() - 268.0).abs() < 1e-9);

    let doc = cmp
        .trait_rows
        .iter()
        .find(|r| r.trait_name == "docility_score")
        .unwrap();
    assert!((doc.parent_a_mean.unwrap() - 4.0).abs() < 1e-9);
    assert!(doc.parent_b_mean.is_none());
    assert!(cmp.limitations.iter().any(|l| l.contains("Missing")));
}

#[test]
fn pb06_observed_pedigree_timeline_generations_and_synthetic_guard() {
    let (edges, _) = breeding::parse_pedigree_csv(&fixture("mrode_pedigree.csv")).unwrap();
    let tl = compute_pedigree_timeline(&edges).unwrap();
    assert_eq!(tl.max_generation, 3);
    let by_id: std::collections::HashMap<_, _> = tl
        .nodes
        .iter()
        .map(|n| (n.accession_code.as_str(), n))
        .collect();
    assert_eq!(by_id["1"].generation, 0);
    assert_eq!(by_id["2"].generation, 0);
    assert_eq!(by_id["3"].generation, 1);
    assert_eq!(by_id["4"].generation, 1);
    assert_eq!(by_id["5"].generation, 2);
    assert_eq!(by_id["6"].generation, 3);
    assert!(tl.nodes.iter().all(|n| n.observed));

    // Reject SYN-* synthetic identifiers mixed into observed pedigree records
    let mut polluted = edges;
    polluted[0].child_code = "SYN-001".into();
    assert!(compute_pedigree_timeline(&polluted).is_err());
}

#[test]
fn pb05_neutral_sandbox_matches_exact_mendelian_expectations_and_reproducibility() {
    let req = SandboxRequest {
        seed: 20261205,
        parent_a_dosages: vec![1, 1],
        parent_b_dosages: vec![1, 1],
        additive_effects: vec![2.0, 1.0],
        dominance_effects: vec![0.0, 0.5],
        env_sd: 0.0,
        n_progeny: 2000,
    };
    let r1 = run_neutral_inheritance_sandbox(&req).unwrap();
    let r2 = run_neutral_inheritance_sandbox(&req).unwrap();
    assert!(r1.scenario_id.starts_with("SYN-"));
    assert!(!r1.observed);
    assert!((r1.simulated_mean - r2.simulated_mean).abs() < 1e-12);
    assert!((r1.simulated_std - r2.simulated_std).abs() < 1e-12);
    assert_eq!(r1.histogram_bins.len(), r2.histogram_bins.len());

    // Expected exact mean for Aa x Aa with a1=2, a2=1, d2=0.5 is 0 + 0.5*0.5 = 0.25
    assert!((r1.expected_mean - 0.25).abs() < 1e-12);
    assert!((r1.simulated_mean - r1.expected_mean).abs() < 0.15);
    // Theoretical additive+dom variance with 2000 replicates should match empirical within 0.2
    assert!((r1.simulated_std - r1.expected_std).abs() < 0.15);
}

#[test]
fn pb07_retrospective_model_card_computes_baseline_bias_and_coverage90() {
    let mat = quantgen::load_dosage_csv(&fixture("diploid_genotypes.csv"), 2).unwrap();
    let (phenos, _) = breeding::parse_phenotype_csv(&fixture("diploid_phenotypes.csv")).unwrap();
    let card = evaluate_model_card(
        &mat,
        &phenos,
        "grain_yield",
        quantgen::CvMode::LeaveOneEnvironmentOut,
        2,
        1.0,
        0.05,
    )
    .unwrap();
    assert!(card.baseline_rmse > card.model_rmse);
    assert!(card.skill_score > 0.4);
    assert!(card.coverage_90 >= 0.5 && card.coverage_90 <= 1.0);
    assert!(card.limitations.iter().any(|l| l.contains("Retrospective")));

    let mat_poly = quantgen::load_dosage_csv(&fixture("diploid_genotypes.csv"), 6).unwrap();
    assert!(
        evaluate_model_card(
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

#[tokio::test]
async fn migration_000004_pb_scenarios_cards_and_domain_events_persist() {
    let dir = tempfile::tempdir().unwrap();
    let ws = Workspace::open(dir.path()).await.unwrap();
    let proj = ws.create_project("PB Verification").await.unwrap();
    let _ = ws
        .import_germplasm_csv(proj.id, &fixture("multi_species_germplasm.csv"))
        .await
        .unwrap();
    let _ = ws
        .import_phenotypes_csv(
            proj.id,
            &fixture("multi_species_phenotypes.csv"),
            "Mixed Species",
        )
        .await
        .unwrap();

    let cmp = ws
        .pb_compare_parents(proj.id, "BRAHMAN-01", "BELG-02")
        .await
        .unwrap();
    assert!(cmp.compatibility.compatible);

    let sim = ws
        .pb_run_synthetic_sandbox(
            proj.id,
            SandboxRequest {
                seed: 7,
                parent_a_dosages: vec![2, 1],
                parent_b_dosages: vec![0, 1],
                additive_effects: vec![1.0, 1.0],
                dominance_effects: vec![0.0, 0.0],
                env_sd: 0.25,
                n_progeny: 200,
            },
        )
        .await
        .unwrap();
    assert!(sim.scenario_id.starts_with("SYN-"));

    let events = ws.list_domain_events(proj.id, 50).await.unwrap();
    assert!(
        events
            .iter()
            .any(|e| e.event_type == "ParentComparisonBuilt")
    );
    assert!(
        events
            .iter()
            .any(|e| e.event_type == "SyntheticScenarioCompleted")
    );

    drop(ws);
    let reopened = Workspace::open(dir.path()).await.unwrap();
    assert!(
        !reopened
            .list_domain_events(proj.id, 50)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(reopened.list_pb_scenarios(proj.id).await.unwrap().len(), 1);
}

#[test]
#[ignore = "Requires locally provisioned real datasets under data/breeding/"]
fn pb08_real_apple_mango_sheep_rice_and_coffee_origin_distinction() {
    // 1. Coffee origin vs cultivar distinction
    let coffee_summary =
        summarize_coffee_origin_vs_cultivar(&real_data("coffee_cqi_trials.csv")).unwrap();
    assert!(coffee_summary.distinct_origins >= 20);
    assert!(coffee_summary.distinct_cultivars >= 10);
    assert!(coffee_summary.unspecified_cultivar_count > 0);

    // 2. Real Apple phenology (CC-BY-4.0)
    let (apple_g, _) =
        breeding::parse_germplasm_csv(&real_data("apple_phenology_germplasm.csv")).unwrap();
    assert!(apple_g.len() >= 15);
    let (apple_p, _) =
        breeding::parse_phenotype_csv(&real_data("apple_phenology_phenotypes.csv")).unwrap();
    assert!(apple_p.len() >= 400);

    // 3. Real Rice 32TRJ CF vs nonCF field observations (CC-BY-4.0) including preserved NAs
    let (rice_p, _) = breeding::parse_phenotype_csv(&real_data("rice_dbn_phenotypes.csv")).unwrap();
    assert!(rice_p.iter().any(|p| p.value.is_none()));
    let rice_env = breeding::compare_trial_environments(&rice_p, "rice_plth").unwrap();
    assert_eq!(rice_env.environments.len(), 2);

    // 4. Real Mango curated trait genetics records present
    let mango_raw = std::fs::read_to_string(real_data("mango_trait_evidence.csv")).unwrap();
    assert!(mango_raw.lines().count() >= 40);

    // 4. Real Soay Sheep pedigree timeline F0/F1/F2 (CC0-1.0)
    let (sheep_edges, _) =
        breeding::parse_pedigree_csv(&real_data("sheep_soay_pedigree.csv")).unwrap();
    let sheep_tl = compute_pedigree_timeline(&sheep_edges).unwrap();
    assert!(sheep_tl.max_generation >= 2);
}
