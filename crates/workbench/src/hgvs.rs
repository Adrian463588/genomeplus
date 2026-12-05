//! Clean-room AG3 HGVS variant parser, validator, 3'-shifter, and VCF-to-HGVS converter
//! inspired by `R07 fulcrumgenomics/ferro-hgvs` (MIT, zero web-service crates).

use crate::Error;
use serde::{Deserialize, Serialize};
use std::fmt;

const VALID_PREFIXES: &[&str] = &[
    "NC", "NT", "NW", "NG", "NM", "NR", "NP", "XM", "XR", "XP", "ENST", "ENSG", "ENSP", "ENSE",
    "ENSR", "LRG",
];

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CoordType {
    Genomic,
    Cds,
    NonCoding,
    Rna,
    Protein,
    Mitochondrial,
}

impl fmt::Display for CoordType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoordType::Genomic => f.write_str("g."),
            CoordType::Cds => f.write_str("c."),
            CoordType::NonCoding => f.write_str("n."),
            CoordType::Rna => f.write_str("r."),
            CoordType::Protein => f.write_str("p."),
            CoordType::Mitochondrial => f.write_str("m."),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HgvsPosition {
    pub raw: String,
    pub base: i64,
    pub offset: Option<i64>,
    pub downstream_utr3: bool,
    pub uncertain: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum HgvsEdit {
    Substitution {
        reference: String,
        alternate: String,
    },
    Deletion {
        deleted: Option<String>,
    },
    Insertion {
        inserted: String,
    },
    Duplication {
        duplicated: Option<String>,
    },
    Inversion {
        inverted: Option<String>,
    },
    Delins {
        deleted: Option<String>,
        inserted: String,
    },
    Identity {
        reference: Option<String>,
    },
    Unknown,
    ProteinFreeform {
        description: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HgvsDiagnosticError {
    pub code: String,
    pub message: String,
    pub hint: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ParsedHgvs {
    pub accession: String,
    pub coord_type: CoordType,
    pub start: HgvsPosition,
    pub end: Option<HgvsPosition>,
    pub edit: HgvsEdit,
    pub canonical_syntax: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HgvsInspectResult {
    pub input: String,
    pub valid: bool,
    pub parsed: Option<ParsedHgvs>,
    pub normalized: Option<String>,
    pub shifted_steps: usize,
    pub reference_checked: bool,
    pub warnings: Vec<String>,
    pub error: Option<HgvsDiagnosticError>,
}

fn diag_err(
    code: impl Into<String>,
    message: impl Into<String>,
    hint: impl Into<String>,
) -> HgvsDiagnosticError {
    HgvsDiagnosticError {
        code: code.into(),
        message: message.into(),
        hint: hint.into(),
    }
}

fn is_valid_iupac_na(s: &str, allow_u: bool) -> bool {
    !s.is_empty()
        && s.bytes().all(|b| {
            let u = b.to_ascii_uppercase();
            matches!(
                u,
                b'A' | b'C'
                    | b'G'
                    | b'T'
                    | b'N'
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
            ) || (allow_u && u == b'U')
        })
}

fn revcomp_acgt(s: &str) -> String {
    s.bytes()
        .rev()
        .map(|b| match b.to_ascii_uppercase() {
            b'A' => 'T',
            b'T' | b'U' => 'A',
            b'C' => 'G',
            b'G' => 'C',
            other => other as char,
        })
        .collect()
}

fn validate_accession(raw: &str) -> Result<String, HgvsDiagnosticError> {
    let acc = raw.trim();
    if acc.is_empty() {
        return Err(diag_err(
            "E1001",
            "Missing accession before ':'.",
            "Expected RefSeq, Ensembl, LRG, or Assembly(chr) identifier such as NM_000088.3 or NC_000020.11.",
        ));
    }
    if acc.starts_with("GRCh") && acc.contains('(') && acc.ends_with(')') {
        return Ok(acc.to_owned());
    }
    // Strip optional genomic context `NC_000013.11(NM_004119.3)`
    let core = if let Some(open) = acc.find('(')
        && acc.ends_with(')')
    {
        &acc[open + 1..acc.len() - 1]
    } else {
        acc
    };

    let (id_part, version_part) = match core.split_once('.') {
        Some((l, r)) => (l, Some(r)),
        None => (core, None),
    };
    if let Some(v) = version_part
        && (v.is_empty() || !v.chars().all(|c| c.is_ascii_digit()))
    {
        return Err(diag_err(
            "E1001",
            format!("Invalid accession version suffix '.{v}' in '{acc}'."),
            "Accession versions must be positive digits (e.g. .11).",
        ));
    }
    if let Some((prefix, num)) = id_part.split_once('_') {
        if !VALID_PREFIXES.contains(&prefix)
            || num.is_empty()
            || !num.chars().all(|c| c.is_ascii_digit())
        {
            return Err(diag_err(
                "E1001",
                format!("Unrecognized RefSeq/LRG accession '{acc}'."),
                "Accepted prefixes: NC_, NG_, NT_, NW_, NM_, NR_, NP_, XM_, XR_, XP_, LRG_.",
            ));
        }
        return Ok(acc.to_owned());
    }
    if VALID_PREFIXES
        .iter()
        .any(|p| p.starts_with("ENS") && id_part.starts_with(p))
    {
        let rest = &id_part[4..];
        if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_digit()) {
            return Err(diag_err(
                "E1001",
                format!("Malformed Ensembl accession '{acc}'."),
                "Ensembl accessions require digits after ENST/ENSG/ENSP.",
            ));
        }
        return Ok(acc.to_owned());
    }
    Err(diag_err(
        "E1001",
        format!("Invalid accession '{acc}'."),
        "Expected RefSeq (NC_/NM_/NG_/NP_), Ensembl (ENST/ENSG/ENSP), or LRG identifier.",
    ))
}

fn parse_position(raw: &str, coord: CoordType) -> Result<HgvsPosition, HgvsDiagnosticError> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(diag_err(
            "E1005",
            "Unexpected end while parsing position.",
            "Provide an HGVS 1-based coordinate.",
        ));
    }
    if s.starts_with("IVS") {
        return Err(diag_err(
            "E1006",
            format!("Retracted IVS notation '{s}' is not valid HGVS."),
            "Use exon-boundary c.<last_exon_pos>+<offset> or genomic g. notation instead.",
        ));
    }
    if s == "?" {
        return Ok(HgvsPosition {
            raw: "?".into(),
            base: 0,
            offset: None,
            downstream_utr3: false,
            uncertain: true,
        });
    }
    let clean = s.trim_start_matches('(').trim_end_matches(')');
    let uncertain = clean.len() != s.len();
    let (downstream_utr3, body) = if let Some(rest) = clean.strip_prefix('*') {
        if !matches!(
            coord,
            CoordType::Cds | CoordType::NonCoding | CoordType::Rna
        ) {
            return Err(diag_err(
                "E1003",
                format!("3' UTR '*' coordinate '{s}' is invalid on {coord}."),
                "Use '*' only on c., n., or r. transcript coordinates.",
            ));
        }
        (true, rest)
    } else {
        (false, clean)
    };

    // Split intronic offset like `100+1` or `100-2` (handle leading `-` for 5' UTR e.g. `-5`)
    let split_idx = body
        .char_indices()
        .skip(usize::from(body.starts_with('-')))
        .find(|(_, ch)| *ch == '+' || *ch == '-')
        .map(|(i, _)| i);

    let (base_str, offset) = if let Some(idx) = split_idx {
        if !matches!(
            coord,
            CoordType::Cds | CoordType::NonCoding | CoordType::Rna
        ) {
            return Err(diag_err(
                "E1003",
                format!("Intronic offset '{s}' is only valid on transcript coordinates."),
                "Use integer genomic coordinates for g. / m.",
            ));
        }
        let b = &body[..idx];
        let o = &body[idx..];
        let off: i64 = o.parse().map_err(|_| {
            diag_err(
                "E1003",
                format!("Invalid intronic offset '{o}' in '{s}'."),
                "Expected integer offset such as +1 or -2.",
            )
        })?;
        (b, Some(off))
    } else {
        (body, None)
    };

    let base: i64 = base_str.parse().map_err(|_| {
        diag_err(
            "E1003",
            format!("Invalid position integer '{s}'."),
            "HGVS positions are 1-based non-zero integers.",
        )
    })?;
    if base == 0 {
        return Err(diag_err(
            "E1003",
            "Position 0 is forbidden in HGVS nomenclature.",
            "Numbering proceeds directly from -1 to 1.",
        ));
    }
    if base < 0
        && !matches!(
            coord,
            CoordType::Cds | CoordType::NonCoding | CoordType::Rna
        )
    {
        return Err(diag_err(
            "E1003",
            format!("Negative position '{s}' is invalid on {coord}."),
            "Negative UTR coordinates require c./n./r. transcripts.",
        ));
    }
    Ok(HgvsPosition {
        raw: s.to_owned(),
        base,
        offset,
        downstream_utr3,
        uncertain,
    })
}

fn split_location_and_edit(rest: &str) -> Result<(&str, &str), HgvsDiagnosticError> {
    if rest == "=" {
        return Ok(("=", "="));
    }
    if rest == "?" {
        return Ok(("?", "?"));
    }
    for kw in ["delins", "del", "ins", "dup", "inv"] {
        if let Some(idx) = rest.find(kw) {
            return Ok((&rest[..idx], &rest[idx..]));
        }
    }
    // Check SNV `ref>alt`: location is everything up to the last non-digit/paren before '>'
    if let Some(gt) = rest.find('>') {
        let prefix = &rest[..gt];
        if let Some(last_pos) = prefix.rfind(|c: char| c.is_ascii_digit() || c == ')' || c == '?')
            && last_pos < prefix.len()
        {
            let loc = &rest[..=last_pos];
            let edit = &rest[last_pos + 1..];
            return Ok((loc, edit));
        }
        return Err(diag_err(
            "E1004",
            "Missing nucleotide before '>' substitution operator.",
            "Expected syntax such as c.10A>G or g.100C>T.",
        ));
    }
    if let Some(idx) = rest.rfind('=') {
        return Ok((&rest[..idx], "="));
    }
    Err(diag_err(
        "E1004",
        format!("Could not identify HGVS edit operator in '{rest}'."),
        "Expected '>', 'del', 'ins', 'dup', 'inv', 'delins', or '='.",
    ))
}

fn parse_na_edit(raw_edit: &str, rna_mode: bool) -> Result<HgvsEdit, HgvsDiagnosticError> {
    let e = raw_edit.trim();
    if e == "=" {
        return Ok(HgvsEdit::Identity { reference: None });
    }
    if e == "?" {
        return Ok(HgvsEdit::Unknown);
    }
    if let Some(rest) = e.strip_prefix("delins") {
        if !is_valid_iupac_na(rest, rna_mode) {
            return Err(diag_err(
                "E1007",
                format!("Invalid inserted sequence '{rest}' in delins."),
                "Use valid IUPAC nucleotides (A/C/G/T/U/N).",
            ));
        }
        return Ok(HgvsEdit::Delins {
            deleted: None,
            inserted: rest.to_owned(),
        });
    }
    if let Some(di_pos) = e.find("ins")
        && let Some(del_prefix) = e[..di_pos].strip_prefix("del")
    {
        let ins_part = &e[di_pos + 3..];
        if (!del_prefix.is_empty() && !is_valid_iupac_na(del_prefix, rna_mode))
            || !is_valid_iupac_na(ins_part, rna_mode)
        {
            return Err(diag_err(
                "E1007",
                format!("Invalid nucleotide bases in delins '{e}'."),
                "Only IUPAC nucleotides are allowed.",
            ));
        }
        return Ok(HgvsEdit::Delins {
            deleted: (!del_prefix.is_empty()).then(|| del_prefix.to_owned()),
            inserted: ins_part.to_owned(),
        });
    }
    if let Some(rest) = e.strip_prefix("del") {
        if !rest.is_empty() && !is_valid_iupac_na(rest, rna_mode) {
            return Err(diag_err(
                "E1007",
                format!("Invalid deleted sequence '{rest}' in '{e}'."),
                "Use ACGT bases or omit deleted sequence (`del`).",
            ));
        }
        return Ok(HgvsEdit::Deletion {
            deleted: (!rest.is_empty()).then(|| rest.to_owned()),
        });
    }
    if let Some(rest) = e.strip_prefix("ins") {
        if !is_valid_iupac_na(rest, rna_mode) {
            return Err(diag_err(
                "E1007",
                format!("Invalid inserted bases '{rest}' in '{e}'."),
                "Insertions require non-empty IUPAC nucleotides after 'ins'.",
            ));
        }
        return Ok(HgvsEdit::Insertion {
            inserted: rest.to_owned(),
        });
    }
    if let Some(rest) = e.strip_prefix("dup") {
        if !rest.is_empty() && !is_valid_iupac_na(rest, rna_mode) {
            return Err(diag_err(
                "E1007",
                format!("Invalid duplicated sequence '{rest}' in '{e}'."),
                "Omit redundant bases or specify valid nucleotides after 'dup'.",
            ));
        }
        return Ok(HgvsEdit::Duplication {
            duplicated: (!rest.is_empty()).then(|| rest.to_owned()),
        });
    }
    if let Some(rest) = e.strip_prefix("inv") {
        if !rest.is_empty() && !is_valid_iupac_na(rest, rna_mode) {
            return Err(diag_err(
                "E1007",
                format!("Invalid inverted sequence '{rest}' in '{e}'."),
                "Omit sequence after 'inv' per modern HGVS.",
            ));
        }
        return Ok(HgvsEdit::Inversion {
            inverted: (!rest.is_empty()).then(|| rest.to_owned()),
        });
    }
    if let Some((ref_b, alt_b)) = e.split_once('>') {
        if ref_b.len() != 1
            || alt_b.len() != 1
            || !is_valid_iupac_na(ref_b, rna_mode)
            || !is_valid_iupac_na(alt_b, rna_mode)
            || ref_b.eq_ignore_ascii_case(alt_b)
        {
            return Err(diag_err(
                "E1004",
                format!("Invalid substitution '{e}'."),
                "Substitutions compare two distinct single bases (e.g. A>G).",
            ));
        }
        return Ok(HgvsEdit::Substitution {
            reference: ref_b.to_owned(),
            alternate: alt_b.to_owned(),
        });
    }
    Err(diag_err(
        "E1004",
        format!("Unrecognized edit '{e}'."),
        "Expected SNV ('>'), 'del', 'ins', 'dup', 'inv', or 'delins'.",
    ))
}

fn canonicalize_edit_syntax(edit: &HgvsEdit) -> String {
    match edit {
        HgvsEdit::Substitution {
            reference,
            alternate,
        } => format!(
            "{}>{}",
            reference.to_ascii_uppercase(),
            alternate.to_ascii_uppercase()
        ),
        HgvsEdit::Deletion { .. } => "del".into(),
        HgvsEdit::Insertion { inserted } => format!("ins{}", inserted.to_ascii_uppercase()),
        HgvsEdit::Duplication { .. } => "dup".into(),
        HgvsEdit::Inversion { .. } => "inv".into(),
        HgvsEdit::Delins { inserted, .. } => format!("delins{}", inserted.to_ascii_uppercase()),
        HgvsEdit::Identity { .. } => "=".into(),
        HgvsEdit::Unknown => "?".into(),
        HgvsEdit::ProteinFreeform { description } => description.clone(),
    }
}

/// Parses an HGVS variant expression and catches SPDI / IVS / malformed coordinate mistakes.
pub fn parse_hgvs_expression(input: &str) -> Result<ParsedHgvs, HgvsDiagnosticError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(diag_err(
            "E1005",
            "HGVS expression is empty.",
            "Enter an expression such as NC_000020.11:g.10100001A>G or NM_000088.3:c.14_15insT.",
        ));
    }

    // Reject 4-part SPDI `ACC:POS:REF:ALT` explicitly (`mutalyzer` & `R07` rule)
    let colon_count = trimmed.matches(':').count();
    if colon_count >= 3 {
        return Err(diag_err(
            "E1002",
            "Input appears to be SPDI notation (4 colon fields), not standard HGVS.",
            "Convert SPDI to `<Accession>:<g./c./n.><coord><edit>` HGVS format.",
        ));
    }

    let (acc_raw, desc_raw) = trimmed.split_once(':').ok_or_else(|| {
        diag_err(
            "E1005",
            "Missing ':' separator between accession and variant description.",
            "Expected `<Accession>:<type>.<position><edit>`.",
        )
    })?;

    let accession = validate_accession(acc_raw)?;
    let (coord_type, rest) = if let Some(r) = desc_raw.strip_prefix("g.") {
        (CoordType::Genomic, r)
    } else if let Some(r) = desc_raw.strip_prefix("c.") {
        (CoordType::Cds, r)
    } else if let Some(r) = desc_raw.strip_prefix("n.") {
        (CoordType::NonCoding, r)
    } else if let Some(r) = desc_raw.strip_prefix("r.") {
        (CoordType::Rna, r)
    } else if let Some(r) = desc_raw.strip_prefix("p.") {
        (CoordType::Protein, r)
    } else if let Some(r) = desc_raw.strip_prefix("m.") {
        (CoordType::Mitochondrial, r)
    } else {
        return Err(diag_err(
            "E1002",
            format!("Missing or invalid coordinate prefix in '{desc_raw}'."),
            "Supported coordinate types: g., c., n., r., p., m.",
        ));
    };

    if rest.is_empty() {
        return Err(diag_err(
            "E1005",
            "Missing variant position and edit after coordinate prefix.",
            "Add coordinate and edit after g./c./p.",
        ));
    }

    if coord_type == CoordType::Protein {
        if rest.contains(|c: char| c.is_whitespace()) {
            return Err(diag_err(
                "E1006",
                "Whitespace is invalid inside protein HGVS expression.",
                "Remove spaces inside p. notation.",
            ));
        }
        let dummy = HgvsPosition {
            raw: rest.to_owned(),
            base: 1,
            offset: None,
            downstream_utr3: false,
            uncertain: rest.contains('(') || rest == "?",
        };
        return Ok(ParsedHgvs {
            canonical_syntax: format!("{accession}:p.{rest}"),
            accession,
            coord_type,
            start: dummy,
            end: None,
            edit: HgvsEdit::ProteinFreeform {
                description: rest.to_owned(),
            },
        });
    }

    if matches!(
        rest.chars().next(),
        Some('I') if rest.starts_with("IVS")
    ) {
        return Err(diag_err(
            "E1006",
            format!("Retracted IVS notation '{desc_raw}' is rejected."),
            "Replace IVS intron notation with standard c.<pos>+<off> coordinates.",
        ));
    }

    let (loc_str, edit_str) = split_location_and_edit(rest)?;
    if loc_str == "=" && edit_str == "=" {
        return Ok(ParsedHgvs {
            canonical_syntax: format!("{accession}:{coord_type}="),
            accession,
            coord_type,
            start: HgvsPosition {
                raw: "=".into(),
                base: 1,
                offset: None,
                downstream_utr3: false,
                uncertain: false,
            },
            end: None,
            edit: HgvsEdit::Identity { reference: None },
        });
    }
    if loc_str == "?" && edit_str == "?" {
        return Ok(ParsedHgvs {
            canonical_syntax: format!("{accession}:{coord_type}?"),
            accession,
            coord_type,
            start: HgvsPosition {
                raw: "?".into(),
                base: 0,
                offset: None,
                downstream_utr3: false,
                uncertain: true,
            },
            end: None,
            edit: HgvsEdit::Unknown,
        });
    }

    let (start, end) = if let Some((l_str, r_str)) = loc_str.split_once('_') {
        let s = parse_position(l_str, coord_type)?;
        let e = parse_position(r_str, coord_type)?;
        if !s.downstream_utr3
            && !e.downstream_utr3
            && s.offset.is_none()
            && e.offset.is_none()
            && s.base > e.base
        {
            return Err(diag_err(
                "E1003",
                format!("Invalid inverted interval '{l_str}_{r_str}' (start > end)."),
                "Order interval bounds from 5' to 3' ascending.",
            ));
        }
        (s, Some(e))
    } else {
        (parse_position(loc_str, coord_type)?, None)
    };

    let mut edit = parse_na_edit(edit_str, coord_type == CoordType::Rna)?;

    // Canonical delins self-revcomp -> inv check (`delATGinsCAT` -> `inv`) even before ref lookup
    if let HgvsEdit::Delins {
        deleted: Some(del),
        inserted,
    } = &edit
        && del.len() > 1
        && inserted.eq_ignore_ascii_case(&revcomp_acgt(del))
    {
        edit = HgvsEdit::Inversion {
            inverted: Some(del.clone()),
        };
    }

    let canon_edit = canonicalize_edit_syntax(&edit);
    let loc_fmt = match &end {
        Some(e) => format!("{}_{}", start.raw, e.raw),
        None => start.raw.clone(),
    };
    let canonical_syntax = format!("{accession}:{coord_type}{loc_fmt}{canon_edit}");

    Ok(ParsedHgvs {
        accession,
        coord_type,
        start,
        end,
        edit,
        canonical_syntax,
    })
}

