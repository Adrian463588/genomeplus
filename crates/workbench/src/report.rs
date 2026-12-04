use crate::{Error, qc::Metrics, store::artifact};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Json,
    Csv,
    Html,
}

#[derive(Serialize, Deserialize)]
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

#[derive(Serialize, Deserialize)]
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

impl Report {
    pub fn render(&self, format: Format) -> Result<String, Error> {
        let json = serde_json::to_string_pretty(self)?;
        Ok(match format {
            Format::Json => json,
            Format::Html => format!(
                "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'\"><title>GenomePlus QC report</title><h1>GenomePlus QC report</h1><p>Research use only.</p><pre>{}</pre></html>",
                json.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
            ),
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
