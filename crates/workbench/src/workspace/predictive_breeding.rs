use super::{GblupRequest, Workspace, timestamp};
use crate::{
    Error, breeding, pb, quantgen,
    store::{
        breeding_trial, domain_event, germplasm_accession, pb_model_card, pb_synthetic_scenario,
        pedigree_edge,
    },
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect,
};
use std::{collections::HashSet, path::Path};

impl Workspace {
    pub(crate) async fn emit_domain_event(
        &self,
        project_id: i64,
        event_type: &str,
        aggregate_id: &str,
        payload_json: String,
    ) {
        let now = timestamp();
        let correlation_id = format!("evt-{project_id}-{now}-{}", event_type);
        let _ = domain_event::ActiveModel {
            project_id: Set(project_id),
            correlation_id: Set(correlation_id),
            event_type: Set(event_type.to_owned()),
            aggregate_id: Set(aggregate_id.to_owned()),
            payload_json: Set(payload_json),
            occurred_at: Set(now),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await;
    }

    pub async fn list_domain_events(
        &self,
        project_id: i64,
        limit: u64,
    ) -> Result<Vec<domain_event::Model>, Error> {
        self.project(project_id).await?;
        Ok(domain_event::Entity::find()
            .filter(domain_event::Column::ProjectId.eq(project_id))
            .order_by_desc(domain_event::Column::Id)
            .limit(limit.min(200))
            .all(&self.0.db)
            .await?)
    }

    pub async fn list_pb_scenarios(
        &self,
        project_id: i64,
    ) -> Result<Vec<pb_synthetic_scenario::Model>, Error> {
        self.project(project_id).await?;
        Ok(pb_synthetic_scenario::Entity::find()
            .filter(pb_synthetic_scenario::Column::ProjectId.eq(project_id))
            .order_by_desc(pb_synthetic_scenario::Column::Id)
            .limit(50)
            .all(&self.0.db)
            .await?)
    }

    pub async fn list_pb_model_cards(
        &self,
        project_id: i64,
    ) -> Result<Vec<pb_model_card::Model>, Error> {
        self.project(project_id).await?;
        Ok(pb_model_card::Entity::find()
            .filter(pb_model_card::Column::ProjectId.eq(project_id))
            .order_by_desc(pb_model_card::Column::Id)
            .limit(50)
            .all(&self.0.db)
            .await?)
    }

    async fn load_accession_profile(
        &self,
        project_id: i64,
        accession_code: &str,
    ) -> Result<pb::AccessionProfile, Error> {
        let row = germplasm_accession::Entity::find()
            .filter(germplasm_accession::Column::ProjectId.eq(project_id))
            .filter(germplasm_accession::Column::AccessionCode.eq(accession_code))
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid(
                "Requested accession was not found in this project.",
            ))?;
        let aliases: Vec<String> = serde_json::from_str::<serde_json::Value>(&row.metadata_json)
            .ok()
            .and_then(|v| v.get("aliases").cloned())
            .and_then(|a| serde_json::from_value(a).ok())
            .unwrap_or_default();
        Ok(pb::AccessionProfile {
            accession_code: row.accession_code,
            name: row.name,
            species: row.species,
            ploidy: row.ploidy,
            origin: row.origin,
            cultivar_or_breed: row.breeding_program,
            aliases,
        })
    }

    pub async fn pb_check_compatibility(
        &self,
        project_id: i64,
        parent_a_code: &str,
        parent_b_code: &str,
    ) -> Result<pb::CompatibilityResult, Error> {
        self.project(project_id).await?;
        let a = self
            .load_accession_profile(project_id, parent_a_code)
            .await?;
        let b = self
            .load_accession_profile(project_id, parent_b_code)
            .await?;
        let res = pb::check_compatibility(&a, &b);
        self.emit_domain_event(
            project_id,
            "AccessionCompatibilityChecked",
            &format!("{}x{}", parent_a_code, parent_b_code),
            serde_json::json!({
                "compatible": res.compatible,
                "status": res.status,
            })
            .to_string(),
        )
        .await;
        Ok(res)
    }

