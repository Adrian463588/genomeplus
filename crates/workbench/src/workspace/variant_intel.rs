//! Workspace-scoped wrappers for AG3 Variant Intelligence (`hgvs` + `deepvariant` + gVCF inspector).

use crate::{Error, Workspace, deepvariant, formats, hgvs, store::reference};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeepVariantPreflightRequest {
    pub bam_file_id: i64,
    pub reference_id: i64,
    pub model_type: String,
    pub organism: String,
    pub custom_checkpoint: Option<String>,
}

impl Workspace {
    pub async fn hgvs_inspect_and_normalize(
        &self,
        project_id: i64,
        expression: String,
        reference_id: Option<i64>,
        contig: Option<String>,
    ) -> Result<hgvs::HgvsInspectResult, Error> {
        self.project(project_id).await?;
        let (ref_window, win_start) = match (reference_id, contig.filter(|c| !c.trim().is_empty()))
        {
            (Some(rid), Some(ctg)) => {
                let ref_row = reference::Entity::find_by_id(rid)
                    .filter(reference::Column::ProjectId.eq(project_id))
                    .one(&self.0.db)
                    .await?
                    .ok_or(Error::Invalid("Reference FASTA not found in this project."))?;
                let fai_str = ref_row.index_path.ok_or(Error::Invalid(
                    "Selected reference lacks a .fai index required for sequence extraction.",
                ))?;
                let parsed = hgvs::parse_hgvs_expression(&expression);
                if let Ok(p) = parsed
                    && p.start.base >= 1
                    && matches!(
                        p.coord_type,
                        hgvs::CoordType::Genomic | hgvs::CoordType::Mitochondrial
                    )
                {
                    let center = p.start.base as u64;
                    let end_p = p.end.as_ref().map(|e| e.base as u64).unwrap_or(center);
                    let w_start = center.saturating_sub(128).max(1);
                    let w_end = end_p.saturating_add(128);
                    let fa_path = PathBuf::from(&ref_row.path);
                    let fai_path = PathBuf::from(&fai_str);
                    let seq = tokio::task::spawn_blocking(move || -> Result<String, Error> {
                        let entries = formats::read_fai(&fai_path)?;
                        let entry = entries
                            .into_iter()
                            .find(|e| e.name == ctg)
                            .ok_or(Error::Invalid("Contig not found in reference .fai index."))?;
                        let clamped_end = w_end.min(entry.length);
                        if center > entry.length || end_p > entry.length {
                            return Err(Error::Invalid(
                                "HGVS position exceeds selected reference contig length.",
                            ));
                        }
                        formats::fetch_fasta_region(&fa_path, &fai_path, &ctg, w_start, clamped_end)
                    })
                    .await
                    .map_err(|_| Error::Invalid("Reference extraction interrupted."))??;
                    (Some(seq.into_bytes()), w_start)
                } else {
                    (None, 1)
                }
            }
            _ => (None, 1),
        };

        let res = tokio::task::spawn_blocking(move || {
            hgvs::inspect_and_normalize_hgvs(&expression, ref_window.as_deref(), win_start)
        })
        .await
        .map_err(|_| Error::Invalid("HGVS normalization interrupted."))?;

        self.record_audit(
            Some(project_id),
            "hgvs_inspected",
            &format!(
                "valid={} norm={}",
                res.valid,
                res.normalized.as_deref().unwrap_or("none")
            ),
        )
        .await;
        Ok(res)
    }

    pub async fn variant_inspect_gvcf(
        &self,
        project_id: i64,
        file_id: i64,
    ) -> Result<deepvariant::GvcfBlockSummary, Error> {
        let pf = self.project_file(project_id, file_id).await?;
        let p = PathBuf::from(pf.path);
        let summary = tokio::task::spawn_blocking(move || deepvariant::inspect_gvcf(&p))
            .await
            .map_err(|_| Error::Invalid("gVCF inspection interrupted."))??;
        self.record_audit(
            Some(project_id),
            "gvcf_inspected",
            &format!(
                "{} variants={} ref_blocks={}",
                summary.file_name, summary.variant_records, summary.nonvariant_ref_blocks
            ),
        )
        .await;
        Ok(summary)
    }

    pub async fn variant_validate_deepvariant_preflight(
        &self,
        project_id: i64,
        req: DeepVariantPreflightRequest,
    ) -> Result<deepvariant::DeepVariantPreflightReport, Error> {
        self.project(project_id).await?;
        let bam = self.project_file(project_id, req.bam_file_id).await?;
        let ref_row = reference::Entity::find_by_id(req.reference_id)
            .filter(reference::Column::ProjectId.eq(project_id))
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid("Reference FASTA not found in this project."))?;

        let bam_p = PathBuf::from(bam.path);
        let ref_p = PathBuf::from(ref_row.path);
        tokio::task::spawn_blocking(move || {
            deepvariant::validate_deepvariant_preflight(
                &bam_p,
                &ref_p,
                &req.model_type,
                &req.organism,
                req.custom_checkpoint.as_deref(),
            )
        })
        .await
        .map_err(|_| Error::Invalid("DeepVariant preflight interrupted."))?
    }
}
