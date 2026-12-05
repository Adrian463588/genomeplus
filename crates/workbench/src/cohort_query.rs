//! Clean-room AG4 Cohort Genotype–Phenotype & Pedigree Query Engine (`R05 gpf` domain adaptation).
//! Reuses existing SeaORM germplasm, phenotype, pedigree, and VCF structures cleanly without GPL code.

use crate::{
    Error, local_file,
    store::{germplasm_accession, pedigree_edge, phenotype_observation},
};
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    io::{BufRead, BufReader, Read},
    path::Path,
};

const MAX_TRIO_ROWS: usize = 500;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CohortPhenotypeFilter {
    pub species: Option<String>,
    pub ploidy: Option<i64>,
    pub origin: Option<String>,
    pub trait_name: Option<String>,
    pub environment_label: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CohortTraitGroup {
    pub trait_name: String,
    pub unit: String,
    pub accession_count: usize,
    pub observed_count: usize,
    pub missing_count: usize,
    pub mean_value: Option<f64>,
    pub min_value: Option<f64>,
    pub max_value: Option<f64>,
    pub environments: Vec<String>,
    pub catalog_sources: Vec<String>,
    pub observation_types: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CohortPhenotypeReport {
    pub matched_accessions: usize,
    pub total_matched_records: usize,
    pub distinct_trait_unit_groups: usize,
    pub mixed_unit_traits: Vec<String>,
    pub groups: Vec<CohortTraitGroup>,
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PedigreeMismatchWarning {
    pub child_code: String,
    pub parent_code: String,
    pub parent_role: String,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PedigreeAuditReport {
    pub total_edges: usize,
    pub distinct_nodes: usize,
    pub root_founders: Vec<String>,
    pub has_cycle: bool,
    pub cycle_nodes: Vec<String>,
    pub self_parent_nodes: Vec<String>,
    pub mismatch_warnings: Vec<PedigreeMismatchWarning>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TrioInheritanceClass {
    DeNovoCandidate,
    TransmittedSire,
    TransmittedDam,
    SharedBiparental,
    MendelianViolation,
    AmbiguousMissing,
    ReferenceMatch,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrioVariantRow {
    pub chromosome: String,
    pub position: u64,
    pub id: String,
    pub reference: String,
    pub alternate: String,
    pub child_code: String,
    pub child_gt: Option<String>,
    pub sire_code: String,
    pub sire_gt: Option<String>,
    pub dam_code: String,
    pub dam_gt: Option<String>,
    pub classification: TrioInheritanceClass,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CohortTrioGenotypeReport {
    pub vcf_name: String,
    pub matched_trios: usize,
    pub scanned_loci: u64,
    pub missing_child_calls: u64,
    pub missing_parent_calls: u64,
    pub classification_counts: BTreeMap<String, u64>,
    pub rows: Vec<TrioVariantRow>,
    pub truncated: bool,
    pub limitations: Vec<String>,
}

fn norm_opt(s: &Option<String>) -> Option<String> {
    s.as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_ascii_lowercase)
}

/// Filters germplasm & phenotypes cleanly by cohort facets, separating distinct units
/// and tracking missing vs numeric observations explicitly.
pub fn query_cohort_phenotypes(
    accessions: &[germplasm_accession::Model],
    observations: &[phenotype_observation::Model],
    filter: &CohortPhenotypeFilter,
) -> CohortPhenotypeReport {
    let f_species = norm_opt(&filter.species);
    let f_origin = norm_opt(&filter.origin);
    let f_trait = norm_opt(&filter.trait_name);
    let f_env = norm_opt(&filter.environment_label);

    let mut matched_acc: HashMap<&str, &germplasm_accession::Model> = HashMap::new();
    for acc in accessions {
        if let Some(sp) = &f_species
            && !acc.species.trim().eq_ignore_ascii_case(sp)
        {
            continue;
        }
        if let Some(pl) = filter.ploidy
            && acc.ploidy != pl
        {
            continue;
        }
        if let Some(org) = &f_origin
            && !acc.origin.trim().to_ascii_lowercase().contains(org)
        {
            continue;
        }
        matched_acc.insert(acc.accession_code.as_str(), acc);
    }

    struct AccBucket {
        accessions: BTreeSet<String>,
        values: Vec<f64>,
        missing: usize,
        envs: BTreeSet<String>,
        sources: BTreeSet<String>,
        obs_types: BTreeSet<String>,
    }

    let mut grouped: BTreeMap<(String, String), AccBucket> = BTreeMap::new();
    let mut trait_units: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut total_matched_records = 0usize;

    for obs in observations {
        let Some(acc) = matched_acc.get(obs.accession_code.as_str()) else {
            continue;
        };
        if let Some(tr) = &f_trait
            && !obs.trait_name.trim().eq_ignore_ascii_case(tr)
        {
            continue;
        }
        if let Some(ev) = &f_env
            && !obs.environment_label.trim().eq_ignore_ascii_case(ev)
        {
            continue;
        }
        total_matched_records += 1;

        let tname = obs.trait_name.trim().to_owned();
        let unit = if obs.unit.trim().is_empty() {
            "unspecified".to_owned()
        } else {
            obs.unit.trim().to_owned()
        };
        trait_units
            .entry(tname.clone())
            .or_default()
            .insert(unit.clone());

        let bucket = grouped.entry((tname, unit)).or_insert_with(|| AccBucket {
            accessions: BTreeSet::new(),
            values: Vec::new(),
            missing: 0,
            envs: BTreeSet::new(),
            sources: BTreeSet::new(),
            obs_types: BTreeSet::new(),
        });
        bucket.accessions.insert(obs.accession_code.clone());
        if !obs.environment_label.trim().is_empty() {
            bucket.envs.insert(obs.environment_label.trim().to_owned());
        }
        if !acc.catalog_source.trim().is_empty() {
            bucket.sources.insert(acc.catalog_source.trim().to_owned());
        }
        if !obs.observation_type.trim().is_empty() {
            bucket
                .obs_types
                .insert(obs.observation_type.trim().to_owned());
        }
        let parsed_val = obs
            .value
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty() && !v.eq_ignore_ascii_case("NA") && *v != ".")
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| v.is_finite());
        if let Some(v) = parsed_val {
            bucket.values.push(v);
        } else {
            bucket.missing += 1;
        }
    }

    let mixed_unit_traits: Vec<String> = trait_units
        .into_iter()
        .filter_map(|(tr, units)| (units.len() > 1).then_some(tr))
        .collect();

    let groups: Vec<CohortTraitGroup> = grouped
        .into_iter()
        .map(|((trait_name, unit), b)| {
            let observed_count = b.values.len();
            let (mean_value, min_value, max_value) = if observed_count > 0 {
                let sum: f64 = b.values.iter().sum();
                let min = b.values.iter().copied().fold(f64::INFINITY, f64::min);
                let max = b.values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                (Some(sum / observed_count as f64), Some(min), Some(max))
            } else {
                (None, None, None)
            };
            CohortTraitGroup {
                trait_name,
                unit,
                accession_count: b.accessions.len(),
                observed_count,
                missing_count: b.missing,
                mean_value,
                min_value,
                max_value,
                environments: b.envs.into_iter().collect(),
                catalog_sources: b.sources.into_iter().collect(),
                observation_types: b.obs_types.into_iter().collect(),
            }
        })
        .collect();

    let mut limitations = vec![
        "Metrics aggregate strictly within identical (trait_name, unit) pairs; missing/NA values remain counted separately and are never imputed as 0.".to_owned(),
    ];
    if !mixed_unit_traits.is_empty() {
        limitations.push(format!(
            "Multiple units detected for trait(s) [{}]; kept in separate rows to prevent invalid unit mixing.",
            mixed_unit_traits.join(", ")
        ));
    }

    CohortPhenotypeReport {
        matched_accessions: matched_acc.len(),
        total_matched_records,
        distinct_trait_unit_groups: groups.len(),
        mixed_unit_traits,
        groups,
        limitations,
    }
}

/// Audits a pedigree graph for directed cycles (`child -> sire/dam` ancestry cycles), self-parenting,
/// and cross-species or cross-ploidy parentage mismatches.
pub fn audit_pedigree_graph(
    accessions: &[germplasm_accession::Model],
    edges: &[pedigree_edge::Model],
) -> PedigreeAuditReport {
    let acc_map: HashMap<&str, &germplasm_accession::Model> = accessions
        .iter()
        .map(|a| (a.accession_code.as_str(), a))
        .collect();

    let mut nodes: BTreeSet<String> = BTreeSet::new();
    let mut parents_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut self_parents: BTreeSet<String> = BTreeSet::new();
    let mut mismatches = Vec::new();

    for e in edges {
        let c = e.child_code.trim();
        if c.is_empty() {
            continue;
        }
        nodes.insert(c.to_owned());
        let p_list = parents_of.entry(c.to_owned()).or_default();

        for (role, p_raw) in [("sire", e.sire_code.trim()), ("dam", e.dam_code.trim())] {
            if p_raw.is_empty() || p_raw == "0" || p_raw.eq_ignore_ascii_case("NA") {
                continue;
            }
            nodes.insert(p_raw.to_owned());
            if p_raw == c {
                self_parents.insert(c.to_owned());
            }
            p_list.push(p_raw.to_owned());

            if let (Some(ca), Some(pa)) = (acc_map.get(c), acc_map.get(p_raw)) {
                if !ca.species.trim().eq_ignore_ascii_case(pa.species.trim()) {
                    mismatches.push(PedigreeMismatchWarning {
                        child_code: c.to_owned(),
                        parent_code: p_raw.to_owned(),
                        parent_role: role.to_owned(),
                        reason: format!(
                            "Species mismatch: child '{}' is {}, {} '{}' is {}.",
                            c, ca.species, role, p_raw, pa.species
                        ),
                    });
                } else if ca.ploidy != pa.ploidy {
                    mismatches.push(PedigreeMismatchWarning {
                        child_code: c.to_owned(),
                        parent_code: p_raw.to_owned(),
                        parent_role: role.to_owned(),
                        reason: format!(
                            "Ploidy mismatch: child '{}' is {}x, {} '{}' is {}x.",
                            c, ca.ploidy, role, p_raw, pa.ploidy
                        ),
                    });
                }
            }
        }
    }

    // 3-color DFS cycle detection: 0 = unvisited, 1 = visiting, 2 = done
    let mut color: HashMap<String, u8> = HashMap::new();
    let mut cycle_nodes: BTreeSet<String> = BTreeSet::new();

    fn dfs(
        u: &str,
        adj: &BTreeMap<String, Vec<String>>,
        color: &mut HashMap<String, u8>,
        cycle_nodes: &mut BTreeSet<String>,
    ) {
        color.insert(u.to_owned(), 1);
        if let Some(ps) = adj.get(u) {
            for p in ps {
                match color.get(p.as_str()).copied().unwrap_or(0) {
                    1 => {
                        cycle_nodes.insert(u.to_owned());
                        cycle_nodes.insert(p.clone());
                    }
                    0 => {
                        dfs(p, adj, color, cycle_nodes);
                        if cycle_nodes.contains(p.as_str()) && color.get(u) == Some(&1) {
                            cycle_nodes.insert(u.to_owned());
                        }
                    }
                    _ => {}
                }
            }
        }
        color.insert(u.to_owned(), 2);
    }

    for n in &nodes {
        if color.get(n.as_str()).copied().unwrap_or(0) == 0 {
            dfs(n, &parents_of, &mut color, &mut cycle_nodes);
        }
    }

    let root_founders: Vec<String> = nodes
        .iter()
        .filter(|n| parents_of.get(n.as_str()).is_none_or(Vec::is_empty))
        .cloned()
        .collect();

    let has_cycle = !cycle_nodes.is_empty() || !self_parents.is_empty();

    PedigreeAuditReport {
        total_edges: edges.len(),
        distinct_nodes: nodes.len(),
        root_founders,
        has_cycle,
        cycle_nodes: cycle_nodes.into_iter().collect(),
        self_parent_nodes: self_parents.into_iter().collect(),
        mismatch_warnings: mismatches,
    }
}

fn parse_gt_alleles(raw_gt: Option<&str>) -> Option<(bool, bool)> {
    let gt = raw_gt?.trim();
    if gt.is_empty() || gt == "." || gt == "./." || gt == ".|." {
        return None;
    }
    let sep = if gt.contains('|') { '|' } else { '/' };
    let parts: Vec<&str> = gt.split(sep).collect();
    if parts.contains(&".") {
        return None;
    }
    let has_ref = parts.contains(&"0");
    let has_alt = parts.iter().any(|p| *p != "0");
    Some((has_ref, has_alt))
}

fn classify_trio(
    child: Option<&str>,
    sire: Option<&str>,
    dam: Option<&str>,
) -> TrioInheritanceClass {
    let (Some((_, c_alt)), Some((s_ref, s_alt)), Some((d_ref, d_alt))) = (
        parse_gt_alleles(child),
        parse_gt_alleles(sire),
        parse_gt_alleles(dam),
    ) else {
        return TrioInheritanceClass::AmbiguousMissing;
    };

    if !c_alt {
        // Homozygous ref child while both parents are 1/1 alt violates Mendelian inheritance
        if !s_ref && !d_ref && s_alt && d_alt {
            return TrioInheritanceClass::MendelianViolation;
        }
        return TrioInheritanceClass::ReferenceMatch;
    }

    match (s_alt, d_alt) {
        (false, false) => TrioInheritanceClass::DeNovoCandidate,
        (true, false) => TrioInheritanceClass::TransmittedSire,
        (false, true) => TrioInheritanceClass::TransmittedDam,
        (true, true) => TrioInheritanceClass::SharedBiparental,
    }
}

/// Streams a project VCF/VCF.gz, maps pedigree trios (`child, sire, dam`) onto VCF samples,
/// and classifies Mendelian transmission without ever coercing missing (`./.`) calls to `0/0`.
pub fn query_cohort_trio_genotypes(
    vcf_path: &Path,
    edges: &[pedigree_edge::Model],
    filter_chrom: Option<&str>,
    max_rows: usize,
) -> Result<CohortTrioGenotypeReport, Error> {
    let mut f = local_file::open_regular(vcf_path)?;
    if f.metadata()?.len() > local_file::MAX_IMPORT_BYTES {
        return Err(Error::Invalid("Cohort VCF exceeds 4 GiB limit."));
    }
    let mut magic = [0u8; 2];
    let n = f.read(&mut magic)?;
    drop(f);
    let f2 = local_file::open_regular(vcf_path)?;
    let mut reader: Box<dyn BufRead> = if n == 2 && magic == [0x1f, 0x8b] {
        Box::new(BufReader::new(MultiGzDecoder::new(BufReader::new(f2))))
    } else {
        Box::new(BufReader::new(f2))
    };

    let row_cap = max_rows.clamp(1, MAX_TRIO_ROWS);
    let chrom_f = filter_chrom.map(str::trim).filter(|s| !s.is_empty());

    let mut line = String::new();
    let mut sample_idx: HashMap<String, usize> = HashMap::new();
    let mut trios: Vec<(&pedigree_edge::Model, usize, usize, usize)> = Vec::new();
    let mut seen_header = false;

    let mut scanned_loci = 0u64;
    let mut missing_child_calls = 0u64;
    let mut missing_parent_calls = 0u64;
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut rows: Vec<TrioVariantRow> = Vec::new();
    let mut truncated = false;

    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let s = line.trim_end_matches(['\r', '\n']);
        if s.is_empty() || s.starts_with("##") {
            continue;
        }
        if s.starts_with("#CHROM") {
            let cols: Vec<&str> = s.split('\t').collect();
            for (idx, name) in cols.iter().enumerate().skip(9) {
                sample_idx.insert((*name).to_owned(), idx);
            }
            for e in edges {
                if let (Some(&ci), Some(&si), Some(&di)) = (
                    sample_idx.get(e.child_code.trim()),
                    sample_idx.get(e.sire_code.trim()),
                    sample_idx.get(e.dam_code.trim()),
                ) {
                    trios.push((e, ci, si, di));
                }
            }
            seen_header = true;
            continue;
        }
        if !seen_header {
            return Err(Error::Invalid("Malformed VCF: missing #CHROM header line."));
        }
        let cols: Vec<&str> = s.split('\t').collect();
        if cols.len() < 10 {
            continue;
        }
        if let Some(cf) = chrom_f
            && cols[0] != cf
        {
            continue;
        }
        let pos: u64 = cols[1]
            .parse()
            .map_err(|_| Error::Invalid("Malformed VCF POS integer."))?;
        let gt_pos = cols[8].split(':').position(|k| k == "GT").unwrap_or(0);
        let extract_gt = |col_idx: usize| -> Option<String> {
            let val = cols.get(col_idx)?.split(':').nth(gt_pos)?.trim();
            if val.is_empty() || val == "." || val == "./." || val == ".|." {
                None
            } else {
                Some(val.to_owned())
            }
        };

        scanned_loci += 1;
        for (edge, ci, si, di) in &trios {
            let c_gt = extract_gt(*ci);
            let s_gt = extract_gt(*si);
            let d_gt = extract_gt(*di);
            if c_gt.is_none() {
                missing_child_calls += 1;
            }
            if s_gt.is_none() {
                missing_parent_calls += 1;
            }
            if d_gt.is_none() {
                missing_parent_calls += 1;
            }
            let cls = classify_trio(c_gt.as_deref(), s_gt.as_deref(), d_gt.as_deref());
            let key = serde_json::to_string(&cls)
                .unwrap_or_else(|_| "\"ambiguous_missing\"".into())
                .trim_matches('"')
                .to_owned();
            *counts.entry(key).or_insert(0) += 1;

            if rows.len() < row_cap {
                rows.push(TrioVariantRow {
                    chromosome: cols[0].to_owned(),
                    position: pos,
                    id: cols[2].to_owned(),
                    reference: cols[3].to_owned(),
                    alternate: cols[4].to_owned(),
                    child_code: edge.child_code.clone(),
                    child_gt: c_gt,
                    sire_code: edge.sire_code.clone(),
                    sire_gt: s_gt,
                    dam_code: edge.dam_code.clone(),
                    dam_gt: d_gt,
                    classification: cls,
                });
            } else {
                truncated = true;
            }
        }
    }

    if trios.is_empty() {
        return Err(Error::Invalid(
            "No complete pedigree trios (child, sire, dam) matched sample columns in the selected VCF.",
        ));
    }

    let vcf_name = vcf_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("cohort.vcf")
        .to_owned();

    Ok(CohortTrioGenotypeReport {
        vcf_name,
        matched_trios: trios.len(),
        scanned_loci,
        missing_child_calls,
        missing_parent_calls,
        classification_counts: counts,
        rows,
        truncated,
        limitations: vec![
            "Missing VCF genotypes (., ./., .|.) are strictly recorded as AmbiguousMissing and never coerced to 0/0 reference.".to_owned(),
            "De novo candidates reflect observed unphased/phased trio alleles only; read-depth/allele-balance validation is required before biological interpretation.".to_owned(),
        ],
    })
}
