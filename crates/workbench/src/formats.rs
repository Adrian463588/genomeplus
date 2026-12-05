//! Bounded local validation and indexed region helpers for genomic formats.
use crate::{Error, local_file, qc, variants};
use flate2::bufread::MultiGzDecoder;
use noodles::bgzf;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    fs::File,
    io::{BufRead, BufReader, Read, Seek, SeekFrom},
    path::Path,
};

const MAX_CONTIGS: usize = 10_000;
const MAX_LINE_BYTES: usize = 262_144;
const MAX_INSPECT_LINES: usize = 250_000;
const MAX_FASTA_REGION: u64 = 1_000_000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContigInfo {
    pub name: String,
    pub length: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaiEntry {
    pub name: String,
    pub length: u64,
    pub offset: u64,
    pub line_bases: u64,
    pub line_width: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct FileInspection {
    pub kind: String,
    pub sha256: String,
    pub bytes: u64,
    pub assembly_declared: Option<String>,
    pub contigs: Vec<ContigInfo>,
    pub metadata_json: String,
}

pub fn vcf_1based_to_bed_0based(pos_1based: u64, ref_len: usize) -> Result<(u64, u64), Error> {
    if pos_1based == 0 || ref_len == 0 {
        return Err(Error::Invalid(
            "VCF position and reference length must be >= 1.",
        ));
    }
    let start = pos_1based - 1;
    let end = start
        .checked_add(ref_len as u64)
        .ok_or(Error::Invalid("Genomic coordinate overflow."))?;
    Ok((start, end))
}

pub fn bed_0based_to_1based_inclusive(start: u64, end: u64) -> Result<(u64, u64), Error> {
    if start >= end {
        return Err(Error::Invalid(
            "BED intervals must satisfy 0 <= start < end.",
        ));
    }
    Ok((start + 1, end))
}

pub fn hash_regular_file(path: &Path) -> Result<(String, u64), Error> {
    let mut file = local_file::open_regular(path)?;
    local_file::copy_and_hash(&mut file, std::io::sink())
}

pub fn read_fai(fai_path: &Path) -> Result<Vec<FaiEntry>, Error> {
    let file = local_file::open_regular(fai_path)?;
    if file.metadata()?.len() > 8_000_000 {
        return Err(Error::Invalid("The FASTA index (.fai) exceeds 8 MB."));
    }
    let reader = BufReader::new(file);
    let mut entries = Vec::new();
    for (idx, line) in reader.lines().enumerate() {
        if idx >= MAX_CONTIGS {
            return Err(Error::Invalid("The FASTA index contains too many contigs."));
        }
        let line = line?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            continue;
        }
        let cols: Vec<_> = line.split('\t').collect();
        if cols.len() < 5 {
            return Err(Error::Invalid("Malformed FASTA index (.fai) entry."));
        }
        let length = cols[1]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid contig length in .fai."))?;
        let offset = cols[2]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid byte offset in .fai."))?;
        let line_bases = cols[3]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid line bases in .fai."))?;
        let line_width = cols[4]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid line width in .fai."))?;
        if cols[0].is_empty() || length == 0 || line_bases == 0 || line_width < line_bases {
            return Err(Error::Invalid("Invalid FASTA index (.fai) geometry."));
        }
        entries.push(FaiEntry {
            name: cols[0].to_owned(),
            length,
            offset,
            line_bases,
            line_width,
        });
    }
    if entries.is_empty() {
        return Err(Error::Invalid("The FASTA index (.fai) is empty."));
    }
    Ok(entries)
}

pub fn fetch_fasta_region(
    fasta_path: &Path,
    fai_path: &Path,
    chrom: &str,
    start_1based: u64,
    end_1based: u64,
) -> Result<String, Error> {
    if start_1based == 0
        || start_1based > end_1based
        || end_1based - start_1based >= MAX_FASTA_REGION
    {
        return Err(Error::Invalid(
            "Select an ordered one-based region of at most 1,000,000 bases.",
        ));
    }
    let entries = read_fai(fai_path)?;
    let entry = entries
        .into_iter()
        .find(|item| item.name == chrom)
        .ok_or(Error::Invalid("Contig was not found in the FASTA index."))?;
    if end_1based > entry.length {
        return Err(Error::Invalid(
            "Requested region exceeds the reference contig length.",
        ));
    }
    let mut file = local_file::open_regular(fasta_path)?;
    if is_gzip_file(&mut file)? {
        return Err(Error::Invalid(
            "Indexed FASTA queries require an uncompressed FASTA paired with .fai.",
        ));
    }
    let zero_start = start_1based - 1;
    let needed = (end_1based - zero_start) as usize;
    let start_line = zero_start / entry.line_bases;
    let start_col = zero_start % entry.line_bases;
    let byte_pos = entry
        .offset
        .checked_add(start_line * entry.line_width + start_col)
        .ok_or(Error::Invalid("FASTA byte offset overflow."))?;
    file.seek(SeekFrom::Start(byte_pos))?;

    let mut out = String::with_capacity(needed);
    let mut reader = BufReader::new(file);
    let mut buf = [0u8; 8192];
    while out.len() < needed {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            return Err(Error::Invalid(
                "FASTA file ended before the indexed contig length.",
            ));
        }
        for &b in &buf[..n] {
            if b == b'\r' || b == b'\n' {
                continue;
            }
            let ch = (b as char).to_ascii_uppercase();
            if !matches!(
                ch,
                'A' | 'C'
                    | 'G'
                    | 'T'
                    | 'U'
                    | 'R'
                    | 'Y'
                    | 'S'
                    | 'W'
                    | 'K'
                    | 'M'
                    | 'B'
                    | 'D'
                    | 'H'
                    | 'V'
                    | 'N'
            ) {
                return Err(Error::Invalid("FASTA contains invalid IUPAC DNA base."));
            }
            out.push(ch);
            if out.len() == needed {
                break;
            }
        }
    }
    Ok(out)
}

