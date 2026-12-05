//! Local indexed multi-track genome browser engine (FASTA/FAI, BAM/BAI, BED, VCF/TBI).
use crate::{
    Error, formats, local_file,
    variants::{self, Variant},
};
use flate2::bufread::MultiGzDecoder;
use noodles::bgzf::{self, VirtualPosition};
use serde::Serialize;
use std::{
    io::{BufRead, BufReader, Read},
    path::Path,
};

const MAX_BROWSER_REGION: u64 = 250_000;
const BAM_EXCLUDE_FLAGS: u16 = 0x4 | 0x100 | 0x200 | 0x400 | 0x800; // 0xF04
const MAX_BAI_REFS: usize = 10_000;
const MAX_BAI_BINS: usize = 40_000;
const MAX_BAI_CHUNKS: usize = 200_000;

#[derive(Serialize)]
pub struct GcBin {
    pub start_1based: u64,
    pub end_1based: u64,
    pub gc_fraction: Option<f64>,
}

#[derive(Serialize)]
pub struct ReferenceTrack {
    pub contig_length: u64,
    pub bases: Option<String>,
    pub binned_gc: Vec<GcBin>,
}

#[derive(Serialize)]
pub struct CoverageBin {
    pub start_1based: u64,
    pub end_1based: u64,
    pub mean_depth: f64,
    pub max_depth: u32,
}

#[derive(Serialize)]
pub struct AlignedReadSpan {
    pub qname: String,
    pub start_1based: u64,
    pub end_1based: u64,
    pub mapq: u8,
    pub reverse: bool,
}

#[derive(Serialize)]
pub struct BamCoverageTrack {
    pub mean_depth: f64,
    pub max_depth: u32,
    pub bases_covered_ge_10x_fraction: f64,
    pub qualifying_reads: u64,
    pub filtered_reads: u64,
    pub filter_flag_mask: &'static str,
    pub bins: Vec<CoverageBin>,
    pub sampled_reads: Vec<AlignedReadSpan>,
}

#[derive(Serialize)]
pub struct BedInterval {
    pub chromosome: String,
    pub start_0based: u64,
    pub end_0based: u64,
    pub start_1based: u64,
    pub end_1based: u64,
    pub label: Option<String>,
}

#[derive(Serialize)]
pub struct BedTrack {
    pub intervals: Vec<BedInterval>,
    pub covered_bases_in_window: u64,
}

#[derive(Serialize)]
pub struct TrackRegionResult {
    pub region: String,
    pub contig: String,
    pub start_1based: u64,
    pub end_1based: u64,
    pub bed_start_0based: u64,
    pub bed_end_0based: u64,
    pub reference_track: Option<ReferenceTrack>,
    pub bam_track: Option<BamCoverageTrack>,
    pub bed_track: Option<BedTrack>,
    pub vcf_track: Option<Vec<Variant>>,
}

pub fn parse_region(region: &str) -> Result<(String, u64, u64), Error> {
    let region = region.trim();
    if region.is_empty() || region.len() > 140 {
        return Err(Error::Invalid("Region exceeds query limit."));
    }
    let (contig, range) = region.split_once(':').ok_or(Error::Invalid(
        "Enter a region such as chr20:10100001-10105000.",
    ))?;
    let (s, e) = range
        .split_once('-')
        .or_else(|| range.split_once('–'))
        .ok_or(Error::Invalid(
            "Enter a region such as chr20:10100001-10105000.",
        ))?;
    let start = s
        .replace(',', "")
        .parse::<u64>()
        .map_err(|_| Error::Invalid("Region start must be a positive integer."))?;
    let end = e
        .replace(',', "")
        .parse::<u64>()
        .map_err(|_| Error::Invalid("Region end must be a positive integer."))?;
    if contig.is_empty() || start == 0 || start > end || end - start >= MAX_BROWSER_REGION {
        return Err(Error::Invalid(
            "Select an ordered one-based region of at most 250,000 bases.",
        ));
    }
    Ok((contig.to_owned(), start, end))
}

