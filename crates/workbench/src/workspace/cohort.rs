//! Workspace-scoped wrappers for AG4 Cohort Genotype–Phenotype Explorer (`cohort_query.rs`).

use crate::{
    Error, Workspace, cohort_query,
    store::{germplasm_accession, pedigree_edge, phenotype_observation},
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use std::path::PathBuf;

impl Workspace {
    pub async fn cohort_query_phenotypes(
        &self,
        project_id: i64,
        filter: cohort_query::CohortPhenotypeFilter,
    ) -> Result<cohort_query::CohortPhenotypeReport, Error> {
        self.project(project_id).await?;
        let acc = germplasm_accession::Entity::find()
            .filter(germplasm_accession::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await?;
        let obs = phenotype_observation::Entity::find()
            .filter(phenotype_observation::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await?;
        let rep = cohort_query::query_cohort_phenotypes(&acc, &obs, &filter);
        self.record_audit(
            Some(project_id),
            "cohort_phenotypes_queried",
            &format!(
                "accessions={} groups={}",
                rep.matched_accessions, rep.distinct_trait_unit_groups
            ),
        )
        .await;
        Ok(rep)
    }

    pub async fn cohort_audit_pedigree(
        &self,
        project_id: i64,
    ) -> Result<cohort_query::PedigreeAuditReport, Error> {
        self.project(project_id).await?;
        let acc = germplasm_accession::Entity::find()
            .filter(germplasm_accession::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await?;
        let edges = pedigree_edge::Entity::find()
            .filter(pedigree_edge::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await?;
        let rep = cohort_query::audit_pedigree_graph(&acc, &edges);
        self.record_audit(
            Some(project_id),
            "cohort_pedigree_audited",
            &format!("edges={} has_cycle={}", rep.total_edges, rep.has_cycle),
        )
        .await;
        Ok(rep)
    }

    pub async fn cohort_query_trio_genotypes(
        &self,
        project_id: i64,
        vcf_file_id: i64,
        filter_chrom: Option<String>,
        max_rows: usize,
    ) -> Result<cohort_query::CohortTrioGenotypeReport, Error> {
        let pf = self.project_file(project_id, vcf_file_id).await?;
        let edges = pedigree_edge::Entity::find()
            .filter(pedigree_edge::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await?;
        if edges.is_empty() {
            return Err(Error::Invalid(
                "No pedigree edges exist in this project for trio matching.",
            ));
        }
        let vcf_path = PathBuf::from(pf.path);
        let rep = tokio::task::spawn_blocking(move || {
            cohort_query::query_cohort_trio_genotypes(
                &vcf_path,
                &edges,
                filter_chrom.as_deref(),
                max_rows,
            )
        })
        .await
        .map_err(|_| Error::Invalid("Cohort trio genotype scan interrupted."))??;
        self.record_audit(
            Some(project_id),
            "cohort_trio_vcf_queried",
            &format!("vcf={} loci={}", rep.vcf_name, rep.scanned_loci),
        )
        .await;
        Ok(rep)
    }
}
