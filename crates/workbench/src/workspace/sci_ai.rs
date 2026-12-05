//! Project-scoped Workspace methods for AG8 Scientific AI (`regulatory.rs` + `mcp_cache.rs`).

use crate::{Error, Workspace, mcp_cache, regulatory, store::evidence_snapshot};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize)]
pub struct CachedMcpQueryResponse {
    pub query_key: String,
    pub offline_hit: bool,
    pub sanitized: bool,
    pub sanitizer_flags: Vec<String>,
    pub snapshots: Vec<evidence_snapshot::Model>,
}

impl Workspace {
    pub async fn sci_eval_regulatory(
        &self,
        project_id: i64,
        file_id: i64,
        seed: u64,
    ) -> Result<regulatory::RegulatoryEvalReport, Error> {
        let pf = self.project_file(project_id, file_id).await?;
        let path = PathBuf::from(pf.path);
        let res =
            tokio::task::spawn_blocking(move || regulatory::evaluate_regulatory_split(&path, seed))
                .await
                .map_err(|_| Error::Invalid("Regulatory evaluation interrupted."))??;

        self.record_audit(
            Some(project_id),
            "sci_eval_regulatory",
            &format!(
                "heldout={} r={:.4} rmse={:.4} leakage={}",
                res.heldout_count, res.pearson_r, res.model_rmse, res.leakage_detected
            ),
        )
        .await;
        Ok(res)
    }

    pub async fn sci_mcp_status(&self) -> mcp_cache::McpStatusReport {
        mcp_cache::mcp_status()
    }

    pub async fn sci_mcp_store_snapshot(
        &self,
        project_id: i64,
        source: String,
        query_key: String,
        raw_content_json: String,
        license: String,
    ) -> Result<evidence_snapshot::Model, Error> {
        self.project(project_id).await?;
        if source.trim().is_empty() || query_key.trim().is_empty() {
            return Err(Error::Invalid(
                "Snapshot source and query_key must not be empty.",
            ));
        }
        let cleaned = mcp_cache::sanitize_prompt_injection(&raw_content_json);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let model = evidence_snapshot::ActiveModel {
            project_id: Set(project_id),
            source: Set(source.trim().to_owned()),
            query_key: Set(query_key.trim().to_owned()),
            content_json: Set(cleaned.sanitized_json),
            content_hash: Set(cleaned.content_hash),
            license: Set(license.trim().to_owned()),
            retrieved_at: Set(now),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await?;

        self.record_audit(
            Some(project_id),
            "sci_mcp_store_snapshot",
            &format!(
                "source={} key={} sanitized={}",
                model.source, model.query_key, cleaned.sanitized
            ),
        )
        .await;
        Ok(model)
    }

    pub async fn sci_mcp_list_snapshots(
        &self,
        project_id: i64,
    ) -> Result<Vec<evidence_snapshot::Model>, Error> {
        self.project(project_id).await?;
        Ok(evidence_snapshot::Entity::find()
            .filter(evidence_snapshot::Column::ProjectId.eq(project_id))
            .order_by_desc(evidence_snapshot::Column::Id)
            .all(&self.0.db)
            .await?)
    }

    pub async fn sci_mcp_query_cached(
        &self,
        project_id: i64,
        query_key: String,
        allow_network_egress: bool,
        target_host: Option<String>,
    ) -> Result<CachedMcpQueryResponse, Error> {
        self.project(project_id).await?;
        let key = query_key.trim().to_owned();
        if key.is_empty() {
            return Err(Error::Invalid("Query key must not be empty."));
        }
        let rows = evidence_snapshot::Entity::find()
            .filter(evidence_snapshot::Column::ProjectId.eq(project_id))
            .filter(evidence_snapshot::Column::QueryKey.eq(&key))
            .order_by_desc(evidence_snapshot::Column::Id)
            .all(&self.0.db)
            .await?;

        if rows.is_empty() {
            let host = target_host.as_deref().unwrap_or("rest.ensembl.org");
            mcp_cache::verify_egress_allowed(allow_network_egress, host)?;
            return Err(Error::Invalid(
                "Offline snapshot missing for query_key; explicit live fetch adapter requires manual snapshot ingestion.",
            ));
        }

        let mut flags = Vec::new();
        let mut sanitized_rows = Vec::with_capacity(rows.len());
        for mut row in rows {
            let check = mcp_cache::sanitize_prompt_injection(&row.content_json);
            flags.extend(check.flags);
            row.content_json = check.sanitized_json;
            sanitized_rows.push(row);
        }

        Ok(CachedMcpQueryResponse {
            query_key: key,
            offline_hit: true,
            sanitized: !flags.is_empty(),
            sanitizer_flags: flags,
            snapshots: sanitized_rows,
        })
    }
}