/// Validates and 3'-normalizes a parsed simple genomic/DNA interval variant against a supplied
/// 1-based reference window `[window_start_1based .. window_start_1based + ref_window.len())`.
pub fn inspect_and_normalize_hgvs(
    expression: &str,
    ref_window: Option<&[u8]>,
    window_start_1based: u64,
) -> HgvsInspectResult {
    let parsed = match parse_hgvs_expression(expression) {
        Ok(p) => p,
        Err(error) => {
            return HgvsInspectResult {
                input: expression.trim().to_owned(),
                valid: false,
                parsed: None,
                normalized: None,
                shifted_steps: 0,
                reference_checked: false,
                warnings: Vec::new(),
                error: Some(error),
            };
        }
    };

    let mut warnings = Vec::new();
    if parsed.start.uncertain || parsed.end.as_ref().is_some_and(|e| e.uncertain) {
        warnings.push("Approximate/uncertain HGVS coordinate breakpoints cannot be shifted deterministically.".into());
    }

    let Some(ref_seq) = ref_window else {
        if !matches!(parsed.edit, HgvsEdit::Identity { .. } | HgvsEdit::Unknown) {
            warnings.push(
                "No reference FASTA window supplied; returning spec-canonical syntax without 3'-shuffle or reference-base verification.".into(),
            );
        }
        return HgvsInspectResult {
            input: expression.trim().to_owned(),
            valid: true,
            normalized: Some(parsed.canonical_syntax.clone()),
            parsed: Some(parsed),
            shifted_steps: 0,
            reference_checked: false,
            warnings,
            error: None,
        };
    };

    if matches!(parsed.coord_type, CoordType::Protein)
        || matches!(parsed.edit, HgvsEdit::Identity { .. } | HgvsEdit::Unknown)
        || parsed.start.base < 1
        || parsed.start.offset.is_some()
        || parsed.end.as_ref().is_some_and(|e| e.offset.is_some())
    {
        warnings.push("Reference-sequence 3'-shifting applies to exonic/genomic contiguous DNA intervals without intronic offsets.".into());
        return HgvsInspectResult {
            input: expression.trim().to_owned(),
            valid: true,
            normalized: Some(parsed.canonical_syntax.clone()),
            parsed: Some(parsed),
            shifted_steps: 0,
            reference_checked: false,
            warnings,
            error: None,
        };
    }

    let start_pos = parsed.start.base as u64;
    let end_pos = parsed
        .end
        .as_ref()
        .map(|e| e.base as u64)
        .unwrap_or(start_pos);
    let win_end = window_start_1based.saturating_add(ref_seq.len() as u64);
    if start_pos < window_start_1based || end_pos >= win_end {
        return HgvsInspectResult {
            input: expression.trim().to_owned(),
            valid: false,
            normalized: None,
            parsed: Some(parsed),
            shifted_steps: 0,
            reference_checked: true,
            warnings,
            error: Some(diag_err(
                "E3001",
                format!(
                    "Variant position {start_pos}..{end_pos} is outside supplied reference window ({window_start_1based}..{}).",
                    win_end.saturating_sub(1)
                ),
                "Choose the matching FASTA contig/reference window.",
            )),
        };
    }

    let idx0 = (start_pos - window_start_1based) as usize;
    let idx1_excl = (end_pos - window_start_1based + 1) as usize;
    let ref_slice: Vec<u8> = ref_seq[idx0..idx1_excl]
        .iter()
        .map(u8::to_ascii_uppercase)
        .collect();

    match &parsed.edit.clone() {
        HgvsEdit::Substitution {
            reference,
            alternate,
        } => {
            if ref_slice.len() != 1 || ref_slice[0] != reference.as_bytes()[0].to_ascii_uppercase()
            {
                return HgvsInspectResult {
                    input: expression.trim().to_owned(),
                    valid: false,
                    normalized: None,
                    parsed: Some(parsed),
                    shifted_steps: 0,
                    reference_checked: true,
                    warnings,
                    error: Some(diag_err(
                        "E3002",
                        format!(
                            "Reference mismatch at position {start_pos}: expected '{}', observed FASTA base '{}'.",
                            reference,
                            String::from_utf8_lossy(&ref_slice)
                        ),
                        "Verify assembly build and transcript/genomic strand.",
                    )),
                };
            }
            let norm = format!(
                "{}:{}{}{}>{}",
                parsed.accession,
                parsed.coord_type,
                start_pos,
                reference.to_ascii_uppercase(),
                alternate.to_ascii_uppercase()
            );
            HgvsInspectResult {
                input: expression.trim().to_owned(),
                valid: true,
                parsed: Some(parsed),
                normalized: Some(norm),
                shifted_steps: 0,
                reference_checked: true,
                warnings,
                error: None,
            }
        }
        HgvsEdit::Deletion { deleted } => {
            if let Some(d) = deleted
                && !d.eq_ignore_ascii_case(&String::from_utf8_lossy(&ref_slice))
            {
                return HgvsInspectResult {
                    input: expression.trim().to_owned(),
                    valid: false,
                    normalized: None,
                    parsed: Some(parsed),
                    shifted_steps: 0,
                    reference_checked: true,
                    warnings,
                    error: Some(diag_err(
                        "E3002",
                        format!(
                            "Deletion reference mismatch at {start_pos}..{end_pos}: stated '{d}', FASTA '{}'.",
                            String::from_utf8_lossy(&ref_slice)
                        ),
                        "Verify stated deleted bases against reference FASTA.",
                    )),
                };
            }
            // Exact HGVS 3'-rule rotation invariant over 0-based [s, e) (`R07 normalize/shuffle.rs`)
            let del_len = idx1_excl - idx0;
            let mut s = idx0;
            let mut e = idx1_excl;
            let mut steps = 0usize;
            while e < ref_seq.len() {
                let left = ref_seq[s].to_ascii_uppercase();
                let next = ref_seq[e].to_ascii_uppercase();
                if left != next {
                    break;
                }
                s += 1;
                e += 1;
                steps += 1;
            }
            let ns = window_start_1based + (s as u64);
            let ne = ns + (del_len as u64) - 1;
            let loc = if del_len == 1 {
                format!("{ns}")
            } else {
                format!("{ns}_{ne}")
            };
            let norm = format!("{}:{}{}del", parsed.accession, parsed.coord_type, loc);
            HgvsInspectResult {
                input: expression.trim().to_owned(),
                valid: true,
                parsed: Some(parsed),
                normalized: Some(norm),
                shifted_steps: steps,
                reference_checked: true,
                warnings,
                error: None,
            }
        }
        HgvsEdit::Duplication { duplicated } => {
            if let Some(d) = duplicated
                && !d.eq_ignore_ascii_case(&String::from_utf8_lossy(&ref_slice))
            {
                return HgvsInspectResult {
                    input: expression.trim().to_owned(),
                    valid: false,
                    normalized: None,
                    parsed: Some(parsed),
                    shifted_steps: 0,
                    reference_checked: true,
                    warnings,
                    error: Some(diag_err(
                        "E3002",
                        format!(
                            "Duplication reference mismatch at {start_pos}..{end_pos}: stated '{d}', FASTA '{}'.",
                            String::from_utf8_lossy(&ref_slice)
                        ),
                        "Verify duplicated bases against reference FASTA.",
                    )),
                };
            }
            let dup_len = idx1_excl - idx0;
            let mut s = idx0;
            let mut e = idx1_excl;
            let mut steps = 0usize;
            while e < ref_seq.len() {
                if !ref_seq[s].eq_ignore_ascii_case(&ref_seq[e]) {
                    break;
                }
                s += 1;
                e += 1;
                steps += 1;
            }
            let ns = window_start_1based + (s as u64);
            let ne = ns + (dup_len as u64) - 1;
            let loc = if dup_len == 1 {
                format!("{ns}")
            } else {
                format!("{ns}_{ne}")
            };
            let norm = format!("{}:{}{}dup", parsed.accession, parsed.coord_type, loc);
            HgvsInspectResult {
                input: expression.trim().to_owned(),
                valid: true,
                parsed: Some(parsed),
                normalized: Some(norm),
                shifted_steps: steps,
                reference_checked: true,
                warnings,
                error: None,
            }
        }
        HgvsEdit::Insertion { inserted } => {
            // Check 3'-shift on insertion: inserted sequence rotates right over identical reference repeat tract;
            // if right-shifted position matches immediately preceding L bases -> canonicalize `dup`!
            let ins_bytes: Vec<u8> = inserted.bytes().map(|b| b.to_ascii_uppercase()).collect();
            let ins_len = ins_bytes.len();
            // Insertions occur between idx0 (left anchor) and idx1 (right anchor = idx0 + 1)
            let mut insert_at = idx0 + 1;
            let mut rot = ins_bytes.clone();
            let mut steps = 0usize;
            while insert_at < ref_seq.len() {
                let next = ref_seq[insert_at].to_ascii_uppercase();
                if rot[0] != next {
                    break;
                }
                rot.rotate_left(1);
                insert_at += 1;
                steps += 1;
            }
            let norm = if insert_at >= ins_len
                && ref_seq[insert_at - ins_len..insert_at]
                    .iter()
                    .map(u8::to_ascii_uppercase)
                    .eq(rot.iter().copied())
            {
                let ds = window_start_1based + ((insert_at - ins_len) as u64);
                let de = ds + (ins_len as u64) - 1;
                if ins_len == 1 {
                    format!("{}:{}{}dup", parsed.accession, parsed.coord_type, ds)
                } else {
                    format!("{}:{}{}_{}dup", parsed.accession, parsed.coord_type, ds, de)
                }
            } else {
                let left_pos = window_start_1based + (insert_at.saturating_sub(1) as u64);
                let right_pos = left_pos + 1;
                let ins_str = String::from_utf8_lossy(&rot);
                format!(
                    "{}:{}{}_{}ins{}",
                    parsed.accession, parsed.coord_type, left_pos, right_pos, ins_str
                )
            };
            HgvsInspectResult {
                input: expression.trim().to_owned(),
                valid: true,
                parsed: Some(parsed),
                normalized: Some(norm),
                shifted_steps: steps,
                reference_checked: true,
                warnings,
                error: None,
            }
        }
        _ => HgvsInspectResult {
            input: expression.trim().to_owned(),
            valid: true,
            normalized: Some(parsed.canonical_syntax.clone()),
            parsed: Some(parsed),
            shifted_steps: 0,
            reference_checked: true,
            warnings,
            error: None,
        },
    }
}

