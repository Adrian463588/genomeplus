use genomeplus_workbench::{Workspace, report::Format};
use sea_orm::{
    ConnectionTrait, SqlxSqliteConnector, sqlx::sqlite::SqliteConnectOptions,
    sqlx::sqlite::SqlitePoolOptions,
};
use std::path::PathBuf;

fn input() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../GenomePlus_Harness/GenomePlus_Harness/fixtures/demo.fastq")
        .canonicalize()
        .unwrap()
}

#[tokio::test]
async fn project_import_run_report_and_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let workspace = Workspace::open(dir.path()).await.unwrap();
    let project = workspace.create_project("<research>").await.unwrap();
    let other = workspace.create_project("Another project").await.unwrap();
    let artifact = workspace.import_fastq(project.id, &input()).await.unwrap();
    assert!(workspace.import_fastq(project.id, &input()).await.is_err());
    assert!(workspace.start_qc(other.id, artifact.id).await.is_err());

    let job = workspace.start_qc(project.id, artifact.id).await.unwrap();
    let run = workspace.wait_for_run(project.id, job.id).await.unwrap();
    assert_eq!(run.state, "completed");
    let report = workspace.report(project.id, job.id).await.unwrap();
    assert_eq!(report.metrics.reads, 2);
    assert_eq!(report.input.sha256, artifact.sha256);
    let html = report.render(Format::Html).unwrap();
    assert!(html.contains("&lt;research&gt;"));
    assert!(!html.contains("<research>"));

    drop(workspace);
    let reopened = Workspace::open(dir.path()).await.unwrap();
    assert_eq!(reopened.projects().await.unwrap().len(), 2);
    let stored = reopened.report(project.id, job.id).await.unwrap();
    assert_eq!(stored.metrics, report.metrics);
}

#[tokio::test]
async fn reopening_marks_persisted_running_jobs_interrupted() {
    let dir = tempfile::tempdir().unwrap();
    let workspace = Workspace::open(dir.path()).await.unwrap();
    assert!(Workspace::open(dir.path()).await.is_err());
    let project = workspace.create_project("Recovery").await.unwrap();
    let artifact = workspace.import_fastq(project.id, &input()).await.unwrap();
    let run = workspace.start_qc(project.id, artifact.id).await.unwrap();
    workspace.wait_for_run(project.id, run.id).await.unwrap();
    drop(workspace);
    {
        let pool = SqlitePoolOptions::new()
            .connect_with(SqliteConnectOptions::new().filename(dir.path().join("workspace.sqlite")))
            .await
            .unwrap();
        let sqlite_version: String = sea_orm::sqlx::query_scalar("SELECT sqlite_version()")
            .fetch_one(&pool)
            .await
            .unwrap();
        let parts: Vec<_> = sqlite_version
            .split('.')
            .map(|part| part.parse::<u32>().unwrap())
            .collect();
        assert!(
            (parts[0], parts[1]) >= (3, 54),
            "found SQLite {sqlite_version}"
        );
        let db = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
        db.execute_unprepared(
            "UPDATE runs SET state='running', finished_at=NULL, report_json=NULL",
        )
        .await
        .unwrap();
    }
    let reopened = Workspace::open(dir.path()).await.unwrap();
    let runs = reopened.runs(project.id).await.unwrap();
    assert_eq!(runs[0].state, "interrupted");
    assert!(runs[0].finished_at.is_some());
    assert!(reopened.report(project.id, run.id).await.is_err());
}

#[tokio::test]
async fn sample_crud_backup_and_delete() {
    let dir = tempfile::tempdir().unwrap();
    let workspace = Workspace::open(dir.path()).await.unwrap();

    // Sample CRUD + SQLi-safe strings
    let p = workspace
        .create_project("Sample & Ref '; DROP TABLE projects;--")
        .await
        .unwrap();
    let s1 = workspace
        .create_sample(p.id, "S1", "Homo sapiens", "Initial note")
        .await
        .unwrap();
    let s1_renamed = workspace
        .rename_sample(p.id, s1.id, "S1-Renamed", "Homo sapiens", "Updated")
        .await
        .unwrap();
    assert_eq!(s1_renamed.label, "S1-Renamed");
    assert_eq!(workspace.samples(p.id).await.unwrap().len(), 1);

    // Backup test
    let backup_path = dir.path().join("backup.sqlite");
    let backup_bytes = workspace.backup_workspace(&backup_path).await.unwrap();
    assert!(backup_bytes > 0);
    assert!(workspace.backup_workspace(&backup_path).await.is_err());

    // Delete sample and project
    workspace.delete_sample(p.id, s1.id).await.unwrap();
    assert!(workspace.samples(p.id).await.unwrap().is_empty());
    workspace.delete_project(p.id).await.unwrap();
    assert!(workspace.projects().await.unwrap().is_empty());
}