pub fn check_assembly_compatibility(
    ref_assembly: &str,
    ref_contigs: &[ContigInfo],
    file_declared_assembly: Option<&str>,
    file_contigs: &[ContigInfo],
) -> Result<(), Error> {
    let ref_norm = normalize_assembly_tag(ref_assembly);
    if let Some(declared) = file_declared_assembly {
        let dec_norm = normalize_assembly_tag(declared);
        if let (Some(r), Some(d)) = (&ref_norm, &dec_norm)
            && r != d
        {
            return Err(Error::Invalid(
                "Assembly mismatch: the file declares a different reference genome than the project reference.",
            ));
        }
    }
    let ref_map: BTreeMap<&str, Option<u64>> = ref_contigs
        .iter()
        .map(|c| (c.name.as_str(), c.length))
        .collect();
    for fc in file_contigs {
        if let Some(expected_len) = ref_map.get(fc.name.as_str())
            && let (Some(a), Some(b)) = (*expected_len, fc.length)
            && a != b
        {
            return Err(Error::Invalid(
                "Contig length mismatch against the registered project reference.",
            ));
        }
    }
    Ok(())
}

pub fn normalize_assembly_tag(raw: &str) -> Option<&'static str> {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("grch38") || lower.contains("hg38") || lower.contains("assembly38") {
        Some("GRCh38")
    } else if lower.contains("grch37") || lower.contains("hg19") || lower.contains("b37") {
        Some("GRCh37")
    } else if lower.contains("t2t") || lower.contains("chm13") {
        Some("T2T-CHM13")
    } else if lower.contains("dm6") || lower.contains("bdgp6") {
        Some("dm6")
    } else {
        None
    }
}

fn is_gzip_file(file: &mut File) -> Result<bool, Error> {
    let mut magic = [0u8; 2];
    let n = file.read(&mut magic)?;
    file.rewind()?;
    Ok(n == 2 && magic == [0x1f, 0x8b])
}

fn open_text_reader(path: &Path) -> Result<(Box<dyn BufRead>, String, u64), Error> {
    let (sha256, bytes) = hash_regular_file(path)?;
    let mut file = local_file::open_regular(path)?;
    let gzip = is_gzip_file(&mut file)?;
    let reader: Box<dyn BufRead> = if gzip {
        Box::new(BufReader::new(MultiGzDecoder::new(BufReader::new(file))))
    } else {
        Box::new(BufReader::new(file))
    };
    Ok((reader, sha256, bytes))
}

fn read_bounded_line(mut reader: &mut dyn BufRead, buf: &mut Vec<u8>) -> Result<bool, Error> {
    buf.clear();
    let n = (&mut reader)
        .take((MAX_LINE_BYTES + 2) as u64)
        .read_until(b'\n', buf)?;
    if n == 0 {
        return Ok(false);
    }
    if buf.len() > MAX_LINE_BYTES {
        return Err(Error::Invalid("File line exceeds bounded size limit."));
    }
    while buf.last().is_some_and(|&b| b == b'\n' || b == b'\r') {
        buf.pop();
    }
    Ok(true)
}

