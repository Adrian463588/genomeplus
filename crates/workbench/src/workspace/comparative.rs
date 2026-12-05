//! Workspace-scoped wrappers and persistence for AG6 Comparative Genomics (`comparative.rs`).

use crate::{
    Error, Workspace, comparative,
    store::{ortholog_group, ortholog_member},
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    TransactionTrait,
};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize)]
pub struct OrthologGroupView {
    pub group: ortholog_group::Model,
    pub members: Vec<ortholog_member::Model>,
}

impl Workspace {
    pub async fn comparative_probe_hmmer(&self) -> comparative::HmmerCapability {
        tokio::task::spawn_blocking(comparative::detect_hmmer)
            .await
            .unwrap_or_else(|_| comparative::detect_hmmer())
    }

    pub async fn comparative_list_groups(
        &self,
        project_id: i64,
    ) -> Result<Vec<OrthologGroupView>, Error> {
        self.project(project_id).await?;
        let groups = ortholog_group::Entity::find()
            .filter(ortholog_group::Column::ProjectId.eq(project_id))
            .order_by_desc(ortholog_group::Column::Id)
            .all(&self.0.db)
            .await?;
        let members = ortholog_member::Entity::find()
            .filter(ortholog_member::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await?;
        Ok(groups
            .into_iter()
            .map(|g| {
                let gm = members
                    .iter()
                    .filter(|m| m.group_id == g.id)
                    .cloned()
                    .collect();
                OrthologGroupView {
                    group: g,
                    members: gm,
                }
            })
            .collect())
    }

    pub async fn comparative_run_orthosnap(
        &self,
        project_id: i64,
        tree_file_id: i64,
        fasta_file_id: i64,
        delimiter: String,
        min_occupancy: usize,
        support_threshold: f64,
    ) -> Result<comparative::OrthosnapRunResult, Error> {
        let tree_pf = self.project_file(project_id, tree_file_id).await?;
        let fa_pf = self.project_file(project_id, fasta_file_id).await?;
        let tpath = PathBuf::from(tree_pf.path);
        let fpath = PathBuf::from(fa_pf.path);

        let res = tokio::task::spawn_blocking(move || {
            comparative::extract_ortholog_subgroups(
                &tpath,
                &fpath,
                &delimiter,
                min_occupancy,
                support_threshold,
            )
        })
        .await
        .map_err(|_| Error::Invalid("Orthosnap extraction interrupted."))??;

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let tx = self.0.db.begin().await?;
        for sg in &res.subgroups {
            let g = ortholog_group::ActiveModel {
                project_id: Set(project_id),
                group_code: Set(sg.subgroup_code.clone()),
                source_tree_sha256: Set(res.source_tree_sha256.clone()),
                source_fasta_sha256: Set(res.source_fasta_sha256.clone()),
                min_occupancy: Set(res.min_occupancy as i64),
                support_threshold: Set(res.support_threshold.to_string()),
                status: Set("orthosnap_single_copy".into()),
                paralog_ambiguity_count: Set(res.paralog_ambiguity_count as i64),
                created_at: Set(now),
                ..Default::default()
            }
            .insert(&tx)
            .await?;
            for m in &sg.members {
                ortholog_member::ActiveModel {
                    group_id: Set(g.id),
                    project_id: Set(project_id),
                    taxon: Set(m.taxon.clone()),
                    gene_id: Set(m.gene_id.clone()),
                    sequence_sha256: Set(m.sequence_sha256.clone()),
                    bitscore: Set(None),
                    evalue: Set(None),
                    status: Set(m.status.clone()),
                    created_at: Set(now),
                    ..Default::default()
                }
                .insert(&tx)
                .await?;
            }
        }
        tx.commit().await?;

        self.record_audit(
            Some(project_id),
            "comparative_orthosnap_run",
            &format!(
                "subgroups={} paralog_ambiguous={}",
                res.subgroups.len(),
                res.paralog_ambiguity_count
            ),
        )
        .await;
        Ok(res)
    }

    pub async fn comparative_import_hmmer_hits(
        &self,
        project_id: i64,
        tblout_file_id: i64,
        fasta_file_id: i64,
        max_evalue: f64,
        min_bitscore: f64,
    ) -> Result<comparative::OrthofisherImportResult, Error> {
        let tbl_pf = self.project_file(project_id, tblout_file_id).await?;
        let fa_pf = self.project_file(project_id, fasta_file_id).await?;
        let tpath = PathBuf::from(tbl_pf.path);
        let fpath = PathBuf::from(fa_pf.path);

        let res = tokio::task::spawn_blocking(move || {
            comparative::import_orthofisher_hits(&tpath, &fpath, max_evalue, min_bitscore)
        })
        .await
        .map_err(|_| Error::Invalid("Orthofisher HMMER import interrupted."))??;

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let tx = self.0.db.begin().await?;
        let g = ortholog_group::ActiveModel {
            project_id: Set(project_id),
            group_code: Set(format!("hmmer:{}", tbl_pf.name)),
            source_tree_sha256: Set(res.tblout_sha256.clone()),
            source_fasta_sha256: Set(res.fasta_sha256.clone()),
            min_occupancy: Set(1),
            support_threshold: Set(format!(
                "E<={:.2e};B>={:.1}",
                res.max_evalue, res.min_bitscore
            )),
            status: Set("orthofisher_hmmer".into()),
            paralog_ambiguity_count: Set(res
                .hits
                .iter()
                .filter(|h| h.status == "paralog_ambiguous")
                .count() as i64),
            created_at: Set(now),
            ..Default::default()
        }
        .insert(&tx)
        .await?;
        for h in &res.hits {
            if h.status != "below_threshold" {
                ortholog_member::ActiveModel {
                    group_id: Set(g.id),
                    project_id: Set(project_id),
                    taxon: Set(h.query_hmm.clone()),
                    gene_id: Set(h.target_name.clone()),
                    sequence_sha256: Set(h.sequence_sha256.clone()),
                    bitscore: Set(Some(h.bitscore.to_string())),
                    evalue: Set(Some(h.evalue.to_string())),
                    status: Set(h.status.clone()),
                    created_at: Set(now),
                    ..Default::default()
                }
                .insert(&tx)
                .await?;
            }
        }
        tx.commit().await?;

        self.record_audit(
            Some(project_id),
            "comparative_orthofisher_imported",
            &format!("passed={}/{}", res.passed_hits, res.total_raw_hits),
        )
        .await;
        Ok(res)
    }
}
