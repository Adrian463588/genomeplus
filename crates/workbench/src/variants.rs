//! Read-only regional queries against a local BGZF VCF and its Tabix index.
use crate::{Error, formats, local_file};
use noodles::{
    bgzf,
    core::Region,
    tabix,
    vcf::{self, variant::io::Write},
};
use serde::Serialize;
use std::{
    io::{self, BufRead, BufReader, Read, Seek},
    path::Path,
};

const MAX_REGION: usize = 1_000_000;
const PAGE_SIZE: usize = 100;
const BAD_INDEX: Error = Error::Invalid("The selected file is not a valid bounded Tabix index.");

fn skip(bytes: &mut &[u8], length: usize) -> Result<(), Error> {
    *bytes = bytes.get(length..).ok_or(BAD_INDEX)?;
    Ok(())
}

fn take_count(bytes: &mut &[u8], maximum: usize) -> Result<usize, Error> {
    let field = bytes
        .get(..4)
        .and_then(|bytes| <[u8; 4]>::try_from(bytes).ok())
        .ok_or(BAD_INDEX)?;
    skip(bytes, 4)?;
    let count = u32::from_le_bytes(field) as usize;
    if count > maximum {
        return Err(BAD_INDEX);
    }
    Ok(count)
}

fn validate_tabix(index: &mut std::fs::File) -> Result<(), Error> {
    let mut decoded = Vec::new();
    flate2::read::MultiGzDecoder::new(&mut *index)
        .take(16_000_001)
        .read_to_end(&mut decoded)?;
    index.rewind()?;
    if decoded.len() > 16_000_000 {
        return Err(BAD_INDEX);
    }
    let mut bytes = decoded.strip_prefix(b"TBI\x01").ok_or(BAD_INDEX)?;
    let references = take_count(&mut bytes, 10_000)?;
    if take_count(&mut bytes, 2)? != 2 {
        return Err(BAD_INDEX);
    }
    skip(&mut bytes, 20)?;
    let names = take_count(&mut bytes, 500_000)?;
    let sequence_names = bytes.get(..names).ok_or(BAD_INDEX)?;
    if sequence_names.iter().filter(|&&byte| byte == 0).count() != references {
        return Err(BAD_INDEX);
    }
    skip(&mut bytes, names)?;
    for _ in 0..references {
        let bins = take_count(&mut bytes, 38_000)?;
        for _ in 0..bins {
            skip(&mut bytes, 4)?;
            let chunks = take_count(&mut bytes, 100_000)?;
            skip(&mut bytes, chunks * 16)?;
        }
        let intervals = take_count(&mut bytes, 33_000)?;
        skip(&mut bytes, intervals * 8)?;
    }
    if !matches!(bytes.len(), 0 | 8) {
        return Err(BAD_INDEX);
    }
    Ok(())
}

fn validate_vcf(file: &mut std::fs::File) -> Result<(), Error> {
    if file.metadata()?.len() > 32_000_000 {
        return Err(Error::Invalid("The indexed VCF exceeds 32 MB."));
    }
    let mut gzip = BufReader::new(flate2::read::MultiGzDecoder::new(&mut *file));
    let mut consumed = 0;
    let mut line = Vec::new();
    loop {
        line.clear();
        let read = (&mut gzip).take(262_145).read_until(b'\n', &mut line)?;
        consumed += read;
        if read > 262_144 || consumed > 128_000_000 {
            return Err(Error::Invalid(
                "The expanded VCF exceeds the line or file limit.",
            ));
        }
        if read == 0 {
            break;
        }
    }
    file.rewind()?;
    Ok(())
}

pub fn verify_sources(vcf_path: &Path, index_path: &Path) -> Result<(), Error> {
    let mut source = local_file::open_regular(vcf_path)?;
    let mut index = local_file::open_regular(index_path)?;
    if index.metadata()?.len() > 8_000_000 {
        return Err(Error::Invalid("The Tabix index exceeds 8 MB."));
    }
    validate_tabix(&mut index)?;
    validate_vcf(&mut source)?;
    Ok(())
}