pub fn inspect_file(
    kind: &str,
    path: &Path,
    index_path: Option<&Path>,
) -> Result<FileInspection, Error> {
    match kind {
        "fastq" => {
            let (sha256, bytes) = hash_regular_file(path)?;
            let file = local_file::open_regular(path)?;
            let metrics = qc::calculate(BufReader::new(file))?;
            Ok(FileInspection {
                kind: kind.to_owned(),
                sha256,
                bytes,
                assembly_declared: None,
                contigs: Vec::new(),
                metadata_json: serde_json::json!({
                    "reads": metrics.reads,
                    "bases": metrics.bases,
                    "mean_phred": metrics.mean_phred,
                })
                .to_string(),
            })
        }
        "fasta" => inspect_fasta(path, index_path),
        "bed" => inspect_bed(path),
        "sam" => inspect_sam(path),
        "bam" => inspect_bam(path, index_path),
        "vcf" | "clinvar_vcf" => inspect_vcf(kind, path, index_path),
        "counts_tsv" => inspect_counts_tsv(path),
        "sample_sheet_csv" => inspect_sample_sheet(path),
        "prediction_tsv" => inspect_prediction_tsv(path),
        "single_cell_csv" => inspect_single_cell_csv(path),
        "single_cell_mtx" => inspect_single_cell_mtx(path),
        "h5ad" => inspect_h5ad(path),
        "newick" => inspect_delimited_or_tree(kind, path, "(", ";"),
        "phyloxml" => inspect_delimited_or_tree(kind, path, "<", ">"),
        "hmmer_tblout" | "network_csv" | "regulatory_tsv" => inspect_nonempty_text(kind, path),
        "gfa" => inspect_gfa(path),
        _ => Err(Error::Invalid("Unsupported genomic file kind.")),
    }
}

fn inspect_fasta(path: &Path, index_path: Option<&Path>) -> Result<FileInspection, Error> {
    let (sha256, bytes) = hash_regular_file(path)?;
    if let Some(fai) = index_path {
        let entries = read_fai(fai)?;
        let mut file = local_file::open_regular(path)?;
        if is_gzip_file(&mut file)? {
            return Err(Error::Invalid(
                "FASTA paired with .fai must be uncompressed.",
            ));
        }
        let mut line = String::new();
        BufReader::new(file).read_line(&mut line)?;
        if !line.starts_with('>') {
            return Err(Error::Invalid("The file is not a valid FASTA sequence."));
        }
        let contigs: Vec<ContigInfo> = entries
            .iter()
            .map(|e| ContigInfo {
                name: e.name.clone(),
                length: Some(e.length),
            })
            .collect();
        return Ok(FileInspection {
            kind: "fasta".into(),
            sha256,
            bytes,
            assembly_declared: None,
            contigs: contigs.clone(),
            metadata_json: serde_json::json!({ "indexed": true, "contigs": contigs.len() })
                .to_string(),
        });
    }

    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    let mut contigs = Vec::new();
    let mut current_name: Option<String> = None;
    let mut current_len: u64 = 0;
    let mut lines = 0usize;
    while read_bounded_line(&mut *reader, &mut line)? {
        lines += 1;
        if lines > 5_000_000 {
            return Err(Error::Invalid(
                "FASTA exceeds the unindexed inspection limit; provide a .fai index.",
            ));
        }
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix(b">") {
            if let Some(prev) = current_name.take() {
                if current_len == 0 {
                    return Err(Error::Invalid("FASTA contig has empty sequence."));
                }
                contigs.push(ContigInfo {
                    name: prev,
                    length: Some(current_len),
                });
                if contigs.len() > MAX_CONTIGS {
                    return Err(Error::Invalid("FASTA has too many contigs."));
                }
            }
            let header = std::str::from_utf8(rest)
                .map_err(|_| Error::Invalid("FASTA header is not UTF-8."))?;
            let name = header.split_whitespace().next().unwrap_or("");
            if name.is_empty() {
                return Err(Error::Invalid("FASTA header is missing contig name."));
            }
            current_name = Some(name.to_owned());
            current_len = 0;
        } else {
            if current_name.is_none() {
                return Err(Error::Invalid(
                    "FASTA sequence appears before a '>' header.",
                ));
            }
            for &b in &line {
                if !matches!(
                    b.to_ascii_uppercase(),
                    b'A' | b'C'
                        | b'G'
                        | b'T'
                        | b'U'
                        | b'R'
                        | b'Y'
                        | b'S'
                        | b'W'
                        | b'K'
                        | b'M'
                        | b'B'
                        | b'D'
                        | b'H'
                        | b'V'
                        | b'N'
                        | b'-'
                ) {
                    return Err(Error::Invalid("FASTA contains invalid IUPAC base."));
                }
            }
            current_len += line.len() as u64;
        }
    }
    if let Some(prev) = current_name {
        if current_len == 0 {
            return Err(Error::Invalid("FASTA contig has empty sequence."));
        }
        contigs.push(ContigInfo {
            name: prev,
            length: Some(current_len),
        });
    }
    if contigs.is_empty() {
        return Err(Error::Invalid("The FASTA file contains no contigs."));
    }
    Ok(FileInspection {
        kind: "fasta".into(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs: contigs.clone(),
        metadata_json: serde_json::json!({ "indexed": false, "contigs": contigs.len() })
            .to_string(),
    })
}

fn inspect_bed(path: &Path) -> Result<FileInspection, Error> {
    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    let mut intervals = 0usize;
    let mut total_bases = 0u64;
    let mut seen_contigs = HashSet::new();
    let mut contigs = Vec::new();
    while read_bounded_line(&mut *reader, &mut line)? {
        let text = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("BED file contains non-UTF-8 text."))?;
        if text.is_empty()
            || text.starts_with('#')
            || text.starts_with("track ")
            || text.starts_with("browser ")
        {
            continue;
        }
        let cols: Vec<_> = text.split('\t').collect();
        if cols.len() < 3 {
            return Err(Error::Invalid(
                "BED records require at least 3 tab-separated columns.",
            ));
        }
        let start = cols[1]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("BED start must be a non-negative integer."))?;
        let end = cols[2]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("BED end must be a non-negative integer."))?;
        if start >= end {
            return Err(Error::Invalid(
                "BED interval must satisfy 0 <= start < end.",
            ));
        }
        if seen_contigs.insert(cols[0].to_owned()) {
            if contigs.len() >= MAX_CONTIGS {
                return Err(Error::Invalid("BED contains too many contigs."));
            }
            contigs.push(ContigInfo {
                name: cols[0].to_owned(),
                length: None,
            });
        }
        intervals += 1;
        total_bases += end - start;
        if intervals > MAX_INSPECT_LINES {
            return Err(Error::Invalid("BED file exceeds record inspection limit."));
        }
    }
    if intervals == 0 {
        return Err(Error::Invalid("The BED file contains no intervals."));
    }
    Ok(FileInspection {
        kind: "bed".into(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs,
        metadata_json: serde_json::json!({
            "intervals": intervals,
            "total_bases": total_bases,
            "coordinates": "0-based half-open"
        })
        .to_string(),
    })
}

