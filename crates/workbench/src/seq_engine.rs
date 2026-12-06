//! Pure-Rust AG2 Sequence Engine (`R11 BioKIT` clean-room incremental utilities
//! + `R06 bwa-mem3` capability-gated external alignment adapter & SAM summary).

use crate::{Error, benchmark, local_file, process_util};
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    process::Stdio,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::Duration,
};

const MAX_LINE_BYTES: usize = 2_000_000;
const MAX_KMER_MAP_ENTRIES: usize = 500_000;
static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AssemblyCurvePoint {
    pub rank: usize,
    pub scaffold_length: u64,
    pub cumulative_length: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AssemblyMetrics {
    pub input_name: String,
    pub sha256: String,
    pub bytes: u64,
    pub scaffold_count: usize,
    pub large_scaffold_threshold_bp: u64,
    pub large_scaffold_count: usize,
    pub large_scaffold_sum_bp: u64,
    pub assembly_size: u64,
    pub longest_scaffold: u64,
    pub shortest_scaffold: u64,
    pub mean_scaffold_length: f64,
    pub n50: u64,
    pub l50: usize,
    pub n90: u64,
    pub l90: usize,
    pub count_a: u64,
    pub count_t: u64,
    pub count_c: u64,
    pub count_g: u64,
    pub count_n: u64,
    pub other_ambiguous_count: u64,
    pub canonical_bases: u64,
    pub gc_fraction_canonical: Option<f64>,
    pub gc_fraction_total_bases: Option<f64>,
    pub a_freq_total: f64,
    pub t_freq_total: f64,
    pub c_freq_total: f64,
    pub g_freq_total: f64,
    pub gc_formula_note: String,
    pub curve: Vec<AssemblyCurvePoint>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct KmerCount {
    pub kmer: String,
    pub count: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct KmerSummary {
    pub k: usize,
    pub canonical: bool,
    pub total_valid_kmers: u64,
    pub distinct_kmers: usize,
    pub truncated_to_limit: usize,
    pub entries: Vec<KmerCount>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TrimMode {
    FirstLowQualityBase,
    TailWindow,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FastqTrimResult {
    pub input_name: String,
    pub output_path: String,
    pub output_sha256: String,
    pub output_bytes: u64,
    pub min_phred: u8,
    pub min_length: usize,
    pub mode: TrimMode,
    pub reads_processed: u64,
    pub reads_kept: u64,
    pub reads_removed: u64,
    pub bases_in: u64,
    pub bases_kept: u64,
    pub mean_kept_length: f64,
    pub stdev_kept_length: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BwaMem3Capability {
    pub available: bool,
    pub runtime: String,
    pub binary_path: Option<String>,
    pub version: Option<String>,
    pub required_index_suffixes: Vec<String>,
    pub memory_budget_note: String,
    pub prerequisite_note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct IndexCompanionStatus {
    pub suffix: String,
    pub present: bool,
    pub bytes: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ReferenceIndexReport {
    pub fasta_path: String,
    pub fasta_bytes: u64,
    pub index_ready: bool,
    pub fai_present: bool,
    pub estimated_mem_mb: u64,
    pub memory_warning: Option<String>,
    pub companions: Vec<IndexCompanionStatus>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlignmentPreset {
    Default,
    CompatBwaMem2,
    CompatBwaMem,
    Fast,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SamAlignmentSummary {
    pub total_records: u64,
    pub primary_mapped: u64,
    pub unmapped: u64,
    pub secondary: u64,
    pub supplementary: u64,
    pub proper_pair: u64,
    pub mapq_ge_20: u64,
    pub mapq_0: u64,
    pub mean_mapq: f64,
    pub header_sq_count: usize,
    pub has_pg_header: bool,
}

fn open_stream_and_hash(path: &Path) -> Result<(Box<dyn BufRead>, u64, String), Error> {
    let mut file = local_file::open_regular(path)?;
    let meta_bytes = file.metadata()?.len();
    if meta_bytes > local_file::MAX_IMPORT_BYTES {
        return Err(Error::Invalid("Input sequence file exceeds 4 GiB limit."));
    }
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = std::io::Read::read(&mut file, &mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let sha = format!("{:x}", hasher.finalize());

    let f2 = local_file::open_regular(path)?;
    let mut br = BufReader::new(f2);
    let is_gz = br.fill_buf()?.starts_with(&[0x1f, 0x8b]);
    let reader: Box<dyn BufRead> = if is_gz {
        Box::new(BufReader::new(MultiGzDecoder::new(br)))
    } else {
        Box::new(br)
    };
    Ok((reader, meta_bytes, sha))
}

fn read_bounded_line(reader: &mut dyn BufRead, buf: &mut Vec<u8>) -> Result<bool, Error> {
    buf.clear();
    let mut total = 0usize;
    loop {
        let avail = reader.fill_buf()?;
        if avail.is_empty() {
            while buf.ends_with(b"\n") || buf.ends_with(b"\r") {
                buf.pop();
            }
            return Ok(total > 0);
        }
        if let Some(pos) = avail.iter().position(|&b| b == b'\n') {
            let take = pos + 1;
            if total + take > MAX_LINE_BYTES {
                return Err(Error::Invalid(
                    "Sequence line exceeds bounded 2 MB line limit.",
                ));
            }
            buf.extend_from_slice(&avail[..take]);
            reader.consume(take);
            while buf.ends_with(b"\n") || buf.ends_with(b"\r") {
                buf.pop();
            }
            return Ok(true);
        }
        let len = avail.len();
        if total + len > MAX_LINE_BYTES {
            return Err(Error::Invalid(
                "Sequence line exceeds bounded 2 MB line limit.",
            ));
        }
        buf.extend_from_slice(avail);
        total += len;
        reader.consume(len);
    }
}

/// Streams a FASTA (plain or `.gz`) and computes exact scaffold N50/L50/N90/L90,
/// explicit strict `A+C+G+T` vs total assembly GC fractions, and bounded continuity curve.
pub fn analyze_fasta(
    path: &Path,
    large_scaffold_threshold_bp: u64,
    cancel: Option<&AtomicBool>,
) -> Result<AssemblyMetrics, Error> {
    let (mut reader, bytes, sha256) = open_stream_and_hash(path)?;
    let input_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("assembly.fasta")
        .to_owned();

    let mut line = Vec::with_capacity(4096);
    let mut scaffold_lengths: Vec<u64> = Vec::new();
    let mut current_len: u64 = 0;
    let mut in_record = false;

    let mut count_a = 0u64;
    let mut count_t = 0u64;
    let mut count_c = 0u64;
    let mut count_g = 0u64;
    let mut count_n = 0u64;
    let mut other_ambiguous = 0u64;

    while read_bounded_line(&mut *reader, &mut line)? {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(Error::Cancelled);
        }
        if line.is_empty() {
            continue;
        }
        if line[0] == b'>' {
            if in_record {
                scaffold_lengths.push(current_len);
                current_len = 0;
            }
            in_record = true;
            continue;
        }
        if !in_record {
            return Err(Error::Invalid(
                "Malformed FASTA: sequence data appeared before any '>' header.",
            ));
        }
        for &raw_b in &line {
            if raw_b.is_ascii_whitespace() {
                continue;
            }
            current_len += 1;
            match raw_b.to_ascii_uppercase() {
                b'A' => count_a += 1,
                b'T' | b'U' => count_t += 1,
                b'C' => count_c += 1,
                b'G' => count_g += 1,
                b'N' => count_n += 1,
                b'R' | b'Y' | b'S' | b'W' | b'K' | b'M' | b'B' | b'D' | b'H' | b'V' | b'-'
                | b'.' => other_ambiguous += 1,
                _ => {
                    return Err(Error::Invalid(
                        "Malformed FASTA: invalid non-IUPAC nucleotide character.",
                    ));
                }
            }
        }
    }
    if in_record {
        scaffold_lengths.push(current_len);
    }
    if scaffold_lengths.is_empty() {
        return Err(Error::Invalid(
            "Malformed or empty FASTA: no '>' records found.",
        ));
    }

    scaffold_lengths.sort_unstable_by(|a, b| b.cmp(a));
    let scaffold_count = scaffold_lengths.len();
    let assembly_size: u64 = scaffold_lengths.iter().copied().sum();
    let longest_scaffold = scaffold_lengths[0];
    let shortest_scaffold = *scaffold_lengths.last().unwrap_or(&0);
    let mean_scaffold_length = assembly_size as f64 / scaffold_count as f64;

    let mut large_scaffold_count = 0usize;
    let mut large_scaffold_sum_bp = 0u64;
    for &len in &scaffold_lengths {
        if len > large_scaffold_threshold_bp {
            large_scaffold_count += 1;
            large_scaffold_sum_bp += len;
        }
    }

    let thresh_50 = (assembly_size as f64) * 0.50;
    let thresh_90 = (assembly_size as f64) * 0.90;
    let mut n50 = 0u64;
    let mut l50 = 0usize;
    let mut n90 = 0u64;
    let mut l90 = 0usize;
    let mut running = 0u64;
    for (idx, &len) in scaffold_lengths.iter().enumerate() {
        running += len;
        if l50 == 0 && (running as f64) >= thresh_50 && assembly_size > 0 {
            l50 = idx + 1;
            n50 = len;
        }
        if l90 == 0 && (running as f64) >= thresh_90 && assembly_size > 0 {
            l90 = idx + 1;
            n90 = len;
        }
    }

    let mut curve = Vec::new();
    let step = (scaffold_count / 200).max(1);
    let mut cum = 0u64;
    for (idx, &len) in scaffold_lengths.iter().enumerate() {
        cum += len;
        if idx % step == 0 || idx + 1 == scaffold_count {
            curve.push(AssemblyCurvePoint {
                rank: idx + 1,
                scaffold_length: len,
                cumulative_length: cum,
            });
        }
    }

    let canonical_bases = count_a + count_t + count_c + count_g;
    let gc_total = count_g + count_c;
    let gc_fraction_canonical =
        (canonical_bases > 0).then(|| gc_total as f64 / canonical_bases as f64);
    let gc_fraction_total_bases =
        (assembly_size > 0).then(|| gc_total as f64 / assembly_size as f64);
    let inv_size = if assembly_size > 0 {
        1.0 / (assembly_size as f64)
    } else {
        0.0
    };

    Ok(AssemblyMetrics {
        input_name,
        sha256,
        bytes,
        scaffold_count,
        large_scaffold_threshold_bp,
        large_scaffold_count,
        large_scaffold_sum_bp,
        assembly_size,
        longest_scaffold,
        shortest_scaffold,
        mean_scaffold_length,
        n50,
        l50,
        n90,
        l90,
        count_a,
        count_t,
        count_c,
        count_g,
        count_n,
        other_ambiguous_count: other_ambiguous,
        canonical_bases,
        gc_fraction_canonical,
        gc_fraction_total_bases,
        a_freq_total: count_a as f64 * inv_size,
        t_freq_total: count_t as f64 * inv_size,
        c_freq_total: count_c as f64 * inv_size,
        g_freq_total: count_g as f64 * inv_size,
        gc_formula_note: "Strict GC = (G+C)/(A+C+G+T); Total-base GC = (G+C)/assembly_size (matching BioKIT genome_assembly_metrics). Ambiguous/N bases are never treated as AT/GC.".to_owned(),
        curve,
    })
}

fn canonicalize_acgt_window(window: &[u8]) -> Vec<u8> {
    let mut rc = Vec::with_capacity(window.len());
    for &b in window.iter().rev() {
        rc.push(match b {
            b'A' => b'T',
            b'T' => b'A',
            b'C' => b'G',
            b'G' => b'C',
            _ => b,
        });
    }
    if rc.as_slice() < window {
        rc
    } else {
        window.to_vec()
    }
}

/// Computes canonical or strand-specific k-mer counts (`1 <= k <= 15`, strict `ACGT`) on a FASTA or FASTQ file.
pub fn compute_kmer_frequency(
    path: &Path,
    k: usize,
    canonical: bool,
    top_limit: usize,
    cancel: Option<&AtomicBool>,
) -> Result<KmerSummary, Error> {
    if !(1..=15).contains(&k) {
        return Err(Error::Invalid("k must be between 1 and 15."));
    }
    let limit = top_limit.clamp(1, 500);
    let (mut reader, _, _) = open_stream_and_hash(path)?;
    let mut line = Vec::with_capacity(4096);
    let mut counts: HashMap<Vec<u8>, u64> = HashMap::new();
    let mut total_valid: u64 = 0;

    let mut is_fastq: Option<bool> = None;
    let mut fq_state = 0u8;
    let mut window: Vec<u8> = Vec::with_capacity(k * 2);

    while read_bounded_line(&mut *reader, &mut line)? {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(Error::Cancelled);
        }
        if line.is_empty() {
            continue;
        }
        if is_fastq.is_none() {
            is_fastq = match line[0] {
                b'>' => Some(false),
                b'@' => Some(true),
                _ => {
                    return Err(Error::Invalid(
                        "Input must start with '>' (FASTA) or '@' (FASTQ).",
                    ));
                }
            };
        }
        if is_fastq == Some(false) {
            if line[0] == b'>' {
                window.clear();
                continue;
            }
        } else {
            let phase = fq_state % 4;
            fq_state = (fq_state + 1) % 4;
            if phase != 1 {
                if phase == 0 {
                    window.clear();
                }
                continue;
            }
        }

        for &raw_b in &line {
            if raw_b.is_ascii_whitespace() {
                continue;
            }
            let b = raw_b.to_ascii_uppercase();
            if matches!(b, b'A' | b'C' | b'G' | b'T') {
                window.push(b);
                if window.len() >= k {
                    let slice = &window[window.len() - k..];
                    let key = if canonical {
                        canonicalize_acgt_window(slice)
                    } else {
                        slice.to_vec()
                    };
                    if !counts.contains_key(&key) && counts.len() >= MAX_KMER_MAP_ENTRIES {
                        return Err(Error::Invalid(
                            "Unique k-mer table cap (500,000 entries) exceeded; reduce k or subset input.",
                        ));
                    }
                    *counts.entry(key).or_insert(0) += 1;
                    total_valid += 1;
                }
            } else {
                window.clear();
            }
        }
    }

    let distinct_kmers = counts.len();
    let mut items: Vec<(Vec<u8>, u64)> = counts.into_iter().collect();
    items.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let entries = items
        .into_iter()
        .take(limit)
        .map(|(bytes, count)| KmerCount {
            kmer: String::from_utf8_lossy(&bytes).into_owned(),
            count,
        })
        .collect();

    Ok(KmerSummary {
        k,
        canonical,
        total_valid_kmers: total_valid,
        distinct_kmers,
        truncated_to_limit: limit,
        entries,
    })
}

/// Streams a FASTQ/FASTQ.gz and applies single-end quality trimming (`FirstLowQualityBase` matches `BioKIT TrimSEFastQ`).
pub fn trim_fastq_to_file(
    input_path: &Path,
    output_path: &Path,
    min_phred: u8,
    min_length: usize,
    mode: TrimMode,
    cancel: Option<&AtomicBool>,
) -> Result<FastqTrimResult, Error> {
    if min_phred > 60 {
        return Err(Error::Invalid(
            "Minimum Phred quality threshold must be <= 60.",
        ));
    }
    if min_length == 0 {
        return Err(Error::Invalid("Minimum read length must be >= 1 bp."));
    }
    let parent = output_path.parent().ok_or(Error::Invalid(
        "Trimmed output path requires a parent directory.",
    ))?;
    fs::create_dir_all(parent)?;

    let (mut reader, _, _) = open_stream_and_hash(input_path)?;
    let input_name = input_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("reads.fastq")
        .to_owned();

    let stage_id = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = parent.join(format!(".gp-trim-{stage_id}.tmp"));
    let out_file = File::create(&tmp_path)?;
    let mut writer = BufWriter::new(out_file);
    let mut out_hasher = Sha256::new();
    let mut out_bytes = 0u64;

    let res = (|| -> Result<FastqTrimResult, Error> {
        let mut h1 = Vec::with_capacity(256);
        let mut seq = Vec::with_capacity(512);
        let mut h2 = Vec::with_capacity(128);
        let mut qual = Vec::with_capacity(512);

        let mut reads_processed = 0u64;
        let mut reads_kept = 0u64;
        let mut reads_removed = 0u64;
        let mut bases_in = 0u64;
        let mut bases_kept = 0u64;

        // Welford running mean & variance for kept read lengths
        let mut mean_len = 0.0f64;
        let mut m2_len = 0.0f64;

        while read_bounded_line(&mut *reader, &mut h1)? {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                return Err(Error::Cancelled);
            }
            if h1.is_empty() {
                continue;
            }
            if !h1.starts_with(b"@") {
                return Err(Error::Invalid(
                    "Malformed FASTQ header line (expected '@').",
                ));
            }
            let ok_seq = read_bounded_line(&mut *reader, &mut seq)?;
            let ok_h2 = read_bounded_line(&mut *reader, &mut h2)?;
            let ok_qual = read_bounded_line(&mut *reader, &mut qual)?;
            if !ok_seq || !ok_h2 || !ok_qual || !h2.starts_with(b"+") {
                return Err(Error::Invalid(
                    "Truncated or malformed 4-line FASTQ record.",
                ));
            }
            if seq.len() != qual.len() || seq.is_empty() {
                return Err(Error::Invalid(
                    "FASTQ sequence and quality string lengths do not match.",
                ));
            }
            for &q in &qual {
                if !(33..=126).contains(&q) {
                    return Err(Error::Invalid(
                        "FASTQ quality character outside Phred+33 ASCII range (33..=126).",
                    ));
                }
            }

            reads_processed += 1;
            bases_in += seq.len() as u64;

            let cut = match mode {
                TrimMode::FirstLowQualityBase => qual
                    .iter()
                    .position(|&q| q - 33 < min_phred)
                    .unwrap_or(seq.len()),
                TrimMode::TailWindow => {
                    let mut end = qual.len();
                    while end > 0 && qual[end - 1] - 33 < min_phred {
                        end -= 1;
                    }
                    end
                }
            };

            if cut >= min_length {
                let s_slice = &seq[..cut];
                let q_slice = &qual[..cut];
                for chunk in [
                    &h1[..],
                    b"\n",
                    s_slice,
                    b"\n",
                    &h2[..],
                    b"\n",
                    q_slice,
                    b"\n",
                ] {
                    writer.write_all(chunk)?;
                    out_hasher.update(chunk);
                    out_bytes += chunk.len() as u64;
                }
                reads_kept += 1;
                bases_kept += cut as u64;

                let n_f = reads_kept as f64;
                let delta = (cut as f64) - mean_len;
                mean_len += delta / n_f;
                let delta2 = (cut as f64) - mean_len;
                m2_len += delta * delta2;
            } else {
                reads_removed += 1;
            }
        }

        if reads_processed == 0 {
            return Err(Error::Invalid("FASTQ file contained zero reads."));
        }
        writer.flush()?;

        let stdev_len = if reads_kept >= 2 {
            (m2_len / ((reads_kept - 1) as f64)).sqrt()
        } else {
            0.0
        };

        Ok(FastqTrimResult {
            input_name,
            output_path: output_path.to_string_lossy().into_owned(),
            output_sha256: format!("{:x}", out_hasher.finalize()),
            output_bytes: out_bytes,
            min_phred,
            min_length,
            mode,
            reads_processed,
            reads_kept,
            reads_removed,
            bases_in,
            bases_kept,
            mean_kept_length: mean_len,
            stdev_kept_length: stdev_len,
        })
    })();

    drop(writer);
    match res {
        Ok(report) => {
            if output_path.exists() {
                let _ = fs::remove_file(output_path);
            }
            fs::rename(&tmp_path, output_path)?;
            Ok(report)
        }
        Err(e) => {
            let _ = fs::remove_file(&tmp_path);
            Err(e)
        }
    }
}

/// Probes optional `bwa-mem3` availability (native PATH, `output/hts-tools/root`, or WSL2).
pub fn detect_bwa_mem3(repo_root: &Path) -> BwaMem3Capability {
    let required = vec![
        ".bwt.2bit.64".to_owned(),
        ".pac".to_owned(),
        ".ann".to_owned(),
        ".amb".to_owned(),
        ".0123".to_owned(),
    ];
    let memory_note = "bwa-mem3 human whole-genome suffix-array index requires ~6-18 GB RAM; keep stride-8 default index under 16 GB Windows x64 RAM limits or align targeted chromosome/panel references.".to_owned();

    for candidate in ["bwa-mem3.exe", "bwa-mem3"] {
        let mut cmd = process_util::hidden_command(candidate);
        cmd.arg("version");
        if let Ok(out) =
            process_util::run_output_with_timeout(&mut cmd, Duration::from_secs(5), 64 * 1024)
            && out.status.success()
        {
            let ver = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            return BwaMem3Capability {
                available: true,
                runtime: "native".to_owned(),
                binary_path: Some(candidate.to_owned()),
                version: (!ver.is_empty()).then_some(ver),
                required_index_suffixes: required,
                memory_budget_note: memory_note,
                prerequisite_note: "Detected native bwa-mem3 binary.".to_owned(),
            };
        }
    }

    let local_bin = repo_root.join("output/hts-tools/root/usr/bin/bwa-mem3");
    let wsl_available = process_util::wsl_is_available();

    if wsl_available {
        let probe_target: Option<String> = if local_bin.is_file() {
            benchmark::to_wsl_path(&local_bin)
        } else {
            let mut which_cmd = process_util::hidden_command(process_util::wsl_executable());
            which_cmd.args(["-e", "which", "bwa-mem3"]);
            process_util::run_output_with_timeout(
                &mut which_cmd,
                Duration::from_secs(10),
                64 * 1024,
            )
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .filter(|s| !s.is_empty())
        };
        if let Some(wsl_bin) = probe_target {
            let mut ver_cmd = process_util::hidden_command(process_util::wsl_executable());
            ver_cmd.args(["-e", &wsl_bin, "version"]);
            let ver = process_util::run_output_with_timeout(
                &mut ver_cmd,
                Duration::from_secs(10),
                64 * 1024,
            )
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .filter(|s| !s.is_empty());
            return BwaMem3Capability {
                available: true,
                runtime: "wsl".to_owned(),
                binary_path: Some(wsl_bin),
                version: ver,
                required_index_suffixes: required,
                memory_budget_note: memory_note,
                prerequisite_note: "Detected bwa-mem3 via WSL2 Linux runtime.".to_owned(),
            };
        }
    }

    BwaMem3Capability {
        available: false,
        runtime: "unavailable".to_owned(),
        binary_path: None,
        version: None,
        required_index_suffixes: required,
        memory_budget_note: memory_note,
        prerequisite_note: "bwa-mem3 prebuilt binaries target linux-64/linux-aarch64/osx-arm64 (MIT). Install in WSL2 (mamba install -c bioconda bwa-mem3) to run external short-read alignment.".to_owned(),
    }
}

/// Checks presence & byte sizes of a FASTA reference's BWA-MEM3/BWA index companion files.
pub fn inspect_reference_index(fasta_path: &Path) -> Result<ReferenceIndexReport, Error> {
    let f = local_file::open_regular(fasta_path)?;
    let fasta_bytes = f.metadata()?.len();
    let base = fasta_path.to_string_lossy();
    let suffixes = [".bwt.2bit.64", ".pac", ".ann", ".amb", ".0123"];
    let mut companions = Vec::with_capacity(suffixes.len());
    let mut index_bytes = 0u64;
    let mut all_present = true;

    for suf in suffixes {
        let p = PathBuf::from(format!("{base}{suf}"));
        let present = p.is_file();
        let bytes = if present {
            fs::metadata(&p).map(|m| m.len()).unwrap_or(0)
        } else {
            0
        };
        if !present {
            all_present = false;
        }
        index_bytes += bytes;
        companions.push(IndexCompanionStatus {
            suffix: suf.to_owned(),
            present,
            bytes,
        });
    }

    let fai_present = PathBuf::from(format!("{base}.fai")).is_file();
    let est_mb = ((fasta_bytes + index_bytes).max(fasta_bytes.saturating_mul(3))) / (1024 * 1024);
    let memory_warning = (est_mb > 4096).then(|| {
        format!(
            "Estimated alignment index working set (~{est_mb} MB) may exceed safe bounds on a 16 GB Windows workstation."
        )
    });

    Ok(ReferenceIndexReport {
        fasta_path: fasta_path.to_string_lossy().into_owned(),
        fasta_bytes,
        index_ready: all_present,
        fai_present,
        estimated_mem_mb: est_mb,
        memory_warning,
        companions,
    })
}

/// Executes `bwa-mem3 mem` strictly via argv array when runtime + index are verified,
/// then parses emitted SAM alignment metrics. Never invokes a shell.
pub fn run_bwa_mem3_align(
    repo_root: &Path,
    fasta_path: &Path,
    reads_path: &Path,
    sam_out_path: &Path,
    preset: AlignmentPreset,
    threads: u8,
) -> Result<SamAlignmentSummary, Error> {
    let cap = detect_bwa_mem3(repo_root);
    let bin = cap.binary_path.ok_or(Error::Invalid(
        "bwa-mem3 is not installed on PATH or WSL2. Install via conda/mamba in WSL2 first.",
    ))?;
    let idx = inspect_reference_index(fasta_path)?;
    if !idx.index_ready {
        return Err(Error::Invalid(
            "Reference BWA-MEM3 index companion files (.bwt.2bit.64, .pac, .ann, .amb, .0123) are missing.",
        ));
    }
    let _ = local_file::open_regular(reads_path)?;
    let t = threads.clamp(1, 8).to_string();

    let mut args: Vec<String> = vec!["mem".into(), "-t".into(), t];
    match preset {
        AlignmentPreset::Default => {}
        AlignmentPreset::CompatBwaMem2 => args.push("--compat=bwa-mem2".into()),
        AlignmentPreset::CompatBwaMem => args.push("--compat=bwa-mem".into()),
        AlignmentPreset::Fast => args.push("--fast".into()),
    }

    let parent = sam_out_path
        .parent()
        .ok_or(Error::Invalid("Output SAM path requires parent directory."))?;
    fs::create_dir_all(parent)?;
    let out_file = File::create(sam_out_path)?;

    let status = if cap.runtime == "wsl" {
        let wsl_ref = benchmark::to_wsl_path(fasta_path)
            .ok_or(Error::Invalid("Cannot convert reference path for WSL."))?;
        let wsl_reads = benchmark::to_wsl_path(reads_path)
            .ok_or(Error::Invalid("Cannot convert reads path for WSL."))?;
        args.push(wsl_ref);
        args.push(wsl_reads);
        process_util::hidden_command(process_util::wsl_executable())
            .arg("-e")
            .arg(&bin)
            .args(&args)
            .stdout(out_file)
            .stderr(Stdio::null())
            .status()?
    } else {
        args.push(fasta_path.to_string_lossy().into_owned());
        args.push(reads_path.to_string_lossy().into_owned());
        process_util::hidden_command(&bin)
            .args(&args)
            .stdout(out_file)
            .stderr(Stdio::null())
            .status()?
    };

    if !status.success() {
        let _ = fs::remove_file(sam_out_path);
        return Err(Error::Invalid("bwa-mem3 exited with non-zero status."));
    }
    summarize_sam(sam_out_path)
}

/// Streams a SAM file and computes exact flag-level alignment and MAPQ summary metrics.
pub fn summarize_sam(path: &Path) -> Result<SamAlignmentSummary, Error> {
    let f = local_file::open_regular(path)?;
    let mut reader = BufReader::new(f);
    let mut line = Vec::with_capacity(2048);

    let mut total_records = 0u64;
    let mut primary_mapped = 0u64;
    let mut unmapped = 0u64;
    let mut secondary = 0u64;
    let mut supplementary = 0u64;
    let mut proper_pair = 0u64;
    let mut mapq_ge_20 = 0u64;
    let mut mapq_0 = 0u64;
    let mut mapq_sum = 0u64;
    let mut header_sq_count = 0usize;
    let mut has_pg_header = false;

    while read_bounded_line(&mut reader, &mut line)? {
        if line.is_empty() {
            continue;
        }
        let s = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("SAM file contains non-UTF-8 characters."))?;
        if s.starts_with('@') {
            if s.starts_with("@SQ\t") {
                header_sq_count += 1;
            } else if s.starts_with("@PG\t") {
                has_pg_header = true;
            }
            continue;
        }
        let cols: Vec<&str> = s.split('\t').collect();
        if cols.len() < 11 {
            return Err(Error::Invalid(
                "Malformed SAM alignment record: fewer than 11 mandatory TAB fields.",
            ));
        }
        let flag: u16 = cols[1]
            .parse()
            .map_err(|_| Error::Invalid("Malformed SAM FLAG integer."))?;
        let mapq: u64 = cols[4]
            .parse()
            .map_err(|_| Error::Invalid("Malformed SAM MAPQ integer."))?;

        total_records += 1;
        if flag & 0x4 != 0 {
            unmapped += 1;
        } else if flag & 0x100 != 0 {
            secondary += 1;
        } else if flag & 0x800 != 0 {
            supplementary += 1;
        } else {
            primary_mapped += 1;
        }
        if flag & 0x2 != 0 {
            proper_pair += 1;
        }
        if mapq >= 20 {
            mapq_ge_20 += 1;
        }
        if mapq == 0 {
            mapq_0 += 1;
        }
        mapq_sum += mapq;
    }

    let mean_mapq = if total_records > 0 {
        mapq_sum as f64 / total_records as f64
    } else {
        0.0
    };

    Ok(SamAlignmentSummary {
        total_records,
        primary_mapped,
        unmapped,
        secondary,
        supplementary,
        proper_pair,
        mapq_ge_20,
        mapq_0,
        mean_mapq,
        header_sq_count,
        has_pg_header,
    })
}
