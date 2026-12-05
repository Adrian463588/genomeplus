use genomeplus_workbench::{
    Error, Workspace,
    dataset_hub::{
        parse_manifest, sanitize_source_uri, stage_and_verify_to_cache, validate_safe_relative_path,
    },
};
use std::{
    fs,
    sync::{Arc, atomic::AtomicBool},
};
use tempfile::tempdir;

#[tokio::test]
async fn ag1_migration_000005_and_manifest_roundtrip_preserve_hashes() {
    let dir = tempdir().expect("tempdir");
    let ws = Workspace::open(dir.path()).await.expect("open workspace");
    let proj = ws.create_project("AG1 Roundtrip").await.expect("project");

    let src_dir = dir.path().join("src_pkg");
    fs::create_dir_all(&src_dir).expect("mkdir");
    let f1 = src_dir.join("reads_demo.fastq");
    fs::write(&f1, b"@r1\nACGT\n+\nIIII\n").expect("write");
    let (sha1, bytes1) =
        genomeplus_workbench::dataset_hub::hash_file_streaming(&f1, None).expect("hash");

    let toml_manifest = format!(
        "schema_version = 4\n[dataset]\nname = \"demo-ag1\"\nversion = \"1.0.0\"\naccession = \"PRJNA1\"\nsource_uri = \"https://example.org/data?token=secret123&acc=1\"\nlicense = \"MIT\"\n[[entries]]\nkey = \"reads\"\nkind = \"local\"\nrelative_path = \"reads_demo.fastq\"\nsha256 = \"{sha1}\"\nsize_bytes = {bytes1}\n"
    );
    let mpath = src_dir.join("genome.toml");
    fs::write(&mpath, toml_manifest).expect("write toml");

    let rel = ws
        .dataset_hub_import_manifest(proj.id, &mpath, false, None)
        .await
        .expect("import manifest");
    assert_eq!(rel.release.state, "verified");
    assert_eq!(rel.files.len(), 1);
    assert_eq!(rel.files[0].sha256, sha1);
    assert_eq!(rel.files[0].size_bytes, bytes1 as i64);
    assert!(rel.release.source_uri.contains("token=REDACTED"));
    assert!(!rel.release.source_uri.contains("secret123"));

    // Repeat resolve produces identical lockfile and release hashes
    let rel2 = ws
        .dataset_hub_import_manifest(proj.id, &mpath, false, None)
        .await
        .expect("repeat import");
    assert_eq!(rel2.release.id, rel.release.id);
    assert_eq!(rel2.release.sha256, rel.release.sha256);

    let lock = ws
        .dataset_hub_export_lock(proj.id, rel.release.id)
        .await
        .expect("export lock");
    assert_eq!(lock.schema_version, 4);
    assert_eq!(lock.entries[0].sha256, sha1);
}

#[tokio::test]
async fn ag1_rejects_tampered_file_and_detects_cache_corruption() {
    let dir = tempdir().expect("tempdir");
    let ws = Workspace::open(dir.path()).await.expect("open workspace");
    let proj = ws.create_project("AG1 Tamper").await.expect("project");

    let src = dir.path().join("sample.fa");
    fs::write(&src, b">chr1\nACGTACGT\n").expect("write");
    let wrong_sha = "0".repeat(64);
    let manifest = format!(
        "{{\"schema_version\":4,\"name\":\"tamper-test\",\"version\":\"1.0\",\"accession\":\"A1\",\"source_uri\":\"\",\"license\":\"MIT\",\"entries\":[{{\"key\":\"fa\",\"kind\":\"local\",\"relative_path\":\"sample.fa\",\"source_uri\":\"\",\"accession\":\"A1\",\"license\":\"MIT\",\"expected_sha256\":\"{wrong_sha}\",\"expected_bytes\":15}}]}}"
    );
    let mpath = dir.path().join("genome.json");
    fs::write(&mpath, manifest).expect("write manifest");

    let err = ws
        .dataset_hub_import_manifest(proj.id, &mpath, false, None)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("tampered") || err.to_string().contains("mismatch"));
    assert!(ws.dataset_hub_list(proj.id).await.expect("list").is_empty());

    // Now register valid file, then tamper with cached blob on disk
    let valid_res = ws
        .dataset_hub_register_local(
            proj.id,
            genomeplus_workbench::RegisterDatasetRequest {
                name: "real-fa".into(),
                version: "1.0".into(),
                accession: "A2".into(),
                source_uri: "".into(),
                license: "CC0-1.0".into(),
                source_paths: vec![src.clone()],
                expected_sha256: None,
            },
            None,
        )
        .await
        .expect("register");
    let cached = std::path::PathBuf::from(&valid_res.files[0].cached_path);
    fs::write(&cached, b">chr1\nGGGGGGGG\n").expect("tamper cache");

    let vrep = ws
        .dataset_hub_verify_release(proj.id, valid_res.release.id)
        .await
        .expect("verify");
    assert_eq!(vrep.overall_state, "tampered");
    assert_eq!(vrep.tampered_count, 1);
    assert_eq!(vrep.files[0].status, "tampered");
}