fn inspect_sam(path: &Path) -> Result<FileInspection, Error> {
    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    let mut contigs = Vec::new();
    let mut header_seen = false;
    let mut records = 0usize;
    while read_bounded_line(&mut *reader, &mut line)? {
        let text = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("SAM file contains non-UTF-8 text."))?;
        if text.is_empty() {
            continue;
        }
        if text.starts_with('@') {
            header_seen = true;
            if text.starts_with("@SQ") {
                let mut sn = None;
                let mut ln = None;
                for tag in text.split('\t').skip(1) {
                    if let Some(v) = tag.strip_prefix("SN:") {
                        sn = Some(v.to_owned());
                    } else if let Some(v) = tag.strip_prefix("LN:") {
                        ln = v.parse::<u64>().ok();
                    }
                }
                if let Some(name) = sn {
                    contigs.push(ContigInfo { name, length: ln });
                }
            }
            continue;
        }
        let cols: Vec<_> = text.split('\t').collect();
        if cols.len() < 11 {
            return Err(Error::Invalid(
                "SAM alignment record has fewer than 11 fields.",
            ));
        }
        let _flag: u16 = cols[1]
            .parse()
            .map_err(|_| Error::Invalid("Invalid SAM FLAG integer."))?;
        let _pos: u64 = cols[3]
            .parse()
            .map_err(|_| Error::Invalid("Invalid SAM POS integer."))?;
        records += 1;
        if records >= 50_000 {
            break;
        }
    }
    if !header_seen && records == 0 {
        return Err(Error::Invalid("The SAM file is empty or invalid."));
    }
    Ok(FileInspection {
        kind: "sam".into(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs,
        metadata_json: serde_json::json!({ "checked_records": records }).to_string(),
    })
}

