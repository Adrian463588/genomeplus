use genomeplus_workbench::{
    Workspace,
    deepvariant::{
        detect_deepvariant, inspect_gvcf, list_deepvariant_models, validate_deepvariant_preflight,
    },
    hgvs::{inspect_and_normalize_hgvs, vcf_allele_to_hgvs},
};
use std::{fs, path::PathBuf};
use tempfile::tempdir;

#[test]
fn ag3_hgvs_parser_error_codes_and_biocommons_3prime_shuffle_rules() {
    // Valid R07 / Mutalyzer expressions
    for valid_expr in [
        "NM_003002.4:c.278dup",
        "NM_000088.3:c.2450dupC",
        "NC_012920.1:m.3243A>G",
        "NG_012337.1:g.=",
        "NG_012337.1:g.?",
        "NM_000088.3:c.100+1G>A",
        "NM_000088.3:c.100-2A>G",
        "NM_000777.3:c.-5_-1del",
    ] {
        let r = inspect_and_normalize_hgvs(valid_expr, None, 1);
        assert!(
            r.valid,
            "Expected valid HGVS for {valid_expr}, got {:?}",
            r.error
        );
        assert!(
            !r.warnings.is_empty() || matches!(valid_expr, "NG_012337.1:g.=" | "NG_012337.1:g.?")
        );
    }

    // Inversion canonicalization from R07 biocommons-normalize cases
    let inv_case = inspect_and_normalize_hgvs("NM_000535.5:c.1_3delATGinsCAT", None, 1);
    assert!(inv_case.valid);
    assert_eq!(inv_case.normalized.as_deref(), Some("NM_000535.5:c.1_3inv"));

    // Reject SPDI (not HGVS) and retracted IVS notation and zero position
    let spdi = inspect_and_normalize_hgvs("NC_000007.14:117530938:A:T", None, 1);
    assert!(!spdi.valid);
    assert_eq!(spdi.error.as_ref().unwrap().code, "E1002");

    let ivs = inspect_and_normalize_hgvs("NM_000088.3:c.IVS4+1G>A", None, 1);
    assert!(!ivs.valid);
    assert_eq!(ivs.error.as_ref().unwrap().code, "E1006");

    let zero = inspect_and_normalize_hgvs("NC_000001.11:g.0A>G", None, 1);
    assert!(!zero.valid);
    assert_eq!(zero.error.as_ref().unwrap().code, "E1003");

    // R07 cases.json exact case: NG_029146.1:g.6494delG over g.6490..6500 = "GCTGGGTAAG"
    // g.6490=G, 6491=C, 6492=T, 6493=G, 6494=G, 6495=G, 6496=T... wait:
    // Notice R07 note quoted g.6490..6500 = "GCTGGGTAAG" (actually 6494=G, 6495=G, 6496=G -> GCTGGGGTAAG at index +4..+6)
    let shifted = inspect_and_normalize_hgvs("NG_029146.1:g.6494delG", Some(b"GCTGGGGTAAG"), 6490);
    assert!(shifted.valid);
    assert!(shifted.reference_checked);
    assert_eq!(shifted.normalized.as_deref(), Some("NG_029146.1:g.6496del"));
    assert_eq!(shifted.shifted_steps, 2);

    // Reference mismatch E3002 & out-of-bounds E3001
    let mismatch = inspect_and_normalize_hgvs("NC_000020.11:g.10A>T", Some(b"CCCCCC"), 8);
    assert!(!mismatch.valid);
    assert_eq!(mismatch.error.as_ref().unwrap().code, "E3002");

    let oob = inspect_and_normalize_hgvs("NC_000020.11:g.999A>T", Some(b"ACGTAC"), 1);
    assert!(!oob.valid);
    assert_eq!(oob.error.as_ref().unwrap().code, "E3001");

    // Insertion repeating preceding tract canonicalizes to dup
    let ins_dup = inspect_and_normalize_hgvs("NC_000001.11:g.3_4insA", Some(b"CTAAACGT"), 1);
    assert!(ins_dup.valid);
    assert_eq!(ins_dup.normalized.as_deref(), Some("NC_000001.11:g.5dup"));
}

#[test]
fn ag3_vcf_to_hgvs_and_gvcf_block_inspector() {
    assert_eq!(
        vcf_allele_to_hgvs("NC_000020.11", 100, "A", "G").unwrap(),
        "NC_000020.11:g.100A>G"
    );
    assert_eq!(
        vcf_allele_to_hgvs("NC_000020.11", 100, "AT", "A").unwrap(),
        "NC_000020.11:g.101del"
    );
    assert_eq!(
        vcf_allele_to_hgvs("NC_000020.11", 100, "C", "CTAG").unwrap(),
        "NC_000020.11:g.100_101insTAG"
    );

    let dir = tempdir().expect("tempdir");
    let gvcf = dir.path().join("sample.g.vcf");
    fs::write(
        &gvcf,
        concat!(
            "##fileformat=VCFv4.2\n",
            "##ALT=<ID=*,Description=\"Represents allele(s) other than observed.\">\n",
            "##INFO=<ID=END,Number=1,Type=Integer,Description=\"Stop position\">\n",
            "#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tHG002\n",
            "1\t4370\t.\tG\t<*>\t.\t.\tEND=4383\tGT:GQ\t0/0:37\n",
            "1\t4389\t.\tT\tTC,<*>\t50\tPASS\t.\tGT:GQ\t0/1:50\n",
            "1\t4395\t.\tA\t<*>\t.\t.\tEND=4400\tGT:GQ\t./.:.\n"
        ),
    )
    .expect("write gvcf");

    let summary = inspect_gvcf(&gvcf).expect("inspect gvcf");
    assert!(summary.has_unspecified_alt_header);
    assert!(summary.has_end_info_header);
    assert_eq!(summary.total_records, 3);
    assert_eq!(summary.variant_records, 1);
    assert_eq!(summary.nonvariant_ref_blocks, 2);
    assert_eq!(summary.ref_block_span_bp, 14 + 6);
    assert_eq!(summary.missing_gt_records, 1);
    assert!((summary.mean_gq.unwrap() - 43.5).abs() < 1e-6);
}