#[tokio::test]
async fn ag1_offline_install_from_cache_produces_identical_lock_hashes() {
    let dir = tempdir().expect("tempdir");
    let ws = Workspace::open(dir.path()).await.expect("open workspace");
    let p1 = ws.create_project("AG1 Source Proj").await.expect("p1");
    let p2 = ws.create_project("AG1 Offline Target").await.expect("p2");

    let src = dir.path().join("variants.vcf");
    fs::write(
        &src,
        b"##fileformat=VCFv4.2\nchr1\t10\t.\tA\tG\t99\tPASS\t.\n",
    )
    .expect("write");
    let r1 = ws
        .dataset_hub_register_local(
            p1.id,
            genomeplus_workbench::RegisterDatasetRequest {
                name: "vcf-pack".into(),
                version: "2.0".into(),
                accession: "HG002".into(),
                source_uri: "".into(),
                license: "CC0-1.0".into(),
                source_paths: vec![src.clone()],
                expected_sha256: None,
            },
            None,
        )
        .await
        .expect("reg");

    // Remove original external source file before offline lock install into project 2
    fs::remove_file(&src).expect("delete source");
    let lock = ws
        .dataset_hub_export_lock(p1.id, r1.release.id)
        .await
        .expect("lock");
    let r2 = ws
        .install_from_lock_in_project(p2.id, lock, None)
        .await
        .expect("offline install");
    assert_eq!(r2.release.sha256, r1.release.sha256);
    assert_eq!(r2.files[0].sha256, r1.files[0].sha256);
    assert_eq!(r2.release.state, "verified");
}

#[tokio::test]
async fn ag1_cancelled_import_leaves_zero_partial_stage_or_db_records() {
    let dir = tempdir().expect("tempdir");
    let ws = Workspace::open(dir.path()).await.expect("open workspace");
    let proj = ws.create_project("AG1 Cancel").await.expect("proj");
    let src = dir.path().join("big.fastq");
    fs::write(&src, b"@r1\nACGTACGT\n+\nIIIIIIII\n").expect("write");
    let cancel = Arc::new(AtomicBool::new(true));
    let cache = dir.path().join("stage_test");
    assert!(matches!(
        stage_and_verify_to_cache(&src, &cache, None, None, Some(&cancel)),
        Err(Error::Cancelled)
    ));
    let leftover: Vec<_> = fs::read_dir(&cache)
        .expect("readdir")
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().contains(".gp-stage-"))
        .collect();
    assert!(leftover.is_empty());

    let res = ws
        .dataset_hub_register_local(
            proj.id,
            genomeplus_workbench::RegisterDatasetRequest {
                name: "cancel-pack".into(),
                version: "1.0".into(),
                accession: "X".into(),
                source_uri: "".into(),
                license: "MIT".into(),
                source_paths: vec![src],
                expected_sha256: None,
            },
            Some(cancel),
        )
        .await;
    assert!(matches!(res, Err(Error::Cancelled)));
    assert!(ws.dataset_hub_list(proj.id).await.expect("list").is_empty());
}

#[test]
fn ag1_rejects_dos_devices_traversal_and_redacts_sensitive_query_tokens() {
    assert!(validate_safe_relative_path("../secret.fa").is_err());
    assert!(validate_safe_relative_path("CON.fa").is_err());
    assert!(validate_safe_relative_path("subdir/NUL").is_err());
    assert!(validate_safe_relative_path("genome.lock").is_err());
    assert!(validate_safe_relative_path(".gp-stage-1.tmp").is_err());
    assert!(validate_safe_relative_path("reads/sample_R1.fastq.gz").is_ok());

    let cleaned = sanitize_source_uri(
        "https://host.org/dl?sig=abc&apikey=xyz&X-Amz-Signature=s3sec&X-Goog-Credential=gc&acc=ERR1",
    )
    .expect("uri");
    assert_eq!(
        cleaned,
        "https://host.org/dl?sig=REDACTED&apikey=REDACTED&X-Amz-Signature=REDACTED&X-Goog-Credential=REDACTED&acc=ERR1"
    );
    assert!(sanitize_source_uri("https://user:pass@host.org/file").is_err());
    assert!(parse_manifest("schema_version = 99\nname = \"x\"\nversion = \"1\"\n").is_err());
}

#[tokio::test]
async fn ag1_cross_project_isolation_blocks_foreign_release_verify() {
    let dir = tempdir().expect("tempdir");
    let ws = Workspace::open(dir.path()).await.expect("open");
    let p1 = ws.create_project("Proj A").await.expect("p1");
    let p2 = ws.create_project("Proj B").await.expect("p2");
    let src = dir.path().join("iso.bed");
    fs::write(&src, b"chr1\t10\t20\tgene1\n").expect("write");

    let r1 = ws
        .dataset_hub_register_local(
            p1.id,
            genomeplus_workbench::RegisterDatasetRequest {
                name: "iso-bed".into(),
                version: "1.0".into(),
                accession: "BED1".into(),
                source_uri: "".into(),
                license: "MIT".into(),
                source_paths: vec![src],
                expected_sha256: None,
            },
            None,
        )
        .await
        .expect("reg");

    assert!(
        ws.dataset_hub_verify_release(p2.id, r1.release.id)
            .await
            .is_err()
    );
    assert!(
        ws.dataset_hub_export_lock(p2.id, r1.release.id)
            .await
            .is_err()
    );
}