#[allow(clippy::too_many_arguments)]
pub fn query_tracks(
    region: &str,
    fasta_path: Option<&Path>,
    fai_path: Option<&Path>,
    bam_path: Option<&Path>,
    bai_path: Option<&Path>,
    bed_path: Option<&Path>,
    vcf_path: Option<&Path>,
    tbi_path: Option<&Path>,
) -> Result<TrackRegionResult, Error> {
    let (contig, start_1based, end_1based) = parse_region(region)?;
    let bed_start_0based = start_1based - 1;
    let bed_end_0based = end_1based;
    let canonical_region = format!("{contig}:{start_1based}-{end_1based}");

    let reference_track = match (fasta_path, fai_path) {
        (Some(fa), Some(fai)) => Some(query_reference_track(
            fa,
            fai,
            &contig,
            start_1based,
            end_1based,
        )?),
        _ => None,
    };

    let bam_track = match (bam_path, bai_path) {
        (Some(bam), Some(bai)) => Some(query_bam_region(
            bam,
            bai,
            &contig,
            bed_start_0based,
            bed_end_0based,
        )?),
        _ => None,
    };

    let bed_track = match bed_path {
        Some(bed) => Some(query_bed_region(
            bed,
            &contig,
            bed_start_0based,
            bed_end_0based,
        )?),
        None => None,
    };

    let vcf_track = match (vcf_path, tbi_path) {
        (Some(vcf), Some(tbi)) => {
            let page = variants::query(vcf, tbi, &canonical_region, 0, false)?;
            Some(page.rows)
        }
        _ => None,
    };

    Ok(TrackRegionResult {
        region: canonical_region,
        contig,
        start_1based,
        end_1based,
        bed_start_0based,
        bed_end_0based,
        reference_track,
        bam_track,
        bed_track,
        vcf_track,
    })
}

fn query_reference_track(
    fasta_path: &Path,
    fai_path: &Path,
    contig: &str,
    start_1based: u64,
    end_1based: u64,
) -> Result<ReferenceTrack, Error> {
    let entries = formats::read_fai(fai_path)?;
    let entry = entries
        .into_iter()
        .find(|e| e.name == contig)
        .ok_or(Error::Invalid(
            "Contig was not found in the reference FASTA.",
        ))?;
    let seq = formats::fetch_fasta_region(fasta_path, fai_path, contig, start_1based, end_1based)?;
    let bytes = seq.as_bytes();
    let len = bytes.len();
    let bin_count = len.clamp(1, 120);
    let bin_size = len.div_ceil(bin_count);
    let mut binned_gc = Vec::with_capacity(bin_count);
    for (idx, chunk) in bytes.chunks(bin_size).enumerate() {
        let mut gc = 0u64;
        let mut canonical = 0u64;
        for &b in chunk {
            match b {
                b'G' | b'C' => {
                    gc += 1;
                    canonical += 1;
                }
                b'A' | b'T' => canonical += 1,
                _ => {}
            }
        }
        let s = start_1based + (idx * bin_size) as u64;
        let e = (s + chunk.len() as u64 - 1).min(end_1based);
        binned_gc.push(GcBin {
            start_1based: s,
            end_1based: e,
            gc_fraction: (canonical > 0).then(|| gc as f64 / canonical as f64),
        });
    }
    Ok(ReferenceTrack {
        contig_length: entry.length,
        bases: (len <= 1000).then_some(seq),
        binned_gc,
    })
}

