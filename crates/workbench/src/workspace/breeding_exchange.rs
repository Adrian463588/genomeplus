use super::{Workspace, timestamp};
use crate::{
    Error,
    breeding::{self, BrapiBundle, BrapiGermplasm, BrapiObservation, BrapiTrial},
    local_file,
    store::{breeding_trial, germplasm_accession, phenotype_observation},
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    io::Read,
    path::Path,
};

type ProjectBundle = BrapiBundle<TrialEntry, ObservationEntry>;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrialEntry {
    #[serde(flatten)]
    trial: BrapiTrial,
    #[serde(default)]
    additional_info: Option<TrialDetails>,
}

#[derive(Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
struct TrialDetails {
    environment_label: String,
    altitude_m: Option<String>,
    temp_c: Option<String>,
    rainfall_mm: Option<String>,
    soil_type: String,
    design_type: String,
    #[serde(default)]
    miappe_json: Option<String>,
}

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash)]
#[serde(rename_all = "camelCase")]
struct ObservationEntry {
    #[serde(flatten)]
    observation: BrapiObservation,
    #[serde(default)]
    additional_info: Option<ObservationDetails>,
}

#[derive(Serialize, Deserialize, Eq, PartialEq, Hash)]
#[serde(rename_all = "camelCase")]
struct ObservationDetails {
    replicate: String,
    provenance_note: String,
}

#[derive(Default, Serialize)]
pub struct BrapiImportSummary {
    pub accessions: usize,
    pub trials: usize,
    pub observations: usize,
}

impl From<breeding_trial::Model> for TrialEntry {
    fn from(row: breeding_trial::Model) -> Self {
        Self {
            trial: BrapiTrial {
                trial_db_id: row.trial_code,
                trial_name: row.name,
                species: row.species,
                location: row.location,
                season: row.season,
            },
            additional_info: Some(TrialDetails {
                environment_label: row.environment_label,
                altitude_m: row.altitude_m,
                temp_c: row.temp_c,
                rainfall_mm: row.rainfall_mm,
                soil_type: row.soil_type,
                design_type: row.design_type,
                miappe_json: Some(row.miappe_json),
            }),
        }
    }
}

impl From<phenotype_observation::Model> for ObservationEntry {
    fn from(row: phenotype_observation::Model) -> Self {
        Self {
            observation: BrapiObservation {
                germplasm_db_id: row.accession_code,
                trial_db_id: row.trial_code,
                environment_label: row.environment_label,
                trait_name: row.trait_name,
                value: row.value,
                unit: row.unit,
                observation_type: row.observation_type,
            },
            additional_info: Some(ObservationDetails {
                replicate: row.replicate,
                provenance_note: row.provenance_note,
            }),
        }
    }
}

impl Workspace {
    pub async fn export_project_brapi(&self, project_id: i64) -> Result<String, Error> {
        self.project(project_id).await?;
        let txn = self.0.db.begin().await?;
        let limit = (breeding::MAX_ROWS + 1) as u64;
        let germplasm: Vec<_> = germplasm_accession::Entity::find()
            .filter(germplasm_accession::Column::ProjectId.eq(project_id))
            .order_by_asc(germplasm_accession::Column::AccessionCode)
            .limit(limit)
            .all(&txn)
            .await?
            .into_iter()
            .map(|row| BrapiGermplasm {
                germplasm_db_id: format!("GP-G-{}", row.id),
                germplasm_name: row.name,
                accession_number: row.accession_code,
                species: row.species,
                origin: row.origin,
                ploidy: row.ploidy,
                breeding_program: row.breeding_program,
            })
            .collect();
        let trials = breeding_trial::Entity::find()
            .filter(breeding_trial::Column::ProjectId.eq(project_id))
            .order_by_asc(breeding_trial::Column::TrialCode)
            .limit(limit)
            .all(&txn)
            .await?
            .into_iter()
            .map(TrialEntry::from)
            .collect();
        let observations = phenotype_observation::Entity::find()
            .filter(phenotype_observation::Column::ProjectId.eq(project_id))
            .order_by_asc(phenotype_observation::Column::Id)
            .limit(limit)
            .all(&txn)
            .await?;
        txn.commit().await?;
        let ids: HashMap<_, _> = germplasm
            .iter()
            .map(|row| (row.accession_number.as_str(), row.germplasm_db_id.as_str()))
            .collect();
        let observations = observations
            .into_iter()
            .map(|row| {
                let mut entry = ObservationEntry::from(row);
                if let Some(&id) = ids.get(entry.observation.germplasm_db_id.as_str()) {
                    entry.observation.germplasm_db_id = id.to_owned();
                }
                entry
            })
            .collect();
        tokio::task::spawn_blocking(move || breeding::encode_brapi(germplasm, trials, observations))
            .await
            .map_err(|_| Error::Invalid("The breeding bundle export stopped."))?
    }

