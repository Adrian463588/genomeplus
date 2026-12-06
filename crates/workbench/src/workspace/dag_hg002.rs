//! Offline runtime for the explicitly provisioned GIAB human chr20 benchmark.
use crate::{Error, benchmark, formats, local_file};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use tempfile::{Builder, TempDir};

pub(super) const PROFILE: &str = "hg002_chr20";
const REGION: &str = "chr20:10100001-10200000";
const WORKER: &str = include_str!("../../../../scripts/hg002_dag_worker.py");
const INPUTS: &[(&str, &str)] = &[
    (
        "chr20.fa",
        "a704b3a25c698bb5219b750d0ba6a333ddb0043904b4921992d5f709771c2666",
    ),
    (
        "reads_1.fq.gz",
        "87136fd689c9c09283480347e0d4e5ef203d8df8ead3c9e7df7b08a5eb4d1059",
    ),
    (
        "reads_2.fq.gz",
        "32d3a7df924dc18e584f0aba5f536bd16e6a00633e19f1ac6e1aafedc1f08d51",
    ),
    (
        "region.confident.bed",
        "ca075b30b93a72b554fa50875e4ada0bc7c5b656a75bb68aff410e2aadb848c8",
    ),
    (
        "truth.vcf.gz",
        "4c5647ce40be45eee314b16854faf8e80511355efb599d177a46db824d5c23cc",
    ),
];
const TOOLS: &[(&str, &str)] = &[
    (
        "minimap2",
        "21d9698740eba718a69ffded1d2d0711d603208a0733f194555818d93f68c5c8",
    ),
    (
        "samtools",
        "177099a8b62346f59e4394fcbd9143746822cedaa42e1a1e902e3e1f298c3f18",
    ),
    (
        "bcftools",
        "d006ee249f30301d9c58ff453d886591769e1ae6d93557c9d04ffd008f7dcba6",
    ),
];

#[derive(Deserialize, Serialize)]
struct Artifact {
    name: String,
    sha256: String,
}

#[derive(Deserialize, Serialize)]
struct StageRecord {
    artifact_set: String,
    files: Vec<Artifact>,
}

pub(super) struct CatalogOutput {
    pub kind: &'static str,
    pub path: PathBuf,
    pub index: PathBuf,
    pub inspection: formats::FileInspection,
}

pub(super) struct GiabRuntime {
    project_root: PathBuf,
    work: TempDir,
    results: TempDir,
    tool_root: PathBuf,
    pub outputs: Vec<CatalogOutput>,
}

fn verified_hash(path: &Path, stop: impl Fn() -> bool) -> Result<String, Error> {
    Ok(local_file::copy_and_hash_until(local_file::open_regular(path)?, std::io::sink(), stop)?.0)
}