pub fn read_bam_header_contigs(bam_path: &Path) -> Result<(String, Vec<ContigInfo>), Error> {
    let file = local_file::open_regular(bam_path)?;
    let mut reader = bgzf::io::Reader::new(file);
    let mut magic = [0u8; 4];
    reader
        .read_exact(&mut magic)
        .map_err(|_| Error::Invalid("The file is not a valid BGZF-compressed BAM."))?;
    if &magic != b"BAM\x01" {
        return Err(Error::Invalid("Missing BAM magic header."));
    }
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf)?;
    let l_text = u32::from_le_bytes(len_buf) as usize;
    if l_text > 16_000_000 {
        return Err(Error::Invalid("BAM header text exceeds limit."));
    }
    let mut header_bytes = vec![0u8; l_text];
    reader.read_exact(&mut header_bytes)?;
    let header_text = String::from_utf8_lossy(&header_bytes).into_owned();
    reader.read_exact(&mut len_buf)?;
    let n_ref = u32::from_le_bytes(len_buf) as usize;
    if n_ref > MAX_CONTIGS {
        return Err(Error::Invalid("BAM declares too many reference contigs."));
    }
    let mut contigs = Vec::with_capacity(n_ref);
    for _ in 0..n_ref {
        reader.read_exact(&mut len_buf)?;
        let l_name = u32::from_le_bytes(len_buf) as usize;
        if l_name == 0 || l_name > 4096 {
            return Err(Error::Invalid("BAM contig name length is invalid."));
        }
        let mut name_buf = vec![0u8; l_name];
        reader.read_exact(&mut name_buf)?;
        if name_buf.last() == Some(&0) {
            name_buf.pop();
        }
        let name = String::from_utf8(name_buf)
            .map_err(|_| Error::Invalid("BAM contig name is not UTF-8."))?;
        reader.read_exact(&mut len_buf)?;
        let l_ref = u32::from_le_bytes(len_buf) as u64;
        contigs.push(ContigInfo {
            name,
            length: Some(l_ref),
        });
    }
    Ok((header_text, contigs))
}

pub fn validate_bai(bai_path: &Path, expected_refs: usize) -> Result<(), Error> {
    let mut file = local_file::open_regular(bai_path)?;
    if file.metadata()?.len() > 64_000_000 {
        return Err(Error::Invalid("The BAI index exceeds 64 MB."));
    }
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)
        .map_err(|_| Error::Invalid("The BAI index is truncated."))?;
    if &magic != b"BAI\x01" {
        return Err(Error::Invalid("Missing BAI magic header."));
    }
    let mut u32_buf = [0u8; 4];
    file.read_exact(&mut u32_buf)?;
    let n_ref = u32::from_le_bytes(u32_buf) as usize;
    if n_ref != expected_refs {
        return Err(Error::Invalid(
            "The BAI index contig count does not match the BAM header.",
        ));
    }
    Ok(())
}

fn inspect_bam(path: &Path, index_path: Option<&Path>) -> Result<FileInspection, Error> {
    let (sha256, bytes) = hash_regular_file(path)?;
    let (header_text, contigs) = read_bam_header_contigs(path)?;
    if let Some(bai) = index_path {
        validate_bai(bai, contigs.len())?;
    }
    let assembly_declared = normalize_assembly_tag(&header_text).map(str::to_owned);
    Ok(FileInspection {
        kind: "bam".into(),
        sha256,
        bytes,
        assembly_declared,
        contigs: contigs.clone(),
        metadata_json: serde_json::json!({
            "indexed": index_path.is_some(),
            "contigs": contigs.len(),
        })
        .to_string(),
    })
}

