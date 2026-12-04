pub mod assistant;
mod local_file;
pub mod qc;
pub mod report;
mod store;
pub mod variants;
mod workspace;

pub use store::{artifact::Model as Artifact, project::Model as Project};
pub use workspace::{Run, Workspace};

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