    pub async fn pb_compare_parents(
        &self,
        project_id: i64,
        parent_a_code: &str,
        parent_b_code: &str,
    ) -> Result<pb::ParentComparisonResult, Error> {
        self.project(project_id).await?;
        let a = self
            .load_accession_profile(project_id, parent_a_code)
            .await?;
        let b = self
            .load_accession_profile(project_id, parent_b_code)
            .await?;
        let obs = self.load_project_phenotype_inputs(project_id, None).await?;
        let res = pb::compare_parents(&a, &b, &obs)?;
        self.emit_domain_event(
            project_id,
            "ParentComparisonBuilt",
            &format!("{}x{}", parent_a_code, parent_b_code),
            serde_json::json!({
                "trait_rows": res.trait_rows.len(),
                "compatible": res.compatibility.compatible,
            })
            .to_string(),
        )
        .await;
        self.record_audit(
            Some(project_id),
            "pb_parent_comparison",
            &format!("{} vs {}", parent_a_code, parent_b_code),
        )
        .await;
        Ok(res)
    }

    pub async fn pb_pedigree_timeline(
        &self,
        project_id: i64,
    ) -> Result<pb::PedigreeTimelineResult, Error> {
        self.project(project_id).await?;
        let rows = pedigree_edge::Entity::find()
            .filter(pedigree_edge::Column::ProjectId.eq(project_id))
            .order_by_asc(pedigree_edge::Column::Id)
            .all(&self.0.db)
            .await?;
        let edges: Vec<breeding::PedigreeInput> = rows
            .into_iter()
            .map(|r| breeding::PedigreeInput {
                child_code: r.child_code,
                sire_code: r.sire_code,
                dam_code: r.dam_code,
                species: r.species,
                sex: r.sex,
                notes: r.notes,
            })
            .collect();
        let res = tokio::task::spawn_blocking(move || pb::compute_pedigree_timeline(&edges))
            .await
            .map_err(|_| Error::Invalid("Pedigree timeline worker stopped."))??;
        self.emit_domain_event(
            project_id,
            "PedigreeTimelineBuilt",
            &format!("project-{project_id}"),
            serde_json::json!({
                "individuals": res.total_individuals,
                "max_generation": res.max_generation,
            })
            .to_string(),
        )
        .await;
        Ok(res)
    }

    pub async fn pb_run_synthetic_sandbox(
        &self,
        project_id: i64,
        req: pb::SandboxRequest,
    ) -> Result<pb::SandboxResult, Error> {
        self.project(project_id).await?;
        let res = tokio::task::spawn_blocking(move || pb::run_neutral_inheritance_sandbox(&req))
            .await
            .map_err(|_| Error::Invalid("Synthetic sandbox worker stopped."))??;
        let summary_json = serde_json::to_string(&res)?;
        let existing = pb_synthetic_scenario::Entity::find()
            .filter(pb_synthetic_scenario::Column::ProjectId.eq(project_id))
            .filter(pb_synthetic_scenario::Column::ScenarioCode.eq(&res.scenario_id))
            .one(&self.0.db)
            .await?;
        if existing.is_none() {
            pb_synthetic_scenario::ActiveModel {
                project_id: Set(project_id),
                scenario_code: Set(res.scenario_id.clone()),
                seed: Set(res.seed as i64),
                loci_count: Set(res.loci_count as i64),
                offspring_count: Set(res.n_progeny as i64),
                expected_mean: Set(format!("{:.6}", res.expected_mean)),
                expected_std: Set(format!("{:.6}", res.expected_std)),
                simulated_mean: Set(format!("{:.6}", res.simulated_mean)),
                simulated_std: Set(format!("{:.6}", res.simulated_std)),
                summary_json: Set(summary_json),
                created_at: Set(timestamp()),
                ..Default::default()
            }
            .insert(&self.0.db)
            .await?;
        }
        self.emit_domain_event(
            project_id,
            "SyntheticScenarioCompleted",
            &res.scenario_id,
            serde_json::json!({
                "seed": res.seed,
                "loci": res.loci_count,
                "n_progeny": res.n_progeny,
            })
            .to_string(),
        )
        .await;
        self.record_audit(
            Some(project_id),
            "pb_synthetic_scenario",
            &format!(
                "{} (seed={}, n={})",
                res.scenario_id, res.seed, res.n_progeny
            ),
        )
        .await;
        Ok(res)
    }