    pub async fn import_project_brapi(
        &self,
        project_id: i64,
        raw_json: &str,
    ) -> Result<(usize, usize), Error> {
        self.project(project_id).await?;
        let summary = self
            .persist_brapi(project_id, parse_project_bundle(raw_json)?)
            .await?;
        Ok((summary.accessions, summary.observations))
    }

    pub async fn import_project_brapi_file(
        &self,
        project_id: i64,
        source: &Path,
    ) -> Result<BrapiImportSummary, Error> {
        self.project(project_id).await?;
        let source = source.to_path_buf();
        let (bundle, sha256) = tokio::task::spawn_blocking(move || {
            let mut raw = String::new();
            local_file::open_regular(&source)?
                .take((breeding::MAX_CSV_BYTES + 1) as u64)
                .read_to_string(&mut raw)?;
            Ok::<_, Error>((
                parse_project_bundle(&raw)?,
                format!("{:x}", Sha256::digest(raw.as_bytes())),
            ))
        })
        .await
        .map_err(|_| Error::Invalid("The breeding bundle import stopped."))??;
        let summary = self.persist_brapi(project_id, bundle).await?;
        self.record_audit(
            Some(project_id),
            "breeding_bundle_imported",
            &format!("sha256 {sha256}"),
        )
        .await;
        Ok(summary)
    }