fn inspect_vcf(
    kind: &str,
    path: &Path,
    index_path: Option<&Path>,
) -> Result<FileInspection, Error> {
    let (sha256, bytes) = hash_regular_file(path)?;
    if let Some(tbi) = index_path {
        variants::verify_sources(path, tbi)?;
    }
    let (mut reader, _, _) = open_text_reader(path)?;
    let mut line = Vec::new();
    let mut assembly_declared = None;
    let mut file_date = None;
    let mut contigs = Vec::new();
    let mut header_cols = None;
    let mut records = 0usize;
    while read_bounded_line(&mut *reader, &mut line)? {
        let text = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("VCF contains non-UTF-8 characters."))?;
        if text.starts_with("##") {
            if let Some(val) = text.strip_prefix("##reference=") {
                assembly_declared = Some(val.rsplit(['/', '\\']).next().unwrap_or(val).to_owned());
            } else if let Some(val) = text.strip_prefix("##fileDate=") {
                file_date = Some(val.to_owned());
            } else if let Some(val) = text.strip_prefix("##contig=<") {
                let inner = val.trim_end_matches('>');
                let mut id = None;
                let mut length = None;
                for kv in inner.split(',') {
                    if let Some(v) = kv.strip_prefix("ID=") {
                        id = Some(v.to_owned());
                    } else if let Some(v) = kv.strip_prefix("length=") {
                        length = v.parse::<u64>().ok();
                    }
                }
                if let Some(name) = id
                    && contigs.len() < MAX_CONTIGS
                {
                    contigs.push(ContigInfo { name, length });
                }
            }
            continue;
        }
        if text.starts_with("#CHROM\t") {
            let cols: Vec<_> = text.split('\t').collect();
            if cols.len() < 8 {
                return Err(Error::Invalid(
                    "VCF header has fewer than 8 standard columns.",
                ));
            }
            header_cols = Some(cols.len());
            continue;
        }
        if text.starts_with('#') {
            continue;
        }
        if header_cols.is_none() {
            return Err(Error::Invalid("VCF is missing the #CHROM header line."));
        }
        let cols: Vec<_> = text.split('\t').collect();
        if cols.len() < 8 {
            return Err(Error::Invalid("VCF record has fewer than 8 columns."));
        }
        cols[1]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("VCF POS must be an integer."))?;
        records += 1;
        if records >= 5_000 {
            break;
        }
    }
    if header_cols.is_none() {
        return Err(Error::Invalid("The file is not a valid VCF."));
    }
    if kind == "clinvar_vcf" && file_date.is_none() {
        return Err(Error::Invalid(
            "ClinVar VCF snapshot must declare ##fileDate in its header.",
        ));
    }
    Ok(FileInspection {
        kind: kind.into(),
        sha256,
        bytes,
        assembly_declared,
        contigs,
        metadata_json: serde_json::json!({
            "indexed": index_path.is_some(),
            "file_date": file_date,
            "checked_records": records,
        })
        .to_string(),
    })
}

fn inspect_counts_tsv(path: &Path) -> Result<FileInspection, Error> {
    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    if !read_bounded_line(&mut *reader, &mut line)? {
        return Err(Error::Invalid("Counts matrix is empty."));
    }
    let header = std::str::from_utf8(&line)
        .map_err(|_| Error::Invalid("Counts matrix header is not UTF-8."))?
        .to_owned();
    let cols: Vec<_> = header.split('\t').collect();
    if cols.len() < 5 || cols[0] != "gene_id" {
        return Err(Error::Invalid(
            "Counts TSV must start with 'gene_id' followed by at least 4 sample columns.",
        ));
    }
    let mut genes = 0usize;
    while read_bounded_line(&mut *reader, &mut line)? {
        if line.is_empty() {
            continue;
        }
        let row = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("Counts matrix contains non-UTF-8 text."))?;
        let parts: Vec<_> = row.split('\t').collect();
        if parts.len() != cols.len() || parts[0].is_empty() {
            return Err(Error::Invalid(
                "Counts matrix row column count does not match header.",
            ));
        }
        for cell in &parts[1..] {
            cell.parse::<u64>().map_err(|_| {
                Error::Invalid("Counts matrix values must be non-negative integers.")
            })?;
        }
        genes += 1;
        if genes > 60_000 {
            return Err(Error::Invalid("Counts matrix exceeds 60,000 gene rows."));
        }
    }
    if genes < 2 {
        return Err(Error::Invalid("Counts matrix contains too few genes."));
    }
    Ok(FileInspection {
        kind: "counts_tsv".into(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs: Vec::new(),
        metadata_json: serde_json::json!({
            "samples": &cols[1..],
            "genes": genes,
        })
        .to_string(),
    })
}

pub fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_quotes = true;
        } else if c == ',' {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out
}

fn inspect_sample_sheet(path: &Path) -> Result<FileInspection, Error> {
    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    if !read_bounded_line(&mut *reader, &mut line)? {
        return Err(Error::Invalid("Sample sheet CSV is empty."));
    }
    let header = std::str::from_utf8(&line)
        .map_err(|_| Error::Invalid("Sample sheet header is not UTF-8."))?
        .to_owned();
    let cols: Vec<String> = split_csv_line(&header)
        .into_iter()
        .map(|s| s.trim().to_owned())
        .collect();
    if !cols.iter().any(|c| c == "condition")
        || (!cols.iter().any(|c| c == "file") && !cols.iter().any(|c| c == "sample"))
    {
        return Err(Error::Invalid(
            "Sample sheet CSV requires 'file' (or 'sample') and 'condition' columns.",
        ));
    }
    let mut rows = 0usize;
    while read_bounded_line(&mut *reader, &mut line)? {
        if line.is_empty() {
            continue;
        }
        let text = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("Sample sheet contains non-UTF-8 text."))?;
        if split_csv_line(text).len() != cols.len() {
            return Err(Error::Invalid(
                "Sample sheet row column count does not match header.",
            ));
        }
        rows += 1;
        if rows > 200 {
            return Err(Error::Invalid("Sample sheet exceeds 200 samples."));
        }
    }
    if rows < 4 {
        return Err(Error::Invalid("Sample sheet requires at least 4 samples."));
    }
    Ok(FileInspection {
        kind: "sample_sheet_csv".into(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs: Vec::new(),
        metadata_json: serde_json::json!({ "samples": rows, "columns": cols }).to_string(),
    })
}