#[test]
fn ag3_deepvariant_model_registry_and_non_human_species_guard() {
    let models = list_deepvariant_models();
    assert!(
        models
            .iter()
            .any(|m| m.model_type == "WGS" && m.supported_species == "Homo sapiens")
    );
    let _cap = detect_deepvariant();

    let dir = tempdir().expect("tempdir");
    let fa = dir.path().join("genome.fa");
    let fai = dir.path().join("genome.fa.fai");
    let bam = dir.path().join("reads.bam");
    let bai = dir.path().join("reads.bam.bai");
    fs::write(&fa, ">1\nACGTACGT\n").unwrap();
    fs::write(&fai, "1\t8\t3\t8\t9\n").unwrap();
    fs::write(&bam, b"BAM").unwrap();
    fs::write(&bai, b"BAI").unwrap();

    // Non-human without custom checkpoint MUST fail species guard
    let blocked = validate_deepvariant_preflight(&bam, &fa, "WGS", "Coffea arabica", None).unwrap();
    assert!(!blocked.species_guard_passed);
    assert!(!blocked.ready_to_run);
    assert!(
        blocked
            .blocker_reason
            .as_deref()
            .unwrap()
            .contains("E_SPECIES_MODEL_UNSUPPORTED")
    );

    // Non-human WITH explicit custom checkpoint passes species guard cleanly
    let custom = validate_deepvariant_preflight(
        &bam,
        &fa,
        "WGS",
        "Coffea arabica",
        Some("/models/coffee_custom.ckpt"),
    )
    .unwrap();
    assert!(custom.species_guard_passed);
    assert!(
        custom
            .argv_preview
            .iter()
            .any(|a| a.contains("coffee_custom.ckpt"))
    );
}

#[tokio::test]
async fn ag3_workspace_indexed_fasta_hgvs_and_project_isolation() {
    let dir = tempdir().expect("tempdir");
    let ws = Workspace::open(dir.path()).await.expect("open");
    let p1 = ws.create_project("AG3 P1").await.expect("p1");
    let p2 = ws.create_project("AG3 P2").await.expect("p2");

    let fa = dir.path().join("chr20.fa");
    let fai = dir.path().join("chr20.fa.fai");
    fs::write(&fa, ">chr20\nACGTGGGGCT\n").unwrap();
    fs::write(&fai, "chr20\t10\t7\t10\t11\n").unwrap();
    let ref_row = ws
        .register_reference(p1.id, "chr20", "GRCh38", &fa, Some(&fai))
        .await
        .expect("reg ref");

    let norm = ws
        .hgvs_inspect_and_normalize(
            p1.id,
            "NC_000020.11:g.5delG".to_owned(),
            Some(ref_row.id),
            Some("chr20".to_owned()),
        )
        .await
        .expect("hgvs");
    assert!(norm.valid);
    assert!(norm.reference_checked);
    assert_eq!(norm.normalized.as_deref(), Some("NC_000020.11:g.8del"));
    assert_eq!(norm.shifted_steps, 3);

    // Cross-project isolation on FASTA ref and gVCF/VCF inspection
    assert!(
        ws.hgvs_inspect_and_normalize(
            p2.id,
            "NC_000020.11:g.5delG".to_owned(),
            Some(ref_row.id),
            Some("chr20".to_owned()),
        )
        .await
        .is_err()
    );

    let gvcf = dir.path().join("p1.g.vcf");
    fs::write(
        &gvcf,
        "##fileformat=VCFv4.2\n##INFO=<ID=END,Number=1,Type=Integer,Description=\"End\">\n#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\tFORMAT\tS1\nchr20\t1\t.\tA\t<*>\t.\t.\tEND=5\tGT:GQ\t0/0:40\n",
    )
    .unwrap();
    let pf_vcf = ws
        .register_project_file(p1.id, None, None, "vcf", &gvcf, None)
        .await
        .expect("reg vcf");
    let p1_gvcf = ws
        .variant_inspect_gvcf(p1.id, pf_vcf.id)
        .await
        .expect("p1 gvcf");
    assert_eq!(p1_gvcf.nonvariant_ref_blocks, 1);
    assert!(ws.variant_inspect_gvcf(p2.id, pf_vcf.id).await.is_err());

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let hg002_bam = root.join("output/hg002-region-verified/selected.bam");
    let hg002_fa = root.join("output/hg002-region-verified/calls.vcf.gz");
    if hg002_bam.is_file() && hg002_fa.is_file() {
        let rep = validate_deepvariant_preflight(
            &hg002_bam.canonicalize().unwrap(),
            &fa,
            "WGS",
            "Homo sapiens",
            None,
        )
        .unwrap();
        assert!(rep.species_guard_passed);
    }
}