#[derive(Clone, Debug, Serialize, serde::Deserialize, PartialEq)]
pub struct VariantPage {
    pub region: String,
    pub reference: Option<String>,
    pub sample_names: Vec<String>,
    pub rows: Vec<Variant>,
    pub next_offset: Option<usize>,
}

#[derive(Clone, Debug, Serialize, serde::Deserialize, PartialEq)]
pub struct Variant {
    pub chromosome: String,
    pub position: usize,
    pub id: String,
    pub reference: String,
    pub alternate: String,
    pub quality: Option<f32>,
    pub filter: String,
    pub info_summary: String,
    pub is_multiallelic: bool,
    pub ref_match: Option<bool>,
    pub expected_ref: Option<String>,
    pub genotype: Vec<Option<String>>,
}

#[derive(Clone, Debug, Default)]
pub struct VariantFilter<'a> {
    pub pass_only: bool,
    pub min_qual: Option<f32>,
    pub genotype_filter: Option<&'a str>,
    pub search_text: Option<&'a str>,
    pub fasta_path: Option<&'a Path>,
    pub fai_path: Option<&'a Path>,
}

fn parse_record(line: &str) -> Result<Variant, Error> {
    let mut fields = line.trim_end_matches(['\r', '\n']).split('\t');
    let mut field = || {
        fields
            .next()
            .ok_or(Error::Invalid("The VCF record has too few columns."))
    };
    let chromosome = field()?.to_owned();
    let position = field()?
        .parse()
        .map_err(|_| Error::Invalid("The VCF position is invalid."))?;
    let id = field()?.to_owned();
    let reference = field()?.to_owned();
    let alternate = field()?.to_owned();
    let quality = match field()? {
        "." => None,
        raw => Some(
            raw.parse()
                .map_err(|_| Error::Invalid("The VCF quality score is invalid."))?,
        ),
    };
    let filter = field()?.to_owned();
    let info_raw = field()?;
    let info_summary = if info_raw == "." {
        String::new()
    } else {
        info_raw.split(';').take(6).collect::<Vec<_>>().join("; ")
    };
    let gt = field()
        .ok()
        .and_then(|format| format.split(':').position(|key| key == "GT"));
    let genotype = fields
        .map(|sample| {
            gt.and_then(|key| sample.split(':').nth(key))
                .filter(|gt| *gt != ".")
                .map(str::to_owned)
        })
        .collect();
    let is_multiallelic = alternate.contains(',');
    Ok(Variant {
        chromosome,
        position,
        id,
        reference,
        alternate,
        quality,
        filter,
        info_summary,
        is_multiallelic,
        ref_match: None,
        expected_ref: None,
        genotype,
    })
}

pub fn query(
    vcf_path: &Path,
    index_path: &Path,
    region: &str,
    offset: usize,
    pass_only: bool,
) -> Result<VariantPage, Error> {
    query_filtered(
        vcf_path,
        index_path,
        region,
        offset,
        VariantFilter {
            pass_only,
            ..Default::default()
        },
    )
}

fn genotype_matches(row: &Variant, mode: &str) -> bool {
    match mode {
        "" | "all" => true,
        "multiallelic" => row.is_multiallelic,
        "missing" => {
            row.genotype.is_empty()
                || row.genotype.iter().any(|gt| {
                    gt.as_deref()
                        .is_none_or(|g| g == "." || g.split(['/', '|']).any(|a| a == "."))
                })
        }
        "het" => row.genotype.iter().flatten().any(|gt| {
            let alleles: Vec<_> = gt.split(['/', '|']).collect();
            alleles.len() >= 2 && alleles.windows(2).any(|w| w[0] != w[1])
        }),
        "hom_alt" => row.genotype.iter().flatten().any(|gt| {
            let alleles: Vec<_> = gt.split(['/', '|']).collect();
            !alleles.is_empty()
                && alleles
                    .iter()
                    .all(|a| *a != "0" && *a != "." && a.chars().all(|c| c.is_ascii_digit()))
        }),
        _ => true,
    }
}

