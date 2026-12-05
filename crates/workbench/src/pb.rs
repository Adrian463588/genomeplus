//! Pure-Rust Predictive Breeding (`GP-PB`, `PB-01`..`PB-10`) domain logic.
//! Hexagonal core: taxonomic/ploidy compatibility, observed parent comparison,
//! topological pedigree timeline, AlphaSimR-aligned seeded neutral sandbox,
//! retrospective CV calibration/baseline model card, and coffee origin/cultivar summary.

use crate::{
    Error,
    breeding::{PedigreeInput, PhenotypeInput, validate_pedigree_acyclic},
    local_file,
    quantgen::{CvMode, GenotypeMatrix, evaluate_gblup_cv},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    io::Read,
    path::Path,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AccessionProfile {
    pub accession_code: String,
    pub name: String,
    pub species: String,
    pub ploidy: i64,
    pub origin: String,
    pub cultivar_or_breed: String,
    pub aliases: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompatibilityStatus {
    CompatibleSpecies,
    SpeciesMismatch,
    PloidyMismatch,
    AmbiguousIdentity,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompatibilityResult {
    pub compatible: bool,
    pub status: CompatibilityStatus,
    pub parent_a: String,
    pub parent_b: String,
    pub species_a: String,
    pub species_b: String,
    pub ploidy_a: i64,
    pub ploidy_b: i64,
    pub reason: String,
    pub disclaimer: String,
}

const KNOWN_GEOGRAPHIC_OR_UNVERIFIED_TOKENS: &[&str] = &[
    "kintamani",
    "gayo",
    "toraja",
    "aceh gayo",
    "mandailing",
    "irc45",
    "140x",
    "unknown",
    "unspecified",
];

/// Returns true if an accession name/code appears to be a bare geographic coffee origin
/// without a verified cultivar name or an unverified shorthand label (`IRC45`, `140X`).
pub fn is_ambiguous_or_geographic_only(code_or_name: &str, cultivar_or_breed: &str) -> bool {
    let norm = code_or_name.trim().to_ascii_lowercase();
    let cv = cultivar_or_breed.trim().to_ascii_lowercase();
    if norm.is_empty() {
        return true;
    }
    if KNOWN_GEOGRAPHIC_OR_UNVERIFIED_TOKENS
        .iter()
        .any(|tok| norm == *tok)
        && (cv.is_empty() || cv == norm || cv == "unspecified")
    {
        return true;
    }
    norm.starts_with("syn-")
}

fn canonical_species(raw: &str) -> String {
    let mut parts = raw.split_whitespace();
    let genus = parts.next().unwrap_or("").to_ascii_lowercase();
    let ep = parts.next().unwrap_or("").to_ascii_lowercase();
    if ep.is_empty() {
        genus
    } else {
        format!("{genus} {ep}")
    }
}

pub fn check_compatibility(a: &AccessionProfile, b: &AccessionProfile) -> CompatibilityResult {
    let sp_a = canonical_species(&a.species);
    let sp_b = canonical_species(&b.species);
    let disclaimer = "Biological research reference only: same-species match does not guarantee fertility, heterosis, or superior offspring performance.".to_owned();

    if a.accession_code.trim() == b.accession_code.trim() {
        return CompatibilityResult {
            compatible: true,
            status: CompatibilityStatus::CompatibleSpecies,
            parent_a: a.accession_code.clone(),
            parent_b: b.accession_code.clone(),
            species_a: a.species.clone(),
            species_b: b.species.clone(),
            ploidy_a: a.ploidy,
            ploidy_b: b.ploidy,
            reason: "Identical accession selected (selfing compatibility depends on crop mating system and inbreeding depression).".to_owned(),
            disclaimer,
        };
    }

    if sp_a.is_empty()
        || sp_b.is_empty()
        || sp_a == "unknown"
        || sp_b == "unknown"
        || is_ambiguous_or_geographic_only(&a.name, &a.cultivar_or_breed)
        || is_ambiguous_or_geographic_only(&b.name, &b.cultivar_or_breed)
        || is_ambiguous_or_geographic_only(&a.accession_code, &a.cultivar_or_breed)
        || is_ambiguous_or_geographic_only(&b.accession_code, &b.cultivar_or_breed)
    {
        return CompatibilityResult {
            compatible: false,
            status: CompatibilityStatus::AmbiguousIdentity,
            parent_a: a.accession_code.clone(),
            parent_b: b.accession_code.clone(),
            species_a: a.species.clone(),
            species_b: b.species.clone(),
            ploidy_a: a.ploidy,
            ploidy_b: b.ploidy,
            reason: "Ambiguous accession identity or geographic-only name without verified cultivar/taxon metadata; resolve accession identity before comparison or scenario design.".to_owned(),
            disclaimer,
        };
    }

    if sp_a != sp_b {
        return CompatibilityResult {
            compatible: false,
            status: CompatibilityStatus::SpeciesMismatch,
            parent_a: a.accession_code.clone(),
            parent_b: b.accession_code.clone(),
            species_a: a.species.clone(),
            species_b: b.species.clone(),
            ploidy_a: a.ploidy,
            ploidy_b: b.ploidy,
            reason: format!(
                "Cross-species reproductive incompatibility: {} × {} cannot be treated as intraspecific crosses.",
                a.species, b.species
            ),
            disclaimer,
        };
    }

    if a.ploidy != b.ploidy {
        return CompatibilityResult {
            compatible: false,
            status: CompatibilityStatus::PloidyMismatch,
            parent_a: a.accession_code.clone(),
            parent_b: b.accession_code.clone(),
            species_a: a.species.clone(),
            species_b: b.species.clone(),
            ploidy_a: a.ploidy,
            ploidy_b: b.ploidy,
            reason: format!(
                "Ploidy mismatch ({}x vs {}x): direct diploid/polyploid Mendelian segregation assumptions do not hold.",
                a.ploidy, b.ploidy
            ),
            disclaimer,
        };
    }

    CompatibilityResult {
        compatible: true,
        status: CompatibilityStatus::CompatibleSpecies,
        parent_a: a.accession_code.clone(),
        parent_b: b.accession_code.clone(),
        species_a: a.species.clone(),
        species_b: b.species.clone(),
        ploidy_a: a.ploidy,
        ploidy_b: b.ploidy,
        reason: format!(
            "Matching taxon ({}) and ploidy ({}x) recorded for side-by-side trait inspection.",
            a.species, a.ploidy
        ),
        disclaimer,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParentComparisonRow {
    pub trait_name: String,
    pub unit: String,
    pub parent_a_n: usize,
    pub parent_a_mean: Option<f64>,
    pub parent_a_min: Option<f64>,
    pub parent_a_max: Option<f64>,
    pub parent_b_n: usize,
    pub parent_b_mean: Option<f64>,
    pub parent_b_min: Option<f64>,
    pub parent_b_max: Option<f64>,
    pub missing_note: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParentComparisonResult {
    pub parent_a: AccessionProfile,
    pub parent_b: AccessionProfile,
    pub compatibility: CompatibilityResult,
    pub trait_rows: Vec<ParentComparisonRow>,
    pub limitations: Vec<String>,
}

pub fn compare_parents(
    a: &AccessionProfile,
    b: &AccessionProfile,
    observations: &[PhenotypeInput],
) -> Result<ParentComparisonResult, Error> {
    let compatibility = check_compatibility(a, b);
    // Group strictly observed phenotypes by (trait_name, unit) — never mix distinct units or imputed/simulated values
    let mut grouped: BTreeMap<(String, String), (Vec<f64>, Vec<f64>)> = BTreeMap::new();
    let mut non_observed_skipped = 0usize;

    for obs in observations {
        let is_a = obs.accession_code == a.accession_code;
        let is_b = obs.accession_code == b.accession_code;
        if !is_a && !is_b {
            continue;
        }
        if obs.observation_type != "observed" {
            non_observed_skipped += 1;
            continue;
        }
        let unit = if obs.unit.trim().is_empty() {
            "unspecified".to_owned()
        } else {
            obs.unit.trim().to_owned()
        };
        let entry = grouped
            .entry((obs.trait_name.clone(), unit))
            .or_insert_with(|| (Vec::new(), Vec::new()));
        if let Some(val) = obs.value
            && val.is_finite()
        {
            if is_a {
                entry.0.push(val);
            } else {
                entry.1.push(val);
            }
        }
    }

    let stats_of = |vals: &[f64]| -> (usize, Option<f64>, Option<f64>, Option<f64>) {
        if vals.is_empty() {
            return (0, None, None, None);
        }
        let sum: f64 = vals.iter().sum();
        let min = vals.iter().copied().fold(f64::INFINITY, f64::min);
        let max = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (
            vals.len(),
            Some(sum / vals.len() as f64),
            Some(min),
            Some(max),
        )
    };

    let mut has_missing = false;
    let trait_rows: Vec<ParentComparisonRow> = grouped
        .into_iter()
        .map(|((trait_name, unit), (va, vb))| {
            let (na, ma, mia, mxa) = stats_of(&va);
            let (nb, mb, mib, mxb) = stats_of(&vb);
            let missing_note = match (na == 0, nb == 0) {
                (true, true) => {
                    has_missing = true;
                    Some("Missing observed numeric records for both accessions.".to_owned())
                }
                (true, false) => {
                    has_missing = true;
                    Some(format!("Missing observed values for {}.", a.accession_code))
                }
                (false, true) => {
                    has_missing = true;
                    Some(format!("Missing observed values for {}.", b.accession_code))
                }
                (false, false) => None,
            };
            ParentComparisonRow {
                trait_name,
                unit,
                parent_a_n: na,
                parent_a_mean: ma,
                parent_a_min: mia,
                parent_a_max: mxa,
                parent_b_n: nb,
                parent_b_mean: mb,
                parent_b_min: mib,
                parent_b_max: mxb,
                missing_note,
            }
        })
        .collect();

    let mut limitations = vec![
        "Comparison shows historical observed measurements only; no composite ranking or mate recommendation is computed.".to_owned(),
    ];
    if has_missing {
        limitations.push(
            "Missing trait values indicate unmeasured or NA records, not inferior biological potential.".to_owned(),
        );
    }
    if non_observed_skipped > 0 {
        limitations.push(format!(
            "Excluded {non_observed_skipped} non-observed (inferred/simulated) records from parent comparison."
        ));
    }

    Ok(ParentComparisonResult {
        parent_a: a.clone(),
        parent_b: b.clone(),
        compatibility,
        trait_rows,
        limitations,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PedigreeTimelineNode {
    pub accession_code: String,
    pub sire_code: String,
    pub dam_code: String,
    pub species: String,
    pub sex: String,
    pub generation: usize,
    pub generation_label: String,
    pub is_founder: bool,
    pub observed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PedigreeTimelineResult {
    pub total_individuals: usize,
    pub founder_count: usize,
    pub max_generation: usize,
    pub nodes: Vec<PedigreeTimelineNode>,
    pub limitations: Vec<String>,
}

fn unknown_p(s: &str) -> bool {
    let t = s.trim();
    t.is_empty() || t == "0" || t.eq_ignore_ascii_case("na") || t.eq_ignore_ascii_case("unknown")
}

pub fn compute_pedigree_timeline(edges: &[PedigreeInput]) -> Result<PedigreeTimelineResult, Error> {
    if edges.is_empty() {
        return Err(Error::Invalid("No observed pedigree records found."));
    }
    for e in edges {
        if e.child_code.trim().to_ascii_uppercase().starts_with("SYN-")
            || e.sire_code.trim().to_ascii_uppercase().starts_with("SYN-")
            || e.dam_code.trim().to_ascii_uppercase().starts_with("SYN-")
        {
            return Err(Error::Invalid(
                "Observed pedigree timeline rejects synthetic SYN-* identifiers.",
            ));
        }
    }
    validate_pedigree_acyclic(edges)?;

    let mut info: BTreeMap<String, (String, String, String, String)> = BTreeMap::new();
    for e in edges {
        let c = e.child_code.trim().to_owned();
        let s = if unknown_p(&e.sire_code) {
            "0".to_owned()
        } else {
            e.sire_code.trim().to_owned()
        };
        let d = if unknown_p(&e.dam_code) {
            "0".to_owned()
        } else {
            e.dam_code.trim().to_owned()
        };
        if s != "0" {
            info.entry(s.clone()).or_insert_with(|| {
                (
                    "0".to_owned(),
                    "0".to_owned(),
                    e.species.clone(),
                    "unknown".to_owned(),
                )
            });
        }
        if d != "0" {
            info.entry(d.clone()).or_insert_with(|| {
                (
                    "0".to_owned(),
                    "0".to_owned(),
                    e.species.clone(),
                    "unknown".to_owned(),
                )
            });
        }
        info.insert(c, (s, d, e.species.clone(), e.sex.clone()));
    }

    let mut in_deg: BTreeMap<String, usize> = BTreeMap::new();
    let mut children: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (id, (s, d, _, _)) in &info {
        let mut deg = 0usize;
        if s != "0" {
            deg += 1;
            children.entry(s.clone()).or_default().push(id.clone());
        }
        if d != "0" && d != s {
            deg += 1;
            children.entry(d.clone()).or_default().push(id.clone());
        }
        in_deg.insert(id.clone(), deg);
    }

    let mut q: VecDeque<String> = in_deg
        .iter()
        .filter(|&(_, deg)| *deg == 0)
        .map(|(k, _)| k.clone())
        .collect();
    let mut gen_map: HashMap<String, usize> = HashMap::new();
    let mut order = Vec::with_capacity(info.len());

    while let Some(id) = q.pop_front() {
        let (s, d, _, _) = &info[&id];
        let g = match (s != "0", d != "0") {
            (false, false) => 0,
            (true, false) => gen_map[s] + 1,
            (false, true) => gen_map[d] + 1,
            (true, true) => gen_map[s].max(gen_map[d]) + 1,
        };
        gen_map.insert(id.clone(), g);
        order.push(id.clone());
        if let Some(kids) = children.get(&id) {
            for k in kids {
                if let Some(cnt) = in_deg.get_mut(k) {
                    *cnt -= 1;
                    if *cnt == 0 {
                        q.push_back(k.clone());
                    }
                }
            }
        }
    }

    let mut founder_count = 0usize;
    let mut max_generation = 0usize;
    let mut nodes: Vec<PedigreeTimelineNode> = order
        .into_iter()
        .map(|id| {
            let (sire_code, dam_code, species, sex) = info[&id].clone();
            let generation = gen_map[&id];
            let is_founder = sire_code == "0" && dam_code == "0";
            if is_founder {
                founder_count += 1;
            }
            max_generation = max_generation.max(generation);
            PedigreeTimelineNode {
                accession_code: id,
                sire_code,
                dam_code,
                species,
                sex,
                generation,
                generation_label: format!("F{generation}"),
                is_founder,
                observed: true,
            }
        })
        .collect();
    nodes.sort_by(|a, b| {
        a.generation
            .cmp(&b.generation)
            .then(a.accession_code.cmp(&b.accession_code))
    });

    Ok(PedigreeTimelineResult {
        total_individuals: nodes.len(),
        founder_count,
        max_generation,
        nodes,
        limitations: vec![
            "Generation depth is topological (1 + max recorded parent generation); unknown parents ('0') terminate ancestral trace.".to_owned(),
            "Observed pedigree nodes remain strictly isolated from synthetic sandbox scenarios.".to_owned(),
        ],
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SandboxRequest {
    pub seed: u64,
    pub parent_a_dosages: Vec<u8>,
    pub parent_b_dosages: Vec<u8>,
    pub additive_effects: Vec<f64>,
    pub dominance_effects: Vec<f64>,
    pub env_sd: f64,
    pub n_progeny: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SandboxLocusExpectation {
    pub locus_id: String,
    pub parent_a_dosage: u8,
    pub parent_b_dosage: u8,
    pub expected_prob: [f64; 3],
    pub simulated_freq: [f64; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistogramBin {
    pub label: String,
    pub lower: f64,
    pub upper: f64,
    pub count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SandboxResult {
    pub scenario_id: String,
    pub observed: bool,
    pub seed: u64,
    pub loci_count: usize,
    pub n_progeny: usize,
    pub expected_mean: f64,
    pub expected_std: f64,
    pub simulated_mean: f64,
    pub simulated_std: f64,
    pub simulated_p10: f64,
    pub simulated_p50: f64,
    pub simulated_p90: f64,
    pub histogram_bins: Vec<HistogramBin>,
    pub locus_details: Vec<SandboxLocusExpectation>,
    pub method: String,
    pub assumptions: Vec<String>,
    pub limitations: Vec<String>,
}

/// Deterministic SplitMix64 generator for reproducible seeded Mendelian simulations.
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn next_unit(&mut self) -> f64 {
        // Uniform in (0, 1) avoiding log(0) in Box-Muller
        let bits = (self.next_u64() >> 11).max(1);
        (bits as f64) / ((1u64 << 53) as f64)
    }

    fn next_normal(&mut self) -> f64 {
        let u1 = self.next_unit();
        let u2 = self.next_unit();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

fn gamete_allele(dosage: u8, rng: &mut SplitMix64) -> Result<u8, Error> {
    match dosage {
        0 => Ok(0),
        2 => Ok(1),
        1 => Ok(if rng.next_unit() < 0.5 { 1 } else { 0 }),
        _ => Err(Error::Invalid("Parent dosage must be diploid 0, 1, or 2.")),
    }
}

fn locus_exact_probs(da: u8, db: u8) -> Result<[f64; 3], Error> {
    let gam = |d: u8| -> Result<(f64, f64), Error> {
        match d {
            0 => Ok((1.0, 0.0)),
            1 => Ok((0.5, 0.5)),
            2 => Ok((0.0, 1.0)),
            _ => Err(Error::Invalid("Parent dosage must be diploid 0, 1, or 2.")),
        }
    };
    let (a0, a1) = gam(da)?;
    let (b0, b1) = gam(db)?;
    Ok([a0 * b0, a0 * b1 + a1 * b0, a1 * b1])
}

/// Pure-Rust clean-room seeded Mendelian / quantitative diploid simulator using AlphaSimR's
/// additive `(x - 1)*a` and dominance `x*(2-x)*d` value coding across neutral unlinked loci.
pub fn run_neutral_inheritance_sandbox(req: &SandboxRequest) -> Result<SandboxResult, Error> {
    let l = req.parent_a_dosages.len();
    if l == 0 || l > 20 {
        return Err(Error::Invalid(
            "Sandbox supports between 1 and 20 fictional loci.",
        ));
    }
    if req.parent_b_dosages.len() != l
        || req.additive_effects.len() != l
        || req.dominance_effects.len() != l
    {
        return Err(Error::Invalid("Sandbox locus arrays must match length."));
    }
    if !(10..=2_000).contains(&req.n_progeny) {
        return Err(Error::Invalid(
            "Sandbox progeny count must be between 10 and 2,000.",
        ));
    }
    if !req.env_sd.is_finite() || req.env_sd < 0.0 {
        return Err(Error::Invalid(
            "Environmental SD must be non-negative and finite.",
        ));
    }
    for i in 0..l {
        if !req.additive_effects[i].is_finite() || !req.dominance_effects[i].is_finite() {
            return Err(Error::Invalid(
                "Locus additive and dominance weights must be finite.",
            ));
        }
    }

    let mut expected_mean = 0.0f64;
    let mut expected_var = req.env_sd * req.env_sd;
    let mut locus_probs = Vec::with_capacity(l);
    let mut sim_counts = vec![[0usize; 3]; l];

    for i in 0..l {
        let probs = locus_exact_probs(req.parent_a_dosages[i], req.parent_b_dosages[i])?;
        let a = req.additive_effects[i];
        let d = req.dominance_effects[i];
        let g = [-a, d, a];
        let e_g = probs[0] * g[0] + probs[1] * g[1] + probs[2] * g[2];
        let e_g2 = probs[0] * g[0] * g[0] + probs[1] * g[1] * g[1] + probs[2] * g[2] * g[2];
        expected_mean += e_g;
        expected_var += (e_g2 - e_g * e_g).max(0.0);
        locus_probs.push(probs);
    }

    let mut rng = SplitMix64::new(req.seed);
    let mut values = Vec::with_capacity(req.n_progeny);
    for _ in 0..req.n_progeny {
        let mut g_total = 0.0f64;
        for i in 0..l {
            let ga = gamete_allele(req.parent_a_dosages[i], &mut rng)?;
            let gb = gamete_allele(req.parent_b_dosages[i], &mut rng)?;
            let dosage = (ga + gb) as usize;
            sim_counts[i][dosage] += 1;
            let val = match dosage {
                0 => -req.additive_effects[i],
                1 => req.dominance_effects[i],
                _ => req.additive_effects[i],
            };
            g_total += val;
        }
        if req.env_sd > 0.0 {
            g_total += req.env_sd * rng.next_normal();
        }
        values.push(g_total);
    }

    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n_f = req.n_progeny as f64;
    let sim_mean = values.iter().sum::<f64>() / n_f;
    let sim_var = values
        .iter()
        .map(|v| (v - sim_mean) * (v - sim_mean))
        .sum::<f64>()
        / (n_f - 1.0).max(1.0);
    let pct = |q: f64| -> f64 {
        let pos = q * (values.len() - 1) as f64;
        let lo = pos.floor() as usize;
        let hi = pos.ceil() as usize;
        let frac = pos - lo as f64;
        values[lo] * (1.0 - frac) + values[hi] * frac
    };

    // 10 histogram bins
    let lo_v = values[0];
    let hi_v = values[values.len() - 1];
    let n_bins = 10usize;
    let width = ((hi_v - lo_v) / n_bins as f64).max(1e-6);
    let mut bin_counts = vec![0usize; n_bins];
    for &v in &values {
        let idx = (((v - lo_v) / width).floor() as usize).min(n_bins - 1);
        bin_counts[idx] += 1;
    }
    let histogram_bins: Vec<HistogramBin> = (0..n_bins)
        .map(|b| {
            let b_lo = lo_v + b as f64 * width;
            let b_hi = if b + 1 == n_bins { hi_v } else { b_lo + width };
            HistogramBin {
                label: format!("{b_lo:.2}..{b_hi:.2}"),
                lower: b_lo,
                upper: b_hi,
                count: bin_counts[b],
            }
        })
        .collect();

    let locus_details = (0..l)
        .map(|i| SandboxLocusExpectation {
            locus_id: format!("SYN-LOC-{:02}", i + 1),
            parent_a_dosage: req.parent_a_dosages[i],
            parent_b_dosage: req.parent_b_dosages[i],
            expected_prob: locus_probs[i],
            simulated_freq: [
                sim_counts[i][0] as f64 / n_f,
                sim_counts[i][1] as f64 / n_f,
                sim_counts[i][2] as f64 / n_f,
            ],
        })
        .collect();

    let mut hasher = Sha256::new();
    hasher.update(
        format!(
            "{}-{}-{:?}-{:?}",
            req.seed, req.n_progeny, req.parent_a_dosages, req.parent_b_dosages
        )
        .as_bytes(),
    );
    let hex = format!("{:x}", hasher.finalize());

    Ok(SandboxResult {
        scenario_id: format!("SYN-{}", hex[..8].to_ascii_uppercase()),
        observed: false,
        seed: req.seed,
        loci_count: l,
        n_progeny: req.n_progeny,
        expected_mean,
        expected_std: expected_var.sqrt(),
        simulated_mean: sim_mean,
        simulated_std: sim_var.sqrt(),
        simulated_p10: pct(0.10),
        simulated_p50: pct(0.50),
        simulated_p90: pct(0.90),
        histogram_bins,
        locus_details,
        method: "Seeded SplitMix64 Neutral Diploid Segregation (AlphaSimR additive/dominance value parametrization)".to_owned(),
        assumptions: vec![
            format!("Fictional diploid unlinked loci ({l} SYN-LOC-* markers); random independent gametic assortment per locus."),
            format!("Environmental variance N(0, {:.3}^2) applied independently to progeny genetic values.", req.env_sd),
        ],
        limitations: vec![
            "Educational synthetic scenario only: fictional loci are NOT mapped to real germplasm accessions or physical linkage maps.".to_owned(),
            "Does not model linkage disequilibrium blocks, epistasis, maternal effects, or field genotype-by-environment interactions.".to_owned(),
        ],
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModelCardResult {
    pub trait_name: String,
    pub cv_mode: CvMode,
    pub ploidy: i64,
    pub lambda_ridge: f64,
    pub n_observations: usize,
    pub n_folds: usize,
    pub model_rmse: f64,
    pub model_mae: f64,
    pub pearson_r: Option<f64>,
    pub spearman_rho: Option<f64>,
    pub baseline_rmse: f64,
    pub baseline_mae: f64,
    pub skill_score: f64,
    pub mean_bias: f64,
    pub calibration_slope: Option<f64>,
    pub coverage_90: f64,
    pub method: String,
    pub limitations: Vec<String>,
}

/// Evaluates GBLUP CV alongside an honest fold-wise training-mean naive baseline,
/// bias, OLS calibration slope, and empirical 90% normal-residual prediction interval coverage.
pub fn evaluate_model_card(
    matrix: &GenotypeMatrix,
    phenotypes: &[PhenotypeInput],
    trait_name: &str,
    cv_mode: CvMode,
    k_folds: usize,
    lambda_ridge: f64,
    maf_min: f64,
) -> Result<ModelCardResult, Error> {
    let gblup = evaluate_gblup_cv(
        matrix,
        phenotypes,
        trait_name,
        cv_mode,
        k_folds,
        lambda_ridge,
        maf_min,
    )?;

    // Build leakage-free per-fold naive mean prediction over identical held-out predictions
    let mut obs_by_acc_env: HashMap<(String, String), Vec<f64>> = HashMap::new();
    for p in phenotypes {
        if p.trait_name == trait_name
            && let Some(v) = p.value
            && v.is_finite()
        {
            let env = if p.environment_label.trim().is_empty() {
                p.trial_code.clone()
            } else {
                p.environment_label.clone()
            };
            obs_by_acc_env
                .entry((p.accession_code.clone(), env))
                .or_default()
                .push(v);
        }
    }

    // Group held-out predictions by fold_label to compute naive mean from out-of-fold points strictly
    let all_pts = &gblup.predictions;
    let n = all_pts.len();
    let mut base_sq = 0.0f64;
    let mut base_abs = 0.0f64;
    let mut bias_sum = 0.0f64;
    let mut resids = Vec::with_capacity(n);

    for pt in all_pts {
        let train_vals: Vec<f64> = all_pts
            .iter()
            .filter(|o| o.fold_label != pt.fold_label)
            .map(|o| o.observed)
            .collect();
        let fold_mean = if train_vals.is_empty() {
            pt.observed
        } else {
            train_vals.iter().sum::<f64>() / train_vals.len() as f64
        };
        let err_base = pt.observed - fold_mean;
        base_sq += err_base * err_base;
        base_abs += err_base.abs();
        bias_sum += pt.predicted - pt.observed;
        resids.push(pt.observed - pt.predicted);
    }

    let baseline_rmse = (base_sq / n.max(1) as f64).sqrt();
    let baseline_mae = base_abs / n.max(1) as f64;
    let base_mse = base_sq / n.max(1) as f64;
    let model_mse = gblup.overall_rmse * gblup.overall_rmse;
    let skill_score = if base_mse > 1e-14 {
        1.0 - (model_mse / base_mse)
    } else {
        0.0
    };

    // Empirical 90% normal interval coverage based on residual SD across out-of-fold points (leave-one-point-out SD approximation or full OOF SD)
    let mean_res = resids.iter().sum::<f64>() / n.max(1) as f64;
    let sd_res = (resids
        .iter()
        .map(|r| (r - mean_res) * (r - mean_res))
        .sum::<f64>()
        / (n.saturating_sub(1)).max(1) as f64)
        .sqrt()
        .max(1e-9);
    let half_90 = 1.644_853_626_951_472_2 * sd_res;
    let covered = resids.iter().filter(|r| r.abs() <= half_90).count();
    let coverage_90 = covered as f64 / n.max(1) as f64;

    // OLS slope of observed ~ predicted for calibration diagnostics
    let mx = all_pts.iter().map(|p| p.predicted).sum::<f64>() / n.max(1) as f64;
    let my = all_pts.iter().map(|p| p.observed).sum::<f64>() / n.max(1) as f64;
    let mut num = 0.0f64;
    let mut den = 0.0f64;
    for p in all_pts {
        num += (p.predicted - mx) * (p.observed - my);
        den += (p.predicted - mx) * (p.predicted - mx);
    }
    let calibration_slope = if den > 1e-12 { Some(num / den) } else { None };

    let mut limitations = gblup.limitations;
    limitations.push(
        "Retrospective cross-validation fit and residual 90% interval coverage do not guarantee prospective generalization across unrepresented seasons or new populations.".to_owned(),
    );

    Ok(ModelCardResult {
        trait_name: gblup.trait_name,
        cv_mode: gblup.cv_mode,
        ploidy: gblup.ploidy,
        lambda_ridge: gblup.lambda_ridge,
        n_observations: n,
        n_folds: gblup.folds.len(),
        model_rmse: gblup.overall_rmse,
        model_mae: gblup.overall_mae,
        pearson_r: gblup.overall_pearson_r,
        spearman_rho: gblup.overall_spearman_rho,
        baseline_rmse,
        baseline_mae,
        skill_score,
        mean_bias: bias_sum / n.max(1) as f64,
        calibration_slope,
        coverage_90,
        method: format!(
            "{} + Fold-wise Naive Baseline & Calibration Card",
            gblup.method
        ),
        limitations,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OriginCultivarRow {
    pub geographic_origin: String,
    pub cultivar: String,
    pub species: String,
    pub n_samples: usize,
    pub mean_cup_points: f64,
    pub mean_altitude_m: Option<f64>,
    pub missing_altitude_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CoffeeOriginCultivarSummary {
    pub total_records: usize,
    pub distinct_origins: usize,
    pub distinct_cultivars: usize,
    pub unspecified_cultivar_count: usize,
    pub missing_altitude_count: usize,
    pub missing_processing_note: String,
    pub top_groups: Vec<OriginCultivarRow>,
}

pub fn summarize_coffee_origin_vs_cultivar(
    path: &Path,
) -> Result<CoffeeOriginCultivarSummary, Error> {
    let mut file = local_file::open_regular(path)?;
    let mut text = String::new();
    file.by_ref()
        .take(32 * 1024 * 1024)
        .read_to_string(&mut text)?;
    let mut lines = text.lines();
    let header_line = lines
        .next()
        .ok_or(Error::Invalid("Coffee CQI CSV is empty."))?;
    let hdr = crate::formats::split_csv_line(header_line);
    let idx = |name: &str| hdr.iter().position(|h| h.eq_ignore_ascii_case(name));
    let i_sp = idx("species").ok_or(Error::Invalid("Missing species column in CQI CSV."))?;
    let i_var = idx("variety").ok_or(Error::Invalid("Missing variety column in CQI CSV."))?;
    let i_ctry = idx("country").ok_or(Error::Invalid("Missing country column in CQI CSV."))?;
    let i_reg = idx("region");
    let i_alt = idx("altitude");
    let i_cup = idx("total_cup_points").ok_or(Error::Invalid(
        "Missing total_cup_points column in CQI CSV.",
    ))?;

    let mut total = 0usize;
    let mut origins = BTreeSet::new();
    let mut cultivars = BTreeSet::new();
    let mut unspec_cult = 0usize;
    let mut missing_alt = 0usize;
    type CoffeeGroupAcc = (Vec<f64>, Vec<f64>, usize);
    let mut grouped: BTreeMap<(String, String, String), CoffeeGroupAcc> = BTreeMap::new();

    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let cols = crate::formats::split_csv_line(line);
        let sp = cols.get(i_sp).map(String::as_str).unwrap_or("").trim();
        let var_raw = cols.get(i_var).map(String::as_str).unwrap_or("").trim();
        let ctry = cols.get(i_ctry).map(String::as_str).unwrap_or("").trim();
        let reg = i_reg
            .and_then(|i| cols.get(i))
            .map(String::as_str)
            .unwrap_or("")
            .trim();
        let origin = match (ctry.is_empty(), reg.is_empty()) {
            (false, false) => format!("{ctry} / {reg}"),
            (false, true) => ctry.to_owned(),
            (true, false) => reg.to_owned(),
            (true, true) => "Unspecified Origin".to_owned(),
        };
        let is_unspec_var = var_raw.is_empty()
            || var_raw.eq_ignore_ascii_case("unspecified")
            || var_raw.eq_ignore_ascii_case("other");
        let cultivar = if var_raw.is_empty() {
            "Unspecified".to_owned()
        } else {
            var_raw.to_owned()
        };
        if is_unspec_var {
            unspec_cult += 1;
        } else {
            cultivars.insert(cultivar.clone());
        }
        origins.insert(origin.clone());
        total += 1;

        let cup = cols
            .get(i_cup)
            .and_then(|s| s.trim().parse::<f64>().ok())
            .filter(|v| v.is_finite());
        let alt = i_alt
            .and_then(|i| cols.get(i))
            .and_then(|s| s.trim().parse::<f64>().ok())
            .filter(|v| v.is_finite());
        if alt.is_none() {
            missing_alt += 1;
        }
        let entry = grouped
            .entry((origin, cultivar, sp.to_owned()))
            .or_insert_with(|| (Vec::new(), Vec::new(), 0));
        if let Some(c) = cup {
            entry.0.push(c);
        }
        if let Some(a) = alt {
            entry.1.push(a);
        } else {
            entry.2 += 1;
        }
    }

    let mut top_groups: Vec<OriginCultivarRow> = grouped
        .into_iter()
        .filter(|(_, (cups, _, _))| !cups.is_empty())
        .map(
            |((origin, cultivar, species), (cups, alts, miss_a))| OriginCultivarRow {
                geographic_origin: origin,
                cultivar,
                species,
                n_samples: cups.len(),
                mean_cup_points: cups.iter().sum::<f64>() / cups.len() as f64,
                mean_altitude_m: if alts.is_empty() {
                    None
                } else {
                    Some(alts.iter().sum::<f64>() / alts.len() as f64)
                },
                missing_altitude_count: miss_a,
            },
        )
        .collect();
    top_groups.sort_by_key(|a| std::cmp::Reverse(a.n_samples));
    top_groups.truncate(25);

    Ok(CoffeeOriginCultivarSummary {
        total_records: total,
        distinct_origins: origins.len(),
        distinct_cultivars: cultivars.len(),
        unspecified_cultivar_count: unspec_cult,
        missing_altitude_count: missing_alt,
        missing_processing_note: "CQI CSV extract omits wet/natural processing method and harvest year columns; shown explicitly as unrecorded rather than inferred from cup score.".to_owned(),
        top_groups,
    })
}