    async fn persist_brapi(
        &self,
        project_id: i64,
        bundle: ProjectBundle,
    ) -> Result<BrapiImportSummary, Error> {
        let _guard = self.0.import.lock().await;
        let txn = self.0.db.begin().await?;
        let now = timestamp();
        let limit = (breeding::MAX_ROWS + 1) as u64;
        let mut summary = BrapiImportSummary::default();
        let old_germplasm = germplasm_accession::Entity::find()
            .filter(germplasm_accession::Column::ProjectId.eq(project_id))
            .limit(limit)
            .all(&txn)
            .await?;
        let old_trials = breeding_trial::Entity::find()
            .filter(breeding_trial::Column::ProjectId.eq(project_id))
            .limit(limit)
            .all(&txn)
            .await?;
        let old_observations = phenotype_observation::Entity::find()
            .filter(phenotype_observation::Column::ProjectId.eq(project_id))
            .limit(limit)
            .all(&txn)
            .await?;
        if old_germplasm.len() > breeding::MAX_ROWS
            || old_trials.len() > breeding::MAX_ROWS
            || old_observations.len() > breeding::MAX_ROWS
        {
            return Err(Error::Invalid(
                "The target project exceeds the breeding bundle comparison limit.",
            ));
        }
        let old_germplasm: HashMap<_, _> = old_germplasm
            .into_iter()
            .map(|row| (row.accession_code.clone(), row))
            .collect();
        for row in bundle.germplasm {
            if let Some(existing) = old_germplasm.get(&row.accession_number) {
                if existing.species != row.species || existing.ploidy != row.ploidy {
                    return Err(Error::Invalid(
                        "An accession already exists with a different species or ploidy.",
                    ));
                }
                continue;
            }
            germplasm_accession::ActiveModel {
                project_id: Set(project_id),
                accession_code: Set(row.accession_number),
                name: Set(row.germplasm_name),
                species: Set(row.species),
                ploidy: Set(row.ploidy),
                origin: Set(row.origin),
                breeding_program: Set(row.breeding_program),
                catalog_source: Set("BrAPI v2.1".to_owned()),
                metadata_json: Set("{}".to_owned()),
                created_at: Set(now),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            summary.accessions += 1;
        }
        let existing_trials: HashMap<_, _> = old_trials
            .into_iter()
            .map(|row| (row.trial_code.clone(), (row.id, TrialEntry::from(row))))
            .collect();
        let mut trial_ids = HashMap::new();
        for entry in bundle.trials {
            let trial = entry.trial;
            let code = trial.trial_db_id;
            let id = if let Some((id, old)) = existing_trials.get(&code) {
                if old.trial.trial_name != trial.trial_name
                    || old.trial.species != trial.species
                    || old.trial.location != trial.location
                    || old.trial.season != trial.season
                {
                    return Err(Error::Invalid(
                        "A trial code already exists with different metadata.",
                    ));
                }
                *id
            } else {
                let details = entry.additional_info.unwrap_or_else(|| TrialDetails {
                    environment_label: trial.location.clone(),
                    altitude_m: None,
                    temp_c: None,
                    rainfall_mm: None,
                    soil_type: String::new(),
                    design_type: String::new(),
                    miappe_json: None,
                });
                summary.trials += 1;
                breeding_trial::ActiveModel {
                    project_id: Set(project_id),
                    trial_code: Set(code.clone()),
                    name: Set(trial.trial_name),
                    species: Set(trial.species),
                    location: Set(trial.location),
                    season: Set(trial.season),
                    environment_label: Set(details.environment_label),
                    altitude_m: Set(details.altitude_m),
                    temp_c: Set(details.temp_c),
                    rainfall_mm: Set(details.rainfall_mm),
                    soil_type: Set(details.soil_type),
                    design_type: Set(details.design_type),
                    miappe_json: Set(details.miappe_json.unwrap_or_else(|| "{}".to_owned())),
                    created_at: Set(now),
                    ..Default::default()
                }
                .insert(&txn)
                .await?
                .id
            };
            trial_ids.insert(code, id);
        }
        let mut previous = HashMap::new();
        for row in old_observations {
            *previous.entry(ObservationEntry::from(row)).or_insert(0) += 1;
        }
        for entry in bundle.observations {
            if let Some(count) = previous.get_mut(&entry).filter(|count| **count > 0) {
                *count -= 1;
                continue;
            }
            let obs = entry.observation;
            let details = entry
                .additional_info
                .ok_or(Error::Invalid("Missing validated observation metadata."))?;
            let trial_id = trial_ids
                .get(&obs.trial_db_id)
                .copied()
                .ok_or(Error::Invalid(
                    "An observation references an unknown trial.",
                ))?;
            phenotype_observation::ActiveModel {
                project_id: Set(project_id),
                trial_id: Set(Some(trial_id)),
                accession_code: Set(obs.germplasm_db_id),
                trial_code: Set(obs.trial_db_id),
                environment_label: Set(obs.environment_label),
                trait_name: Set(obs.trait_name),
                value: Set(obs.value),
                unit: Set(obs.unit),
                replicate: Set(details.replicate),
                observation_type: Set(obs.observation_type),
                provenance_note: Set(details.provenance_note),
                created_at: Set(now),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            summary.observations += 1;
        }
        txn.commit().await?;
        Ok(summary)
    }
}

fn valid_id(id: &str) -> bool {
    !id.trim().is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)
}

fn parse_project_bundle(raw: &str) -> Result<ProjectBundle, Error> {
    let mut bundle: ProjectBundle = breeding::decode_brapi(raw).map_err(|error| match error {
        Error::Json(_) => Error::Invalid("Choose a valid GenomePlus breeding bundle JSON file."),
        other => other,
    })?;
    let mut accessions = HashSet::new();
    let mut source_ids = HashMap::new();
    for accession in &bundle.germplasm {
        if !valid_id(&accession.germplasm_db_id)
            || !valid_id(&accession.accession_number)
            || accession.ploidy > 16
            || !accessions.insert(accession.accession_number.as_str())
            || source_ids
                .insert(
                    accession.germplasm_db_id.as_str(),
                    accession.accession_number.as_str(),
                )
                .is_some()
        {
            return Err(Error::Invalid(
                "The bundle contains an invalid or duplicate accession.",
            ));
        }
    }
    let mut trials = HashSet::new();
    for entry in &bundle.trials {
        if !valid_id(&entry.trial.trial_db_id) || !trials.insert(entry.trial.trial_db_id.as_str()) {
            return Err(Error::Invalid(
                "The bundle contains an invalid or duplicate trial code.",
            ));
        }
    }
    for entry in &mut bundle.observations {
        let obs = &mut entry.observation;
        if !valid_id(&obs.germplasm_db_id)
            || obs.trait_name.trim().is_empty()
            || !matches!(
                obs.observation_type.as_str(),
                "observed" | "inferred" | "simulated"
            )
            || obs
                .value
                .as_deref()
                .is_some_and(|value| !value.parse::<f64>().is_ok_and(f64::is_finite))
        {
            return Err(Error::Invalid(
                "The bundle contains an invalid phenotype observation.",
            ));
        }
        if !trials.contains(obs.trial_db_id.as_str()) {
            return Err(Error::Invalid(
                "An observation references an unknown trial.",
            ));
        }
        if let Some(&accession) = source_ids.get(obs.germplasm_db_id.as_str()) {
            obs.germplasm_db_id = accession.to_owned();
        } else if obs.germplasm_db_id.starts_with("GP-G-")
            && !accessions.contains(obs.germplasm_db_id.as_str())
        {
            return Err(Error::Invalid(
                "An observation references an unknown germplasm ID.",
            ));
        }
        entry
            .additional_info
            .get_or_insert_with(|| ObservationDetails {
                replicate: "1".to_owned(),
                provenance_note: "BrAPI v2.1 import".to_owned(),
            });
    }
    Ok(bundle)
}
