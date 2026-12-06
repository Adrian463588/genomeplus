pub mod annotation;
pub mod assistant;
pub mod benchmark;
pub mod breeding;
pub mod browser;
pub mod cohort_query;
pub mod comparative;
pub mod dag_workflow;
pub mod dataset_hub;
pub mod deepvariant;
pub mod formats;
pub mod genetics;
pub mod hgvs;
mod local_file;
pub mod mcp_cache;
pub mod network;
pub mod pangenome;
pub mod pb;
pub mod phylo;
pub mod process_util;
pub mod qc;
pub mod quantgen;
pub mod regulatory;
pub mod report;
pub mod rnaseq;
pub mod sc_sparse;
pub mod seq_engine;
pub mod single_cell;
pub mod store;
pub mod variants;
mod workspace;

pub use serde_json;
pub use store::{
    artifact::Model as Artifact, audit_event::Model as AuditEvent,
    breeding_trial::Model as BreedingTrial, chat_message::Model as ChatMessage,
    domain_event::Model as DomainEvent, evidence_snapshot::Model as EvidenceSnapshot,
    germplasm_accession::Model as GermplasmAccession, graph_edge::Model as GraphEdge,
    pb_model_card::Model as PbModelCard, pb_synthetic_scenario::Model as PbSyntheticScenario,
    pedigree_edge::Model as PedigreeEdge, phenotype_observation::Model as PhenotypeObservation,
    project::Model as Project, project_file::Model as ProjectFile, reference::Model as Reference,
    sample::Model as Sample, trait_evidence::Model as TraitEvidence,
    workflow_checkpoint::Model as WorkflowCheckpoint,
};
pub use workspace::DagActiveRun;
pub use workspace::{
    BrapiImportSummary, BreedingOverview, BwaMem3AlignRequest, CachedMcpQueryResponse,
    DatasetReleaseView, DeepVariantPreflightRequest, GblupRequest, GwasRequest,
    MultiQcReportPayload, NetworkExportPayload, OrthologGroupView, RegisterDatasetRequest, Run,
    TrimFastqResponse, WorkflowRunView, Workspace, WorkspaceInfo,
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Invalid(&'static str),
    #[error("FASTQ record {0}: {1}.")]
    Record(u64, &'static str),
    #[error("The operation was cancelled.")]
    Cancelled,
    #[error("File operation failed.")]
    Io(#[from] std::io::Error),
    #[error("Workspace database operation failed.")]
    Database(#[from] sea_orm::DbErr),
    #[error("Stored analysis result could not be read or encoded.")]
    Json(#[from] serde_json::Error),
}
