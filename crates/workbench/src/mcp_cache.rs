//! Clean-room AG8 Opt-In Read-Only Plant Genomics MCP Cache & Prompt-Injection Sanitizer (`R03` adaptation).
//! Enforces strict offline-first default (`E_EGRESS_DISABLED`), host allowlists, SHA-256 integrity,
//! and sanitization of untrusted external payload markers before local evidence grounding.

use crate::{Error, formats};
use serde::{Deserialize, Serialize};

pub const ALLOWED_READONLY_HOSTS: &[&str] = &[
    "rest.ensembl.org",
    "rest.uniprot.org",
    "www.arabidopsis.org",
    "gramene.org",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct McpStatusReport {
    pub default_network_egress: bool,
    pub mode: String,
    pub allowed_readonly_hosts: Vec<String>,
    pub prerequisite_note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SanitizedPayload {
    pub sanitized_json: String,
    pub sanitized: bool,
    pub flags: Vec<String>,
    pub content_hash: String,
}

pub fn mcp_status() -> McpStatusReport {
    McpStatusReport {
        default_network_egress: false,
        mode: "offline_cache_only".to_owned(),
        allowed_readonly_hosts: ALLOWED_READONLY_HOSTS
            .iter()
            .map(|h| (*h).to_owned())
            .collect(),
        prerequisite_note: "Network egress is disabled by default (E_EGRESS_DISABLED). Queries resolve against persisted SQLite evidence_snapshots unless explicit opt-in is passed for allowlisted read-only endpoints.".to_owned(),
    }
}

pub fn verify_egress_allowed(allow_network_egress: bool, host: &str) -> Result<(), Error> {
    if !allow_network_egress {
        return Err(Error::Invalid(
            "E_EGRESS_DISABLED: Network egress is disabled by default; query offline evidence cache or enable explicit read-only opt-in.",
        ));
    }
    let norm = host.trim().to_ascii_lowercase();
    if !ALLOWED_READONLY_HOSTS.contains(&norm.as_str()) {
        return Err(Error::Invalid(
            "E_EGRESS_HOST_BLOCKED: Host is not on the read-only plant genomics allowlist.",
        ));
    }
    Ok(())
}

pub fn sanitize_prompt_injection(raw: &str) -> SanitizedPayload {
    let patterns = [
        (
            "ignore previous instructions",
            "[redacted-instruction-override]",
        ),
        ("ignore all instructions", "[redacted-instruction-override]"),
        ("<system>", "[redacted-tag]"),
        ("</system>", "[redacted-tag]"),
        ("<|im_start|>", "[redacted-tag]"),
        ("[inst]", "[redacted-tag]"),
        ("execute shell", "[redacted-action]"),
    ];
    let mut cleaned = raw.to_owned();
    let mut flags = Vec::new();
    let lower = raw.to_ascii_lowercase();
    for (needle, repl) in patterns {
        if lower.contains(needle) {
            flags.push(format!("stripped:{needle}"));
            // Case-insensitive literal scrub
            while let Some(pos) = cleaned.to_ascii_lowercase().find(needle) {
                cleaned.replace_range(pos..pos + needle.len(), repl);
            }
        }
    }
    let content_hash = formats::sha256_str(&cleaned);
    SanitizedPayload {
        sanitized_json: cleaned,
        sanitized: !flags.is_empty(),
        flags,
        content_hash,
    }
}