pub fn query_filtered(
    vcf_path: &Path,
    index_path: &Path,
    region: &str,
    offset: usize,
    filter: VariantFilter<'_>,
) -> Result<VariantPage, Error> {
    if region.len() > 140 || offset > 1_000_000 {
        return Err(Error::Invalid("Region or offset exceeds the query limit."));
    }
    let coords = region
        .split_once(':')
        .and_then(|(_, range)| range.split_once('-'));
    let (start, end) = coords
        .and_then(|(start, end)| Some((start.parse::<usize>().ok()?, end.parse::<usize>().ok()?)))
        .ok_or(Error::Invalid(
            "Enter a one-based region such as chr6:151944357-151944400.",
        ))?;
    if start == 0 || start > end || end - start >= MAX_REGION {
        return Err(Error::Invalid(
            "Select an ordered region of at most one million bases.",
        ));
    }
    let parsed: Region = region
        .parse()
        .map_err(|_| Error::Invalid("The region could not be parsed."))?;
    let mut file = local_file::open_regular(vcf_path)?;
    let mut index_file = local_file::open_regular(index_path)?;
    if index_file.metadata()?.len() > 8_000_000 {
        return Err(Error::Invalid("The Tabix index exceeds 8 MB."));
    }
    validate_tabix(&mut index_file)?;
    validate_vcf(&mut file)?;
    let index = tabix::io::Reader::new(index_file)
        .read_index()
        .map_err(|_| Error::Invalid("The selected file is not a valid Tabix index."))?;
    let mut reader = vcf::io::Reader::new(bgzf::io::Reader::new(file));
    let header = reader
        .read_header()
        .map_err(|_| Error::Invalid("The input is not a supported BGZF VCF."))?;
    let sample_names = header
        .sample_names()
        .iter()
        .take(100)
        .cloned()
        .collect::<Vec<_>>();
    if header.sample_names().len() > 100 {
        return Err(Error::Invalid(
            "This viewer supports callsets with up to 100 samples.",
        ));
    }
    let line: vcf::header::record::key::Other = "reference"
        .parse()
        .map_err(|_| Error::Invalid("Invalid VCF reference declaration."))?;
    let reference = header
        .other_records()
        .get(&line)
        .and_then(|record| match record {
            vcf::header::record::value::Collection::Unstructured(values) => values
                .first()
                .cloned()
                .map(|value| value.rsplit(['/', '\\']).next().unwrap_or("").to_owned()),
            _ => None,
        });
    let query = reader.query(&header, &index, &parsed).map_err(|_| {
        Error::Invalid("The region is absent from the index or the index could not be read.")
    })?;
    let mut rows = Vec::new();
    let mut matched = 0;
    let mut encoded = Vec::new();
    for (index, result) in query.records().enumerate() {
        if index >= 200_000 {
            return Err(Error::Invalid(
                "This region contains too many variants. Select a shorter interval.",
            ));
        }
        let record = result
            .map_err(|_: io::Error| Error::Invalid("The indexed VCF record could not be read."))?;
        encoded.clear();
        vcf::io::Writer::new(&mut encoded).write_variant_record(&header, &record)?;
        let text = std::str::from_utf8(&encoded)
            .map_err(|_| Error::Invalid("The VCF record is not UTF-8."))?;
        let mut row = parse_record(text)?;
        if filter.pass_only && row.filter != "PASS" {
            continue;
        }
        if let Some(min_q) = filter.min_qual
            && row.quality.is_none_or(|q| q < min_q)
        {
            continue;
        }
        if let Some(gt_mode) = filter.genotype_filter
            && !genotype_matches(&row, gt_mode)
        {
            continue;
        }
        if let Some(needle) = filter.search_text.map(str::trim).filter(|s| !s.is_empty()) {
            let n = needle.to_ascii_lowercase();
            let hay = format!(
                "{} {} {} {} {}",
                row.id, row.reference, row.alternate, row.filter, row.info_summary
            )
            .to_ascii_lowercase();
            if !hay.contains(&n) {
                continue;
            }
        }
        if matched >= offset {
            row.genotype.resize(sample_names.len(), None);
            if let (Some(fa), Some(fai)) = (filter.fasta_path, filter.fai_path)
                && !row.reference.is_empty()
                && let Ok(expected) = formats::fetch_fasta_region(
                    fa,
                    fai,
                    &row.chromosome,
                    row.position as u64,
                    (row.position + row.reference.len() - 1) as u64,
                )
            {
                row.ref_match = Some(expected.eq_ignore_ascii_case(&row.reference));
                row.expected_ref = Some(expected);
            }
            rows.push(row);
        }
        matched += 1;
        if rows.len() > PAGE_SIZE {
            rows.pop();
            return Ok(VariantPage {
                region: region.into(),
                reference,
                sample_names,
                rows,
                next_offset: Some(offset + PAGE_SIZE),
            });
        }
    }
    Ok(VariantPage {
        region: region.into(),
        reference,
        sample_names,
        rows,
        next_offset: None,
    })
}