/// Converts a normalized VCF allele (`chrom`, `pos` 1-based, `ref_allele`, `alt_allele`)
/// into genomic `g.` HGVS notation without inventing transcript annotations.
pub fn vcf_allele_to_hgvs(
    accession_or_chrom: &str,
    pos_1based: u64,
    ref_allele: &str,
    alt_allele: &str,
) -> Result<String, Error> {
    if pos_1based == 0 || ref_allele.is_empty() || alt_allele.is_empty() {
        return Err(Error::Invalid(
            "VCF allele requires 1-based position, REF, and ALT.",
        ));
    }
    let mut r = ref_allele.trim().as_bytes().to_vec();
    let mut a = alt_allele.trim().as_bytes().to_vec();
    let mut start = pos_1based;

    // Trim shared suffix first while keeping >=1 base
    while r.len() > 1 && a.len() > 1 && r.last() == a.last() {
        r.pop();
        a.pop();
    }
    // Trim shared prefix
    let mut p = 0usize;
    while p < r.len() && p < a.len() && r[p].eq_ignore_ascii_case(&a[p]) {
        p += 1;
        start += 1;
    }
    let rem_r = &r[p..];
    let rem_a = &a[p..];

    if rem_r.len() == 1 && rem_a.len() == 1 {
        return Ok(format!(
            "{accession_or_chrom}:g.{start}{}>{}",
            (rem_r[0] as char).to_ascii_uppercase(),
            (rem_a[0] as char).to_ascii_uppercase()
        ));
    }
    if rem_r.is_empty() && !rem_a.is_empty() {
        let left = start.saturating_sub(1).max(1);
        let ins_str = String::from_utf8_lossy(rem_a).to_ascii_uppercase();
        return Ok(format!(
            "{accession_or_chrom}:g.{left}_{}ins{ins_str}",
            left + 1
        ));
    }
    if !rem_r.is_empty() && rem_a.is_empty() {
        let end = start + (rem_r.len() as u64) - 1;
        return if rem_r.len() == 1 {
            Ok(format!("{accession_or_chrom}:g.{start}del"))
        } else {
            Ok(format!("{accession_or_chrom}:g.{start}_{end}del"))
        };
    }
    let end = start + (rem_r.len() as u64) - 1;
    let ins_str = String::from_utf8_lossy(rem_a).to_ascii_uppercase();
    if rem_r.len() == 1 {
        Ok(format!("{accession_or_chrom}:g.{start}delins{ins_str}"))
    } else {
        Ok(format!(
            "{accession_or_chrom}:g.{start}_{end}delins{ins_str}"
        ))
    }
}
