//! Project-scoped Workspace methods for AG9 Typed DAG Studio & Unified MultiQC (`dag_workflow.rs`).

use crate::{Error, Workspace, dag_workflow, local_file, qc, store::workflow_checkpoint};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    TransactionTrait,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    io::{BufReader, Seek},
};

#[derive(Default, Deserialize, Serialize)]
struct QcTotals {
    reads: u64,
    bases: u64,
    gc_bases: u64,
    canonical_bases: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct MultiQcReportPayload {
    pub format: String,
    pub node_count: usize,
    pub content: String,
}

impl Workspace {
    pub fn dag_validate_spec(
        &self,
        spec: dag_workflow::DagSpec,
    ) -> Result<dag_workflow::DagValidationReport, Error> {
        dag_workflow::validate_dag(&spec)
    }

    pub async fn dag_execute_or_resume(
        &self,
        project_id: i64,
        spec: dag_workflow::DagSpec,
    ) -> Result<dag_workflow::DagExecutionResult, Error> {
        self.project(project_id).await?;
        dag_workflow::validate_dag(&spec)?;
        let _analysis = self
            .0
            .active
            .try_lock()
            .map_err(|_| Error::Invalid("An analysis is already running."))?;
        if _analysis.is_some() {
            return Err(Error::Invalid("An analysis is already running."));
        }

        let nodes: HashMap<_, _> = spec
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), node))
            .collect();
        let mut input_ids = HashMap::new();
        for node in &spec.nodes {
            match node.kind.as_str() {
                "fastq_qc" => {
                    let id = node
                        .params
                        .get("artifact_id")
                        .and_then(|id| id.parse::<i64>().ok());
                    let id = id
                        .filter(|id| {
                            *id > 0 && node.params.len() == 1 && node.depends_on.is_empty()
                        })
                        .ok_or(Error::Invalid(
                            "FASTQ QC requires one project FASTQ artifact_id and no dependencies.",
                        ))?;
                    input_ids.insert(node.id.clone(), id);
                }
                "aggregate_report"
                    if node.params.is_empty()
                        && !node.depends_on.is_empty()
                        && node
                            .depends_on
                            .iter()
                            .all(|id| nodes[id.as_str()].kind == "fastq_qc") => {}
                "aggregate_report" => {
                    return Err(Error::Invalid(
                        "An aggregate report needs FASTQ QC dependencies and no parameters.",
                    ));
                }
                _ => {
                    return Err(Error::Invalid(
                        "E_DAG_UNSUPPORTED_NODE: This workflow step is unavailable. Use fastq_qc and aggregate_report.",
                    ));
                }
            }
        }

        let mut dataset_rows = HashMap::new();
        if !input_ids.is_empty() {
            use crate::store::artifact;
            let entries = artifact::Entity::find()
                .filter(artifact::Column::ProjectId.eq(project_id))
                .filter(artifact::Column::Id.is_in(input_ids.values().copied()))
                .all(&self.0.db)
                .await?;
            for entry in entries {
                dataset_rows.insert(entry.id, entry.sha256);
            }
        }
        let mut sources = HashMap::new();
        for (node, id) in &input_ids {
            let sha256 = dataset_rows.get(id).ok_or(Error::Invalid(
                "FASTQ dataset was not found in this project.",
            ))?;
            sources.insert(node.clone(), sha256.clone());
        }

        let existing = workflow_checkpoint::Entity::find()
            .filter(workflow_checkpoint::Column::ProjectId.eq(project_id))
            .filter(workflow_checkpoint::Column::DagRunId.eq(&spec.dag_run_id))
            .all(&self.0.db)
            .await?;

        let mut completed_map: HashMap<(String, String), (String, String)> = HashMap::new();
        for row in &existing {
            if row.status == "completed" {
                completed_map.insert(
                    (row.node_id.clone(), row.input_digest.clone()),
                    (row.output_json.clone(), row.output_digest.clone()),
                );
            }
        }

        let objects = self.0.objects.clone();
        let worker_spec = spec.clone();
        let res = tokio::task::spawn_blocking(move || {
            let mut files = HashMap::new();
            for (id, sha256) in dataset_rows {
                let mut input = local_file::open_regular(&objects.join(&sha256))?;
                let (actual, _) = local_file::copy_and_hash(&mut input, std::io::sink())?;
                if actual != sha256 {
                    return Err(Error::Invalid("Dataset checksum changed. Import the original file again."));
                }
                files.insert(id, input);
            }
            dag_workflow::execute_dag(&worker_spec, &completed_map, Some(&sources), |node, _, parents| {
                if let Some(&id) = input_ids.get(&node.id) {
                    let input = files.get_mut(&id).ok_or(Error::Invalid("FASTQ dataset is unavailable."))?;
                    input.rewind()?;
                    let metrics = qc::calculate(BufReader::new(input))?;
                    Ok(serde_json::to_string(&serde_json::json!({
                        "schema_version": 1, "method": "fastq-qc-phred33-v1",
                        "artifact_id": id, "sha256": sources[&node.id],
                        "reads": metrics.reads, "bases": metrics.bases, "gc_bases": metrics.gc_bases,
                        "canonical_bases": metrics.canonical_bases, "mean_phred": metrics.mean_phred,
                    }))?)
                } else {
                    let mut totals = QcTotals::default();
                    for parent in parents {
                        let qc: QcTotals = serde_json::from_str(parent)?;
                        totals.reads += qc.reads;
                        totals.bases += qc.bases;
                        totals.gc_bases += qc.gc_bases;
                        totals.canonical_bases += qc.canonical_bases;
                    }
                    Ok(serde_json::to_string(&serde_json::json!({
                        "schema_version": 1, "method": "fastq-qc-aggregate-v1",
                        "reads": totals.reads, "bases": totals.bases, "gc_bases": totals.gc_bases,
                        "canonical_bases": totals.canonical_bases, "input_count": parents.len(),
                    }))?)
                }
            })
        })
        .await
        .map_err(|_| Error::Invalid("The DAG workflow worker stopped unexpectedly."))??;

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let tx = self.0.db.begin().await?;
        workflow_checkpoint::Entity::delete_many()
            .filter(workflow_checkpoint::Column::ProjectId.eq(project_id))
            .filter(workflow_checkpoint::Column::DagRunId.eq(&spec.dag_run_id))
            .exec(&tx)
            .await?;

        for ex in &res.executions {
            workflow_checkpoint::ActiveModel {
                project_id: Set(project_id),
                dag_run_id: Set(spec.dag_run_id.clone()),
                node_id: Set(ex.node_id.clone()),
                status: Set(ex.status.clone()),
                input_digest: Set(ex.input_digest.clone()),
                output_json: Set(ex.output_json.clone()),
                output_digest: Set(ex.output_digest.clone()),
                created_at: Set(now),
                ..Default::default()
            }
            .insert(&tx)
            .await?;
        }
        tx.commit().await?;

        self.record_audit(
            Some(project_id),
            "dag_execute_or_resume",
            &format!(
                "run={} completed={} reused={} cancelled={}",
                res.dag_run_id, res.completed_count, res.reused_count, res.cancelled_count
            ),
        )
        .await;
        Ok(res)
    }

    pub async fn dag_list_checkpoints(
        &self,
        project_id: i64,
    ) -> Result<Vec<workflow_checkpoint::Model>, Error> {
        self.project(project_id).await?;
        let mut rows = workflow_checkpoint::Entity::find()
            .filter(workflow_checkpoint::Column::ProjectId.eq(project_id))
            .order_by_asc(workflow_checkpoint::Column::Id)
            .all(&self.0.db)
            .await?;
        for row in &mut rows {
            if row.status == "completed"
                && serde_json::from_str::<serde_json::Value>(&row.output_json)
                    .is_ok_and(|output| output.get("schema_version").is_none())
            {
                row.status = "plan_only".to_owned();
            }
        }
        Ok(rows)
    }

    pub async fn dag_export_multiqc_report(
        &self,
        project_id: i64,
        format: String,
    ) -> Result<MultiQcReportPayload, Error> {
        let proj = self.project(project_id).await?;
        let rows = self.dag_list_checkpoints(project_id).await?;
        let summary_rows: Vec<dag_workflow::MultiQcCheckpointRow> = rows
            .into_iter()
            .map(|r| dag_workflow::MultiQcCheckpointRow {
                dag_run_id: r.dag_run_id,
                node_id: r.node_id,
                status: r.status,
                input_digest: r.input_digest,
                output_digest: r.output_digest,
                output_json: r.output_json,
            })
            .collect();
        let fmt = format.trim().to_ascii_lowercase();
        let content = dag_workflow::build_multiqc_report(&proj.name, &summary_rows, &fmt)?;
        Ok(MultiQcReportPayload {
            format: fmt,
            node_count: summary_rows.len(),
            content,
        })
    }
}
