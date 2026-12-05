//! Project-scoped Workspace methods for AG7 Evolution & Networks (`phylo.rs` + `network.rs`).

use crate::{Error, Workspace, network, phylo, store::graph_edge};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    TransactionTrait,
};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize)]
pub struct NetworkExportPayload {
    pub format: String,
    pub non_causal_notice: String,
    pub edge_count: usize,
    pub content: String,
}

impl Workspace {
    pub async fn evo_inspect_tree(
        &self,
        project_id: i64,
        tree_file_id: i64,
    ) -> Result<phylo::PhyloTreeInspection, Error> {
        let pf = self.project_file(project_id, tree_file_id).await?;
        let path = PathBuf::from(pf.path);
        let res = tokio::task::spawn_blocking(move || phylo::inspect_tree_file(&path))
            .await
            .map_err(|_| Error::Invalid("Tree inspection interrupted."))??;
        self.record_audit(
            Some(project_id),
            "evo_inspect_tree",
            &format!(
                "format={} nodes={} leaves={}",
                res.format, res.node_count, res.leaf_count
            ),
        )
        .await;
        Ok(res)
    }

    pub async fn evo_build_network(
        &self,
        project_id: i64,
        network_file_id: i64,
        max_distance: f64,
        graph_name: String,
    ) -> Result<network::NetworkGraphSummary, Error> {
        let pf = self.project_file(project_id, network_file_id).await?;
        let path = PathBuf::from(pf.path);
        let gname = graph_name.clone();
        let res = tokio::task::spawn_blocking(move || {
            network::build_evidence_network(&path, max_distance, &gname)
        })
        .await
        .map_err(|_| Error::Invalid("Network construction interrupted."))??;

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let tx = self.0.db.begin().await?;
        for e in &res.edges {
            graph_edge::ActiveModel {
                project_id: Set(project_id),
                graph_name: Set(res.graph_name.clone()),
                source_node: Set(e.source_node.clone()),
                target_node: Set(e.target_node.clone()),
                distance: Set(e.distance.to_string()),
                evidence_id: Set(e.evidence_id.clone()),
                relation: Set(e.relation.clone()),
                source_sha256: Set(res.source_sha256.clone()),
                created_at: Set(now),
                ..Default::default()
            }
            .insert(&tx)
            .await?;
        }
        tx.commit().await?;

        self.record_audit(
            Some(project_id),
            "evo_build_network",
            &format!(
                "graph={} edges={} nodes={} components={}",
                res.graph_name, res.filtered_edge_count, res.node_count, res.component_count
            ),
        )
        .await;
        Ok(res)
    }

    pub async fn evo_list_graph_edges(
        &self,
        project_id: i64,
    ) -> Result<Vec<graph_edge::Model>, Error> {
        self.project(project_id).await?;
        Ok(graph_edge::Entity::find()
            .filter(graph_edge::Column::ProjectId.eq(project_id))
            .order_by_desc(graph_edge::Column::Id)
            .all(&self.0.db)
            .await?)
    }

    pub async fn evo_export_network(
        &self,
        project_id: i64,
        format: String,
    ) -> Result<NetworkExportPayload, Error> {
        let rows = self.evo_list_graph_edges(project_id).await?;
        let edges: Vec<network::NetworkEdgeRecord> = rows
            .into_iter()
            .map(|r| network::NetworkEdgeRecord {
                source_node: r.source_node,
                target_node: r.target_node,
                distance: r.distance.parse().unwrap_or(0.0),
                evidence_id: r.evidence_id,
                relation: r.relation,
            })
            .collect();
        let fmt = format.trim().to_ascii_lowercase();
        let content = match fmt.as_str() {
            "csv" => network::format_network_csv(&edges),
            "json" => serde_json::to_string_pretty(&edges)?,
            _ => return Err(Error::Invalid("Export format must be `csv` or `json`.")),
        };
        Ok(NetworkExportPayload {
            format: fmt,
            non_causal_notice: network::NON_CAUSAL_NOTICE.to_owned(),
            edge_count: edges.len(),
            content,
        })
    }
}
