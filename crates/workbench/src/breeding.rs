//! Breeding domain parsers, MIAPPE/BrAPI v2.1 interoperability, trial stability analysis, and reports.
use crate::{Error, formats, local_file, report::Format};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

pub(crate) const MAX_CSV_BYTES: usize = 32 * 1024 * 1024;
pub(crate) const MAX_ROWS: usize = 50_000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct GermplasmInput {
    pub accession_code: String,
    pub name: String,
    pub species: String,
    pub ploidy: i64,
    pub origin: String,
    pub breeding_program: String,
    pub catalog_source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PhenotypeInput {
    pub accession_code: String,
    pub trial_code: String,
    pub environment_label: String,
    pub trait_name: String,
    pub value: Option<f64>,
    pub unit: String,
    pub replicate: String,
    pub observation_type: String,
    pub provenance_note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PedigreeInput {
    pub child_code: String,
    pub sire_code: String,
    pub dam_code: String,
    pub species: String,
    pub sex: String,
    pub notes: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WcrCatalogEntry {
    pub slug: String,
    pub name: String,
    pub species: String,
    pub ploidy: i64,
    pub summary: String,
    pub url: String,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WcrCatalog {
    pub source: String,
    pub provenance_note: String,
    pub entries: Vec<WcrCatalogEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnvironmentSummary {
    pub environment: String,
    pub observation_count: usize,
    pub missing_count: usize,
    pub mean_value: f64,
    pub sd_value: f64,
    pub min_value: f64,
    pub max_value: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AccessionComparisonRow {
    pub accession_code: String,
    pub env_count: usize,
    pub observation_count: usize,
    pub mean_value: f64,
    pub sd_value: f64,
    pub stability_slope: Option<f64>,
    pub env_means: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrialEnvironmentComparison {
    pub trait_name: String,
    pub unit: String,
    pub environments: Vec<EnvironmentSummary>,
    pub accessions: Vec<AccessionComparisonRow>,
    pub total_observations: usize,
    pub missing_observations: usize,
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrapiMetadata {
    pub pagination: BrapiPagination,
    pub status: Vec<BrapiStatus>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrapiPagination {
    #[serde(rename = "currentPage")]
    pub current_page: usize,
    #[serde(rename = "pageSize")]
    pub page_size: usize,
    #[serde(rename = "totalCount")]
    pub total_count: usize,
    #[serde(rename = "totalPages")]
    pub total_pages: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrapiStatus {
    pub message: String,
    #[serde(rename = "messageType")]
    pub message_type: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrapiBundle<T = BrapiTrial, O = BrapiObservation> {
    #[serde(rename = "brapiVersion")]
    pub brapi_version: String,
    pub metadata: BrapiMetadata,
    pub germplasm: Vec<BrapiGermplasm>,
    pub trials: Vec<T>,
    pub observations: Vec<O>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BrapiGermplasm {
    #[serde(rename = "germplasmDbId")]
    pub germplasm_db_id: String,
    #[serde(rename = "germplasmName")]
    pub germplasm_name: String,
    #[serde(rename = "accessionNumber")]
    pub accession_number: String,
    pub species: String,
    #[serde(rename = "countryOfOriginCode")]
    pub origin: String,
    pub ploidy: i64,
    #[serde(rename = "breedingMethodDbId")]
    pub breeding_program: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BrapiTrial {
    #[serde(rename = "trialDbId")]
    pub trial_db_id: String,
    #[serde(rename = "trialName")]
    pub trial_name: String,
    #[serde(rename = "commonCropName")]
    pub species: String,
    #[serde(rename = "trialDescription")]
    pub location: String,
    pub season: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BrapiObservation {
    #[serde(rename = "germplasmDbId")]
    pub germplasm_db_id: String,
    #[serde(rename = "trialDbId")]
    pub trial_db_id: String,
    #[serde(rename = "observationUnitName")]
    pub environment_label: String,
    #[serde(rename = "observationVariableName")]
    pub trait_name: String,
    pub value: Option<String>,
    pub unit: String,
    #[serde(rename = "observationType")]
    pub observation_type: String,
}

fn read_bounded_lines(path: &Path) -> Result<(Vec<String>, String), Error> {
    let file = local_file::open_regular(path)?;
    let meta = file.metadata()?;
    if meta.len() as usize > MAX_CSV_BYTES {
        return Err(Error::Invalid(
            "Breeding CSV file exceeds the 32 MB local parser budget.",
        ));
    }
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut lines = Vec::new();
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        hasher.update(line.as_bytes());
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if !trimmed.trim().is_empty() {
            lines.push(trimmed.to_owned());
            if lines.len() > MAX_ROWS {
                return Err(Error::Invalid(
                    "Breeding CSV exceeds the 50,000-row workbench limit.",
                ));
            }
        }
    }
    let sha = format!("{:x}", hasher.finalize());
    if lines.len() < 2 {
        return Err(Error::Invalid(
            "CSV file must include a header row and at least one record.",
        ));
    }
    Ok((lines, sha))
}

fn col_map(header: &str) -> HashMap<String, usize> {
    formats::split_csv_line(header)
        .into_iter()
        .enumerate()
        .map(|(i, h)| (h.trim().to_ascii_lowercase(), i))
        .collect()
}

fn cell<'a>(cols: &'a [String], idx: Option<&usize>) -> &'a str {
    idx.and_then(|&i| cols.get(i))
        .map(|s| s.trim())
        .unwrap_or("")
}

pub fn parse_germplasm_csv(path: &Path) -> Result<(Vec<GermplasmInput>, String), Error> {
    let (lines, sha) = read_bounded_lines(path)?;
    let map = col_map(&lines[0]);
    let idx_code = map
        .get("accession_code")
        .or_else(|| map.get("accession"))
        .or_else(|| map.get("id"))
        .ok_or(Error::Invalid(
            "Germplasm CSV requires an accession_code column.",
        ))?;
    let idx_sp = map.get("species").ok_or(Error::Invalid(
        "Germplasm CSV requires an explicit species column.",
    ))?;
    let idx_ploidy = map.get("ploidy").ok_or(Error::Invalid(
        "Germplasm CSV requires an explicit positive integer ploidy column.",
    ))?;

    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for line in &lines[1..] {
        let cols = formats::split_csv_line(line);
        let code = cell(&cols, Some(idx_code)).to_owned();
        let species = cell(&cols, Some(idx_sp)).to_owned();
        if code.is_empty() || species.is_empty() {
            return Err(Error::Invalid(
                "Germplasm row is missing accession_code or species.",
            ));
        }
        let ploidy = cell(&cols, Some(idx_ploidy))
            .parse::<i64>()
            .ok()
            .filter(|&p| (1..=16).contains(&p))
            .ok_or(Error::Invalid(
                "Germplasm ploidy must be an explicit integer between 1 and 16.",
            ))?;
        if !seen.insert(code.clone()) {
            return Err(Error::Invalid(
                "Duplicate accession_code detected in germplasm CSV.",
            ));
        }
        let name = cell(&cols, map.get("name"));
        out.push(GermplasmInput {
            name: if name.is_empty() {
                code.clone()
            } else {
                name.to_owned()
            },
            accession_code: code,
            species,
            ploidy,
            origin: cell(&cols, map.get("origin")).to_owned(),
            breeding_program: cell(&cols, map.get("breeding_program")).to_owned(),
            catalog_source: cell(&cols, map.get("catalog_source")).to_owned(),
        });
    }
    Ok((out, sha))
}

pub fn parse_phenotype_csv(path: &Path) -> Result<(Vec<PhenotypeInput>, String), Error> {
    let (lines, sha) = read_bounded_lines(path)?;
    let map = col_map(&lines[0]);
    let idx_acc = map
        .get("accession_code")
        .or_else(|| map.get("accession"))
        .ok_or(Error::Invalid(
            "Phenotype CSV requires an accession_code column.",
        ))?;

    // Support wide Coffee CQI sensory trial CSVs cleanly alongside standard long-format trait/value CSVs.
    if !map.contains_key("trait")
        && !map.contains_key("trait_name")
        && map.contains_key("total_cup_points")
    {
        let traits = [
            "total_cup_points",
            "aroma",
            "flavor",
            "acidity",
            "body",
            "balance",
            "sweetness",
        ];
        let mut out = Vec::new();
        for line in &lines[1..] {
            let cols = formats::split_csv_line(line);
            let accession_code = cell(&cols, Some(idx_acc)).to_owned();
            if accession_code.is_empty() {
                continue;
            }
            let country = cell(&cols, map.get("country"));
            let env = if country.is_empty() {
                "Global_CQI".to_owned()
            } else {
                country.to_owned()
            };
            let species = cell(&cols, map.get("species"));
            let trial_code = if species.contains("canephora") {
                format!("CQI_ROB_{}", env.replace(' ', "_"))
            } else {
                format!("CQI_ARA_{}", env.replace(' ', "_"))
            };
            for &tr in &traits {
                if let Some(&idx_t) = map.get(tr) {
                    let raw = cell(&cols, Some(&idx_t));
                    let value = raw.parse::<f64>().ok().filter(|v| v.is_finite());
                    out.push(PhenotypeInput {
                        accession_code: accession_code.clone(),
                        trial_code: trial_code.clone(),
                        environment_label: env.clone(),
                        trait_name: tr.to_owned(),
                        value,
                        unit: "points".to_owned(),
                        replicate: "1".to_owned(),
                        observation_type: "observed".to_owned(),
                        provenance_note: cell(&cols, map.get("variety")).to_owned(),
                    });
                }
            }
        }
        return Ok((out, sha));
    }

    let idx_trait = map
        .get("trait")
        .or_else(|| map.get("trait_name"))
        .ok_or(Error::Invalid("Phenotype CSV requires a trait column."))?;
    let idx_val = map
        .get("value")
        .ok_or(Error::Invalid("Phenotype CSV requires a value column."))?;

    let mut out = Vec::new();
    for line in &lines[1..] {
        let cols = formats::split_csv_line(line);
        let accession_code = cell(&cols, Some(idx_acc)).to_owned();
        let trait_name = cell(&cols, Some(idx_trait)).to_owned();
        if accession_code.is_empty() || trait_name.is_empty() {
            return Err(Error::Invalid(
                "Phenotype row requires accession_code and trait.",
            ));
        }
        let raw_val = cell(&cols, Some(idx_val));
        let value = if raw_val.is_empty()
            || raw_val.eq_ignore_ascii_case("na")
            || raw_val.eq_ignore_ascii_case("nan")
            || raw_val == "."
        {
            None
        } else {
            let v = raw_val.parse::<f64>().map_err(|_| {
                Error::Invalid("Phenotype value must be numeric or NA/empty for missing.")
            })?;
            if !v.is_finite() {
                return Err(Error::Invalid(
                    "Non-finite phenotype values are not permitted.",
                ));
            }
            Some(v)
        };
        let raw_type = cell(&cols, map.get("observation_type"));
        let observation_type = if raw_type.is_empty() {
            "observed".to_owned()
        } else if matches!(raw_type, "observed" | "inferred" | "simulated") {
            raw_type.to_owned()
        } else {
            return Err(Error::Invalid(
                "observation_type must be observed, inferred, or simulated.",
            ));
        };
        let env = cell(
            &cols,
            map.get("environment")
                .or_else(|| map.get("environment_label")),
        );
        let trial = cell(&cols, map.get("trial_code"));
        out.push(PhenotypeInput {
            accession_code,
            trial_code: if trial.is_empty() {
                "TRIAL_DEFAULT".to_owned()
            } else {
                trial.to_owned()
            },
            environment_label: if env.is_empty() {
                "Env_Default".to_owned()
            } else {
                env.to_owned()
            },
            trait_name,
            value,
            unit: cell(&cols, map.get("unit")).to_owned(),
            replicate: {
                let r = cell(&cols, map.get("replicate"));
                if r.is_empty() {
                    "1".to_owned()
                } else {
                    r.to_owned()
                }
            },
            observation_type,
            provenance_note: cell(&cols, map.get("provenance_note")).to_owned(),
        });
    }
    Ok((out, sha))
}

pub fn parse_pedigree_csv(path: &Path) -> Result<(Vec<PedigreeInput>, String), Error> {
    let (lines, sha) = read_bounded_lines(path)?;
    let map = col_map(&lines[0]);
    let idx_child = map
        .get("child_code")
        .or_else(|| map.get("id"))
        .or_else(|| map.get("individual"))
        .ok_or(Error::Invalid("Pedigree CSV requires a child_code column."))?;
    let idx_sire = map
        .get("sire_code")
        .or_else(|| map.get("sire"))
        .ok_or(Error::Invalid("Pedigree CSV requires a sire_code column."))?;
    let idx_dam = map
        .get("dam_code")
        .or_else(|| map.get("dam"))
        .ok_or(Error::Invalid("Pedigree CSV requires a dam_code column."))?;

    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for line in &lines[1..] {
        let cols = formats::split_csv_line(line);
        let child = cell(&cols, Some(idx_child)).to_owned();
        if child.is_empty() {
            return Err(Error::Invalid("Pedigree child_code cannot be empty."));
        }
        if !seen.insert(child.clone()) {
            return Err(Error::Invalid(
                "Duplicate individual ID detected in pedigree CSV.",
            ));
        }
        let clean_parent = |raw: &str| {
            if raw.is_empty() || raw == "0" || raw.eq_ignore_ascii_case("na") {
                String::new()
            } else {
                raw.to_owned()
            }
        };
        let sire = clean_parent(cell(&cols, Some(idx_sire)));
        let dam = clean_parent(cell(&cols, Some(idx_dam)));
        if sire == child || dam == child {
            return Err(Error::Invalid(
                "Pedigree validation failed: an individual cannot be its own parent.",
            ));
        }
        out.push(PedigreeInput {
            child_code: child,
            sire_code: sire,
            dam_code: dam,
            species: cell(&cols, map.get("species")).to_owned(),
            sex: {
                let s = cell(&cols, map.get("sex"));
                if s.is_empty() {
                    "unknown".to_owned()
                } else {
                    s.to_owned()
                }
            },
            notes: cell(&cols, map.get("notes")).to_owned(),
        });
    }
    validate_pedigree_acyclic(&out)?;
    Ok((out, sha))
}

pub fn validate_pedigree_acyclic(edges: &[PedigreeInput]) -> Result<(), Error> {
    let mut by_child: HashMap<&str, (&str, &str)> = HashMap::new();
    for e in edges {
        by_child.insert(&e.child_code, (&e.sire_code, &e.dam_code));
    }
    // 0 = unvisited, 1 = visiting, 2 = visited
    let mut state: HashMap<&str, u8> = HashMap::new();
    fn dfs<'a>(
        node: &'a str,
        by_child: &HashMap<&'a str, (&'a str, &'a str)>,
        state: &mut HashMap<&'a str, u8>,
    ) -> Result<(), Error> {
        match state.get(node).copied().unwrap_or(0) {
            1 => {
                return Err(Error::Invalid(
                    "Pedigree graph contains a directed ancestry cycle.",
                ));
            }
            2 => return Ok(()),
            _ => {}
        }
        state.insert(node, 1);
        if let Some(&(sire, dam)) = by_child.get(node) {
            if !sire.is_empty() {
                dfs(sire, by_child, state)?;
            }
            if !dam.is_empty() {
                dfs(dam, by_child, state)?;
            }
        }
        state.insert(node, 2);
        Ok(())
    }
    for e in edges {
        dfs(&e.child_code, &by_child, &mut state)?;
    }
    Ok(())
}

pub fn compare_trial_environments(
    observations: &[PhenotypeInput],
    trait_name: &str,
) -> Result<TrialEnvironmentComparison, Error> {
    let matching: Vec<&PhenotypeInput> = observations
        .iter()
        .filter(|o| o.trait_name == trait_name)
        .collect();
    if matching.is_empty() {
        return Err(Error::Invalid(
            "No phenotype observations match the selected trait.",
        ));
    }
    let unit = matching
        .iter()
        .find(|o| !o.unit.is_empty())
        .map(|o| o.unit.clone())
        .unwrap_or_default();

    let mut by_env: BTreeMap<String, Vec<Option<f64>>> = BTreeMap::new();
    let mut by_acc_env: BTreeMap<String, BTreeMap<String, Vec<f64>>> = BTreeMap::new();
    let mut missing_observations = 0usize;
    for o in &matching {
        by_env
            .entry(o.environment_label.clone())
            .or_default()
            .push(o.value);
        if let Some(v) = o.value {
            by_acc_env
                .entry(o.accession_code.clone())
                .or_default()
                .entry(o.environment_label.clone())
                .or_default()
                .push(v);
        } else {
            missing_observations += 1;
        }
    }

    let mut env_grand_means: HashMap<String, f64> = HashMap::new();
    let mut env_summaries = Vec::new();
    for (env, vals) in &by_env {
        let non_null: Vec<f64> = vals.iter().flatten().copied().collect();
        let miss = vals.len() - non_null.len();
        if non_null.is_empty() {
            continue;
        }
        let n = non_null.len() as f64;
        let mean = non_null.iter().sum::<f64>() / n;
        let var = if non_null.len() > 1 {
            non_null.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0)
        } else {
            0.0
        };
        let min_v = non_null.iter().copied().fold(f64::INFINITY, f64::min);
        let max_v = non_null.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        env_grand_means.insert(env.clone(), mean);
        env_summaries.push(EnvironmentSummary {
            environment: env.clone(),
            observation_count: non_null.len(),
            missing_count: miss,
            mean_value: mean,
            sd_value: var.sqrt(),
            min_value: min_v,
            max_value: max_v,
        });
    }

    let mut accessions = Vec::new();
    for (acc, env_map) in by_acc_env {
        let mut all_vals = Vec::new();
        let mut env_means = BTreeMap::new();
        let mut pairs = Vec::new();
        for (env, vs) in env_map {
            let m = vs.iter().sum::<f64>() / vs.len() as f64;
            env_means.insert(env.clone(), m);
            all_vals.extend(vs);
            if let Some(&em) = env_grand_means.get(&env) {
                pairs.push((em, m));
            }
        }
        if all_vals.is_empty() {
            continue;
        }
        let n = all_vals.len() as f64;
        let mean = all_vals.iter().sum::<f64>() / n;
        let var = if all_vals.len() > 1 {
            all_vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0)
        } else {
            0.0
        };
        let stability_slope = if pairs.len() >= 2 {
            let mx = pairs.iter().map(|(x, _)| *x).sum::<f64>() / pairs.len() as f64;
            let my = pairs.iter().map(|(_, y)| *y).sum::<f64>() / pairs.len() as f64;
            let num: f64 = pairs.iter().map(|(x, y)| (x - mx) * (y - my)).sum();
            let den: f64 = pairs.iter().map(|(x, _)| (x - mx).powi(2)).sum();
            (den > 1e-12).then_some(num / den)
        } else {
            None
        };
        accessions.push(AccessionComparisonRow {
            accession_code: acc,
            env_count: env_means.len(),
            observation_count: all_vals.len(),
            mean_value: mean,
            sd_value: var.sqrt(),
            stability_slope,
            env_means,
        });
    }
    accessions.sort_by(|a, b| {
        b.mean_value
            .partial_cmp(&a.mean_value)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.accession_code.cmp(&b.accession_code))
    });

    Ok(TrialEnvironmentComparison {
        trait_name: trait_name.to_owned(),
        unit,
        environments: env_summaries,
        accessions,
        total_observations: matching.len(),
        missing_observations,
        limitations: vec![
            "Finlay-Wilkinson regression slope describes linear sensitivity to environmental means across observed sites; sparse trials (<=2 environments) have wide uncertainty.".into(),
            "Trial comparisons reflect historical recorded observations and do not guarantee future cultivar superiority.".into(),
        ],
    })
}

pub fn export_brapi_v21(
    germplasm: &[BrapiGermplasm],
    trials: &[BrapiTrial],
    observations: &[BrapiObservation],
) -> Result<String, Error> {
    encode_brapi(germplasm.to_vec(), trials.to_vec(), observations.to_vec())
}

pub(crate) fn encode_brapi<T: Serialize, O: Serialize>(
    germplasm: Vec<BrapiGermplasm>,
    trials: Vec<T>,
    observations: Vec<O>,
) -> Result<String, Error> {
    let total = germplasm.len() + trials.len() + observations.len();
    if total > MAX_ROWS {
        return Err(Error::Invalid(
            "A breeding bundle can contain at most 50,000 records.",
        ));
    }
    let bundle = BrapiBundle {
        brapi_version: "2.1".to_owned(),
        metadata: BrapiMetadata {
            pagination: BrapiPagination {
                current_page: 0,
                page_size: total.max(1),
                total_count: total,
                total_pages: 1,
            },
            status: vec![BrapiStatus {
                message: "Exported offline from GenomePlus local breeding workspace.".to_owned(),
                message_type: "INFO".to_owned(),
            }],
        },
        germplasm,
        trials,
        observations,
    };
    let raw = serde_json::to_string_pretty(&bundle)?;
    if raw.len() > MAX_CSV_BYTES {
        return Err(Error::Invalid("The breeding bundle exceeds 32 MiB."));
    }
    Ok(raw)
}

pub fn import_brapi_v21(raw_json: &str) -> Result<BrapiBundle, Error> {
    decode_brapi(raw_json)
}

pub(crate) fn decode_brapi<T: serde::de::DeserializeOwned, O: serde::de::DeserializeOwned>(
    raw_json: &str,
) -> Result<BrapiBundle<T, O>, Error> {
    if raw_json.len() > MAX_CSV_BYTES {
        return Err(Error::Invalid("BrAPI JSON exceeds 32 MB import budget."));
    }
    let bundle: BrapiBundle<T, O> = serde_json::from_str(raw_json.trim_start_matches('\u{feff}'))?;
    if !bundle.brapi_version.starts_with("2.") {
        return Err(Error::Invalid("Unsupported BrAPI version (expected 2.x)."));
    }
    if bundle.germplasm.len() + bundle.trials.len() + bundle.observations.len() > MAX_ROWS {
        return Err(Error::Invalid(
            "A breeding bundle can contain at most 50,000 records.",
        ));
    }
    for g in &bundle.germplasm {
        if g.accession_number.trim().is_empty() || g.species.trim().is_empty() || g.ploidy < 1 {
            return Err(Error::Invalid(
                "BrAPI germplasm entry requires accessionNumber, species, and positive ploidy.",
            ));
        }
    }
    Ok(bundle)
}

pub fn load_wcr_catalog(path: &Path) -> Result<WcrCatalog, Error> {
    let file = File::open(local_file::open_regular(path).and(Ok(path))?)?;
    let meta = file.metadata()?;
    if meta.len() > 8 * 1024 * 1024 {
        return Err(Error::Invalid("WCR catalog JSON exceeds size limit."));
    }
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

pub fn render_breeding_report(
    project_name: &str,
    title: &str,
    summary_rows: &[(&str, String)],
    limitations: &[String],
    format: Format,
) -> Result<String, Error> {
    match format {
        Format::Json => Ok(serde_json::to_string_pretty(&serde_json::json!({
            "project": project_name,
            "title": title,
            "metrics": summary_rows,
            "limitations": limitations,
            "research_use_only": true
        }))?),
        Format::Csv => {
            let mut out = String::from("metric,value\n");
            for (k, v) in summary_rows {
                let safe_v = v.replace([',', '\r', '\n'], " ");
                let safe_v = if safe_v.starts_with(['=', '+', '-', '@']) {
                    format!("'{safe_v}")
                } else {
                    safe_v
                };
                out.push_str(&format!("{k},{safe_v}\n"));
            }
            Ok(out)
        }
        Format::Html => {
            let esc = |s: &str| {
                s.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
                    .replace('"', "&quot;")
            };
            let rows_html: String = summary_rows
                .iter()
                .map(|(k, v)| format!("<tr><th>{}</th><td>{}</td></tr>", esc(k), esc(v)))
                .collect();
            let lim_html: String = limitations
                .iter()
                .map(|l| format!("<li>{}</li>", esc(l)))
                .collect();
            Ok(format!(
                "<!doctype html><html><head><meta charset=\"utf-8\">\
                 <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
                 <title>{t}</title>\
                 <style>body{{font-family:system-ui,sans-serif;max-width:860px;margin:24px auto;padding:0 16px;color:#263444}}table{{border-collapse:collapse;width:100%}}th,td{{text-align:left;padding:8px;border-bottom:1px solid #c3c1c9}}</style>\
                 </head><body><h1>{t}</h1><p><strong>Project:</strong> {p} · <em>Research use only</em></p>\
                 <table>{rows}</table><h2>Limitations &amp; Assumptions</h2><ul>{lims}</ul></body></html>",
                t = esc(title),
                p = esc(project_name),
                rows = rows_html,
                lims = lim_html
            ))
        }
    }
}
