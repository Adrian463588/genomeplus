use genomeplus_workbench::{
    Workspace,
    dag_workflow::{self, DagNodeSpec, DagSpec},
};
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