fn query_bed_region(
    bed_path: &Path,
    contig: &str,
    q_start: u64,
    q_end: u64,
) -> Result<BedTrack, Error> {
    let file = local_file::open_regular(bed_path)?;
    let mut reader = BufReader::new(file);
    let mut header = [0u8; 2];
    let n = reader.read(&mut header)?;
    drop(reader);
    let file = local_file::open_regular(bed_path)?;
    let lines: Box<dyn BufRead> = if n == 2 && header == [0x1f, 0x8b] {
        Box::new(BufReader::new(MultiGzDecoder::new(BufReader::new(file))))
    } else {
        Box::new(BufReader::new(file))
    };

    let mut intervals = Vec::new();
    let mut clipped_spans: Vec<(u64, u64)> = Vec::new();
    for line in lines.lines() {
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
        let start = cols[1]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid BED start coordinate."))?;
        let end = cols[2]
            .parse::<u64>()
            .map_err(|_| Error::Invalid("Invalid BED end coordinate."))?;
        if start < q_end && end > q_start {
            let clipped_s = start.max(q_start);
            let clipped_e = end.min(q_end);
            if clipped_s < clipped_e {
                clipped_spans.push((clipped_s, clipped_e));
            }
            if intervals.len() < 500 {
                let (s1, e1) = formats::bed_0based_to_1based_inclusive(start, end)?;
                intervals.push(BedInterval {
                    chromosome: contig.to_owned(),
                    start_0based: start,
                    end_0based: end,
                    start_1based: s1,
                    end_1based: e1,
                    label: cols.get(3).map(|s| (*s).to_owned()),
                });
            }
        }
    }
    clipped_spans.sort_unstable();
    let mut covered_bases_in_window = 0u64;
    let mut cur: Option<(u64, u64)> = None;
    for (s, e) in clipped_spans {
        match cur {
            Some((cs, ce)) if s <= ce => cur = Some((cs, ce.max(e))),
            Some((cs, ce)) => {
                covered_bases_in_window += ce - cs;
                cur = Some((s, e));
            }
            None => cur = Some((s, e)),
        }
    }
    if let Some((cs, ce)) = cur {
        covered_bases_in_window += ce - cs;
    }
    Ok(BedTrack {
        intervals,
        covered_bases_in_window,
    })
}

fn reg2bins(beg: u64, end: u64) -> Vec<u32> {
    let end = end.saturating_sub(1);
    let mut bins = vec![0u32];
    for (shift, offset) in [(26, 1), (23, 9), (20, 73), (17, 585), (14, 4681)] {
        let start = offset + (beg >> shift);
        let stop = offset + (end >> shift);
        for k in start..=stop {
            if let Ok(b) = u32::try_from(k) {
                bins.push(b);
            }
        }
    }
    bins
}

fn read_u32_le(r: &mut impl Read) -> Result<u32, Error> {
    let mut buf = [0u8; 4];
    r.read_exact(&mut buf)?;
    Ok(u32::from_le_bytes(buf))
}

fn read_u64_le(r: &mut impl Read) -> Result<u64, Error> {
    let mut buf = [0u8; 8];
    r.read_exact(&mut buf)?;
    Ok(u64::from_le_bytes(buf))
}

