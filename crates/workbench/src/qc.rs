//! Streaming FASTQ quality control. Coordinates in the output are one-based.
use crate::Error;
use flate2::bufread::MultiGzDecoder;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader, Read},
};

const MAX_LINE: usize = 100_000;
const MAX_RECORDS: u64 = 25_000_000;
const MAX_BASES: u64 = 2_000_000_000;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Metrics {
    pub reads: u64,
    pub bases: u64,
    pub canonical_bases: u64,
    pub ambiguous_bases: u64,
    pub n_bases: u64,
    pub gc_bases: u64,
    pub gc_fraction: Option<f64>,
    pub mean_phred: f64,
    pub phred_encoding: u8,
    pub per_position_mean_phred: Vec<f64>,
    pub per_position_observations: Vec<u64>,
    pub read_lengths: BTreeMap<usize, u64>,
}

pub fn calculate(input: impl BufRead) -> Result<Metrics, Error> {
    calculate_until(input, || false)
}

pub fn calculate_until(input: impl BufRead, stop: impl Fn() -> bool) -> Result<Metrics, Error> {
    let mut input = BufReader::new(input);
    if input.fill_buf()?.starts_with(&[0x1f, 0x8b]) {
        summarize(BufReader::new(MultiGzDecoder::new(input)), stop)
    } else {
        summarize(input, stop)
    }
}

fn read_line(mut input: impl BufRead, line: &mut Vec<u8>) -> Result<bool, Error> {
    line.clear();
    let found = input
        .by_ref()
        .take((MAX_LINE + 3) as u64)
        .read_until(b'\n', line)?
        > 0;
    if line.last() == Some(&b'\n') {
        line.pop();
        if line.last() == Some(&b'\r') {
            line.pop();
        }
    }
    if line.len() > MAX_LINE {
        return Err(Error::Invalid("FASTQ line exceeds the supported size."));
    }
    Ok(found)
}

fn summarize(mut input: impl BufRead, stop: impl Fn() -> bool) -> Result<Metrics, Error> {
    let mut lines: [Vec<u8>; 4] = Default::default();
    let (mut reads, mut bases, mut canonical, mut n, mut gc, mut quality) = (0, 0, 0, 0, 0, 0);
    let (mut sums, mut observations) = (Vec::<u64>::new(), Vec::<u64>::new());
    let mut lengths = BTreeMap::new();

    loop {
        if stop() {
            return Err(Error::Cancelled);
        }
        if !read_line(&mut input, &mut lines[0])? {
            break;
        }
        for line in &mut lines[1..] {
            if !read_line(&mut input, line)? {
                return Err(Error::Record(reads + 1, "incomplete record"));
            }
        }
        let [header, sequence, separator, scores] = &lines;
        if !header.starts_with(b"@") || header.len() < 2 || !separator.starts_with(b"+") {
            return Err(Error::Record(reads + 1, "invalid header or separator"));
        }
        if separator.len() > 1 && separator[1..] != header[1..] {
            return Err(Error::Record(
                reads + 1,
                "separator identifier differs from the header",
            ));
        }
        if sequence.is_empty() || sequence.len() != scores.len() {
            return Err(Error::Record(
                reads + 1,
                "sequence and quality lengths must match",
            ));
        }
        if reads >= MAX_RECORDS || bases + sequence.len() as u64 > MAX_BASES {
            return Err(Error::Invalid(
                "Input exceeds this QC workflow's resource limit.",
            ));
        }
        if sums.len() < scores.len() {
            sums.resize(scores.len(), 0);
            observations.resize(scores.len(), 0);
        }
        for (index, (&base, &score)) in sequence.iter().zip(scores).enumerate() {
            match base.to_ascii_uppercase() {
                b'G' | b'C' => {
                    gc += 1;
                    canonical += 1;
                }
                b'A' | b'T' => canonical += 1,
                b'N' => n += 1,
                b'R' | b'Y' | b'S' | b'W' | b'K' | b'M' | b'B' | b'D' | b'H' | b'V' => {}
                _ => return Err(Error::Record(reads + 1, "invalid IUPAC DNA base")),
            }
            if !(33..=126).contains(&score) {
                return Err(Error::Record(reads + 1, "invalid Phred+33 quality byte"));
            }
            let score = u64::from(score - 33);
            quality += score;
            sums[index] += score;
            observations[index] += 1;
        }
        reads += 1;
        bases += sequence.len() as u64;
        *lengths.entry(sequence.len()).or_default() += 1;
    }

    if reads == 0 {
        return Err(Error::Invalid("The FASTQ file contains no reads."));
    }

    Ok(Metrics {
        reads,
        bases,
        canonical_bases: canonical,
        ambiguous_bases: bases - canonical,
        n_bases: n,
        gc_bases: gc,
        gc_fraction: (canonical > 0).then(|| gc as f64 / canonical as f64),
        mean_phred: quality as f64 / bases as f64,
        phred_encoding: 33,
        per_position_mean_phred: sums
            .iter()
            .zip(&observations)
            .map(|(total, count)| *total as f64 / *count as f64)
            .collect(),
        per_position_observations: observations,
        read_lengths: lengths,
    })
}