#[tokio::test]
async fn reference_assembly_mismatch_and_demo_provisioning() {
    let dir = tempfile::tempdir().unwrap();
    let workspace = Workspace::open(dir.path()).await.unwrap();
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();

    let p = workspace.create_project("Assembly check").await.unwrap();
    let s1 = workspace
        .create_sample(p.id, "S1", "Homo sapiens", "")
        .await
        .unwrap();

    // Reference registration + assembly mismatch rejection
    let fa = repo_root.join("output/hg002-region-verified/chr20.fa");
    let fai = repo_root.join("output/hg002-region-verified/chr20.fa.fai");
    let ref_grch37 = workspace
        .register_reference(p.id, "GRCh37", "test-37", &fa, Some(&fai))
        .await
        .unwrap();
    let d07 = repo_root.join("data/D07/S4.vcf.gz");
    let d07_tbi = repo_root.join("data/D07/S4.vcf.gz.tbi");
    // S4 declares Homo_sapiens_assembly38.fasta -> must fail against GRCh37
    assert!(
        workspace
            .register_project_file(
                p.id,
                Some(s1.id),
                Some(ref_grch37.id),
                "vcf",
                &d07,
                Some(&d07_tbi)
            )
            .await
            .is_err()
    );

    // Offline demo provisioning
    let demo = workspace.provision_demo_project(&repo_root).await.unwrap();
    assert!(demo.name.contains("Demo"));
    assert!(!workspace.project_files(demo.id).await.unwrap().is_empty());
    assert!(!workspace.references(demo.id).await.unwrap().is_empty());
}

#[test]
fn rejects_path_traversal_and_malformed_inputs() {
    use genomeplus_workbench::formats;
    assert!(
        formats::inspect_file("bed", PathBuf::from("relative/path.bed").as_path(), None).is_err()
    );
    assert!(
        formats::inspect_file("bed", PathBuf::from("C:\\..\\evil.bed").as_path(), None).is_err()
    );
}

#[tokio::test]
async fn isolates_reports_and_syncs_all_33_knowledge_entries() {
    let dir = tempfile::tempdir().unwrap();
    let workspace = Workspace::open(dir.path()).await.unwrap();
    let p_a = workspace.create_project("Project Alpha").await.unwrap();
    let p_b = workspace.create_project("Project Beta").await.unwrap();
    let art_a = workspace.import_fastq(p_a.id, &input()).await.unwrap();
    let job_a = workspace.start_qc(p_a.id, art_a.id).await.unwrap();
    workspace.wait_for_run(p_a.id, job_a.id).await.unwrap();

    // Cross-project isolation: Project B cannot read Project A's report.
    assert!(workspace.report(p_b.id, job_a.id).await.is_err());
    assert!(workspace.runs(p_b.id).await.unwrap().is_empty());

    // Delete Project A leaves Project B intact.
    workspace.delete_project(p_a.id).await.unwrap();
    let projects = workspace.projects().await.unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].id, p_b.id);

    // FTS5 active in SQLite and 43 KB entries indexed on workspace open/sync.
    let info = workspace.workspace_info().await.unwrap();
    assert!(info.fts5_enabled);
    drop(workspace);

    let pool = SqlitePoolOptions::new()
        .connect_with(SqliteConnectOptions::new().filename(dir.path().join("workspace.sqlite")))
        .await
        .unwrap();
    let kb_count: i64 = sea_orm::sqlx::query_scalar("SELECT COUNT(*) FROM knowledge_entries")
        .fetch_one(&pool)
        .await
        .unwrap();
    let fts_count: i64 = sea_orm::sqlx::query_scalar("SELECT COUNT(*) FROM knowledge_fts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(kb_count, 43);
    assert_eq!(fts_count, 43);
}
