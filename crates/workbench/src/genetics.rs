//! Mendelian pedigree simulation and VCF population genetics (Wigginton 2005 exact HWE).
use crate::{Error, formats, local_file};
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader, Read},
    path::Path,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OffspringOutcome {
    pub genotype: String,
    pub sex: String,
    pub phenotype: String,
    pub probability: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PedigreeSimulation {
    pub mode: String,
    pub mother_genotype: String,
    pub father_genotype: String,
    pub outcomes: Vec<OffspringOutcome>,
    pub affected_probability: f64,
    pub carrier_probability: f64,
    pub unaffected_probability: f64,
    pub assumptions: Vec<String>,
    pub disclaimer: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PopulationVariantStat {
    pub chromosome: String,
    pub position: u64,
    pub id: String,
    pub reference: String,
    pub alternate: String,
    pub n_called: usize,
    pub n_missing: usize,
    pub missing_rate: f64,
    pub n_aa: usize,
    pub n_ab: usize,
    pub n_bb: usize,
    pub ac_ref: usize,
    pub ac_alt: usize,
    pub an: usize,
    pub af: Option<f64>,
    pub maf: Option<f64>,
    pub ho: Option<f64>,
    pub he: Option<f64>,
    pub chi_square: Option<f64>,
    pub hwe_exact_p: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PopulationAnalysisResult {
    pub input_sha256: String,
    pub sample_count: usize,
    pub variants_analyzed: usize,
    pub variants_skipped_multiallelic: usize,
    pub loci: Vec<PopulationVariantStat>,
    pub assumptions: Vec<String>,
}

fn canonical_auto(a: char, b: char) -> String {
    if a == b {
        format!("{a}{b}")
    } else {
        "Aa".to_owned()
    }
}

pub fn simulate_pedigree(
    mode: &str,
    mother_genotype: &str,
    father_genotype: &str,
) -> Result<PedigreeSimulation, Error> {
    let mut table: BTreeMap<(String, String, String), f64> = BTreeMap::new();
    match mode {
        "autosomal_recessive" | "autosomal_dominant" => {
            let parse_auto = |g: &str| -> Result<[char; 2], Error> {
                match g.trim() {
                    "AA" => Ok(['A', 'A']),
                    "Aa" | "aA" => Ok(['A', 'a']),
                    "aa" => Ok(['a', 'a']),
                    _ => Err(Error::Invalid(
                        "Autosomal parental genotype must be AA, Aa, or aa.",
                    )),
                }
            };
            let m = parse_auto(mother_genotype)?;
            let f = parse_auto(father_genotype)?;
            for &mg in &m {
                for &fg in &f {
                    let g = canonical_auto(mg, fg);
                    let phen = if mode == "autosomal_recessive" {
                        match g.as_str() {
                            "aa" => "affected",
                            "Aa" => "carrier",
                            _ => "unaffected",
                        }
                    } else {
                        match g.as_str() {
                            "AA" | "Aa" => "affected",
                            _ => "unaffected",
                        }
                    };
                    *table
                        .entry((g, "Any".to_owned(), phen.to_owned()))
                        .or_default() += 0.25;
                }
            }
        }
        "x_linked_recessive" | "x_linked_dominant" => {
            let m_gametes = match mother_genotype.trim() {
                "XAXA" => ['A', 'A'],
                "XAXa" | "XaXA" => ['A', 'a'],
                "XaXa" => ['a', 'a'],
                _ => {
                    return Err(Error::Invalid(
                        "X-linked maternal genotype must be XAXA, XAXa, or XaXa.",
                    ));
                }
            };
            let f_gametes: [(char, &str); 2] = match father_genotype.trim() {
                "XAY" => [('A', "Female"), ('Y', "Male")],
                "XaY" => [('a', "Female"), ('Y', "Male")],
                _ => {
                    return Err(Error::Invalid(
                        "X-linked paternal genotype must be XAY or XaY.",
                    ));
                }
            };
            for &mg in &m_gametes {
                for &(fg, sex) in &f_gametes {
                    let (g, phen) = if sex == "Male" {
                        let g = format!("X{mg}Y");
                        let phen = if mg == 'a' { "affected" } else { "unaffected" };
                        (g, phen)
                    } else {
                        let g = match (mg, fg) {
                            ('A', 'A') => "XAXA".to_owned(),
                            ('a', 'a') => "XaXa".to_owned(),
                            _ => "XAXa".to_owned(),
                        };
                        let phen = if mode == "x_linked_recessive" {
                            match g.as_str() {
                                "XaXa" => "affected",
                                "XAXa" => "carrier",
                                _ => "unaffected",
                            }
                        } else {
                            match g.as_str() {
                                "XAXA" | "XAXa" => "affected",
                                _ => "unaffected",
                            }
                        };
                        (g, phen)
                    };
                    *table
                        .entry((g, sex.to_owned(), phen.to_owned()))
                        .or_default() += 0.25;
                }
            }
        }
        _ => {
            return Err(Error::Invalid(
                "Unsupported inheritance mode; select autosomal or X-linked.",
            ));
        }
    }

    let mut affected = 0.0;
    let mut carrier = 0.0;
    let mut unaffected = 0.0;
    let outcomes: Vec<OffspringOutcome> = table
        .into_iter()
        .map(|((genotype, sex, phenotype), probability)| {
            match phenotype.as_str() {
                "affected" => affected += probability,
                "carrier" => carrier += probability,
                _ => unaffected += probability,
            }
            OffspringOutcome {
                genotype,
                sex,
                phenotype,
                probability,
            }
        })
        .collect();

    Ok(PedigreeSimulation {
        mode: mode.to_owned(),
        mother_genotype: mother_genotype.trim().to_owned(),
        father_genotype: father_genotype.trim().to_owned(),
        outcomes,
        affected_probability: affected,
        carrier_probability: carrier,
        unaffected_probability: unaffected,
        assumptions: vec![
            "Single-locus Mendelian segregation with independent assortment and complete penetrance.".into(),
            "Assumes zero de novo mutation rate and accurate parental genotypes.".into(),
        ],
        disclaimer: "Educational Mendelian simulation for research only — not clinical genetic counseling.".into(),
    })
}

/// Exact Hardy-Weinberg Equilibrium p-value (Wigginton, Cutler & Abecasis, Am J Hum Genet 2005).
pub fn hwe_exact_test(obs_hom1: usize, obs_hets: usize, obs_hom2: usize) -> Option<f64> {
    let n = obs_hom1 + obs_hets + obs_hom2;
    if n == 0 {
        return None;
    }
    let obs_homr = obs_hom1.min(obs_hom2);
    let rare_copies = 2 * obs_homr + obs_hets;
    if rare_copies == 0 {
        return Some(1.0);
    }
    let mut het_probs = vec![0.0f64; rare_copies + 1];
    let mut mid = (rare_copies * (2 * n - rare_copies)) / (2 * n);
    if (rare_copies & 1) != (mid & 1) {
        mid += 1;
    }
    het_probs[mid] = 1.0;
    let mut sum = 1.0;

    let mut curr_hets = mid;
    let mut curr_homr = (rare_copies - mid) / 2;
    let mut curr_homc = n - curr_hets - curr_homr;
    while curr_hets >= 2 {
        let next = het_probs[curr_hets] * (curr_hets as f64) * ((curr_hets - 1) as f64)
            / (4.0 * ((curr_homr + 1) as f64) * ((curr_homc + 1) as f64));
        het_probs[curr_hets - 2] = next;
        sum += next;
        curr_hets -= 2;
        curr_homr += 1;
        curr_homc += 1;
    }

    curr_hets = mid;
    curr_homr = (rare_copies - mid) / 2;
    curr_homc = n - curr_hets - curr_homr;
    while curr_hets + 2 <= rare_copies {
        let next = het_probs[curr_hets] * 4.0 * (curr_homr as f64) * (curr_homc as f64)
            / (((curr_hets + 2) as f64) * ((curr_hets + 1) as f64));
        het_probs[curr_hets + 2] = next;
        sum += next;
        curr_hets += 2;
        curr_homr -= 1;
        curr_homc -= 1;
    }

    let target = het_probs[obs_hets];
    let p_sum: f64 = het_probs
        .iter()
        .filter(|&&p| p <= target + 1e-12 * target)
        .sum();
    Some((p_sum / sum).min(1.0))
}

pub fn analyze_vcf_population(vcf_path: &Path) -> Result<PopulationAnalysisResult, Error> {
    let (sha256, _) = formats::hash_regular_file(vcf_path)?;
    let mut file = local_file::open_regular(vcf_path)?;
    let mut magic = [0u8; 2];
    let n = file.read(&mut magic)?;
    drop(file);
    let file = local_file::open_regular(vcf_path)?;
    let reader: Box<dyn BufRead> = if n == 2 && magic == [0x1f, 0x8b] {
        Box::new(BufReader::new(MultiGzDecoder::new(BufReader::new(file))))
    } else {
        Box::new(BufReader::new(file))
    };

    let mut sample_count = 0usize;
    let mut loci = Vec::new();
    let mut skipped_multi = 0usize;

    for line in reader.lines() {
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() || line.starts_with("##") {
            continue;
        }
        if line.starts_with("#CHROM\t") {
            let cols: Vec<_> = line.split('\t').collect();
            if cols.len() < 10 {
                return Err(Error::Invalid(
                    "Population analysis requires a VCF with sample genotype columns.",
                ));
            }
            sample_count = cols.len() - 9;
            if sample_count > 100 {
                return Err(Error::Invalid("Population VCF exceeds 100-sample limit."));
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if sample_count == 0 {
            return Err(Error::Invalid("Missing #CHROM header in VCF."));
        }
        let cols: Vec<_> = line.split('\t').collect();
        if cols.len() < 9 + sample_count {
            continue;
        }
        if cols[4].contains(',') {
            skipped_multi += 1;
            continue;
        }
        let pos = cols[1]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid VCF POS."))?;
        let gt_idx = cols[8].split(':').position(|k| k == "GT");
        let (mut n_aa, mut n_ab, mut n_bb, mut n_missing) = (0usize, 0usize, 0usize, 0usize);
        for sample_field in &cols[9..(9 + sample_count)] {
            let gt = gt_idx
                .and_then(|idx| sample_field.split(':').nth(idx))
                .unwrap_or(".");
            match gt {
                "0/0" | "0|0" => n_aa += 1,
                "0/1" | "1/0" | "0|1" | "1|0" => n_ab += 1,
                "1/1" | "1|1" => n_bb += 1,
                _ => n_missing += 1,
            }
        }
        let n_called = n_aa + n_ab + n_bb;
        let ac_ref = 2 * n_aa + n_ab;
        let ac_alt = 2 * n_bb + n_ab;
        let an = 2 * n_called;
        let af = (an > 0).then(|| ac_alt as f64 / an as f64);
        let maf = af.map(|p| p.min(1.0 - p));
        let ho = (n_called > 0).then(|| n_ab as f64 / n_called as f64);
        let he = af.map(|p| 2.0 * p * (1.0 - p));
        let chi_square = match (af, n_called) {
            (Some(p), n) if n > 0 && p > 0.0 && p < 1.0 => {
                let q = 1.0 - p;
                let nf = n as f64;
                let e_aa = nf * q * q;
                let e_ab = nf * 2.0 * p * q;
                let e_bb = nf * p * p;
                Some(
                    (n_aa as f64 - e_aa).powi(2) / e_aa
                        + (n_ab as f64 - e_ab).powi(2) / e_ab
                        + (n_bb as f64 - e_bb).powi(2) / e_bb,
                )
            }
            _ => None,
        };
        let hwe_exact_p = hwe_exact_test(n_aa, n_ab, n_bb);
        loci.push(PopulationVariantStat {
            chromosome: cols[0].to_owned(),
            position: pos,
            id: cols[2].to_owned(),
            reference: cols[3].to_owned(),
            alternate: cols[4].to_owned(),
            n_called,
            n_missing,
            missing_rate: n_missing as f64 / sample_count as f64,
            n_aa,
            n_ab,
            n_bb,
            ac_ref,
            ac_alt,
            an,
            af,
            maf,
            ho,
            he,
            chi_square,
            hwe_exact_p,
        });
        if loci.len() >= 10_000 {
            break;
        }
    }

    if loci.is_empty() {
        return Err(Error::Invalid("No biallelic diploid loci found in VCF."));
    }

    Ok(PopulationAnalysisResult {
        input_sha256: sha256,
        sample_count,
        variants_analyzed: loci.len(),
        variants_skipped_multiallelic: skipped_multi,
        loci,
        assumptions: vec![
            "Diploid biallelic loci; multiallelic records are excluded and reported separately."
                .into(),
            "Small sample sizes reduce statistical power for Hardy-Weinberg departure testing."
                .into(),
        ],
    })
}
