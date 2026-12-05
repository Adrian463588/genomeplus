use crate::{Error, qc::Metrics, store::artifact};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Json,
    Csv,
    Html,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Input {
    pub name: String,
    pub sha256: String,
    pub bytes: i64,
}

impl From<artifact::Model> for Input {
    fn from(artifact: artifact::Model) -> Self {
        Self {
            name: artifact.name,
            sha256: artifact.sha256,
            bytes: artifact.bytes,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub schema_version: u8,
    pub software_version: String,
    pub method: String,
    pub run_id: i64,
    pub project: String,
    pub finished_at_unix: i64,
    pub input: Input,
    pub metrics: Metrics,
    pub limitations: Vec<String>,
}

pub fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

impl Report {
    pub fn render(&self, format: Format) -> Result<String, Error> {
        let json = serde_json::to_string_pretty(self)?;
        Ok(match format {
            Format::Json => json,
            Format::Html => {
                let gc_display = self
                    .metrics
                    .gc_fraction
                    .map_or_else(|| "Undefined".to_owned(), |v| format!("{:.4}%", 100.0 * v));
                let mut rows_html = String::new();
                for (len, count) in &self.metrics.read_lengths {
                    let _ = write!(rows_html, "<tr><td>{len} bp</td><td>{count}</td></tr>");
                }
                let mut limits_html = String::new();
                for lim in &self.limitations {
                    let _ = write!(limits_html, "<li>{}</li>", escape_html(lim));
                }
                format!(
                    "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
<title>GenomePlus QC report</title>\
<style>body{{font-family:\"Segoe UI\",system-ui,sans-serif;margin:2rem auto;max-width:920px;color:#263444;background:#f7f5ef;line-height:1.5}}\
.card{{background:#fff;border:1px solid #c3c1c9;border-radius:12px;padding:1.25rem;margin-bottom:1rem}}\
table{{border-collapse:collapse;width:100%}}th,td{{text-align:left;padding:.5rem;border-bottom:1px solid #c3c1c9}}\
.mono{{font-family:monospace;word-break:break-all}}.notice{{background:#dceaf7;padding:.6rem .9rem;border-radius:8px}}</style></head>\
<body><h1>GenomePlus QC report</h1>\
<p class=\"notice\">Research use only. Not for clinical diagnosis.</p>\
<section class=\"card\"><h2>Provenance</h2><table>\
<tr><th>Project</th><td>{}</td></tr>\
<tr><th>Run ID</th><td>{}</td></tr>\
<tr><th>Input File</th><td>{}</td></tr>\
<tr><th>Input SHA-256</th><td class=\"mono\">{}</td></tr>\
<tr><th>Input Size</th><td>{} bytes</td></tr>\
<tr><th>Method</th><td>{}</td></tr>\
<tr><th>Software Version</th><td>{}</td></tr>\
<tr><th>Finished (Unix UTC)</th><td>{}</td></tr>\
</table></section>\
<section class=\"card\"><h2>Quality Metrics</h2><table>\
<tr><th>Reads</th><td>{}</td></tr>\
<tr><th>Total Bases</th><td>{}</td></tr>\
<tr><th>Canonical Bases (A/C/G/T)</th><td>{}</td></tr>\
<tr><th>Ambiguous Bases</th><td>{} ({} N)</td></tr>\
<tr><th>GC (A/C/G/T denominator)</th><td>{}</td></tr>\
<tr><th>Mean Phred+33</th><td>{:.4}</td></tr>\
</table></section>\
<section class=\"card\"><h2>Read Length Distribution</h2><table><thead><tr><th>Length</th><th>Reads</th></tr></thead><tbody>{}</tbody></table></section>\
<section class=\"card\"><h2>Methodological Limitations</h2><ul>{}</ul></section>\
<details class=\"card\"><summary>Raw JSON Payload</summary><pre>{}</pre></details>\
</body></html>",
                    escape_html(&self.project),
                    self.run_id,
                    escape_html(&self.input.name),
                    escape_html(&self.input.sha256),
                    self.input.bytes,
                    escape_html(&self.method),
                    escape_html(&self.software_version),
                    self.finished_at_unix,
                    self.metrics.reads,
                    self.metrics.bases,
                    self.metrics.canonical_bases,
                    self.metrics.ambiguous_bases,
                    self.metrics.n_bases,
                    gc_display,
                    self.metrics.mean_phred,
                    rows_html,
                    limits_html,
                    escape_html(&json),
                )
            }
            Format::Csv => {
                let mut csv = String::from("result,position_or_length,value\r\n");
                for (metric, value) in serde_json::to_value(&self.metrics)?
                    .as_object()
                    .into_iter()
                    .flatten()
                {
                    match value {
                        serde_json::Value::Array(values) => {
                            for (index, value) in values.iter().enumerate() {
                                let _ = write!(csv, "{metric},{},{value}\r\n", index + 1);
                            }
                        }
                        serde_json::Value::Object(values) => {
                            for (length, value) in values {
                                let _ = write!(csv, "{metric},{length},{value}\r\n");
                            }
                        }
                        _ => {
                            let _ = write!(csv, "{metric},,{value}\r\n");
                        }
                    }
                }
                let _ = write!(
                    csv,
                    "run_id,,{}\r\ninput_sha256,,{}\r\ninput_bytes,,{}\r\nfinished_at_unix,,{}\r\nsoftware_version,,{}\r\nmethod,,{}\r\n",
                    self.run_id,
                    self.input.sha256,
                    self.input.bytes,
                    self.finished_at_unix,
                    self.software_version,
                    self.method
                );
                csv
            }
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_workflow_report(
    title: &str,
    project_name: &str,
    run_id: i64,
    workflow_kind: &str,
    workflow_version: &str,
    state: &str,
    created_at: i64,
    finished_at: Option<i64>,
    payload: &serde_json::Value,
    format: Format,
) -> Result<String, Error> {
    let envelope = serde_json::json!({
        "title": title,
        "research_use_only": true,
        "project": project_name,
        "run_id": run_id,
        "workflow_kind": workflow_kind,
        "workflow_version": workflow_version,
        "state": state,
        "created_at_unix": created_at,
        "finished_at_unix": finished_at,
        "result": payload,
    });
    let pretty = serde_json::to_string_pretty(&envelope)?;
    Ok(match format {
        Format::Json => pretty,
        Format::Csv => {
            let mut csv = String::from("key,value\r\n");
            let mut stack = vec![("".to_owned(), envelope)];
            while let Some((prefix, val)) = stack.pop() {
                match val {
                    serde_json::Value::Object(map) => {
                        for (k, v) in map.into_iter().rev() {
                            let key = if prefix.is_empty() {
                                k
                            } else {
                                format!("{prefix}.{k}")
                            };
                            stack.push((key, v));
                        }
                    }
                    serde_json::Value::Array(arr) => {
                        let summary = format!("[{} items]", arr.len());
                        let _ = write!(
                            csv,
                            "\"{}\",\"{}\"\r\n",
                            prefix.replace('"', "\"\""),
                            summary
                        );
                    }
                    other => {
                        let s = match other {
                            serde_json::Value::String(s) => s,
                            v => v.to_string(),
                        };
                        let _ = write!(
                            csv,
                            "\"{}\",\"{}\"\r\n",
                            prefix.replace('"', "\"\""),
                            s.replace('"', "\"\"")
                        );
                    }
                }
            }
            csv
        }
        Format::Html => format!(
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
<title>{}</title>\
<style>body{{font-family:\"Segoe UI\",system-ui,sans-serif;margin:2rem auto;max-width:920px;color:#263444;background:#f7f5ef;line-height:1.5}}\
.card{{background:#fff;border:1px solid #c3c1c9;border-radius:12px;padding:1.25rem;margin-bottom:1rem}}\
table{{border-collapse:collapse;width:100%}}th,td{{text-align:left;padding:.5rem;border-bottom:1px solid #c3c1c9}}\
.notice{{background:#dceaf7;padding:.6rem .9rem;border-radius:8px}}pre{{overflow-x:auto}}</style></head>\
<body><h1>{}</h1><p class=\"notice\">Research use only. Not for clinical diagnosis.</p>\
<section class=\"card\"><h2>Workflow Provenance</h2><table>\
<tr><th>Project</th><td>{}</td></tr>\
<tr><th>Workflow</th><td>{} ({})</td></tr>\
<tr><th>Run ID</th><td>{}</td></tr>\
<tr><th>State</th><td>{}</td></tr>\
</table></section>\
<section class=\"card\"><h2>Structured Result</h2><pre>{}</pre></section></body></html>",
            escape_html(title),
            escape_html(title),
            escape_html(project_name),
            escape_html(workflow_kind),
            escape_html(workflow_version),
            run_id,
            escape_html(state),
            escape_html(&pretty),
        ),
    })
}
