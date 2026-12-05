//! Workspace-scoped wrappers for AG2 Sequence Engine (`seq_engine.rs`).

use crate::{
    Error, Workspace,
    seq_engine::{
        self, AssemblyMetrics, BwaMem3Capability, FastqTrimResult, KmerSummary,
        ReferenceIndexReport, TrimMode,
    },
    store::{artifact, reference},
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TrimFastqResponse {
    pub report: FastqTrimResult,
    pub imported_dataset_id: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BwaMem3AlignRequest {
    pub reference_kind: String,
    pub reference_id: i64,
    pub reads_kind: String,
    pub reads_id: i64,
    pub preset: seq_engine::AlignmentPreset,
    pub threads: u8,
}

impl Workspace {
    async fn resolve_seq_source_path(
        &self,
        project_id: i64,
        source_kind: &str,
        source_id: i64,
    ) -> Result<(String, PathBuf), Error> {
        self.project(project_id).await?;
        match source_kind {
            "reference" => {
                let r = reference::Entity::find_by_id(source_id)
                    .filter(reference::Column::ProjectId.eq(project_id))
                    .one(&self.0.db)
                    .await?
                    .ok_or(Error::Invalid("Reference FASTA not found in this project."))?;
                Ok((r.name, PathBuf::from(r.path)))
            }
            "project_file" => {
                let pf = self.project_file(project_id, source_id).await?;
                Ok((pf.name, PathBuf::from(pf.path)))
            }
            "dataset" => {
                let art = artifact::Entity::find_by_id(source_id)
                    .filter(artifact::Column::ProjectId.eq(project_id))
                    .one(&self.0.db)
                    .await?
                    .ok_or(Error::Invalid("FASTQ dataset not found in this project."))?;
                Ok((art.name, self.0.objects.join(&art.sha256)))
            }
            _ => Err(Error::Invalid(
                "Source kind must be 'reference', 'project_file', or 'dataset'.",
            )),
        }
    }

    pub async fn seq_analyze_fasta(
        &self,
        project_id: i64,
        source_kind: &str,
        source_id: i64,
        large_scaffold_threshold_bp: u64,
    ) -> Result<AssemblyMetrics, Error> {
        let (label, path) = self
            .resolve_seq_source_path(project_id, source_kind, source_id)
            .await?;
        let mut metrics = tokio::task::spawn_blocking(move || {
            seq_engine::analyze_fasta(&path, large_scaffold_threshold_bp, None)
        })
        .await
        .map_err(|_| Error::Invalid("FASTA analysis task interrupted."))??;
        metrics.input_name = label;
        self.record_audit(
            Some(project_id),
            "seq_fasta_analyzed",
            &format!(
                "{} scaffolds={} N50={} bp",
                metrics.input_name, metrics.scaffold_count, metrics.n50
            ),
        )
        .await;
        Ok(metrics)
    }

    pub async fn seq_kmer_frequency(
        &self,
        project_id: i64,
        source_kind: &str,
        source_id: i64,
        k: usize,
        canonical: bool,
        top_limit: usize,
    ) -> Result<KmerSummary, Error> {
        let (_, path) = self
            .resolve_seq_source_path(project_id, source_kind, source_id)
            .await?;
        tokio::task::spawn_blocking(move || {
            seq_engine::compute_kmer_frequency(&path, k, canonical, top_limit, None)
        })
        .await
        .map_err(|_| Error::Invalid("k-mer counting task interrupted."))?
    }

    pub async fn seq_trim_fastq(
        &self,
        project_id: i64,
        source_kind: &str,
        source_id: i64,
        min_phred: u8,
        min_length: usize,
        mode: TrimMode,
    ) -> Result<TrimFastqResponse, Error> {
        let (label, src_path) = self
            .resolve_seq_source_path(project_id, source_kind, source_id)
            .await?;
        let stem = label
            .trim_end_matches(".gz")
            .trim_end_matches(".fastq")
            .trim_end_matches(".fq");
        let out_dir = self.0.root.join("trimmed").join(project_id.to_string());
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let out_path = out_dir.join(format!(
            "{stem}.q{min_phred}_l{min_length}_{ts}.trimmed.fastq"
        ));

        let mut report = tokio::task::spawn_blocking(move || {
            seq_engine::trim_fastq_to_file(&src_path, &out_path, min_phred, min_length, mode, None)
        })
        .await
        .map_err(|_| Error::Invalid("FASTQ trimming task interrupted."))??;
        report.input_name = label;

        let trimmed_path = PathBuf::from(&report.output_path);
        let imported_dataset_id = match self.import_fastq(project_id, &trimmed_path).await {
            Ok(ds) => Some(ds.id),
            Err(_) => None,
        };

        self.record_audit(
            Some(project_id),
            "seq_fastq_trimmed",
            &format!(
                "{} -> kept {}/{} reads",
                report.input_name, report.reads_kept, report.reads_processed
            ),
        )
        .await;
        Ok(TrimFastqResponse {
            report,
            imported_dataset_id,
        })
    }

    pub async fn seq_inspect_reference_index(
        &self,
        project_id: i64,
        source_kind: &str,
        source_id: i64,
    ) -> Result<ReferenceIndexReport, Error> {
        let (_, path) = self
            .resolve_seq_source_path(project_id, source_kind, source_id)
            .await?;
        tokio::task::spawn_blocking(move || seq_engine::inspect_reference_index(&path))
            .await
            .map_err(|_| Error::Invalid("Reference index check interrupted."))?
    }

    pub async fn seq_probe_bwa_mem3(&self) -> BwaMem3Capability {
        let root = self.0.root.clone();
        tokio::task::spawn_blocking(move || seq_engine::detect_bwa_mem3(&root))
            .await
            .unwrap_or_else(|_| seq_engine::detect_bwa_mem3(std::path::Path::new(".")))
    }

    pub async fn seq_summarize_sam(
        &self,
        project_id: i64,
        source_kind: &str,
        source_id: i64,
    ) -> Result<seq_engine::SamAlignmentSummary, Error> {
        let (_, path) = self
            .resolve_seq_source_path(project_id, source_kind, source_id)
            .await?;
        tokio::task::spawn_blocking(move || seq_engine::summarize_sam(&path))
            .await
            .map_err(|_| Error::Invalid("SAM summary task interrupted."))?
    }

    pub async fn seq_run_bwa_mem3_align(
        &self,
        project_id: i64,
        req: BwaMem3AlignRequest,
    ) -> Result<seq_engine::SamAlignmentSummary, Error> {
        let (ref_label, ref_path) = self
            .resolve_seq_source_path(project_id, &req.reference_kind, req.reference_id)
            .await?;
        let (reads_label, reads_path) = self
            .resolve_seq_source_path(project_id, &req.reads_kind, req.reads_id)
            .await?;
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let sam_out = self
            .0
            .root
            .join("alignments")
            .join(project_id.to_string())
            .join(format!("bwa_mem3_{ts}.sam"));
        let root = self.0.root.clone();
        let preset = req.preset;
        let threads = req.threads;
        let summary = tokio::task::spawn_blocking(move || {
            seq_engine::run_bwa_mem3_align(&root, &ref_path, &reads_path, &sam_out, preset, threads)
        })
        .await
        .map_err(|_| Error::Invalid("bwa-mem3 alignment task interrupted."))??;
        self.record_audit(
            Some(project_id),
            "seq_bwa_mem3_aligned",
            &format!(
                "ref={ref_label} reads={reads_label} mapped={}/{}",
                summary.primary_mapped, summary.total_records
            ),
        )
        .await;
        Ok(summary)
    }
}
