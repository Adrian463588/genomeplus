//! ClinVar GRCh38 exact allele annotation and optional licensed predictive score joiner.
use crate::{Error, formats, local_file};
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{BufRead, BufReader, Read},
    path::Path,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AlleleKey {
    pub chromosome: String,
    pub position: u64,
    pub reference: String,
    pub alternate: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClinVarEvidence {
    pub variation_id: String,
    pub submitted_significance: Option<String>,
    pub review_status: Option<String>,
    pub conditions: Option<String>,
    pub conflict_details: Option<String>,
    pub has_conflict: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PredictiveScore {
    pub target: String,
    pub model_version: String,
    pub scale: String,
    pub assembly: String,
    pub license: String,
    pub score: String,
    pub disclaimer: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnnotatedVariantRecord {
    pub chromosome: String,
    pub position: u64,
    pub reference: String,
    pub alternate: String,
    pub evidence: Vec<ClinVarEvidence>,
    pub predictions: Vec<PredictiveScore>,
    pub missing_notice: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClinVarAnnotationResult {
    pub source: String,
    pub snapshot_date: String,
    pub snapshot_sha256: String,
    pub calls_sha256: String,
    pub method: String,
    pub total_calls: usize,
    pub annotated_calls: usize,
    pub conflict_calls: usize,
    pub predictions_available: bool,
    pub research_use_only: bool,
    pub limitations: Vec<String>,
    pub records: Vec<AnnotatedVariantRecord>,
}

fn open_text(path: &Path) -> Result<Box<dyn BufRead>, Error> {
    let mut file = local_file::open_regular(path)?;
    let mut magic = [0u8; 2];
    let n = file.read(&mut magic)?;
    drop(file);
    let file = local_file::open_regular(path)?;
    if n == 2 && magic == [0x1f, 0x8b] {
        Ok(Box::new(BufReader::new(MultiGzDecoder::new(
            BufReader::new(file),
        ))))
    } else {
        Ok(Box::new(BufReader::new(file)))
    }
}

fn canonical_chrom(raw: &str) -> String {
    raw.strip_prefix("chr").unwrap_or(raw).to_owned()
}

fn load_vcf_alleles(path: &Path) -> Result<BTreeSet<AlleleKey>, Error> {
    let reader = open_text(path)?;
    let mut keys = BTreeSet::new();
    for line in reader.lines() {
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<_> = line.split('\t').collect();
        if cols.len() < 5 {
            continue;
        }
        let pos = cols[1]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid VCF position in calls file."))?;
        let ref_a = cols[3];
        let alt_a = cols[4];
        if !alt_a.contains(',')
            && ref_a
                .bytes()
                .chain(alt_a.bytes())
                .all(|b| matches!(b, b'A' | b'C' | b'G' | b'T'))
        {
            keys.insert(AlleleKey {
                chromosome: canonical_chrom(cols[0]),
                position: pos,
                reference: ref_a.to_owned(),
                alternate: alt_a.to_owned(),
            });
        }
    }
    Ok(keys)
}

fn load_predictions(
    path: &Path,
    targets: &BTreeSet<AlleleKey>,
) -> Result<BTreeMap<AlleleKey, Vec<PredictiveScore>>, Error> {
    let reader = open_text(path)?;
    let mut meta = BTreeMap::new();
    let mut header: Option<Vec<String>> = None;
    let mut map: BTreeMap<AlleleKey, Vec<PredictiveScore>> = BTreeMap::new();
    for line in reader.lines() {
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            continue;
        }
        if let Some(comment) = line.strip_prefix('#') {
            if let Some((k, v)) = comment.split_once('=') {
                meta.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
            }
            continue;
        }
        let cols: Vec<_> = line.split('\t').collect();
        if header.is_none() {
            header = Some(cols.into_iter().map(str::to_owned).collect());
            continue;
        }
        if cols.len() < 5 {
            continue;
        }
        let h = header.as_ref().unwrap();
        let idx = |name: &str| h.iter().position(|c| c == name);
        let (Some(ic), Some(ip), Some(ir), Some(ia), Some(is)) = (
            idx("chrom"),
            idx("pos"),
            idx("ref"),
            idx("alt"),
            idx("score"),
        ) else {
            return Err(Error::Invalid(
                "Prediction TSV missing required columns (chrom, pos, ref, alt, score).",
            ));
        };
        let Ok(pos) = cols[ip].parse::<u64>() else {
            continue;
        };
        let key = AlleleKey {
            chromosome: canonical_chrom(cols[ic]),
            position: pos,
            reference: cols[ir].to_owned(),
            alternate: cols[ia].to_owned(),
        };
        if targets.contains(&key) {
            map.entry(key).or_default().push(PredictiveScore {
                target: meta
                    .get("target")
                    .cloned()
                    .unwrap_or_else(|| "unknown".into()),
                model_version: meta
                    .get("model_version")
                    .cloned()
                    .unwrap_or_else(|| "unknown".into()),
                scale: meta
                    .get("scale")
                    .cloned()
                    .unwrap_or_else(|| "uncalibrated".into()),
                assembly: meta
                    .get("assembly")
                    .cloned()
                    .unwrap_or_else(|| "GRCh38".into()),
                license: meta
                    .get("license")
                    .cloned()
                    .unwrap_or_else(|| "unspecified".into()),
                score: cols[is].to_owned(),
                disclaimer: "Computational research score only — not a clinical classification."
                    .into(),
            });
        }
    }
    Ok(map)
}

pub fn annotate_with_clinvar(
    calls_vcf: &Path,
    clinvar_vcf: &Path,
    prediction_tsv: Option<&Path>,
) -> Result<ClinVarAnnotationResult, Error> {
    let (calls_sha, _) = formats::hash_regular_file(calls_vcf)?;
    let (snapshot_sha, _) = formats::hash_regular_file(clinvar_vcf)?;

    let targets = load_vcf_alleles(calls_vcf)?;
    if targets.is_empty() {
        return Err(Error::Invalid(
            "No normalized biallelic ACGT records found in the input VCF.",
        ));
    }

    let reader = open_text(clinvar_vcf)?;
    let mut is_grch38 = false;
    let mut snapshot_date = None;
    let mut annotations: BTreeMap<AlleleKey, Vec<ClinVarEvidence>> = BTreeMap::new();

    for line in reader.lines() {
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            continue;
        }
        if let Some(val) = line.strip_prefix("##reference=") {
            if val.contains("GRCh38") {
                is_grch38 = true;
            }
            continue;
        }
        if let Some(val) = line.strip_prefix("##fileDate=") {
            snapshot_date = Some(val.to_owned());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if !is_grch38 {
            return Err(Error::Invalid("ClinVar VCF must declare GRCh38 assembly."));
        }
        let cols: Vec<_> = line.split('\t').collect();
        if cols.len() < 8 {
            continue;
        }
        let Ok(pos) = cols[1].parse::<u64>() else {
            continue;
        };
        let key = AlleleKey {
            chromosome: canonical_chrom(cols[0]),
            position: pos,
            reference: cols[3].to_owned(),
            alternate: cols[4].to_owned(),
        };
        if !targets.contains(&key) {
            continue;
        }
        let mut clnsig = None;
        let mut clnrevstat = None;
        let mut clndn = None;
        let mut clnsigconf = None;
        for part in cols[7].split(';') {
            if let Some((k, v)) = part.split_once('=') {
                match k {
                    "CLNSIG" => clnsig = Some(v.to_owned()),
                    "CLNREVSTAT" => clnrevstat = Some(v.to_owned()),
                    "CLNDN" => clndn = Some(v.to_owned()),
                    "CLNSIGCONF" => clnsigconf = Some(v.to_owned()),
                    _ => {}
                }
            }
        }
        let has_conflict = clnsigconf.is_some()
            || clnsig
                .as_deref()
                .is_some_and(|s| s.to_ascii_lowercase().contains("conflicting"));
        annotations.entry(key).or_default().push(ClinVarEvidence {
            variation_id: cols[2].to_owned(),
            submitted_significance: clnsig,
            review_status: clnrevstat,
            conditions: clndn,
            conflict_details: clnsigconf,
            has_conflict,
        });
    }

    if !is_grch38 {
        return Err(Error::Invalid("ClinVar VCF must declare GRCh38 assembly."));
    }
    let snapshot_date = snapshot_date
        .filter(|s| !s.is_empty())
        .ok_or(Error::Invalid("ClinVar VCF must declare ##fileDate."))?;

    let predictions = match prediction_tsv {
        Some(path) => load_predictions(path, &targets)?,
        None => BTreeMap::new(),
    };

    let mut annotated_calls = 0usize;
    let mut conflict_calls = 0usize;
    let mut records = Vec::with_capacity(targets.len());
    for key in &targets {
        let ev = annotations.get(key).cloned().unwrap_or_default();
        let preds = predictions.get(key).cloned().unwrap_or_default();
        if !ev.is_empty() {
            annotated_calls += 1;
            if ev.iter().any(|e| e.has_conflict) {
                conflict_calls += 1;
            }
        }
        let missing_notice = ev.is_empty().then(|| {
            "No exact allele match in this ClinVar snapshot; absence of a record is not evidence of benignity.".to_owned()
        });
        records.push(AnnotatedVariantRecord {
            chromosome: key.chromosome.clone(),
            position: key.position,
            reference: key.reference.clone(),
            alternate: key.alternate.clone(),
            evidence: ev,
            predictions: preds,
            missing_notice,
        });
    }

    Ok(ClinVarAnnotationResult {
        source: "NCBI ClinVar GRCh38 VCF".into(),
        snapshot_date,
        snapshot_sha256: snapshot_sha,
        calls_sha256: calls_sha,
        method: "Exact normalized chromosome, 1-based position, REF and ALT allele join".into(),
        total_calls: targets.len(),
        annotated_calls,
        conflict_calls,
        predictions_available: prediction_tsv.is_some(),
        research_use_only: true,
        limitations: vec![
            "ClinVar aggregates submitted interpretations and is not a clinical diagnosis.".into(),
            "Multi-allelic ClinVar records require explicit per-allele splitting before joining."
                .into(),
            "Absence from a regional ClinVar snapshot does not imply benign status.".into(),
        ],
        records,
    })
}