fn inspect_prediction_tsv(path: &Path) -> Result<FileInspection, Error> {
    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    let mut meta = BTreeMap::new();
    let mut header_seen = false;
    let mut rows = 0usize;
    while read_bounded_line(&mut *reader, &mut line)? {
        let text = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("Prediction score file is not UTF-8."))?;
        if text.is_empty() {
            continue;
        }
        if let Some(comment) = text.strip_prefix('#') {
            if let Some((k, v)) = comment.split_once('=') {
                meta.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
            }
            continue;
        }
        let cols: Vec<_> = text.split('\t').collect();
        if !header_seen {
            if cols.len() < 5
                || !cols.contains(&"chrom")
                || !cols.contains(&"pos")
                || !cols.contains(&"ref")
                || !cols.contains(&"alt")
                || !cols.contains(&"score")
            {
                return Err(Error::Invalid(
                    "Prediction TSV requires header columns: chrom, pos, ref, alt, score.",
                ));
            }
            header_seen = true;
            continue;
        }
        if cols.len() < 5 {
            return Err(Error::Invalid("Prediction TSV row has too few columns."));
        }
        rows += 1;
        if rows > MAX_INSPECT_LINES {
            return Err(Error::Invalid("Prediction TSV exceeds row limit."));
        }
    }
    for req in ["target", "model_version", "scale", "assembly", "license"] {
        if !meta.contains_key(req) {
            return Err(Error::Invalid(
                "Prediction score TSV must declare #target=, #model_version=, #scale=, #assembly=, and #license=.",
            ));
        }
    }
    Ok(FileInspection {
        kind: "prediction_tsv".into(),
        sha256,
        bytes,
        assembly_declared: meta.get("assembly").cloned(),
        contigs: Vec::new(),
        metadata_json: serde_json::json!({
            "rows": rows,
            "target": meta.get("target"),
            "model_version": meta.get("model_version"),
            "scale": meta.get("scale"),
            "license": meta.get("license"),
        })
        .to_string(),
    })
}

fn inspect_single_cell_csv(path: &Path) -> Result<FileInspection, Error> {
    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    if !read_bounded_line(&mut *reader, &mut line)? {
        return Err(Error::Invalid("Single-cell matrix is empty."));
    }
    let header = std::str::from_utf8(&line)
        .map_err(|_| Error::Invalid("Single-cell matrix header is not UTF-8."))?
        .to_owned();
    let sep = if header.contains('\t') { '\t' } else { ',' };
    let cols: Vec<_> = header.split(sep).collect();
    if cols.len() < 4 || cols.len() > 5_001 {
        return Err(Error::Invalid(
            "Single-cell matrix must contain 3 to 5,000 genes.",
        ));
    }
    let mut cells = 0usize;
    while read_bounded_line(&mut *reader, &mut line)? {
        if line.is_empty() {
            continue;
        }
        let row = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("Single-cell matrix contains non-UTF-8 text."))?;
        let parts: Vec<_> = row.split(sep).collect();
        if parts.len() != cols.len() || parts[0].trim().is_empty() {
            return Err(Error::Invalid("Single-cell matrix row shape mismatch."));
        }
        for cell in &parts[1..] {
            let v: f64 = cell
                .trim()
                .parse()
                .map_err(|_| Error::Invalid("Single-cell counts must be numeric."))?;
            if !v.is_finite() || v < 0.0 {
                return Err(Error::Invalid("Single-cell counts must be non-negative."));
            }
        }
        cells += 1;
        if cells > 5_000 {
            return Err(Error::Invalid("Single-cell matrix exceeds 5,000 cells."));
        }
    }
    if cells < 4 {
        return Err(Error::Invalid(
            "Single-cell matrix requires at least 4 cells.",
        ));
    }
    Ok(FileInspection {
        kind: "single_cell_csv".into(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs: Vec::new(),
        metadata_json: serde_json::json!({ "cells": cells, "genes": cols.len() - 1 }).to_string(),
    })
}

