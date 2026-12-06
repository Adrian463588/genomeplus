//! GIAB regional small-variant concordance benchmark and external bioinformatics tool detection.
use crate::{Error, browser, formats, local_file, process_util};
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    io::{BufRead, BufReader, Read},
    path::Path,
    time::Duration,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExternalToolStatus {
    pub wsl_available: bool,
    pub samtools: Option<String>,
    pub bcftools: Option<String>,
    pub minimap2: Option<String>,
    pub pydeseq2: Option<String>,
    pub r_deseq2: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct StratifiedMetrics {
    pub tp: usize,
    pub fp: usize,
    pub fn_count: usize,
    pub precision: Option<f64>,
    pub recall: Option<f64>,
    pub f1: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GiabBenchmarkResult {
    pub region: String,
    pub assembly: String,
    pub method: String,
    pub confident_bases: u64,
    pub snv: StratifiedMetrics,
    pub indel: StratifiedMetrics,
    pub calls_total_in_region: usize,
    pub truth_total_in_region: usize,
    pub excluded_complex_records: usize,
    pub input_sha256: std::collections::BTreeMap<String, String>,
    pub limitations: Vec<String>,
}

pub fn detect_external_tools(repo_root: &Path) -> ExternalToolStatus {
    let pydeseq2 = detect_pydeseq2(repo_root);
    let hts_root = repo_root.join("output/hts-tools/root");
    let wsl_available = process_util::wsl_is_available();

    let (samtools, bcftools, minimap2, r_deseq2) = if wsl_available {
        (
            probe_wsl_tool(&hts_root, "samtools"),
            probe_wsl_tool(&hts_root, "bcftools"),
            probe_wsl_tool(&hts_root, "minimap2"),
            probe_wsl_r_deseq2(),
        )
    } else {
        (None, None, None, None)
    };

    ExternalToolStatus {
        wsl_available,
        samtools,
        bcftools,
        minimap2,
        pydeseq2,
        r_deseq2,
    }
}

fn detect_pydeseq2(repo_root: &Path) -> Option<String> {
    let py = repo_root.join("output/rna-venv/Scripts/python.exe");
    if !py.is_file() {
        return None;
    }
    let mut cmd = process_util::hidden_command(py);
    cmd.args([
        "-c",
        "import pydeseq2; print(f'PyDESeq2 {pydeseq2.__version__}')",
    ]);
    let out =
        process_util::run_output_with_timeout(&mut cmd, Duration::from_secs(10), 64 * 1024).ok()?;
    if out.status.success() {
        let s = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        (!s.is_empty()).then_some(s)
    } else {
        None
    }
}

fn probe_wsl_tool(hts_root: &Path, name: &str) -> Option<String> {
    let bin = hts_root.join("usr/bin").join(name);
    let cmd = if bin.is_file() {
        let wsl_root = to_wsl_path(hts_root)?;
        format!(
            "LD_LIBRARY_PATH='{wsl_root}/usr/lib/x86_64-linux-gnu' '{wsl_root}/usr/bin/{name}' --version 2>&1 | head -n 1"
        )
    } else {
        format!("command -v {name} >/dev/null 2>&1 && {name} --version 2>&1 | head -n 1")
    };
    let mut cmd_exec = process_util::hidden_command(process_util::wsl_executable());
    cmd_exec.args(["bash", "-lc", &cmd]);
    let out =
        process_util::run_output_with_timeout(&mut cmd_exec, Duration::from_secs(10), 64 * 1024)
            .ok()?;
    if out.status.success() {
        let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        (!text.is_empty()).then_some(text)
    } else {
        None
    }
}

fn probe_wsl_r_deseq2() -> Option<String> {
    let mut cmd = process_util::hidden_command(process_util::wsl_executable());
    cmd.args([
        "bash",
        "-lc",
        "command -v Rscript >/dev/null 2>&1 && Rscript -e \"cat(as.character(packageVersion('DESeq2')))\"",
    ]);
    let out =
        process_util::run_output_with_timeout(&mut cmd, Duration::from_secs(10), 64 * 1024).ok()?;
    if out.status.success() {
        let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        (!text.is_empty()).then_some(format!("R DESeq2 {text}"))
    } else {
        None
    }
}

pub fn to_wsl_path(path: &Path) -> Option<String> {
    let s = path.to_string_lossy();
    let bytes = s.as_bytes();
    if bytes.len() >= 3 && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/') {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        let rest = s[3..].replace('\\', "/");
        Some(format!("/mnt/{drive}/{rest}"))
    } else {
        None
    }
}

fn open_vcf_or_bed(path: &Path) -> Result<Box<dyn BufRead>, Error> {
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

fn load_clipped_bed(
    bed_path: &Path,
    contig: &str,
    beg: u64,
    end: u64,
) -> Result<Vec<(u64, u64)>, Error> {
    let reader = open_vcf_or_bed(bed_path)?;
    let mut intervals = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty()
            || line.starts_with('#')
            || line.starts_with("track ")
            || line.starts_with("browser ")
        {
            continue;
        }
        let cols: Vec<_> = line.split('\t').collect();
        if cols.len() < 3 || cols[0] != contig {
            continue;
        }
        let s = cols[1]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid BED start in confidence regions."))?;
        let e = cols[2]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid BED end in confidence regions."))?;
        if s < end && e > beg {
            let cs = s.max(beg);
            let ce = e.min(end);
            if cs < ce {
                intervals.push((cs, ce));
            }
        }
    }
    intervals.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::with_capacity(intervals.len());
    for (s, e) in intervals {
        if let Some((_, last_e)) = merged.last_mut()
            && s <= *last_e
        {
            *last_e = (*last_e).max(e);
        } else {
            merged.push((s, e));
        }
    }
    Ok(merged)
}

fn in_intervals(pos_0based: u64, intervals: &[(u64, u64)]) -> bool {
    let idx = intervals.partition_point(|&(s, _)| s <= pos_0based);
    idx > 0 && pos_0based < intervals[idx - 1].1
}

#[derive(Hash, PartialEq, Eq, Clone)]
struct Allele {
    chrom: String,
    pos: u64,
    ref_allele: String,
    alt_allele: String,
}

fn load_region_alleles(
    vcf_path: &Path,
    contig: &str,
    beg_0based: u64,
    end_0based: u64,
    intervals: &[(u64, u64)],
    truth_pass_filter: bool,
) -> Result<(HashSet<Allele>, usize, Option<String>), Error> {
    let reader = open_vcf_or_bed(vcf_path)?;
    let mut set = HashSet::new();
    let mut excluded = 0usize;
    let mut declared_ref = None;
    for line in reader.lines() {
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            continue;
        }
        if let Some(val) = line.strip_prefix("##reference=") {
            declared_ref = Some(val.to_owned());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        let cols: Vec<_> = line.split('\t').collect();
        if cols.len() < 7 || cols[0] != contig {
            continue;
        }
        let pos_1based = cols[1]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid VCF POS during benchmark."))?;
        if pos_1based == 0 {
            continue;
        }
        let pos0 = pos_1based - 1;
        if pos0 < beg_0based || pos0 >= end_0based || !in_intervals(pos0, intervals) {
            continue;
        }
        if truth_pass_filter && cols[6] != "PASS" && cols[6] != "." {
            continue;
        }
        let ref_a = cols[3];
        for alt_a in cols[4].split(',') {
            let valid_bases = ref_a
                .bytes()
                .chain(alt_a.bytes())
                .all(|b| matches!(b, b'A' | b'C' | b'G' | b'T'));
            if valid_bases && (ref_a.len() == 1 || alt_a.len() == 1) {
                set.insert(Allele {
                    chrom: contig.to_owned(),
                    pos: pos_1based,
                    ref_allele: ref_a.to_owned(),
                    alt_allele: alt_a.to_owned(),
                });
            } else {
                excluded += 1;
            }
        }
    }
    Ok((set, excluded, declared_ref))
}

fn stratify(query: &HashSet<Allele>, truth: &HashSet<Allele>, snv: bool) -> StratifiedMetrics {
    let q: HashSet<&Allele> = query
        .iter()
        .filter(|a| (a.ref_allele.len() == 1 && a.alt_allele.len() == 1) == snv)
        .collect();
    let t: HashSet<&Allele> = truth
        .iter()
        .filter(|a| (a.ref_allele.len() == 1 && a.alt_allele.len() == 1) == snv)
        .collect();
    let tp = q.intersection(&t).count();
    let fp = q.difference(&t).count();
    let fn_count = t.difference(&q).count();
    let precision = (tp + fp > 0).then(|| tp as f64 / (tp + fp) as f64);
    let recall = (tp + fn_count > 0).then(|| tp as f64 / (tp + fn_count) as f64);
    let f1 =
        (2 * tp + fp + fn_count > 0).then(|| (2 * tp) as f64 / (2 * tp + fp + fn_count) as f64);
    StratifiedMetrics {
        tp,
        fp,
        fn_count,
        precision,
        recall,
        f1,
    }
}

pub fn run_giab_concordance(
    calls_vcf: &Path,
    truth_vcf: &Path,
    confidence_bed: &Path,
    region: &str,
    assembly: &str,
) -> Result<GiabBenchmarkResult, Error> {
    let (contig, start_1based, end_1based) = browser::parse_region(region)?;
    let beg0 = start_1based - 1;
    let end0 = end_1based;
    let canonical_region = format!("{contig}:{start_1based}-{end_1based}");

    let (calls_sha, _) = formats::hash_regular_file(calls_vcf)?;
    let (truth_sha, _) = formats::hash_regular_file(truth_vcf)?;
    let (bed_sha, _) = formats::hash_regular_file(confidence_bed)?;

    if calls_sha == truth_sha {
        return Err(Error::Invalid(
            "Query calls and truth VCF cannot be the exact same file.",
        ));
    }

    let intervals = load_clipped_bed(confidence_bed, &contig, beg0, end0)?;
    if intervals.is_empty() {
        return Err(Error::Invalid(
            "Confidence BED has no intervals overlapping the selected region.",
        ));
    }
    let confident_bases: u64 = intervals.iter().map(|(s, e)| e - s).sum();

    let (query_alleles, ex_q, ref_q) =
        load_region_alleles(calls_vcf, &contig, beg0, end0, &intervals, false)?;
    let (truth_alleles, ex_t, ref_t) =
        load_region_alleles(truth_vcf, &contig, beg0, end0, &intervals, true)?;

    if let (Some(rq), Some(rt)) = (
        ref_q.as_deref().and_then(formats::normalize_assembly_tag),
        ref_t.as_deref().and_then(formats::normalize_assembly_tag),
    ) && rq != rt
    {
        return Err(Error::Invalid(
            "Calls and truth VCFs declare incompatible reference assemblies.",
        ));
    }

    if query_alleles.is_empty() || truth_alleles.is_empty() {
        return Err(Error::Invalid(
            "Concordance requires both query calls and truth variants in the confident region.",
        ));
    }

    let mut input_sha256 = std::collections::BTreeMap::new();
    if let Some(name) = calls_vcf.file_name().and_then(|s| s.to_str()) {
        input_sha256.insert(name.to_owned(), calls_sha);
    }
    if let Some(name) = truth_vcf.file_name().and_then(|s| s.to_str()) {
        input_sha256.insert(name.to_owned(), truth_sha);
    }
    if let Some(name) = confidence_bed.file_name().and_then(|s| s.to_str()) {
        input_sha256.insert(name.to_owned(), bed_sha);
    }

    Ok(GiabBenchmarkResult {
        region: canonical_region,
        assembly: assembly.to_owned(),
        method: "Exact normalized allele concordance inside clipped confidence BED (simple SNV and indel records)".into(),
        confident_bases,
        snv: stratify(&query_alleles, &truth_alleles, true),
        indel: stratify(&query_alleles, &truth_alleles, false),
        calls_total_in_region: query_alleles.len(),
        truth_total_in_region: truth_alleles.len(),
        excluded_complex_records: ex_q + ex_t,
        input_sha256,
        limitations: vec![
            "Subset-region benchmark metrics do not establish whole-genome variant calling accuracy.".into(),
            "Exact allele matching excludes haplotype-equivalent complex representations and genotype zygosity comparison.".into(),
        ],
    })
}
