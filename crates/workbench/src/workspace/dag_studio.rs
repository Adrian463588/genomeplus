//! Project-scoped Workspace methods for AG9 Typed DAG Studio & Unified MultiQC (`dag_workflow.rs`).

use crate::{Error, Workspace, dag_workflow, store::workflow_checkpoint};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    TransactionTrait,
};
use serde::Serialize;
use std::collections::HashMap;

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

        let res = dag_workflow::execute_dag_with_checkpoints(&spec, &completed_map)?;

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
        Ok(workflow_checkpoint::Entity::find()
            .filter(workflow_checkpoint::Column::ProjectId.eq(project_id))
            .order_by_asc(workflow_checkpoint::Column::Id)
            .all(&self.0.db)
            .await?)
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