fn collect_bai_chunks(
    bai_path: &Path,
    ref_idx: usize,
    beg: u64,
    end: u64,
) -> Result<Vec<(u64, u64)>, Error> {
    let mut file = local_file::open_regular(bai_path)?;
    if file.metadata()?.len() > 64_000_000 {
        return Err(Error::Invalid("The BAI index exceeds 64 MB."));
    }
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;
    if &magic != b"BAI\x01" {
        return Err(Error::Invalid("Missing BAI magic header."));
    }
    let n_ref = read_u32_le(&mut file)? as usize;
    if n_ref > MAX_BAI_REFS || ref_idx >= n_ref {
        return Err(Error::Invalid("Reference contig not present in BAI index."));
    }
    let target_bins: std::collections::HashSet<u32> = reg2bins(beg, end).into_iter().collect();
    let mut raw_chunks = Vec::new();
    let mut min_linear_offset = 0u64;

    for idx in 0..n_ref {
        let n_bin = read_u32_le(&mut file)? as usize;
        if n_bin > MAX_BAI_BINS {
            return Err(Error::Invalid("BAI bin count exceeds limit."));
        }
        for _ in 0..n_bin {
            let bin = read_u32_le(&mut file)?;
            let n_chunk = read_u32_le(&mut file)? as usize;
            if n_chunk > MAX_BAI_CHUNKS {
                return Err(Error::Invalid("BAI chunk count exceeds limit."));
            }
            for _ in 0..n_chunk {
                let cnk_beg = read_u64_le(&mut file)?;
                let cnk_end = read_u64_le(&mut file)?;
                if idx == ref_idx && bin != 37450 && target_bins.contains(&bin) && cnk_end > cnk_beg
                {
                    raw_chunks.push((cnk_beg, cnk_end));
                }
            }
        }
        let n_intv = read_u32_le(&mut file)? as usize;
        if n_intv > 500_000 {
            return Err(Error::Invalid("BAI linear index exceeds limit."));
        }
        let target_intv = (beg >> 14) as usize;
        for intv_idx in 0..n_intv {
            let ioffset = read_u64_le(&mut file)?;
            if idx == ref_idx && intv_idx == target_intv {
                min_linear_offset = ioffset;
            }
        }
        if idx == ref_idx {
            break;
        }
    }

    let mut filtered: Vec<(u64, u64)> = raw_chunks
        .into_iter()
        .filter(|&(_, cnk_end)| cnk_end > min_linear_offset)
        .collect();
    filtered.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::with_capacity(filtered.len());
    for (s, e) in filtered {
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

pub fn query_bam_region(
    bam_path: &Path,
    bai_path: &Path,
    contig: &str,
    beg_0based: u64,
    end_0based: u64,
) -> Result<BamCoverageTrack, Error> {
    let (_, contigs) = formats::read_bam_header_contigs(bam_path)?;
    formats::validate_bai(bai_path, contigs.len())?;
    let (ref_idx, ref_info) = contigs
        .iter()
        .enumerate()
        .find(|(_, c)| c.name == contig)
        .ok_or(Error::Invalid("Contig was not found in the BAM header."))?;
    let contig_len = ref_info.length.unwrap_or(u64::MAX);
    let end_0based = end_0based.min(contig_len);
    if beg_0based >= end_0based {
        return Err(Error::Invalid("Queried region is outside the BAM contig."));
    }
    let region_len = (end_0based - beg_0based) as usize;
    let chunks = collect_bai_chunks(bai_path, ref_idx, beg_0based, end_0based)?;

    let file = local_file::open_regular(bam_path)?;
    let mut reader = bgzf::io::Reader::new(file);

    let mut depth = vec![0u32; region_len];
    let mut qualifying_reads = 0u64;
    let mut filtered_reads = 0u64;
    let mut sampled_reads = Vec::new();
    let mut record_buf = Vec::new();
    let mut visited_records = 0usize;

    for (chunk_beg, chunk_end) in chunks {
        reader.seek(VirtualPosition::from(chunk_beg))?;
        let end_vpos = VirtualPosition::from(chunk_end);
        while reader.virtual_position() < end_vpos {
            let mut size_bytes = [0u8; 4];
            match reader.read_exact(&mut size_bytes) {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(err) => return Err(Error::Io(err)),
            }
            let block_size = u32::from_le_bytes(size_bytes) as usize;
            if !(32..=16_000_000).contains(&block_size) {
                return Err(Error::Invalid("BAM alignment record size is invalid."));
            }
            record_buf.resize(block_size, 0);
            reader.read_exact(&mut record_buf)?;
            visited_records += 1;
            if visited_records > 2_000_000 {
                return Err(Error::Invalid(
                    "BAM region exceeds alignment inspection limit; select a smaller window.",
                ));
            }

            let rec_ref_id = i32::from_le_bytes(record_buf[0..4].try_into().unwrap());
            if rec_ref_id < 0 {
                continue;
            }
            if rec_ref_id as usize > ref_idx {
                break;
            }
            if rec_ref_id as usize != ref_idx {
                continue;
            }
            let pos = i32::from_le_bytes(record_buf[4..8].try_into().unwrap());
            if pos < 0 {
                continue;
            }
            let pos = pos as u64;
            if pos >= end_0based {
                break;
            }

            let l_read_name = record_buf[8] as usize;
            let mapq = record_buf[9];
            let n_cigar_op = u16::from_le_bytes(record_buf[12..14].try_into().unwrap()) as usize;
            let flag = u16::from_le_bytes(record_buf[14..16].try_into().unwrap());
            let cigar_start = 32 + l_read_name;
            let cigar_end = cigar_start + n_cigar_op * 4;
            if cigar_end > record_buf.len() || l_read_name == 0 {
                return Err(Error::Invalid("Corrupt BAM alignment record."));
            }

            // Compute aligned reference blocks from CIGAR operations.
            let mut ref_cursor = pos;
            let mut aligned_blocks: Vec<(u64, u64)> = Vec::new();
            for &chunk in record_buf[cigar_start..cigar_end].as_chunks::<4>().0 {
                let raw = u32::from_le_bytes(chunk);
                let op_len = u64::from(raw >> 4);
                let op = raw & 0xF;
                match op {
                    0 | 7 | 8 => {
                        // M, =, X consume reference and contribute to aligned base depth
                        aligned_blocks.push((ref_cursor, ref_cursor + op_len));
                        ref_cursor += op_len;
                    }
                    2 | 3 => {
                        // D, N consume reference without aligned read base
                        ref_cursor += op_len;
                    }
                    _ => {}
                }
            }
            let read_end = ref_cursor;
            if read_end <= beg_0based {
                continue;
            }
            if (flag & BAM_EXCLUDE_FLAGS) != 0 {
                filtered_reads += 1;
                continue;
            }

            qualifying_reads += 1;
            for (bs, be) in aligned_blocks {
                let cs = bs.max(beg_0based);
                let ce = be.min(end_0based);
                if cs < ce {
                    let i0 = (cs - beg_0based) as usize;
                    let i1 = (ce - beg_0based) as usize;
                    for d in &mut depth[i0..i1] {
                        *d = d.saturating_add(1);
                    }
                }
            }
            if sampled_reads.len() < 80 {
                let qname_bytes = &record_buf[32..(32 + l_read_name - 1)];
                let qname = String::from_utf8_lossy(qname_bytes).into_owned();
                sampled_reads.push(AlignedReadSpan {
                    qname,
                    start_1based: pos.max(beg_0based) + 1,
                    end_1based: read_end.min(end_0based),
                    mapq,
                    reverse: (flag & 0x10) != 0,
                });
            }
        }
    }

    let total_depth: u64 = depth.iter().map(|&d| u64::from(d)).sum();
    let max_depth = depth.iter().copied().max().unwrap_or(0);
    let ge_10 = depth.iter().filter(|&&d| d >= 10).count();
    let mean_depth = total_depth as f64 / region_len as f64;
    let bases_covered_ge_10x_fraction = ge_10 as f64 / region_len as f64;

    let bin_count = region_len.clamp(1, 120);
    let bin_size = region_len.div_ceil(bin_count);
    let mut bins = Vec::with_capacity(bin_count);
    for (idx, slice) in depth.chunks(bin_size).enumerate() {
        let sum: u64 = slice.iter().map(|&d| u64::from(d)).sum();
        let max_d = slice.iter().copied().max().unwrap_or(0);
        let s = beg_0based + (idx * bin_size) as u64 + 1;
        let e = (s + slice.len() as u64 - 1).min(end_0based);
        bins.push(CoverageBin {
            start_1based: s,
            end_1based: e,
            mean_depth: sum as f64 / slice.len() as f64,
            max_depth: max_d,
        });
    }

    Ok(BamCoverageTrack {
        mean_depth,
        max_depth,
        bases_covered_ge_10x_fraction,
        qualifying_reads,
        filtered_reads,
        filter_flag_mask: "0xF04 (excludes unmapped, secondary, QC-fail, duplicate, supplementary)",
        bins,
        sampled_reads,
    })
}
