//! Pure-Rust AG1 Dataset Hub (`R01 K81ta/mona` schema v4 clean-room core).
//! Handles `genome.toml` / JSON manifest parsing, path & URL sanitization,
//! streaming SHA-256 verification, cancellable CAS staging, and offline cache locks.

use crate::{Error, local_file};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

pub const SCHEMA_VERSION: u32 = 4;
const STAGE_PREFIX: &str = ".gp-stage-";
static STAGE_SEQ: AtomicU64 = AtomicU64::new(1);

const DOS_DEVICES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

const SENSITIVE_QUERY_KEYS: &[&str] = &[
    "access_key",
    "access_token",
    "accesskey",
    "accesstoken",
    "apikey",
    "api_key",
    "auth",
    "authorization",
    "awsaccesskeyid",
    "client_secret",
    "credential",
    "credentials",
    "expires",
    "googleaccessid",
    "jwt",
    "key_pair_id",
    "oauth_token",
    "password",
    "policy",
    "refresh_token",
    "sas",
    "secret",
    "security_token",
    "sig",
    "signature",
    "token",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DatasetEntrySpec {
    pub key: String,
    pub kind: String,
    pub relative_path: String,
    pub source_uri: String,
    pub accession: String,
    pub license: String,
    pub expected_sha256: Option<String>,
    pub expected_bytes: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GenomeManifest {
    pub schema_version: u32,
    pub name: String,
    pub version: String,
    pub accession: String,
    pub source_uri: String,
    pub license: String,
    pub entries: Vec<DatasetEntrySpec>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DatasetLockEntry {
    pub key: String,
    pub relative_path: String,
    pub source_uri: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub accession: String,
    pub license: String,
    pub verified: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GenomeLock {
    pub schema_version: u32,
    pub name: String,
    pub version: String,
    pub accession: String,
    pub license: String,
    pub manifest_sha256: String,
    pub entries: Vec<DatasetLockEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StagedBlob {
    pub sha256: String,
    pub size_bytes: u64,
    pub cache_path: PathBuf,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CachedFileCheck {
    pub relative_path: String,
    pub expected_sha256: String,
    pub observed_sha256: Option<String>,
    pub expected_bytes: u64,
    pub observed_bytes: Option<u64>,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DatasetVerificationReport {
    pub release_id: i64,
    pub release_name: String,
    pub release_version: String,
    pub overall_state: String,
    pub verified_count: usize,
    pub tampered_count: usize,
    pub missing_count: usize,
    pub files: Vec<CachedFileCheck>,
}

/// Validates a manifest relative path against traversal, Windows DOS reserved names, and staging prefixes.
pub fn validate_safe_relative_path(raw: &str) -> Result<String, Error> {
    let s = raw.trim();
    if s.is_empty()
        || s.chars()
            .any(|c| c.is_control() || matches!(c, '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*'))
    {
        return Err(Error::Invalid(
            "Dataset relative path contains empty or unsafe characters.",
        ));
    }
    let parts: Vec<&str> = s.split('/').collect();
    for (idx, part) in parts.iter().enumerate() {
        if part.is_empty() || *part == "." || *part == ".." || part.ends_with(['.', ' ']) {
            return Err(Error::Invalid(
                "Dataset relative path contains invalid segment or dot traversal.",
            ));
        }
        let stem = part.split('.').next().unwrap_or("").trim_end();
        let upper = stem.to_ascii_uppercase();
        if DOS_DEVICES.iter().any(|dev| *dev == upper) {
            return Err(Error::Invalid(
                "Dataset path uses a reserved Windows device identifier.",
            ));
        }
        let lower = part.to_ascii_lowercase();
        if (idx == 0
            && (lower == "genome.toml"
                || lower == "genome.lock"
                || lower == "mona.toml"
                || lower == "mona.lock"))
            || lower.starts_with(STAGE_PREFIX)
            || lower.starts_with(".mona-stage-")
        {
            return Err(Error::Invalid(
                "Dataset path collides with reserved manifest or staging names.",
            ));
        }
    }
    Ok(parts.join("/"))
}

/// Strips embedded userinfo or sensitive query parameters (`token`, `sig`, `sas`, `apikey`, etc.).
pub fn sanitize_source_uri(raw: &str) -> Result<String, Error> {
    let s = raw.trim();
    if s.is_empty() {
        return Ok(String::new());
    }
    if s.chars().any(char::is_control) {
        return Err(Error::Invalid("Dataset source URI contains control chars."));
    }
    let (base, frag) = match s.split_once('#') {
        Some((b, f)) => (b, Some(f)),
        None => (s, None),
    };
    let clean_base = if let Some((scheme_rest, path_q)) = base.split_once("://") {
        let lower_scheme = scheme_rest.to_ascii_lowercase();
        if !matches!(lower_scheme.as_str(), "https" | "http" | "local" | "file") {
            return Err(Error::Invalid(
                "Dataset source URI scheme must be http, https, local, or file.",
            ));
        }
        let host_split = path_q.split_once('/');
        let authority = host_split.map(|(a, _)| a).unwrap_or(path_q);
        if authority.contains('@') {
            return Err(Error::Invalid(
                "Dataset source URI must not contain embedded credentials.",
            ));
        }
        base
    } else {
        base
    };
    let mut sanitized = if let Some((path, query)) = clean_base.split_once('?') {
        let pairs: Vec<String> = query
            .split('&')
            .filter(|kv| !kv.is_empty())
            .map(|kv| match kv.split_once('=') {
                Some((k, v)) => {
                    let kl = k.to_ascii_lowercase().replace('-', "_");
                    if SENSITIVE_QUERY_KEYS.iter().any(|sk| *sk == kl)
                        || kl.starts_with("x_amz_")
                        || kl.starts_with("x_goog_")
                        || kl.starts_with("x_ms_")
                    {
                        format!("{k}=REDACTED")
                    } else {
                        format!("{k}={v}")
                    }
                }
                None => kv.to_owned(),
            })
            .collect();
        if pairs.is_empty() {
            path.to_owned()
        } else {
            format!("{path}?{}", pairs.join("&"))
        }
    } else {
        clean_base.to_owned()
    };
    if let Some(f) = frag
        && !f.is_empty()
    {
        sanitized.push('#');
        sanitized.push_str(f);
    }
    Ok(sanitized)
}

fn unquote_toml_val(raw: &str) -> Result<String, Error> {
    let v = raw.trim();
    if (v.starts_with('"') && v.ends_with('"') && v.len() >= 2)
        || (v.starts_with('\'') && v.ends_with('\'') && v.len() >= 2)
    {
        Ok(v[1..v.len() - 1].to_owned())
    } else {
        Ok(v.to_owned())
    }
}

/// Parses either a canonical JSON manifest/lock OR a bounded `genome.toml` (`schema_version = 4`).
pub fn parse_manifest(text: &str) -> Result<GenomeManifest, Error> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(Error::Invalid("Dataset manifest is empty."));
    }
    if trimmed.starts_with('{') {
        let mut parsed: GenomeManifest = serde_json::from_str(trimmed)
            .map_err(|_| Error::Invalid("Dataset JSON manifest does not match schema."))?;
        validate_manifest(&mut parsed)?;
        return Ok(parsed);
    }

    let mut manifest = GenomeManifest {
        schema_version: 0,
        name: String::new(),
        version: String::new(),
        accession: String::new(),
        source_uri: String::new(),
        license: String::new(),
        entries: Vec::new(),
    };
    let mut section = String::from("root");
    let mut cur_entry: Option<DatasetEntrySpec> = None;

    for raw_line in trimmed.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line == "[[entries]]" {
            if let Some(e) = cur_entry.take() {
                manifest.entries.push(e);
            }
            section = "entry".to_owned();
            cur_entry = Some(DatasetEntrySpec {
                key: String::new(),
                kind: "local".to_owned(),
                relative_path: String::new(),
                source_uri: String::new(),
                accession: String::new(),
                license: String::new(),
                expected_sha256: None,
                expected_bytes: None,
            });
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if let Some(e) = cur_entry.take() {
                manifest.entries.push(e);
            }
            section = line[1..line.len() - 1].trim().to_owned();
            continue;
        }
        let (k_raw, v_raw) = line.split_once('=').ok_or(Error::Invalid(
            "Malformed key=value line in dataset manifest.",
        ))?;
        let key = k_raw.trim();
        let val = unquote_toml_val(v_raw)?;
        match (section.as_str(), key) {
            ("root" | "dataset", "schema_version") => {
                manifest.schema_version = val
                    .parse::<u32>()
                    .map_err(|_| Error::Invalid("Manifest schema_version must be integer 4."))?;
            }
            ("root" | "dataset", "name") => manifest.name = val,
            ("root" | "dataset", "version") => manifest.version = val,
            ("root" | "dataset", "accession") => manifest.accession = val,
            ("root" | "dataset", "source_uri" | "source") => manifest.source_uri = val,
            ("root" | "dataset", "license") => manifest.license = val,
            ("entry", "key") => {
                if let Some(e) = cur_entry.as_mut() {
                    e.key = val;
                }
            }
            ("entry", "kind") => {
                if let Some(e) = cur_entry.as_mut() {
                    e.kind = val;
                }
            }
            ("entry", "relative_path" | "path") => {
                if let Some(e) = cur_entry.as_mut() {
                    e.relative_path = val;
                }
            }
            ("entry", "source_uri" | "url") => {
                if let Some(e) = cur_entry.as_mut() {
                    e.source_uri = val;
                }
            }
            ("entry", "accession") => {
                if let Some(e) = cur_entry.as_mut() {
                    e.accession = val;
                }
            }
            ("entry", "license") => {
                if let Some(e) = cur_entry.as_mut() {
                    e.license = val;
                }
            }
            ("entry", "sha256" | "expected_sha256") => {
                if let Some(e) = cur_entry.as_mut()
                    && !val.is_empty()
                {
                    e.expected_sha256 = Some(val.to_ascii_lowercase());
                }
            }
            ("entry", "size_bytes" | "expected_bytes") => {
                if let Some(e) = cur_entry.as_mut()
                    && !val.is_empty()
                {
                    e.expected_bytes =
                        Some(val.parse::<u64>().map_err(|_| {
                            Error::Invalid("Invalid size_bytes in manifest entry.")
                        })?);
                }
            }
            _ => {
                return Err(Error::Invalid(
                    "Unknown section or field in dataset manifest.",
                ));
            }
        }
    }
    if let Some(e) = cur_entry.take() {
        manifest.entries.push(e);
    }
    validate_manifest(&mut manifest)?;
    Ok(manifest)
}

fn validate_manifest(m: &mut GenomeManifest) -> Result<(), Error> {
    if m.schema_version != SCHEMA_VERSION {
        return Err(Error::Invalid("Manifest schema_version must be 4."));
    }
    if m.name.trim().is_empty() || m.version.trim().is_empty() {
        return Err(Error::Invalid("Manifest name and version are required."));
    }
    if m.entries.is_empty() {
        return Err(Error::Invalid(
            "Dataset manifest must list at least one entry.",
        ));
    }
    m.source_uri = sanitize_source_uri(&m.source_uri)?;
    for entry in &mut m.entries {
        entry.relative_path = validate_safe_relative_path(&entry.relative_path)?;
        if entry.key.trim().is_empty() {
            entry.key = entry.relative_path.clone();
        }
        entry.source_uri = sanitize_source_uri(&entry.source_uri)?;
        if let Some(sha) = &entry.expected_sha256 {
            let norm = sha.trim().to_ascii_lowercase();
            if norm.len() != 64 || !norm.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(Error::Invalid(
                    "Manifest entry SHA-256 digest must be 64 hex characters.",
                ));
            }
            entry.expected_sha256 = Some(norm);
        }
    }
    Ok(())
}

/// Computes SHA-256 and exact byte count from a regular local file cleanly with optional cancellation.
pub fn hash_file_streaming(
    path: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<(String, u64), Error> {
    let file = local_file::open_regular(path)?;
    let mut reader = file.take(local_file::MAX_IMPORT_BYTES + 1);
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(Error::Cancelled);
        }
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > local_file::MAX_IMPORT_BYTES {
            return Err(Error::Invalid("Dataset file exceeds 2 GB safety cap."));
        }
        hasher.update(&buf[..n]);
    }
    if total == 0 {
        return Err(Error::Invalid("Dataset file cannot be empty."));
    }
    Ok((format!("{:x}", hasher.finalize()), total))
}

pub fn cas_blob_path(cache_dir: &Path, sha256: &str) -> PathBuf {
    cache_dir.join(&sha256[..2]).join(sha256)
}

/// Stages a source file into `.gp-stage-*`, verifies SHA-256/bytes and cancellation,
/// then atomically commits to immutable content-addressed cache `<cache_dir>/<xx>/<sha256>`.
pub fn stage_and_verify_to_cache(
    source: &Path,
    cache_dir: &Path,
    expected_sha256: Option<&str>,
    expected_bytes: Option<u64>,
    cancel: Option<&AtomicBool>,
) -> Result<StagedBlob, Error> {
    fs::create_dir_all(cache_dir)?;
    let seq = STAGE_SEQ.fetch_add(1, Ordering::Relaxed);
    let stage_path = cache_dir.join(format!("{STAGE_PREFIX}{}-{seq}.tmp", std::process::id()));

    let copy_res: Result<(String, u64), Error> = (|| {
        let input = local_file::open_regular(source)?;
        let mut reader = input.take(local_file::MAX_IMPORT_BYTES + 1);
        let mut out = File::create(&stage_path)?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut bytes = 0u64;
        loop {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                return Err(Error::Cancelled);
            }
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            bytes += n as u64;
            if bytes > local_file::MAX_IMPORT_BYTES {
                return Err(Error::Invalid("Dataset file exceeds 2 GB safety cap."));
            }
            hasher.update(&buf[..n]);
            out.write_all(&buf[..n])?;
        }
        if bytes == 0 {
            return Err(Error::Invalid("Dataset file cannot be empty."));
        }
        out.sync_all()?;
        Ok((format!("{:x}", hasher.finalize()), bytes))
    })();

    let (sha, size) = match copy_res {
        Ok(v) => v,
        Err(e) => {
            let _ = fs::remove_file(&stage_path);
            return Err(e);
        }
    };

    if let Some(exp_b) = expected_bytes
        && exp_b != size
    {
        let _ = fs::remove_file(&stage_path);
        return Err(Error::Invalid(
            "Dataset byte size mismatch: file appears tampered or truncated.",
        ));
    }
    if let Some(exp_sha) = expected_sha256
        && !exp_sha.eq_ignore_ascii_case(&sha)
    {
        let _ = fs::remove_file(&stage_path);
        return Err(Error::Invalid(
            "Dataset SHA-256 mismatch: file appears tampered or corrupted.",
        ));
    }

    let final_path = cas_blob_path(cache_dir, &sha);
    if let Some(parent) = final_path.parent() {
        fs::create_dir_all(parent)?;
    }
    if final_path.exists() {
        let _ = fs::remove_file(&stage_path);
        let (cached_sha, cached_size) = hash_file_streaming(&final_path, cancel)?;
        if !cached_sha.eq_ignore_ascii_case(&sha) || cached_size != size {
            return Err(Error::Invalid(
                "Existing immutable cache entry failed SHA-256 integrity check.",
            ));
        }
    } else {
        fs::rename(&stage_path, &final_path)?;
    }

    Ok(StagedBlob {
        sha256: sha,
        size_bytes: size,
        cache_path: final_path,
    })
}

/// Resolves and verifies every entry in a `GenomeLock` purely from the local immutable cache (offline).
pub fn install_from_lock_cache(
    lock: &GenomeLock,
    cache_dir: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<StagedBlob>, Error> {
    if lock.schema_version != SCHEMA_VERSION {
        return Err(Error::Invalid("Unsupported genome.lock schema_version."));
    }
    if lock.entries.is_empty() {
        return Err(Error::Invalid("genome.lock contains zero entries."));
    }
    let mut resolved = Vec::with_capacity(lock.entries.len());
    for entry in &lock.entries {
        validate_safe_relative_path(&entry.relative_path)?;
        let blob_path = cas_blob_path(cache_dir, &entry.sha256);
        if !blob_path.is_file() {
            return Err(Error::Invalid(
                "Offline cache install failed: required dataset blob missing from local cache.",
            ));
        }
        let (obs_sha, obs_bytes) = hash_file_streaming(&blob_path, cancel)?;
        if !obs_sha.eq_ignore_ascii_case(&entry.sha256) || obs_bytes != entry.size_bytes {
            return Err(Error::Invalid(
                "Offline cache install failed: cached blob failed SHA-256 verification.",
            ));
        }
        resolved.push(StagedBlob {
            sha256: obs_sha,
            size_bytes: obs_bytes,
            cache_path: blob_path,
        });
    }
    Ok(resolved)
}

pub fn build_lock(
    name: &str,
    version: &str,
    accession: &str,
    license: &str,
    manifest_bytes: &[u8],
    entries: Vec<DatasetLockEntry>,
) -> GenomeLock {
    let mut h = Sha256::new();
    h.update(manifest_bytes);
    GenomeLock {
        schema_version: SCHEMA_VERSION,
        name: name.to_owned(),
        version: version.to_owned(),
        accession: accession.to_owned(),
        license: license.to_owned(),
        manifest_sha256: format!("{:x}", h.finalize()),
        entries,
    }
}

pub fn release_digest(entries: &[DatasetLockEntry]) -> (String, u64) {
    let mut h = Sha256::new();
    let mut total_bytes = 0u64;
    let mut sorted = entries.to_vec();
    sorted.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    for e in sorted {
        total_bytes = total_bytes.saturating_add(e.size_bytes);
        h.update(e.relative_path.as_bytes());
        h.update(b":");
        h.update(e.sha256.as_bytes());
        h.update(b":");
        h.update(e.size_bytes.to_string().as_bytes());
        h.update(b"\n");
    }
    (format!("{:x}", h.finalize()), total_bytes)
}