fn inspect_gfa(path: &Path) -> Result<FileInspection, Error> {
    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    let mut segments = 0usize;
    let mut links = 0usize;
    let mut paths = 0usize;
    while read_bounded_line(&mut *reader, &mut line)? {
        let text = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("GFA contains non-UTF-8 characters."))?;
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let cols: Vec<_> = text.split('\t').collect();
        match cols[0] {
            "H" => {}
            "S" => {
                if cols.len() < 3 {
                    return Err(Error::Invalid("Malformed GFA segment (S) record."));
                }
                segments += 1;
            }
            "L" => {
                if cols.len() < 6 {
                    return Err(Error::Invalid("Malformed GFA link (L) record."));
                }
                links += 1;
            }
            "P" => {
                if cols.len() < 4 {
                    return Err(Error::Invalid("Malformed GFA path (P) record."));
                }
                paths += 1;
            }
            _ => return Err(Error::Invalid("Unsupported GFA record type.")),
        }
        if segments > 10_000 || links > 40_000 {
            return Err(Error::Invalid("GFA graph exceeds bounded viewer limits."));
        }
    }
    if segments == 0 {
        return Err(Error::Invalid("GFA file contains no segments."));
    }
    Ok(FileInspection {
        kind: "gfa".into(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs: Vec::new(),
        metadata_json: serde_json::json!({
            "segments": segments,
            "links": links,
            "paths": paths
        })
        .to_string(),
    })
}

pub fn sha256_str(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn inspect_single_cell_mtx(path: &Path) -> Result<FileInspection, Error> {
    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    if !read_bounded_line(&mut *reader, &mut line)? {
        return Err(Error::Invalid("MatrixMarket file is empty."));
    }
    let header = std::str::from_utf8(&line)
        .map_err(|_| Error::Invalid("MatrixMarket header is not valid UTF-8."))?;
    if !header.trim_start().starts_with("%%MatrixMarket") {
        return Err(Error::Invalid("Missing %%MatrixMarket header banner."));
    }
    Ok(FileInspection {
        kind: "single_cell_mtx".into(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs: Vec::new(),
        metadata_json: serde_json::json!({ "header": header.trim() }).to_string(),
    })
}

fn inspect_h5ad(path: &Path) -> Result<FileInspection, Error> {
    let (sha256, bytes) = hash_regular_file(path)?;
    let mut file = local_file::open_regular(path)?;
    let mut magic = [0u8; 8];
    if file.read_exact(&mut magic).is_err() || &magic != b"\x89HDF\r\n\x1a\n" {
        return Err(Error::Invalid(
            "Invalid .h5ad file: missing HDF5 magic signature.",
        ));
    }
    Ok(FileInspection {
        kind: "h5ad".into(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs: Vec::new(),
        metadata_json: serde_json::json!({ "hdf5": true }).to_string(),
    })
}

fn inspect_delimited_or_tree(
    kind: &str,
    path: &Path,
    required_a: &str,
    required_b: &str,
) -> Result<FileInspection, Error> {
    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    let mut non_empty = 0usize;
    let mut found_a = false;
    let mut found_b = false;
    while read_bounded_line(&mut *reader, &mut line)? {
        let s = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("Text genomic file contains non-UTF-8 characters."))?;
        if !s.trim().is_empty() {
            non_empty += 1;
            if s.contains(required_a) {
                found_a = true;
            }
            if s.contains(required_b) {
                found_b = true;
            }
        }
        if non_empty > MAX_INSPECT_LINES {
            break;
        }
    }
    if non_empty == 0 || !found_a || !found_b {
        return Err(Error::Invalid(
            "Input file does not match required tree or XML structure.",
        ));
    }
    Ok(FileInspection {
        kind: kind.to_owned(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs: Vec::new(),
        metadata_json: serde_json::json!({ "lines": non_empty }).to_string(),
    })
}

fn inspect_nonempty_text(kind: &str, path: &Path) -> Result<FileInspection, Error> {
    let (mut reader, sha256, bytes) = open_text_reader(path)?;
    let mut line = Vec::new();
    let mut lines = 0usize;
    while read_bounded_line(&mut *reader, &mut line)? {
        let s = std::str::from_utf8(&line)
            .map_err(|_| Error::Invalid("Text genomic file contains non-UTF-8 characters."))?;
        if !s.trim().is_empty() {
            lines += 1;
        }
        if lines > MAX_INSPECT_LINES {
            break;
        }
    }
    if lines == 0 {
        return Err(Error::Invalid("Genomic table file is empty."));
    }
    Ok(FileInspection {
        kind: kind.to_owned(),
        sha256,
        bytes,
        assembly_declared: None,
        contigs: Vec::new(),
        metadata_json: serde_json::json!({ "lines": lines }).to_string(),
    })
}
