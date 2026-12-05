pub mod annotation;
pub mod assistant;
pub mod benchmark;
pub mod browser;
pub mod formats;
pub mod genetics;
mod local_file;
pub mod pangenome;
pub mod qc;
pub mod report;
pub mod rnaseq;
pub mod single_cell;
pub mod store;
pub mod variants;
mod workspace;

pub use serde_json;
pub use store::{
    artifact::Model as Artifact, audit_event::Model as AuditEvent,
    chat_message::Model as ChatMessage, project::Model as Project,
    project_file::Model as ProjectFile, reference::Model as Reference, sample::Model as Sample,
};
pub use workspace::{Run, WorkflowRunView, Workspace, WorkspaceInfo};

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
