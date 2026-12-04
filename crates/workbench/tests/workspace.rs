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