fn wsl_path(path: &Path) -> Result<String, Error> {
    let raw = path
        .to_str()
        .ok_or(Error::Invalid("HG002 workspace path must be Unicode."))?;
    benchmark::to_wsl_path(Path::new(raw.strip_prefix(r"\\?\").unwrap_or(raw))).ok_or(
        Error::Invalid("HG002 execution requires a local Windows drive visible to WSL."),
    )
}

impl GiabRuntime {
    pub fn prepare(
        root: &Path,
        project_id: i64,
        assets: &Path,
        stop: impl Fn() -> bool + Copy,
    ) -> Result<Self, Error> {
        let project_root = root.join("dag-artifacts").join(project_id.to_string());
        let sources = assets.join("output/hg002-region-verified");
        let tool_root = assets.join("output/hts-tools/root");
        if INPUTS.iter().any(|(file, _)| !sources.join(file).is_file()) {
            return Err(Error::Invalid(
                "Provision the verified HG002 benchmark inputs before running this workflow.",
            ));
        }
        for (tool, hash) in TOOLS {
            let path = tool_root.join("usr/bin").join(tool);
            if !path.is_file() || verified_hash(&path, stop)? != *hash {
                return Err(Error::Invalid(
                    "Provision the pinned local HG002 HTS tools before running this workflow.",
                ));
            }
        }
        fs::create_dir_all(&project_root)?;
        let work = Builder::new().prefix("work-").tempdir_in(&project_root)?;
        let results = Builder::new().prefix("hg002-").tempdir_in(&project_root)?;
        for (name, expected) in INPUTS {
            let input = local_file::open_regular(&sources.join(name))?;
            let (actual, _) = local_file::copy_and_hash_until(
                input,
                File::create(work.path().join(name))?,
                stop,
            )?;
            if actual != *expected {
                return Err(Error::Invalid(
                    "The HG002 benchmark input checksum differs from the verified release.",
                ));
            }
        }
        fs::write(work.path().join("worker.py"), WORKER)?;
        Ok(Self {
            project_root,
            work,
            results,
            tool_root,
            outputs: Vec::new(),
        })
    }

    pub fn identity() -> String {
        formats::sha256_str(&format!("{WORKER}{INPUTS:?}{TOOLS:?}"))
    }

    fn restore(
        &self,
        data: &str,
        expected: &[&str],
        stop: impl Fn() -> bool + Copy,
    ) -> Result<PathBuf, Error> {
        let record: StageRecord = serde_json::from_str(data)?;
        if !record.artifact_set.starts_with("hg002-")
            || !record
                .artifact_set
                .bytes()
                .all(|v| v.is_ascii_alphanumeric() || v == b'-')
            || record.files.len() != expected.len()
        {
            return Err(Error::Invalid(
                "The saved HG002 artifact manifest is invalid.",
            ));
        }
        let dir = self.project_root.join(&record.artifact_set);
        for (entry, name) in record.files.iter().zip(expected) {
            if entry.name != *name || verified_hash(&dir.join(name), stop)? != entry.sha256 {
                return Err(Error::Invalid("A saved HG002 output has changed."));
            }
        }
        Ok(dir)
    }

    pub fn can_reuse(&self, data: &str, stop: impl Fn() -> bool + Copy) -> bool {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(data) else {
            return false;
        };
        let names = match value.get("method").and_then(|v| v.as_str()) {
            Some("hg002-minimap2-v1") => &["hg002-aligned.bam", "hg002-aligned.bam.bai"],
            Some("hg002-bcftools-v1") => &["hg002-called.vcf.gz", "hg002-called.vcf.gz.tbi"],
            _ => return true,
        };
        self.restore(data, names, stop).is_ok()
    }

    pub fn execute(
        &mut self,
        alignment: Option<&str>,
        stop: impl Fn() -> bool + Copy,
    ) -> Result<String, Error> {
        if stop() {
            return Err(Error::Cancelled);
        }
        let input_alignment = alignment
            .map(|json| self.restore(json, &["hg002-aligned.bam", "hg002-aligned.bam.bai"], stop))
            .transpose()?
            .map(|dir| wsl_path(&dir.join("hg002-aligned.bam")))
            .transpose()?
            .unwrap_or_default();
        let cancel = self.work.path().join("stop");
        #[cfg(windows)]
        let wsl =
            PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
                .join("System32/wsl.exe");
        #[cfg(not(windows))]
        let wsl = PathBuf::from("wsl.exe");
        let mut job = Command::new(wsl)
            .args([
                "--distribution",
                "Ubuntu-22.04",
                "--cd",
                &wsl_path(self.work.path())?,
                "--exec",
                "/usr/bin/python3",
                "-I",
                "worker.py",
                if alignment.is_some() { "call" } else { "align" },
                &wsl_path(&self.tool_root)?,
                &wsl_path(self.results.path())?,
                &wsl_path(&cancel)?,
                &input_alignment,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(File::create(self.work.path().join("worker.log"))?)
            .spawn()
            .map_err(|_| {
                Error::Invalid("HG002 execution requires WSL Ubuntu-22.04 and local Python 3.")
            })?;
        let started = Instant::now();
        let mut stop_at = None;
        loop {
            if let Some(exit) = job.try_wait()? {
                if stop() {
                    return Err(Error::Cancelled);
                }
                if !exit.success() {
                    return Err(Error::Invalid(
                        "The HG002 worker did not complete. Check WSL Ubuntu-22.04 and the pinned HTS runtime.",
                    ));
                }
                break;
            }
            if stop_at.is_none() && (stop() || started.elapsed() >= Duration::from_secs(135)) {
                let _ = File::create(&cancel);
                stop_at = Some(Instant::now());
            }
            if stop_at.is_some_and(|at| at.elapsed() >= Duration::from_secs(5)) {
                let _ = job.kill();
                let _ = job.wait();
                return Err(if stop() {
                    Error::Cancelled
                } else {
                    Error::Invalid("The HG002 worker exceeded its time limit.")
                });
            }
            thread::sleep(Duration::from_millis(40));
        }
        let (method, kind, name, idx_name, metrics) = if alignment.is_some() {
            let name = "hg002-called.vcf.gz";
            let report = benchmark::run_giab_concordance(
                &self.results.path().join(name),
                &self.work.path().join("truth.vcf.gz"),
                &self.work.path().join("region.confident.bed"),
                REGION,
                "GRCh38 chr20",
            )?;
            (
                "hg002-bcftools-v1",
                "vcf",
                name,
                "hg002-called.vcf.gz.tbi",
                serde_json::to_value(report)?,
            )
        } else {
            let idxstats = fs::read_to_string(self.results.path().join("alignment.tsv"))?;
            let mapped = idxstats
                .lines()
                .find_map(|line| {
                    let mut columns = line.split('\t');
                    (columns.next()? == "chr20")
                        .then(|| columns.nth(1)?.parse::<u64>().ok())
                        .flatten()
                })
                .filter(|mapped| *mapped > 0)
                .ok_or(Error::Invalid(
                    "HG002 alignment did not produce mapped reads.",
                ))?;
            (
                "hg002-minimap2-v1",
                "bam",
                "hg002-aligned.bam",
                "hg002-aligned.bam.bai",
                serde_json::json!({"mapped_records": mapped}),
            )
        };
        let path = self.results.path().join(name);
        let index = self.results.path().join(idx_name);
        let inspection = formats::inspect_file(kind, &path, Some(&index))?;
        let files = [
            Artifact {
                name: name.into(),
                sha256: inspection.sha256.clone(),
            },
            Artifact {
                name: idx_name.into(),
                sha256: verified_hash(&index, stop)?,
            },
        ];
        self.outputs.push(CatalogOutput {
            kind,
            path,
            index,
            inspection,
        });
        Ok(serde_json::to_string(&serde_json::json!({
            "schema_version": 1, "method": method, "profile": PROFILE, "region": REGION,
            "artifact_set": self.results.path().file_name().and_then(|name| name.to_str()),
            "files": files, "metrics": metrics,
        }))?)
    }

    pub fn retain_outputs(self) {
        if !self.outputs.is_empty() {
            let _ = self.results.keep();
        }
    }
}
