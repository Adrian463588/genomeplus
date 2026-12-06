//! AG3 DeepVariant adapter (`R02 google/deepvariant`, BSD-3-Clause),
//! published model registry with strict species guard, and gVCF `<*>` non-variant inspector.

use crate::{Error, local_file, process_util};
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Read},
    path::Path,
    time::Duration,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DeepVariantModelProfile {
    pub model_type: String,
    pub version: String,
    pub supported_species: String,
    pub modality: String,
    pub published_hg003_snp_f1: Option<f64>,
    pub published_hg003_indel_f1: Option<f64>,
    pub provenance_note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DeepVariantCapability {
    pub available: bool,
    pub runtime: String,
    pub docker_image: Option<String>,
    pub binary_path: Option<String>,
    pub hardware_warning: String,
    pub prerequisite_note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DeepVariantPreflightReport {
    pub ready_to_run: bool,
    pub model_type: String,
    pub organism: String,
    pub species_guard_passed: bool,
    pub custom_checkpoint_supplied: bool,
    pub runtime: String,
    pub fai_present: bool,
    pub bai_present: bool,
    pub argv_preview: Vec<String>,
    pub blocker_reason: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct GvcfBlockSummary {
    pub file_name: String,
    pub sample_names: Vec<String>,
    pub has_unspecified_alt_header: bool,
    pub has_end_info_header: bool,
    pub total_records: u64,
    pub variant_records: u64,
    pub nonvariant_ref_blocks: u64,
    pub ref_block_span_bp: u64,
    pub missing_gt_records: u64,
    pub mean_gq: Option<f64>,
}

/// Official `DeepVariant 1.10.0` pretrained release profiles with upstream benchmark attribution (`R02 metrics.md`).
pub fn list_deepvariant_models() -> Vec<DeepVariantModelProfile> {
    vec![
        DeepVariantModelProfile {
            model_type: "WGS".into(),
            version: "1.10.0".into(),
            supported_species: "Homo sapiens".into(),
            modality: "Illumina PCR-free short-read WGS".into(),
            published_hg003_snp_f1: Some(0.996136),
            published_hg003_indel_f1: Some(0.995980),
            provenance_note:
                "Published R02 metrics.md (HG003 benchmark on n2-standard-96; not host-executed)."
                    .into(),
        },
        DeepVariantModelProfile {
            model_type: "WES".into(),
            version: "1.10.0".into(),
            supported_species: "Homo sapiens".into(),
            modality: "Illumina Whole Exome Capture".into(),
            published_hg003_snp_f1: Some(0.992926),
            published_hg003_indel_f1: Some(0.983280),
            provenance_note: "Published R02 metrics.md (HG003 exome benchmark).".into(),
        },
        DeepVariantModelProfile {
            model_type: "PACBIO".into(),
            version: "1.10.0".into(),
            supported_species: "Homo sapiens".into(),
            modality: "PacBio HiFi CCS long reads".into(),
            published_hg003_snp_f1: Some(0.998520),
            published_hg003_indel_f1: Some(0.994173),
            provenance_note: "Published R02 metrics.md (HG003 PacBio benchmark).".into(),
        },
        DeepVariantModelProfile {
            model_type: "ONT_R104".into(),
            version: "1.10.0".into(),
            supported_species: "Homo sapiens".into(),
            modality: "Oxford Nanopore R10.4.1 simplex".into(),
            published_hg003_snp_f1: Some(0.998451),
            published_hg003_indel_f1: Some(0.930243),
            provenance_note: "Published R02 metrics.md (HG003 ONT R10.4 benchmark).".into(),
        },
        DeepVariantModelProfile {
            model_type: "HYBRID_PACBIO_ILLUMINA".into(),
            version: "1.10.0".into(),
            supported_species: "Homo sapiens".into(),
            modality: "Hybrid PacBio HiFi + Illumina".into(),
            published_hg003_snp_f1: Some(0.999199),
            published_hg003_indel_f1: Some(0.996838),
            provenance_note: "Published R02 metrics.md (HG003 hybrid benchmark).".into(),
        },
        DeepVariantModelProfile {
            model_type: "MASSEQ".into(),
            version: "1.10.0".into(),
            supported_species: "Homo sapiens".into(),
            modality: "PacBio MAS-Seq / Kinnex RNA isoform sequencing".into(),
            published_hg003_snp_f1: None,
            published_hg003_indel_f1: None,
            provenance_note: "R02 DeepVariant 1.10.0 release RNA model.".into(),
        },
        DeepVariantModelProfile {
            model_type: "RNASEQ".into(),
            version: "1.10.0".into(),
            supported_species: "Homo sapiens".into(),
            modality: "Illumina RNA-seq short reads".into(),
            published_hg003_snp_f1: None,
            published_hg003_indel_f1: None,
            provenance_note: "Published R02 metrics.md reports HG005 RNA-seq SNP F1 0.9516.".into(),
        },
    ]
}

/// Probes Docker image (`google/deepvariant`) and WSL2 Linux runtime without guessing availability.
pub fn detect_deepvariant() -> DeepVariantCapability {
    let hw_warn = "DeepVariant requires a Linux x86_64/AVX container (google/deepvariant:1.10.0); whole-genome inference typically exceeds 16 GB Windows x64 RAM limits unless restricted to targeted --regions.".to_owned();

    let mut docker_cmd = process_util::hidden_command("docker");
    docker_cmd.args([
        "images",
        "--format",
        "{{.Repository}}:{{.Tag}}",
        "google/deepvariant",
    ]);
    if let Ok(out) =
        process_util::run_output_with_timeout(&mut docker_cmd, Duration::from_secs(8), 64 * 1024)
        && out.status.success()
    {
        let imgs = String::from_utf8_lossy(&out.stdout);
        if let Some(first_img) = imgs.lines().map(str::trim).find(|l| !l.is_empty()) {
            return DeepVariantCapability {
                available: true,
                runtime: "docker".into(),
                docker_image: Some(first_img.to_owned()),
                binary_path: None,
                hardware_warning: hw_warn,
                prerequisite_note: format!("Detected local Docker image '{first_img}'."),
            };
        }
    }

    if process_util::wsl_is_available() {
        let mut wsl_cmd = process_util::hidden_command(process_util::wsl_executable());
        wsl_cmd.args(["-e", "which", "run_deepvariant"]);
        if let Ok(out) =
            process_util::run_output_with_timeout(&mut wsl_cmd, Duration::from_secs(10), 64 * 1024)
            && out.status.success()
        {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            if !p.is_empty() {
                return DeepVariantCapability {
                    available: true,
                    runtime: "wsl".into(),
                    docker_image: None,
                    binary_path: Some(p),
                    hardware_warning: hw_warn,
                    prerequisite_note: "Detected run_deepvariant inside WSL2.".into(),
                };
            }
        }
    }

    DeepVariantCapability {
        available: false,
        runtime: "unavailable".into(),
        docker_image: None,
        binary_path: None,
        hardware_warning: hw_warn,
        prerequisite_note: "Neither Docker image google/deepvariant nor WSL2 run_deepvariant is installed. Pull google/deepvariant:1.10.0 (Docker Desktop) to run external calling; existing BCFtools/GIAB tools remain unaffected.".into(),
    }
}

fn is_human_organism(org: &str) -> bool {
    let low = org.trim().to_ascii_lowercase();
    matches!(
        low.as_str(),
        "homo sapiens" | "human" | "hsapiens" | "grch38" | "grch37" | "hg38" | "hg19"
    )
}

/// Validates DeepVariant preflight inputs (`organism`, `custom_checkpoint`, `.fai`, `.bai`, runtime)
/// and blocks unsupported non-human species unless an explicit custom model checkpoint is supplied.
pub fn validate_deepvariant_preflight(
    bam_path: &Path,
    fasta_path: &Path,
    model_type: &str,
    organism: &str,
    custom_checkpoint: Option<&str>,
) -> Result<DeepVariantPreflightReport, Error> {
    let valid_model = list_deepvariant_models()
        .iter()
        .any(|m| m.model_type.eq_ignore_ascii_case(model_type.trim()));
    if !valid_model && custom_checkpoint.is_none_or(|c| c.trim().is_empty()) {
        return Err(Error::Invalid(
            "Unsupported DeepVariant model_type without a custom checkpoint.",
        ));
    }

    let _ = local_file::open_regular(bam_path)?;
    let _ = local_file::open_regular(fasta_path)?;

    let fai_present = Path::new(&format!("{}.fai", fasta_path.display())).is_file();
    let bai_present = Path::new(&format!("{}.bai", bam_path.display())).is_file()
        || bam_path.with_extension("bai").is_file();

    let custom_supplied = custom_checkpoint.is_some_and(|c| !c.trim().is_empty());
    let human_ok = is_human_organism(organism);
    let species_guard_passed = human_ok || custom_supplied;
    let cap = detect_deepvariant();

    let mut blocker_reason = None;
    if !species_guard_passed {
        blocker_reason = Some(format!(
            "E_SPECIES_MODEL_UNSUPPORTED: Built-in DeepVariant model '{model_type}' is calibrated for Homo sapiens only; organism '{organism}' requires an explicit custom_checkpoint."
        ));
    } else if !fai_present || !bai_present {
        blocker_reason = Some("Missing .fai reference index or .bai alignment index.".into());
    } else if !cap.available {
        blocker_reason = Some(cap.prerequisite_note.clone());
    }

    let mut argv = vec![
        "/opt/deepvariant/bin/run_deepvariant".to_owned(),
        format!("--model_type={}", model_type.trim().to_ascii_uppercase()),
        format!(
            "--ref={}",
            fasta_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("ref.fa")
        ),
        format!(
            "--reads={}",
            bam_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("reads.bam")
        ),
        "--output_vcf=output.vcf.gz".into(),
        "--output_gvcf=output.g.vcf.gz".into(),
    ];
    if let Some(ckpt) = custom_checkpoint.filter(|c| !c.trim().is_empty()) {
        argv.push(format!("--customized_model={ckpt}"));
    }

    let ready_to_run = species_guard_passed && fai_present && bai_present && cap.available;

    Ok(DeepVariantPreflightReport {
        ready_to_run,
        model_type: model_type.trim().to_ascii_uppercase(),
        organism: organism.trim().to_owned(),
        species_guard_passed,
        custom_checkpoint_supplied: custom_supplied,
        runtime: cap.runtime,
        fai_present,
        bai_present,
        argv_preview: argv,
        blocker_reason,
    })
}

/// Streams a local `.g.vcf` / `.vcf` / `.vcf.gz` file and reports gVCF `<*>` reference blocks,
/// variant counts, `INFO/END` span, and missing-genotype totals without coercing `./.` to `0/0`.
pub fn inspect_gvcf(path: &Path) -> Result<GvcfBlockSummary, Error> {
    let mut f = local_file::open_regular(path)?;
    if f.metadata()?.len() > local_file::MAX_IMPORT_BYTES {
        return Err(Error::Invalid("gVCF input exceeds 4 GiB limit."));
    }
    let mut magic = [0u8; 2];
    let n = f.read(&mut magic)?;
    drop(f);
    let f2 = local_file::open_regular(path)?;
    let mut reader: Box<dyn BufRead> = if n == 2 && magic == [0x1f, 0x8b] {
        Box::new(BufReader::new(MultiGzDecoder::new(BufReader::new(f2))))
    } else {
        Box::new(BufReader::new(f2))
    };

    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("variants.g.vcf")
        .to_owned();
    let mut line = String::new();
    let mut sample_names = Vec::new();
    let mut has_unspecified_alt_header = false;
    let mut has_end_info_header = false;

    let mut total_records = 0u64;
    let mut variant_records = 0u64;
    let mut nonvariant_ref_blocks = 0u64;
    let mut ref_block_span_bp = 0u64;
    let mut missing_gt_records = 0u64;
    let mut gq_sum = 0.0f64;
    let mut gq_count = 0u64;

    loop {
        line.clear();
        let read = reader.read_line(&mut line)?;
        if read == 0 {
            break;
        }
        let s = line.trim_end_matches(['\r', '\n']);
        if s.is_empty() {
            continue;
        }
        if s.starts_with("##") {
            if s.contains("##ALT=<ID=*") || s.contains("##ALT=<ID=NON_REF") {
                has_unspecified_alt_header = true;
            }
            if s.contains("INFO=<ID=END") {
                has_end_info_header = true;
            }
            continue;
        }
        if s.starts_with("#CHROM") {
            let cols: Vec<&str> = s.split('\t').collect();
            if cols.len() > 9 {
                sample_names = cols[9..].iter().map(|c| (*c).to_owned()).collect();
            }
            continue;
        }
        let cols: Vec<&str> = s.split('\t').collect();
        if cols.len() < 8 {
            return Err(Error::Invalid("Malformed VCF/gVCF line (< 8 TAB columns)."));
        }
        let pos: u64 = cols[1]
            .parse()
            .map_err(|_| Error::Invalid("Malformed VCF/gVCF POS integer."))?;
        let alt = cols[4];
        let info = cols[7];

        total_records += 1;
        let is_ref_block = alt == "<*>" || alt == "<NON_REF>" || alt == ".";
        if is_ref_block {
            nonvariant_ref_blocks += 1;
            let end_val = info
                .split(';')
                .find_map(|kv| kv.strip_prefix("END="))
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(pos);
            if end_val >= pos {
                ref_block_span_bp += end_val - pos + 1;
            }
        } else {
            variant_records += 1;
        }

        if cols.len() >= 10 {
            let fmt_keys: Vec<&str> = cols[8].split(':').collect();
            let sample_vals: Vec<&str> = cols[9].split(':').collect();
            if let Some(gt_idx) = fmt_keys.iter().position(|k| *k == "GT")
                && let Some(gt) = sample_vals.get(gt_idx)
                && (*gt == "." || *gt == "./." || *gt == ".|.")
            {
                missing_gt_records += 1;
            }
            if let Some(gq_idx) = fmt_keys.iter().position(|k| *k == "GQ")
                && let Some(gq_raw) = sample_vals.get(gq_idx)
                && let Ok(gq) = gq_raw.parse::<f64>()
                && gq.is_finite()
            {
                gq_sum += gq;
                gq_count += 1;
            }
        }
    }

    if total_records == 0 && sample_names.is_empty() && !has_end_info_header {
        return Err(Error::Invalid(
            "File did not contain a valid VCF/gVCF header or records.",
        ));
    }

    Ok(GvcfBlockSummary {
        file_name,
        sample_names,
        has_unspecified_alt_header,
        has_end_info_header,
        total_records,
        variant_records,
        nonvariant_ref_blocks,
        ref_block_span_bp,
        missing_gt_records,
        mean_gq: (gq_count > 0).then(|| gq_sum / gq_count as f64),
    })
}
