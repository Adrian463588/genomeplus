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

    // Run 1: cancel at `align` -> only `qc` completes and checkpoints
    let first = ws
        .dag_execute_or_resume(p1.id, sample_spec("dag-run-1", true))
        .await
        .unwrap();
    assert_eq!(first.completed_count, 1);
    assert_eq!(first.reused_count, 0);
    let qc_digest_1 = first.executions[0].output_digest.clone();

    // Run 2 (Resume without cancel): `qc` must reuse checkpoint with identical output digest
    let resumed = ws
        .dag_execute_or_resume(p1.id, sample_spec("dag-run-1", false))
        .await
        .unwrap();
    assert_eq!(resumed.completed_count, 4);
    assert_eq!(resumed.reused_count, 1);
    assert!(resumed.executions[0].reused_from_checkpoint);
    assert_eq!(resumed.executions[0].output_digest, qc_digest_1);

    let saved = ws.dag_list_checkpoints(p1.id).await.unwrap();
    assert_eq!(saved.len(), 4);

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
    assert_eq!(html.node_count, 4);
    assert_eq!(json.node_count, 4);
    assert_eq!(csv.node_count, 4);
    assert!(html.content.contains(&qc_digest_1));
    assert!(json.content.contains(&qc_digest_1));
    assert!(csv.content.contains(&qc_digest_1));

    // Cross-project ACL isolation
    assert!(ws.dag_list_checkpoints(p2.id).await.unwrap().is_empty());
}
