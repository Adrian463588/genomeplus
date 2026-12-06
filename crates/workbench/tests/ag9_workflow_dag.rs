use genomeplus_workbench::{
    Workspace,
    dag_workflow::{self, DagNodeSpec, DagSpec},
};

#[tokio::test]
async fn live_cancel_preserves_checkpoints_and_scopes_attempts() {
    let dir = tempfile::tempdir().unwrap();
    let ws = Workspace::open(dir.path()).await.unwrap();
    let active = ws.create_project("Cancel active DAG").await.unwrap();
    let other = ws.create_project("Other DAG project").await.unwrap();
    let path = dir.path().join("fixture.fastq");
    let fixture =
        include_bytes!("../../../GenomePlus_Harness/GenomePlus_Harness/fixtures/demo.fastq");
    std::fs::write(&path, fixture.repeat(100_000)).unwrap();
    let input = ws.import_fastq(active.id, &path).await.unwrap();
    let qc = |id: String| DagNodeSpec {
        id,
        kind: "fastq_qc".into(),
        depends_on: vec![],
        params: BTreeMap::from([("artifact_id".into(), input.id.to_string())]),
        simulate_cancel: false,
    };
    let mut spec = DagSpec {
        dag_run_id: "live".into(),
        title: "Live cancellation".into(),
        nodes: vec![qc("first".into())],
    };
    ws.dag_execute_or_resume(active.id, spec.clone())
        .await
        .unwrap();
    let saved = ws.dag_list_checkpoints(active.id).await.unwrap();
    spec.nodes.extend((2..=32).map(|id| qc(format!("qc-{id}"))));
    let worker = ws.clone();
    let job = tokio::spawn(async move { worker.dag_execute_or_resume(active.id, spec).await });
    let running = tokio::time::timeout(std::time::Duration::from_secs(3), async {
        loop {
            if let Some(running) = ws.dag_active_run(active.id) {
                break running;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert!(ws.dag_active_run(other.id).is_none());
    assert!(!ws.dag_cancel_run(other.id, running.attempt_id));
    assert!(!ws.dag_cancel_run(active.id, running.attempt_id + 1));
    assert!(ws.dag_cancel_run(active.id, running.attempt_id));
    assert!(matches!(
        job.await.unwrap(),
        Err(genomeplus_workbench::Error::Cancelled)
    ));
    assert_eq!(ws.dag_list_checkpoints(active.id).await.unwrap(), saved);
    assert!(ws.dag_active_run(active.id).is_none());
    assert!(!ws.dag_cancel_run(active.id, running.attempt_id));
}
use std::collections::{BTreeMap, HashMap};
use tempfile::tempdir;

fn sample_spec(run_id: &str, cancel_align: bool) -> DagSpec {
    DagSpec {
        dag_run_id: run_id.to_owned(),
        title: "Clean-room Genomics DAG".to_owned(),
        nodes: vec![
            DagNodeSpec {
                id: "qc".into(),
                kind: "fastq_qc".into(),
                depends_on: vec![],
                params: BTreeMap::from([("q_min".into(), "20".into())]),
                simulate_cancel: false,
            },
            DagNodeSpec {
                id: "align".into(),
                kind: "seq_align".into(),
                depends_on: vec!["qc".into()],
                params: BTreeMap::from([("preset".into(), "illumina".into())]),
                simulate_cancel: cancel_align,
            },
            DagNodeSpec {
                id: "variants".into(),
                kind: "call_variants".into(),
                depends_on: vec!["align".into()],
                params: BTreeMap::from([("model".into(), "WGS".into())]),
                simulate_cancel: false,
            },
            DagNodeSpec {
                id: "multiqc".into(),
                kind: "aggregate_report".into(),
                depends_on: vec!["variants".into()],
                params: BTreeMap::new(),
                simulate_cancel: false,
            },
        ],
    }
}

fn hg002_spec() -> DagSpec {
    let mut spec = sample_spec("hg002-test", false);
    spec.nodes.remove(3);
    spec.nodes.remove(0);
    spec.nodes[0].depends_on.clear();
    spec.nodes[0].params = BTreeMap::from([("profile".into(), "hg002_chr20".into())]);
    spec.nodes[1].params.clear();
    spec
}

#[tokio::test]
async fn hg002_missing_assets_leave_no_results() {
    let dir = tempdir().unwrap();
    let ws = Workspace::open(dir.path()).await.unwrap();
    let project = ws.create_project("HG002 without assets").await.unwrap();
    let res = ws
        .dag_execute_with_assets(project.id, hg002_spec(), Some(dir.path().to_owned()))
        .await;
    assert!(
        res.unwrap_err()
            .to_string()
            .contains("Provision the verified HG002")
    );
    assert!(
        ws.dag_list_checkpoints(project.id)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(ws.project_files(project.id).await.unwrap().is_empty());
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "Requires the locally provisioned public HG002 data, WSL Ubuntu-22.04 and pinned HTS tools"]
async fn hg002_real_dag_matches_recorded_concordance() {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let dir = tempdir().unwrap();
    let ws = Workspace::open(dir.path()).await.unwrap();
    let project = ws.create_project("HG002 production DAG").await.unwrap();
    let result = ws
        .dag_execute_with_assets(project.id, hg002_spec(), Some(assets.clone()))
        .await
        .unwrap();
    assert_eq!(result.completed_count, 2);
    assert_eq!(result.reused_count, 0);
    let alignment: serde_json::Value =
        serde_json::from_str(&result.executions[0].output_json).unwrap();
    assert!(alignment["metrics"]["mapped_records"].as_u64().unwrap() > 0);
    let calls: serde_json::Value = serde_json::from_str(&result.executions[1].output_json).unwrap();
    assert_eq!(calls["metrics"]["confident_bases"], 98_273);
    assert_eq!(calls["metrics"]["snv"]["tp"], 182);
    assert_eq!(calls["metrics"]["indel"]["tp"], 38);
    assert_eq!(calls["metrics"]["indel"]["fp"], 1);
    assert_eq!(calls["metrics"]["indel"]["fn_count"], 5);
    drop(ws);
    let ws = Workspace::open(dir.path()).await.unwrap();
    assert_eq!(ws.project_files(project.id).await.unwrap().len(), 2);
    let reused = ws
        .dag_execute_with_assets(project.id, hg002_spec(), Some(assets))
        .await
        .unwrap();
    assert_eq!(reused.reused_count, 2);
    assert_eq!(ws.project_files(project.id).await.unwrap().len(), 2);
}

#[test]
fn ag9_dag_rejects_cycles_and_cancels_transitive_descendants() {
    let cycle = DagSpec {
        dag_run_id: "cyc-1".into(),
        title: "Cycle".into(),
        nodes: vec![
            DagNodeSpec {
                id: "a".into(),
                kind: "step".into(),
                depends_on: vec!["b".into()],
                params: BTreeMap::new(),
                simulate_cancel: false,
            },
            DagNodeSpec {
                id: "b".into(),
                kind: "step".into(),
                depends_on: vec!["a".into()],
                params: BTreeMap::new(),
                simulate_cancel: false,
            },
        ],
    };
    let err = dag_workflow::validate_dag(&cycle).unwrap_err();
    assert!(err.to_string().contains("E_DAG_CYCLE"));

    let canceled = dag_workflow::execute_dag_with_checkpoints(
        &sample_spec("cancel-run", true),
        &HashMap::new(),
    )
    .unwrap();
    assert_eq!(canceled.completed_count, 1);
    assert_eq!(canceled.cancelled_count, 3);
    assert_eq!(canceled.executions[0].status, "completed");
    assert_eq!(canceled.executions[1].status, "cancelled");
    assert_eq!(canceled.executions[2].status, "cancelled");
    assert_eq!(canceled.executions[3].status, "cancelled");
    assert!(canceled.executions[2].output_digest.is_empty());
}

#[tokio::test]
async fn ag9_workspace_resume_hits_checkpoints_and_multiqc_reports_are_consistent() {
    let dir = tempdir().unwrap();
    let ws = Workspace::open(dir.path()).await.unwrap();
    let p1 = ws.create_project("AG9 DAG P1").await.unwrap();
    let p2 = ws.create_project("AG9 DAG P2").await.unwrap();
    let fixture = dir.path().join("demo.fastq");
    std::fs::write(
        &fixture,
        include_bytes!("../../../GenomePlus_Harness/GenomePlus_Harness/fixtures/demo.fastq"),
    )
    .unwrap();
    let input = ws.import_fastq(p1.id, &fixture).await.unwrap();
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "../../../GenomePlus_Harness/GenomePlus_Harness/fixtures/expected_qc.json"
    ))
    .unwrap();
    let mut spec = sample_spec("dag-run-1", false);
    assert!(ws.dag_execute_or_resume(p1.id, spec.clone()).await.is_err());
    assert!(ws.dag_list_checkpoints(p1.id).await.unwrap().is_empty());
    spec.nodes[0].params = BTreeMap::from([("artifact_id".into(), input.id.to_string())]);
    let err = ws
        .dag_execute_or_resume(p1.id, spec.clone())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("E_DAG_UNSUPPORTED_NODE"));
    assert!(ws.dag_list_checkpoints(p1.id).await.unwrap().is_empty());
    spec.nodes.drain(1..3);
    spec.nodes[1].depends_on = vec!["qc".into()];
    assert!(ws.dag_execute_or_resume(p2.id, spec.clone()).await.is_err());

    spec.nodes[1].simulate_cancel = true;
    let first = ws.dag_execute_or_resume(p1.id, spec.clone()).await.unwrap();
    assert_eq!(first.completed_count, 1);
    assert_eq!(first.cancelled_count, 1);
    assert_eq!(first.reused_count, 0);
    let qc: serde_json::Value = serde_json::from_str(&first.executions[0].output_json).unwrap();
    assert_eq!(qc["reads"], expected["reads"]);
    assert_eq!(qc["bases"], expected["bases"]);
    assert_eq!(qc["sha256"], input.sha256);
    let qc_digest_1 = first.executions[0].output_digest.clone();

    drop(ws);
    let ws = Workspace::open(dir.path()).await.unwrap();
    spec.nodes[1].simulate_cancel = false;
    let resumed = ws.dag_execute_or_resume(p1.id, spec.clone()).await.unwrap();
    assert_eq!(resumed.completed_count, 2);
    assert_eq!(resumed.reused_count, 1);
    assert!(resumed.executions[0].reused_from_checkpoint);
    assert_eq!(resumed.executions[0].output_digest, qc_digest_1);

    let saved = ws.dag_list_checkpoints(p1.id).await.unwrap();
    assert_eq!(saved.len(), 2);
    let aggregate: serde_json::Value =
        serde_json::from_str(&resumed.executions[1].output_json).unwrap();
    assert_eq!(aggregate["reads"], qc["reads"]);
    assert_eq!(aggregate["bases"], qc["bases"]);

    // Unified MultiQC export across HTML, JSON, CSV must embed identical digests
    let html = ws
        .dag_export_multiqc_report(p1.id, "html".into())
        .await
        .unwrap();
    let json = ws
        .dag_export_multiqc_report(p1.id, "json".into())
        .await
        .unwrap();
    let csv = ws
        .dag_export_multiqc_report(p1.id, "csv".into())
        .await
        .unwrap();
    assert_eq!(html.node_count, 2);
    assert_eq!(json.node_count, 2);
    assert_eq!(csv.node_count, 2);
    assert!(html.content.contains(&qc_digest_1));
    assert!(json.content.contains(&qc_digest_1));
    assert!(csv.content.contains(&qc_digest_1));

    // Cross-project ACL isolation
    assert!(ws.dag_list_checkpoints(p2.id).await.unwrap().is_empty());
    std::fs::write(dir.path().join("objects").join(&input.sha256), b"changed").unwrap();
    assert!(ws.dag_execute_or_resume(p1.id, spec).await.is_err());
    assert_eq!(ws.dag_list_checkpoints(p1.id).await.unwrap().len(), 2);
}

#[test]
fn ag9_report_escapes_user_labels_in_export_formats() {
    let rows = [dag_workflow::MultiQcCheckpointRow {
        dag_run_id: "run,1".into(),
        node_id: "=2+2".into(),
        status: "completed".into(),
        input_digest: "input".into(),
        output_digest: "output".into(),
        output_json: r#"{"label":"<result>"}"#.into(),
    }];
    let html = dag_workflow::build_multiqc_report("Project <A>", &rows, "html").unwrap();
    assert!(html.contains("Project &lt;A&gt;"));
    assert!(html.contains("&lt;result&gt;"));
    let csv = dag_workflow::build_multiqc_report("Project <A>", &rows, "csv").unwrap();
    assert_eq!(
        csv.lines().nth(1),
        Some("\"run,1\",'=2+2,completed,input,output")
    );
}