    pub async fn pb_evaluate_model_card(
        &self,
        project_id: i64,
        species: &str,
        req: GblupRequest,
    ) -> Result<pb::ModelCardResult, Error> {
        let phenos = self
            .load_project_phenotype_inputs(project_id, Some(&req.trait_name))
            .await?;
        let card = tokio::task::spawn_blocking(move || {
            let m = quantgen::load_dosage_csv(&req.path, req.ploidy)?;
            pb::evaluate_model_card(
                &m,
                &phenos,
                &req.trait_name,
                req.cv_mode,
                req.k_folds,
                req.lambda_ridge,
                req.maf_min,
            )
        })
        .await
        .map_err(|_| Error::Invalid("Model card worker stopped."))??;
        let card_json = serde_json::to_string(&card)?;
        pb_model_card::ActiveModel {
            project_id: Set(project_id),
            trait_name: Set(card.trait_name.clone()),
            species: Set(species.to_owned()),
            cv_mode: Set(format!("{:?}", card.cv_mode)),
            sample_count: Set(card.n_observations as i64),
            baseline_rmse: Set(format!("{:.6}", card.baseline_rmse)),
            model_rmse: Set(format!("{:.6}", card.model_rmse)),
            skill_score: Set(format!("{:.6}", card.skill_score)),
            bias: Set(format!("{:.6}", card.mean_bias)),
            coverage_90: Set(format!("{:.6}", card.coverage_90)),
            card_json: Set(card_json),
            created_at: Set(timestamp()),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await?;
        self.emit_domain_event(
            project_id,
            "ModelEvaluationCompleted",
            &card.trait_name,
            serde_json::json!({
                "skill_score": card.skill_score,
                "coverage_90": card.coverage_90,
            })
            .to_string(),
        )
        .await;
        Ok(card)
    }

    pub async fn seed_pb_datasets(&self, project_id: i64, asset_root: &Path) {
        let existing_trials: HashSet<String> = breeding_trial::Entity::find()
            .filter(breeding_trial::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|t| t.trial_code)
            .collect();
        let apple_g = asset_root.join("data/breeding/apple_phenology_germplasm.csv");
        if apple_g.is_file() {
            let _ = self.import_germplasm_csv(project_id, &apple_g).await;
        }
        let apple_p = asset_root.join("data/breeding/apple_phenology_phenotypes.csv");
        if apple_p.is_file() && !existing_trials.iter().any(|t| t.starts_with("APPLE_")) {
            let _ = self
                .import_phenotypes_csv(project_id, &apple_p, "Malus domestica")
                .await;
        }
        let sheep_g = asset_root.join("data/breeding/sheep_soay_germplasm.csv");
        if sheep_g.is_file() {
            let _ = self.import_germplasm_csv(project_id, &sheep_g).await;
        }
        let sheep_ped = asset_root.join("data/breeding/sheep_soay_pedigree.csv");
        if sheep_ped.is_file() {
            let _ = self.import_pedigree_csv(project_id, &sheep_ped).await;
        }
        let sheep_p = asset_root.join("data/breeding/sheep_soay_phenotypes.csv");
        if sheep_p.is_file() && !existing_trials.iter().any(|t| t.starts_with("SOAY_")) {
            let _ = self
                .import_phenotypes_csv(project_id, &sheep_p, "Ovis aries")
                .await;
        }
        let rice_g = asset_root.join("data/breeding/rice_dbn_germplasm.csv");
        if rice_g.is_file() {
            let _ = self.import_germplasm_csv(project_id, &rice_g).await;
        }
        let rice_p = asset_root.join("data/breeding/rice_dbn_phenotypes.csv");
        if rice_p.is_file() && !existing_trials.iter().any(|t| t.starts_with("DBNRRC_")) {
            let _ = self
                .import_phenotypes_csv(project_id, &rice_p, "Oryza sativa")
                .await;
        }
        let fix_g = asset_root.join("fixtures/breeding/multi_species_germplasm.csv");
        if fix_g.is_file() {
            let _ = self.import_germplasm_csv(project_id, &fix_g).await;
        }
        let fix_p = asset_root.join("fixtures/breeding/multi_species_phenotypes.csv");
        if fix_p.is_file() && !existing_trials.contains("HERD_2025") {
            let _ = self
                .import_phenotypes_csv(project_id, &fix_p, "Mixed Species")
                .await;
        }
    }
}