pub(crate) fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_owned()
    }
}

pub fn export_variants_csv(page: &VariantPage) -> String {
    let mut out =
        String::from("chromosome,position,id,reference,alternate,quality,filter,ref_match");
    for sample in &page.sample_names {
        out.push(',');
        out.push_str(&csv_escape(&format!("{sample}_GT")));
    }
    out.push_str("\r\n");
    for row in &page.rows {
        let qual = row.quality.map_or_else(String::new, |q| q.to_string());
        let ref_match = row.ref_match.map_or_else(String::new, |v| v.to_string());
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{}",
            csv_escape(&row.chromosome),
            row.position,
            csv_escape(&row.id),
            csv_escape(&row.reference),
            csv_escape(&row.alternate),
            qual,
            csv_escape(&row.filter),
            ref_match
        ));
        for gt in &row.genotype {
            out.push(',');
            out.push_str(&csv_escape(gt.as_deref().unwrap_or(".")));
        }
        out.push_str("\r\n");
    }
    out
}

pub fn export_variants_json(page: &VariantPage) -> Result<String, Error> {
    Ok(serde_json::to_string_pretty(page)?)
}

pub fn parse_exported_variants_csv(csv_text: &str) -> Result<Vec<Variant>, Error> {
    let mut lines = csv_text.lines();
    let header = lines
        .next()
        .ok_or(Error::Invalid("Variant CSV export is empty."))?;
    let cols: Vec<_> = split_csv_line(header);
    if cols.len() < 8 || cols[0] != "chromosome" || cols[1] != "position" {
        return Err(Error::Invalid("Unexpected variant CSV header."));
    }
    let mut rows = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let fields = split_csv_line(line);
        if fields.len() != cols.len() {
            return Err(Error::Invalid("Variant CSV column count mismatch."));
        }
        let position = fields[1]
            .parse::<usize>()
            .map_err(|_| Error::Invalid("Invalid position in variant CSV."))?;
        let quality = if fields[5].is_empty() {
            None
        } else {
            Some(
                fields[5]
                    .parse::<f32>()
                    .map_err(|_| Error::Invalid("Invalid quality in variant CSV."))?,
            )
        };
        let ref_match = match fields[7].as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        };
        let alternate = fields[4].clone();
        let is_multiallelic = alternate.contains(',');
        let genotype = fields[8..]
            .iter()
            .map(|gt| if gt == "." { None } else { Some(gt.clone()) })
            .collect();
        rows.push(Variant {
            chromosome: fields[0].clone(),
            position,
            id: fields[2].clone(),
            reference: fields[3].clone(),
            alternate,
            quality,
            filter: fields[6].clone(),
            info_summary: String::new(),
            is_multiallelic,
            ref_match,
            expected_ref: None,
            genotype,
        });
    }
    Ok(rows)
}

fn split_csv_line(line: &str) -> Vec<String> {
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
