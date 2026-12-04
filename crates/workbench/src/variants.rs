//! Read-only regional queries against a local BGZF VCF and its Tabix index.
use crate::{Error, local_file};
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

#[derive(Serialize)]
pub struct VariantPage {
    pub region: String,
    pub reference: Option<String>,
    pub sample_names: Vec<String>,
    pub rows: Vec<Variant>,
    pub next_offset: Option<usize>,
}

#[derive(Serialize)]
pub struct Variant {
    pub chromosome: String,
    pub position: usize,
    pub id: String,
    pub reference: String,
    pub alternate: String,
    pub quality: Option<f32>,
    pub filter: String,
    pub genotype: Vec<Option<String>>,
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
    field()?; // INFO remains in the source VCF.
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
    Ok(Variant {
        chromosome,
        position,
        id,
        reference,
        alternate,
        quality,
        filter,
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
        if pass_only && row.filter != "PASS" {
            continue;
        }
        if matched >= offset {
            row.genotype.resize(sample_names.len(), None);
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
