use crate::{
    Error, breeding, formats, local_file, qc, quantgen,
    report::Report,
    store::{
        Migrator, artifact, audit_event, breeding_trial, chat_message, germplasm_accession,
        pedigree_edge, phenotype_observation, project, project_file, reference, run, sample,
        trait_evidence, workflow_run,
    },
};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::Set,
    ColumnTrait, ConnectionTrait, DatabaseBackend, DatabaseConnection, EntityTrait, QueryFilter,
    QueryOrder, SqlxSqliteConnector, Statement, TransactionTrait,
    sea_query::Expr,
    sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};
use sea_orm_migration::MigratorTrait;
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File, OpenOptions},
    io::{BufReader, Seek},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct Workspace(Arc<Inner>);

struct Inner {
    root: PathBuf,
    db_path: PathBuf,
    db: DatabaseConnection,
    objects: PathBuf,
    _lock: File,
    active: Mutex<Option<ActiveRun>>,
    active_workflows: Mutex<HashMap<i64, Arc<AtomicBool>>>,
    import: Mutex<()>,
}

#[derive(serde::Deserialize)]
pub struct GwasRequest {
    pub path: PathBuf,
    pub ploidy: i64,
    pub trait_name: String,
    pub env_filter: Option<String>,
    pub include_pcs: usize,
    pub maf_min: f64,
}

#[derive(serde::Deserialize)]
pub struct GblupRequest {
    pub path: PathBuf,
    pub ploidy: i64,
    pub trait_name: String,
    pub cv_mode: quantgen::CvMode,
    pub k_folds: usize,
    pub lambda_ridge: f64,
    pub maf_min: f64,
}

#[derive(Serialize)]
pub struct BreedingOverview {
    pub project_id: i64,
    pub germplasm: Vec<germplasm_accession::Model>,
    pub trials: Vec<breeding_trial::Model>,
    pub phenotypes_preview: Vec<phenotype_observation::Model>,
    pub phenotype_count: usize,
    pub trait_names: Vec<String>,
    pub pedigree_edges: Vec<pedigree_edge::Model>,
    pub trait_evidence: Vec<trait_evidence::Model>,
}

#[derive(Serialize)]
pub struct WorkspaceInfo {
    pub root: String,
    pub sqlite_version: String,
    pub database_bytes: u64,
    pub fts5_enabled: bool,
    pub encryption_status: String,
    pub audit_event_count: usize,
}

#[derive(Serialize)]
pub struct WorkflowRunView {
    pub id: i64,
    pub project_id: i64,
    pub workflow_kind: String,
    pub workflow_version: String,
    pub state: String,
    pub params_json: String,
    pub progress_current: i64,
    pub progress_total: i64,
    pub stage_label: String,
    pub created_at: i64,
    pub finished_at: Option<i64>,
    pub error: Option<String>,
    pub result_json: Option<String>,
    pub logs_json: String,
}

impl From<workflow_run::Model> for WorkflowRunView {
    fn from(m: workflow_run::Model) -> Self {
        Self {
            id: m.id,
            project_id: m.project_id,
            workflow_kind: m.workflow_kind,
            workflow_version: m.workflow_version,
            state: m.state,
            params_json: m.params_json,
            progress_current: m.progress_current,
            progress_total: m.progress_total,
            stage_label: m.stage_label,
            created_at: m.created_at,
            finished_at: m.finished_at,
            error: m.error,
            result_json: m.result_json,
            logs_json: m.logs_json,
        }
    }
}

struct ActiveRun {
    project_id: i64,
    id: i64,
    cancelled: Arc<AtomicBool>,
}

#[derive(Serialize)]
pub struct Run {
    pub id: i64,
    pub artifact_id: i64,
    pub state: String,
    pub created_at: i64,
    pub finished_at: Option<i64>,
    pub error: Option<String>,
}

impl From<run::Model> for Run {
    fn from(model: run::Model) -> Self {
        Self {
            id: model.id,
            artifact_id: model.artifact_id,
            state: model.state,
            created_at: model.created_at,
            finished_at: model.finished_at,
            error: model.error,
        }
    }
}

fn timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn project_name(name: &str) -> Result<String, Error> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
        return Err(Error::Invalid("Enter a project name of 1–100 characters."));
    }
    Ok(name.to_string())
}

impl Workspace {
    pub async fn open(root: &Path) -> Result<Self, Error> {
        fs::create_dir_all(root)?;
        let root = root.canonicalize()?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .read(true)
            .open(root.join("workspace.lock"))?;
        lock.try_lock()
            .map_err(|_| Error::Invalid("The workspace is already open."))?;
        let objects = root.join("objects");
        fs::create_dir_all(&objects)?;
        let db_path = root.join("workspace.sqlite");
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&db_path)
                    .create_if_missing(true)
                    .foreign_keys(true)
                    .journal_mode(SqliteJournalMode::Wal)
                    .busy_timeout(Duration::from_secs(5)),
            )
            .await
            .map_err(|error| Error::Database(sea_orm::DbErr::Custom(error.to_string())))?;
        let db = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
        Migrator::up(&db, None).await?;
        let _ = crate::assistant::sync_knowledge_base(&db).await;
        let now = timestamp();
        run::Entity::update_many()
            .col_expr(run::Column::State, Expr::value("interrupted"))
            .col_expr(run::Column::FinishedAt, Expr::value(now))
            .filter(run::Column::State.is_in(["queued", "running"]))
            .exec(&db)
            .await?;
        workflow_run::Entity::update_many()
            .col_expr(workflow_run::Column::State, Expr::value("interrupted"))
            .col_expr(workflow_run::Column::FinishedAt, Expr::value(now))
            .filter(workflow_run::Column::State.is_in(["queued", "running"]))
            .exec(&db)
            .await?;
        Ok(Self(Arc::new(Inner {
            root,
            db_path,
            db,
            objects,
            _lock: lock,
            active: Mutex::new(None),
            active_workflows: Mutex::new(HashMap::new()),
            import: Mutex::new(()),
        })))
    }

    pub fn db(&self) -> &DatabaseConnection {
        &self.0.db
    }

    pub fn root(&self) -> &Path {
        &self.0.root
    }

    pub async fn project(&self, id: i64) -> Result<project::Model, Error> {
        project::Entity::find_by_id(id)
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid("Project was not found."))
    }

    pub async fn projects(&self) -> Result<Vec<project::Model>, Error> {
        Ok(project::Entity::find()
            .order_by_desc(project::Column::Id)
            .all(&self.0.db)
            .await?)
    }

    pub async fn create_project(&self, name: &str) -> Result<project::Model, Error> {
        Ok(project::ActiveModel {
            name: Set(project_name(name)?),
            created_at: Set(timestamp()),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await?)
    }

    pub async fn rename_project(&self, id: i64, name: &str) -> Result<project::Model, Error> {
        let mut project: project::ActiveModel = self.project(id).await?.into();
        project.name = Set(project_name(name)?);
        Ok(project.update(&self.0.db).await?)
    }

    pub async fn artifacts(&self, project_id: i64) -> Result<Vec<artifact::Model>, Error> {
        self.project(project_id).await?;
        Ok(artifact::Entity::find()
            .filter(artifact::Column::ProjectId.eq(project_id))
            .order_by_desc(artifact::Column::Id)
            .all(&self.0.db)
            .await?)
    }

    pub async fn import_fastq(
        &self,
        project_id: i64,
        path: &Path,
    ) -> Result<artifact::Model, Error> {
        let _guard = self
            .0
            .import
            .try_lock()
            .map_err(|_| Error::Invalid("An import is already running."))?;
        self.project(project_id).await?;
        let name = path
            .file_name()
            .ok_or(Error::Invalid("Choose a FASTQ file."))?
            .to_string_lossy()
            .into_owned();
        let source = path.to_path_buf();
        let objects = self.0.objects.clone();
        let (sha256, bytes, temporary) = tokio::task::spawn_blocking(move || {
            let mut temporary = tempfile::NamedTempFile::new_in(objects)?;
            let (sha256, bytes) = local_file::copy_and_hash(
                local_file::open_regular(&source)?,
                temporary.as_file_mut(),
            )?;
            temporary.as_file_mut().sync_all()?;
            temporary.as_file_mut().rewind()?;
            qc::calculate(BufReader::new(temporary.as_file_mut()))?;
            Ok::<_, Error>((sha256, bytes, temporary))
        })
        .await
        .map_err(|_| Error::Invalid("The import worker stopped unexpectedly."))??;

        if artifact::Entity::find()
            .filter(artifact::Column::ProjectId.eq(project_id))
            .filter(artifact::Column::Sha256.eq(&sha256))
            .one(&self.0.db)
            .await?
            .is_some()
        {
            return Err(Error::Invalid("This file is already in the project."));
        }
        if let Err(error) = temporary.persist_noclobber(self.0.objects.join(&sha256))
            && error.error.kind() != std::io::ErrorKind::AlreadyExists
        {
            return Err(Error::Io(error.error));
        }
        Ok(artifact::ActiveModel {
            project_id: Set(project_id),
            name: Set(name),
            sha256: Set(sha256),
            bytes: Set(bytes as i64),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await?)
    }

    pub async fn runs(&self, project_id: i64) -> Result<Vec<Run>, Error> {
        self.project(project_id).await?;
        Ok(run::Entity::find()
            .filter(run::Column::ProjectId.eq(project_id))
            .order_by_desc(run::Column::Id)
            .all(&self.0.db)
            .await?
            .into_iter()
            .map(Run::from)
            .collect())
    }

    async fn run(&self, project_id: i64, run_id: i64) -> Result<run::Model, Error> {
        run::Entity::find_by_id(run_id)
            .filter(run::Column::ProjectId.eq(project_id))
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid("Analysis was not found in this project."))
    }

    pub async fn start_qc(&self, project_id: i64, artifact_id: i64) -> Result<Run, Error> {
        let mut active = self.0.active.lock().await;
        if active.is_some() {
            return Err(Error::Invalid("An analysis is already running."));
        }
        let project = self.project(project_id).await?;
        let artifact = artifact::Entity::find_by_id(artifact_id)
            .filter(artifact::Column::ProjectId.eq(project_id))
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid("Dataset was not found in this project."))?;
        let job = run::ActiveModel {
            project_id: Set(project_id),
            artifact_id: Set(artifact_id),
            state: Set("queued".into()),
            created_at: Set(timestamp()),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await?;
        let id = job.id;
        let cancelled = Arc::new(AtomicBool::new(false));
        *active = Some(ActiveRun {
            project_id,
            id,
            cancelled: cancelled.clone(),
        });
        let workspace = self.clone();
        tokio::spawn(async move {
            workspace
                .execute(job.clone(), project, artifact, cancelled)
                .await;
        });
        Ok(Run::from(self.run(project_id, id).await?))
    }

    async fn execute(
        &self,
        job: run::Model,
        project: project::Model,
        artifact: artifact::Model,
        cancelled: Arc<AtomicBool>,
    ) {
        let path = self.0.objects.join(&artifact.sha256);
        let mut update: run::ActiveModel = job.clone().into();
        update.state = Set("running".into());
        let result = match update.update(&self.0.db).await {
            Ok(_) => {
                let flag = cancelled.clone();
                tokio::task::spawn_blocking(move || {
                    let mut input = local_file::open_regular(&path)?;
                    let (hash, _) = local_file::copy_and_hash(&mut input, std::io::sink())?;
                    if hash != artifact.sha256 {
                        return Err(Error::Invalid("Dataset checksum changed. Import the original file again."));
                    }
                    input.rewind()?;
                    let metrics = qc::calculate_until(BufReader::new(input), || flag.load(Ordering::Relaxed))?;
                    let report = Report { schema_version: 1, software_version: env!("CARGO_PKG_VERSION").to_owned(),
                        method: "fastq-qc-phred33-v1".to_owned(), run_id: job.id, project: project.name,
                        finished_at_unix: timestamp(), input: artifact.into(), metrics,
                        limitations: vec!["GC uses only A, C, G and T bases.".into(),
                            "Phred+33 is required. Quality scores alone do not determine downstream suitability.".into()] };
                    Ok::<_, Error>(serde_json::to_string(&report)?)
                }).await.unwrap_or(Err(Error::Invalid("The analysis worker stopped unexpectedly.")))
            }
            Err(error) => Err(Error::Database(error)),
        };
        let mut active = self.0.active.lock().await;
        let mut update: run::ActiveModel = job.into();
        update.finished_at = Set(Some(timestamp()));
        match result {
            _ if cancelled.load(Ordering::Relaxed) => update.state = Set("cancelled".into()),
            Ok(report) => {
                update.state = Set("completed".into());
                update.report_json = Set(Some(report));
            }
            Err(error) => {
                update.state = Set("failed".into());
                update.error = Set(Some(error.to_string()));
            }
        }
        if update.update(&self.0.db).await.is_ok() {
            *active = None;
        }
    }

    pub async fn cancel(&self, project_id: i64, run_id: i64) -> Result<(), Error> {
        let active = self.0.active.lock().await;
        let job = active
            .as_ref()
            .filter(|job| job.project_id == project_id && job.id == run_id)
            .ok_or(Error::Invalid("This analysis is no longer running."))?;
        job.cancelled.store(true, Ordering::Relaxed);
        Ok(())
    }

    pub async fn wait_for_run(&self, project_id: i64, id: i64) -> Result<Run, Error> {
        for _ in 0..1000 {
            let job = self.run(project_id, id).await?;
            if job.finished_at.is_some() {
                let _guard = self.0.active.lock().await;
                return Ok(job.into());
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        Err(Error::Invalid("Analysis has not finished."))
    }

    pub async fn report(&self, project_id: i64, run_id: i64) -> Result<Report, Error> {
        let job = self.run(project_id, run_id).await?;
        let report = job
            .report_json
            .ok_or(Error::Invalid("No report is available for this analysis."))?;
        Ok(serde_json::from_str(&report)?)
    }

    pub async fn delete_project(&self, id: i64) -> Result<(), Error> {
        {
            let active = self.0.active.lock().await;
            if active.as_ref().is_some_and(|job| job.project_id == id) {
                return Err(Error::Invalid(
                    "Cancel the active analysis before deleting this project.",
                ));
            }
        }
        let target = self.project(id).await?;
        let tx = self.0.db.begin().await?;
        run::Entity::delete_many()
            .filter(run::Column::ProjectId.eq(id))
            .exec(&tx)
            .await?;
        artifact::Entity::delete_many()
            .filter(artifact::Column::ProjectId.eq(id))
            .exec(&tx)
            .await?;
        project_file::Entity::delete_many()
            .filter(project_file::Column::ProjectId.eq(id))
            .exec(&tx)
            .await?;
        reference::Entity::delete_many()
            .filter(reference::Column::ProjectId.eq(id))
            .exec(&tx)
            .await?;
        sample::Entity::delete_many()
            .filter(sample::Column::ProjectId.eq(id))
            .exec(&tx)
            .await?;
        workflow_run::Entity::delete_many()
            .filter(workflow_run::Column::ProjectId.eq(id))
            .exec(&tx)
            .await?;
        chat_message::Entity::delete_many()
            .filter(chat_message::Column::ProjectId.eq(id))
            .exec(&tx)
            .await?;
        project::Entity::delete_by_id(id).exec(&tx).await?;
        audit_event::ActiveModel {
            project_id: Set(None),
            event_type: Set("project_deleted".into()),
            occurred_at: Set(timestamp()),
            details_redacted: Set(format!("Deleted project id={id} ({})", target.name)),
            ..Default::default()
        }
        .insert(&tx)
        .await?;
        tx.commit().await?;

        // Clean up object blobs no longer referenced by any remaining project.
        let referenced: HashSet<String> = artifact::Entity::find()
            .all(&self.0.db)
            .await?
            .into_iter()
            .map(|a| a.sha256)
            .collect();
        if let Ok(entries) = fs::read_dir(&self.0.objects) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str()
                    && !referenced.contains(name)
                {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
        Ok(())
    }

    pub async fn samples(&self, project_id: i64) -> Result<Vec<sample::Model>, Error> {
        self.project(project_id).await?;
        Ok(sample::Entity::find()
            .filter(sample::Column::ProjectId.eq(project_id))
            .order_by_desc(sample::Column::Id)
            .all(&self.0.db)
            .await?)
    }

    pub async fn create_sample(
        &self,
        project_id: i64,
        label: &str,
        organism: &str,
        notes: &str,
    ) -> Result<sample::Model, Error> {
        self.project(project_id).await?;
        let label = clean_text(label, 80, "Enter a sample label of 1–80 characters.")?;
        let organism = clean_optional_text(organism, 100, "Organism name exceeds 100 characters.")?;
        let notes = clean_optional_text(notes, 400, "Sample notes exceed 400 characters.")?;
        let created = sample::ActiveModel {
            project_id: Set(project_id),
            label: Set(label),
            organism: Set(organism),
            notes: Set(notes),
            created_at: Set(timestamp()),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await?;
        self.record_audit(Some(project_id), "sample_created", &created.label)
            .await;
        Ok(created)
    }

    pub async fn rename_sample(
        &self,
        project_id: i64,
        sample_id: i64,
        label: &str,
        organism: &str,
        notes: &str,
    ) -> Result<sample::Model, Error> {
        self.project(project_id).await?;
        let current = sample::Entity::find_by_id(sample_id)
            .filter(sample::Column::ProjectId.eq(project_id))
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid("Sample was not found in this project."))?;
        let mut active: sample::ActiveModel = current.into();
        active.label = Set(clean_text(
            label,
            80,
            "Enter a sample label of 1–80 characters.",
        )?);
        active.organism = Set(clean_optional_text(
            organism,
            100,
            "Organism name exceeds 100 characters.",
        )?);
        active.notes = Set(clean_optional_text(
            notes,
            400,
            "Sample notes exceed 400 characters.",
        )?);
        Ok(active.update(&self.0.db).await?)
    }

    pub async fn delete_sample(&self, project_id: i64, sample_id: i64) -> Result<(), Error> {
        self.project(project_id).await?;
        let res = sample::Entity::delete_many()
            .filter(sample::Column::ProjectId.eq(project_id))
            .filter(sample::Column::Id.eq(sample_id))
            .exec(&self.0.db)
            .await?;
        if res.rows_affected == 0 {
            return Err(Error::Invalid("Sample was not found in this project."));
        }
        self.record_audit(
            Some(project_id),
            "sample_deleted",
            &format!("sample_id={sample_id}"),
        )
        .await;
        Ok(())
    }

    pub async fn references(&self, project_id: i64) -> Result<Vec<reference::Model>, Error> {
        self.project(project_id).await?;
        Ok(reference::Entity::find()
            .filter(reference::Column::ProjectId.eq(project_id))
            .order_by_desc(reference::Column::Id)
            .all(&self.0.db)
            .await?)
    }

    pub async fn register_reference(
        &self,
        project_id: i64,
        assembly: &str,
        accession: &str,
        fasta_path: &Path,
        fai_path: Option<&Path>,
    ) -> Result<reference::Model, Error> {
        self.project(project_id).await?;
        let assembly = clean_text(
            assembly,
            60,
            "Enter a reference assembly name (e.g. GRCh38).",
        )?;
        let accession = clean_optional_text(accession, 80, "Accession exceeds 80 characters.")?;
        let fasta_owned = fasta_path.to_path_buf();
        let fai_owned = fai_path.map(Path::to_path_buf);
        let inspection = tokio::task::spawn_blocking(move || {
            formats::inspect_file("fasta", &fasta_owned, fai_owned.as_deref())
        })
        .await
        .map_err(|_| Error::Invalid("Reference inspection stopped unexpectedly."))??;

        if reference::Entity::find()
            .filter(reference::Column::ProjectId.eq(project_id))
            .filter(reference::Column::Sha256.eq(&inspection.sha256))
            .one(&self.0.db)
            .await?
            .is_some()
        {
            return Err(Error::Invalid(
                "This reference FASTA is already registered in the project.",
            ));
        }

        let name = fasta_path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or(Error::Invalid("Choose a valid FASTA file."))?
            .to_owned();
        let canonical_path = fasta_path.canonicalize()?.to_string_lossy().into_owned();
        let canonical_index = fai_path
            .map(|p| p.canonicalize().map(|c| c.to_string_lossy().into_owned()))
            .transpose()?;
        let contigs_json = serde_json::to_string(&inspection.contigs)?;

        let saved = reference::ActiveModel {
            project_id: Set(project_id),
            assembly: Set(assembly),
            accession: Set(accession),
            name: Set(name),
            path: Set(canonical_path),
            index_path: Set(canonical_index),
            sha256: Set(inspection.sha256),
            bytes: Set(inspection.bytes as i64),
            contig_manifest_json: Set(contigs_json),
            created_at: Set(timestamp()),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await?;
        self.record_audit(Some(project_id), "reference_registered", &saved.assembly)
            .await;
        Ok(saved)
    }

    pub async fn project_files(&self, project_id: i64) -> Result<Vec<project_file::Model>, Error> {
        self.project(project_id).await?;
        Ok(project_file::Entity::find()
            .filter(project_file::Column::ProjectId.eq(project_id))
            .order_by_desc(project_file::Column::Id)
            .all(&self.0.db)
            .await?)
    }

    pub async fn project_file(
        &self,
        project_id: i64,
        file_id: i64,
    ) -> Result<project_file::Model, Error> {
        self.project(project_id).await?;
        project_file::Entity::find_by_id(file_id)
            .filter(project_file::Column::ProjectId.eq(project_id))
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid("File was not found in this project."))
    }

    pub async fn register_project_file(
        &self,
        project_id: i64,
        sample_id: Option<i64>,
        reference_id: Option<i64>,
        kind: &str,
        path: &Path,
        index_path: Option<&Path>,
    ) -> Result<project_file::Model, Error> {
        self.project(project_id).await?;
        if let Some(sid) = sample_id {
            sample::Entity::find_by_id(sid)
                .filter(sample::Column::ProjectId.eq(project_id))
                .one(&self.0.db)
                .await?
                .ok_or(Error::Invalid("Sample was not found in this project."))?;
        }
        let ref_model = if let Some(rid) = reference_id {
            Some(
                reference::Entity::find_by_id(rid)
                    .filter(reference::Column::ProjectId.eq(project_id))
                    .one(&self.0.db)
                    .await?
                    .ok_or(Error::Invalid("Reference was not found in this project."))?,
            )
        } else {
            None
        };

        let kind_owned = kind.to_owned();
        let path_owned = path.to_path_buf();
        let idx_owned = index_path.map(Path::to_path_buf);
        let inspection = tokio::task::spawn_blocking(move || {
            formats::inspect_file(&kind_owned, &path_owned, idx_owned.as_deref())
        })
        .await
        .map_err(|_| Error::Invalid("File validation worker stopped unexpectedly."))??;

        if let Some(ref r) = ref_model {
            let ref_contigs: Vec<formats::ContigInfo> =
                serde_json::from_str(&r.contig_manifest_json).unwrap_or_default();
            formats::check_assembly_compatibility(
                &r.assembly,
                &ref_contigs,
                inspection.assembly_declared.as_deref(),
                &inspection.contigs,
            )?;
        }

        if project_file::Entity::find()
            .filter(project_file::Column::ProjectId.eq(project_id))
            .filter(project_file::Column::Kind.eq(kind))
            .filter(project_file::Column::Sha256.eq(&inspection.sha256))
            .one(&self.0.db)
            .await?
            .is_some()
        {
            return Err(Error::Invalid(
                "This file is already registered in the project.",
            ));
        }

        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or(Error::Invalid("Choose a valid file."))?
            .to_owned();
        let canonical_path = path.canonicalize()?.to_string_lossy().into_owned();
        let canonical_index = index_path
            .map(|p| p.canonicalize().map(|c| c.to_string_lossy().into_owned()))
            .transpose()?;

        let saved = project_file::ActiveModel {
            project_id: Set(project_id),
            sample_id: Set(sample_id),
            kind: Set(kind.to_owned()),
            name: Set(name),
            path: Set(canonical_path),
            index_path: Set(canonical_index),
            sha256: Set(inspection.sha256),
            bytes: Set(inspection.bytes as i64),
            reference_id: Set(reference_id),
            assembly_declared: Set(inspection.assembly_declared),
            metadata_json: Set(inspection.metadata_json),
            created_at: Set(timestamp()),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await?;
        self.record_audit(
            Some(project_id),
            "file_registered",
            &format!("{}:{}", saved.kind, saved.name),
        )
        .await;
        Ok(saved)
    }

    pub async fn workflow_runs(&self, project_id: i64) -> Result<Vec<WorkflowRunView>, Error> {
        self.project(project_id).await?;
        Ok(workflow_run::Entity::find()
            .filter(workflow_run::Column::ProjectId.eq(project_id))
            .order_by_desc(workflow_run::Column::Id)
            .all(&self.0.db)
            .await?
            .into_iter()
            .map(WorkflowRunView::from)
            .collect())
    }

    pub async fn workflow_run(
        &self,
        project_id: i64,
        run_id: i64,
    ) -> Result<WorkflowRunView, Error> {
        self.project(project_id).await?;
        let model = workflow_run::Entity::find_by_id(run_id)
            .filter(workflow_run::Column::ProjectId.eq(project_id))
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid(
                "Workflow run was not found in this project.",
            ))?;
        Ok(WorkflowRunView::from(model))
    }

    pub async fn create_workflow_run(
        &self,
        project_id: i64,
        kind: &str,
        version: &str,
        params_json: String,
        progress_total: i64,
        stage_label: &str,
    ) -> Result<(WorkflowRunView, Arc<AtomicBool>), Error> {
        self.project(project_id).await?;
        let model = workflow_run::ActiveModel {
            project_id: Set(project_id),
            workflow_kind: Set(kind.to_owned()),
            workflow_version: Set(version.to_owned()),
            state: Set("running".into()),
            params_json: Set(params_json),
            progress_current: Set(0),
            progress_total: Set(progress_total),
            stage_label: Set(stage_label.to_owned()),
            created_at: Set(timestamp()),
            logs_json: Set("[]".into()),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await?;
        let flag = Arc::new(AtomicBool::new(false));
        self.0
            .active_workflows
            .lock()
            .await
            .insert(model.id, flag.clone());
        Ok((WorkflowRunView::from(model), flag))
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn finish_workflow_run(
        &self,
        run_id: i64,
        state: &str,
        progress_current: i64,
        stage_label: &str,
        error: Option<String>,
        result_json: Option<String>,
        logs: Vec<String>,
    ) -> Result<WorkflowRunView, Error> {
        self.0.active_workflows.lock().await.remove(&run_id);
        let current = workflow_run::Entity::find_by_id(run_id)
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid("Workflow run was not found."))?;
        let mut active: workflow_run::ActiveModel = current.into();
        active.state = Set(state.to_owned());
        active.progress_current = Set(progress_current);
        active.stage_label = Set(stage_label.to_owned());
        active.finished_at = Set(Some(timestamp()));
        active.error = Set(error);
        active.result_json = Set(result_json);
        active.logs_json = Set(serde_json::to_string(&logs)?);
        let updated = active.update(&self.0.db).await?;
        Ok(WorkflowRunView::from(updated))
    }

    pub async fn cancel_workflow_run(&self, project_id: i64, run_id: i64) -> Result<(), Error> {
        let model = workflow_run::Entity::find_by_id(run_id)
            .filter(workflow_run::Column::ProjectId.eq(project_id))
            .one(&self.0.db)
            .await?
            .ok_or(Error::Invalid(
                "Workflow run was not found in this project.",
            ))?;
        if let Some(flag) = self.0.active_workflows.lock().await.get(&run_id) {
            flag.store(true, Ordering::Relaxed);
            return Ok(());
        }
        if matches!(model.state.as_str(), "queued" | "running") {
            let mut active: workflow_run::ActiveModel = model.into();
            active.state = Set("cancelled".into());
            active.finished_at = Set(Some(timestamp()));
            active.stage_label = Set("Cancelled".into());
            active.update(&self.0.db).await?;
            return Ok(());
        }
        Err(Error::Invalid("This workflow is no longer running."))
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn add_chat_message(
        &self,
        project_id: i64,
        run_id: Option<i64>,
        role: &str,
        content: &str,
        evidence_json: &str,
        model: &str,
        digest: &str,
        status: &str,
    ) -> Result<chat_message::Model, Error> {
        self.project(project_id).await?;
        Ok(chat_message::ActiveModel {
            project_id: Set(project_id),
            run_id: Set(run_id),
            role: Set(role.to_owned()),
            content: Set(content.to_owned()),
            evidence_json: Set(evidence_json.to_owned()),
            model: Set(model.to_owned()),
            digest: Set(digest.to_owned()),
            status: Set(status.to_owned()),
            created_at: Set(timestamp()),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await?)
    }

    pub async fn chat_history(&self, project_id: i64) -> Result<Vec<chat_message::Model>, Error> {
        self.project(project_id).await?;
        Ok(chat_message::Entity::find()
            .filter(chat_message::Column::ProjectId.eq(project_id))
            .order_by_asc(chat_message::Column::Id)
            .all(&self.0.db)
            .await?)
    }

    pub async fn clear_chat_history(&self, project_id: i64) -> Result<(), Error> {
        self.project(project_id).await?;
        chat_message::Entity::delete_many()
            .filter(chat_message::Column::ProjectId.eq(project_id))
            .exec(&self.0.db)
            .await?;
        Ok(())
    }

    pub async fn record_audit(&self, project_id: Option<i64>, event_type: &str, details: &str) {
        let _ = audit_event::ActiveModel {
            project_id: Set(project_id),
            event_type: Set(event_type.to_owned()),
            occurred_at: Set(timestamp()),
            details_redacted: Set(details.chars().take(240).collect()),
            ..Default::default()
        }
        .insert(&self.0.db)
        .await;
    }

    pub async fn audit_events(&self, limit: u64) -> Result<Vec<audit_event::Model>, Error> {
        use sea_orm::QuerySelect;
        Ok(audit_event::Entity::find()
            .order_by_desc(audit_event::Column::Id)
            .limit(limit.min(200))
            .all(&self.0.db)
            .await?)
    }

    pub async fn workspace_info(&self) -> Result<WorkspaceInfo, Error> {
        let row = self
            .0
            .db
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Sqlite,
                "SELECT sqlite_version()",
            ))
            .await?
            .ok_or(Error::Invalid("Could not query SQLite version."))?;
        let sqlite_version: String = row.try_get_by_index(0)?;
        let fts5_enabled = self
            .0
            .db
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Sqlite,
                "SELECT 1 FROM sqlite_master WHERE name='knowledge_fts'",
            ))
            .await?
            .is_some();
        let database_bytes = fs::metadata(&self.0.db_path).map(|m| m.len()).unwrap_or(0);
        let events = audit_event::Entity::find().all(&self.0.db).await?.len();
        Ok(WorkspaceInfo {
            root: self.0.root.to_string_lossy().into_owned(),
            sqlite_version,
            database_bytes,
            fts5_enabled,
            encryption_status: "Standard SQLite WAL storage (not database-encrypted; enable Windows BitLocker or an encrypted volume for disk encryption).".into(),
            audit_event_count: events,
        })
    }

    pub async fn backup_workspace(&self, destination: &Path) -> Result<u64, Error> {
        if destination.exists() {
            return Err(Error::Invalid(
                "Choose a new file path for the workspace backup.",
            ));
        }
        let parent = destination
            .parent()
            .ok_or(Error::Invalid("Choose a valid backup folder."))?;
        fs::create_dir_all(parent)?;
        let escaped = destination.to_string_lossy().replace('\'', "''");
        self.0
            .db
            .execute_unprepared(&format!("VACUUM INTO '{escaped}'"))
            .await?;
        let bytes = fs::metadata(destination)?.len();
        self.record_audit(None, "workspace_backup", &format!("{bytes} bytes"))
            .await;
        Ok(bytes)
    }

    pub async fn provision_demo_project(&self, asset_root: &Path) -> Result<project::Model, Error> {
        let demo_name = "GenomePlus Offline Demo (Public Subsets)";
        if let Some(existing) = self
            .projects()
            .await?
            .into_iter()
            .find(|p| p.name == demo_name)
        {
            return Ok(existing);
        }
        let project = self.create_project(demo_name).await?;
        let _ = self
            .create_sample(
                project.id,
                "D01 Oral Microbiome Read Set",
                "Human oral metagenome (Galaxy training subset)",
                "Public CC-BY-4.0 Galaxy FASTQE tutorial subset (812 reads).",
            )
            .await;
        let _ = self
            .create_sample(
                project.id,
                "HG002 GIAB chr20 Subset",
                "Homo sapiens (GRCh38)",
                "NIST GIAB v5.0q chr20:10100001-10200000 regional subset.",
            )
            .await;
        let _ = self
            .create_sample(
                project.id,
                "Pasilla Drosophila RNA-seq",
                "Drosophila melanogaster",
                "Bioconductor Pasilla 7-sample gene count matrix and layout metadata.",
            )
            .await;

        let d01 = asset_root.join("data/D01/female_oral2.fastq-4143.gz");
        if d01.is_file() {
            let _ = self.import_fastq(project.id, &d01).await;
        }
        let ref_fa = asset_root.join("output/hg002-region-verified/chr20.fa");
        let ref_fai = asset_root.join("output/hg002-region-verified/chr20.fa.fai");
        let ref_id = if ref_fa.is_file() && ref_fai.is_file() {
            self.register_reference(
                project.id,
                "GRCh38",
                "UCSC hg38 chr20",
                &ref_fa,
                Some(&ref_fai),
            )
            .await
            .ok()
            .map(|r| r.id)
        } else {
            None
        };

        let candidates: Vec<(&str, PathBuf, Option<PathBuf>)> = vec![
            (
                "vcf",
                asset_root.join("data/D07/S4.vcf.gz"),
                Some(asset_root.join("data/D07/S4.vcf.gz.tbi")),
            ),
            (
                "bam",
                asset_root.join("output/hg002-region-verified/aligned.bam"),
                Some(asset_root.join("output/hg002-region-verified/aligned.bam.bai")),
            ),
            (
                "vcf",
                asset_root.join("output/hg002-region-verified/calls.vcf.gz"),
                Some(asset_root.join("output/hg002-region-verified/calls.vcf.gz.tbi")),
            ),
            (
                "vcf",
                asset_root.join("output/hg002-region-verified/truth.vcf.gz"),
                Some(asset_root.join("output/hg002-region-verified/truth.vcf.gz.tbi")),
            ),
            (
                "bed",
                asset_root.join("output/hg002-region-verified/region.confident.bed"),
                None,
            ),
            (
                "vcf",
                asset_root.join("data/D02/HG002_GRCh38_v5.0q_chr20_positive_check.vcf.gz"),
                None,
            ),
            (
                "clinvar_vcf",
                asset_root.join("data/D04/clinvar_20261129_chr20_positive_check.vcf.gz"),
                None,
            ),
            (
                "counts_tsv",
                asset_root.join("data/D05/pasilla_gene_counts.tsv.gz"),
                None,
            ),
            (
                "sample_sheet_csv",
                asset_root.join("data/D05/pasilla_sample_annotation.csv"),
                None,
            ),
            (
                "vcf",
                asset_root.join("fixtures/sprint08/pop_sample.vcf"),
                None,
            ),
            (
                "single_cell_csv",
                asset_root.join("fixtures/sprint08/single_cell_3clusters.csv"),
                None,
            ),
            (
                "gfa",
                asset_root.join("fixtures/sprint08/hla_bubble.gfa"),
                None,
            ),
        ];
        for (kind, path, idx) in candidates {
            if path.is_file() && idx.as_ref().is_none_or(|p| p.is_file()) {
                let _ = self
                    .register_project_file(
                        project.id,
                        None,
                        if matches!(kind, "bam" | "vcf" | "bed" | "clinvar_vcf")
                            && !path.to_string_lossy().contains("pop_sample")
                        {
                            ref_id
                        } else {
                            None
                        },
                        kind,
                        &path,
                        idx.as_deref(),
                    )
                    .await;
            }
        }
        self.record_audit(Some(project.id), "demo_provisioned", &project.name)
            .await;
        Ok(project)
    }

    pub async fn breeding_overview(&self, project_id: i64) -> Result<BreedingOverview, Error> {
        self.project(project_id).await?;
        let germplasm = germplasm_accession::Entity::find()
            .filter(germplasm_accession::Column::ProjectId.eq(project_id))
            .order_by_asc(germplasm_accession::Column::AccessionCode)
            .all(&self.0.db)
            .await?;
        let trials = breeding_trial::Entity::find()
            .filter(breeding_trial::Column::ProjectId.eq(project_id))
            .order_by_asc(breeding_trial::Column::TrialCode)
            .all(&self.0.db)
            .await?;
        let all_phenos = phenotype_observation::Entity::find()
            .filter(phenotype_observation::Column::ProjectId.eq(project_id))
            .order_by_asc(phenotype_observation::Column::Id)
            .all(&self.0.db)
            .await?;
        let mut trait_set = std::collections::BTreeSet::new();
        for p in &all_phenos {
            trait_set.insert(p.trait_name.clone());
        }
        let phenotype_count = all_phenos.len();
        let phenotypes_preview = all_phenos.into_iter().take(400).collect();
        let pedigree_edges = pedigree_edge::Entity::find()
            .filter(pedigree_edge::Column::ProjectId.eq(project_id))
            .order_by_asc(pedigree_edge::Column::Id)
            .all(&self.0.db)
            .await?;
        let trait_evidence = trait_evidence::Entity::find()
            .filter(trait_evidence::Column::ProjectId.eq(project_id))
            .order_by_asc(trait_evidence::Column::Id)
            .all(&self.0.db)
            .await?;
        Ok(BreedingOverview {
            project_id,
            germplasm,
            trials,
            phenotypes_preview,
            phenotype_count,
            trait_names: trait_set.into_iter().collect(),
            pedigree_edges,
            trait_evidence,
        })
    }

    pub async fn import_germplasm_csv(&self, project_id: i64, path: &Path) -> Result<usize, Error> {
        self.project(project_id).await?;
        let owned = path.to_path_buf();
        let (items, _sha) =
            tokio::task::spawn_blocking(move || breeding::parse_germplasm_csv(&owned))
                .await
                .map_err(|_| Error::Invalid("Germplasm CSV worker stopped."))??;
        let count = self.upsert_germplasm_rows(project_id, &items).await?;
        self.record_audit(
            Some(project_id),
            "breeding_germplasm_imported",
            &format!("{count} accessions"),
        )
        .await;
        Ok(count)
    }

    async fn upsert_germplasm_rows(
        &self,
        project_id: i64,
        items: &[breeding::GermplasmInput],
    ) -> Result<usize, Error> {
        let existing: HashSet<String> = germplasm_accession::Entity::find()
            .filter(germplasm_accession::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await?
            .into_iter()
            .map(|m| m.accession_code)
            .collect();
        let now = timestamp();
        let txn = self.0.db.begin().await?;
        let mut inserted = 0usize;
        let mut seen_batch = existing;
        for g in items {
            if !seen_batch.insert(g.accession_code.clone()) {
                continue;
            }
            germplasm_accession::ActiveModel {
                project_id: Set(project_id),
                accession_code: Set(g.accession_code.clone()),
                name: Set(g.name.clone()),
                species: Set(g.species.clone()),
                ploidy: Set(g.ploidy.clamp(1, 16)),
                origin: Set(g.origin.clone()),
                breeding_program: Set(g.breeding_program.clone()),
                catalog_source: Set(g.catalog_source.clone()),
                metadata_json: Set("{}".to_owned()),
                created_at: Set(now),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            inserted += 1;
        }
        txn.commit().await?;
        Ok(inserted)
    }

    pub async fn import_phenotypes_csv(
        &self,
        project_id: i64,
        path: &Path,
        default_species: &str,
    ) -> Result<usize, Error> {
        self.project(project_id).await?;
        let owned = path.to_path_buf();
        let (items, _sha) =
            tokio::task::spawn_blocking(move || breeding::parse_phenotype_csv(&owned))
                .await
                .map_err(|_| Error::Invalid("Phenotype CSV worker stopped."))??;
        let count = self
            .insert_phenotype_rows(project_id, &items, default_species)
            .await?;
        self.record_audit(
            Some(project_id),
            "breeding_phenotypes_imported",
            &format!("{count} observations"),
        )
        .await;
        Ok(count)
    }

    async fn insert_phenotype_rows(
        &self,
        project_id: i64,
        items: &[breeding::PhenotypeInput],
        default_species: &str,
    ) -> Result<usize, Error> {
        let mut trial_ids: HashMap<String, i64> = breeding_trial::Entity::find()
            .filter(breeding_trial::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await?
            .into_iter()
            .map(|t| (t.trial_code, t.id))
            .collect();
        let now = timestamp();
        let txn = self.0.db.begin().await?;
        let mut inserted = 0usize;
        for o in items {
            let trial_code = if o.trial_code.trim().is_empty() {
                "TRIAL_DEFAULT".to_owned()
            } else {
                o.trial_code.clone()
            };
            let tid = if let Some(&id) = trial_ids.get(&trial_code) {
                id
            } else {
                let model = breeding_trial::ActiveModel {
                    project_id: Set(project_id),
                    trial_code: Set(trial_code.clone()),
                    name: Set(trial_code.clone()),
                    species: Set(default_species.to_owned()),
                    location: Set(o.environment_label.clone()),
                    season: Set("Multi-Env".to_owned()),
                    environment_label: Set(o.environment_label.clone()),
                    altitude_m: Set(None),
                    temp_c: Set(None),
                    rainfall_mm: Set(None),
                    soil_type: Set(String::new()),
                    design_type: Set("Imported".to_owned()),
                    miappe_json: Set("{}".to_owned()),
                    created_at: Set(now),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
                trial_ids.insert(trial_code.clone(), model.id);
                model.id
            };
            phenotype_observation::ActiveModel {
                project_id: Set(project_id),
                trial_id: Set(Some(tid)),
                accession_code: Set(o.accession_code.clone()),
                trial_code: Set(trial_code),
                environment_label: Set(o.environment_label.clone()),
                trait_name: Set(o.trait_name.clone()),
                value: Set(o.value.map(|v| format!("{v:.6}"))),
                unit: Set(o.unit.clone()),
                replicate: Set(o.replicate.clone()),
                observation_type: Set(
                    if matches!(
                        o.observation_type.as_str(),
                        "observed" | "inferred" | "simulated"
                    ) {
                        o.observation_type.clone()
                    } else {
                        "observed".to_owned()
                    },
                ),
                provenance_note: Set(o.provenance_note.clone()),
                created_at: Set(now),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            inserted += 1;
        }
        txn.commit().await?;
        Ok(inserted)
    }

    pub async fn import_pedigree_csv(&self, project_id: i64, path: &Path) -> Result<usize, Error> {
        self.project(project_id).await?;
        let owned = path.to_path_buf();
        let (items, _sha) =
            tokio::task::spawn_blocking(move || breeding::parse_pedigree_csv(&owned))
                .await
                .map_err(|_| Error::Invalid("Pedigree CSV worker stopped."))??;
        breeding::validate_pedigree_acyclic(&items)?;
        let count = self.upsert_pedigree_rows(project_id, &items).await?;
        self.record_audit(
            Some(project_id),
            "breeding_pedigree_imported",
            &format!("{count} edges"),
        )
        .await;
        Ok(count)
    }

    async fn upsert_pedigree_rows(
        &self,
        project_id: i64,
        items: &[breeding::PedigreeInput],
    ) -> Result<usize, Error> {
        let existing: HashSet<String> = pedigree_edge::Entity::find()
            .filter(pedigree_edge::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await?
            .into_iter()
            .map(|e| e.child_code)
            .collect();
        let now = timestamp();
        let txn = self.0.db.begin().await?;
        let mut seen = existing;
        let mut inserted = 0usize;
        for e in items {
            if !seen.insert(e.child_code.clone()) {
                continue;
            }
            pedigree_edge::ActiveModel {
                project_id: Set(project_id),
                child_code: Set(e.child_code.clone()),
                sire_code: Set(e.sire_code.clone()),
                dam_code: Set(e.dam_code.clone()),
                species: Set(e.species.clone()),
                sex: Set(e.sex.clone()),
                notes: Set(e.notes.clone()),
                created_at: Set(now),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            inserted += 1;
        }
        txn.commit().await?;
        Ok(inserted)
    }

    async fn load_project_phenotype_inputs(
        &self,
        project_id: i64,
        trait_name: Option<&str>,
    ) -> Result<Vec<breeding::PhenotypeInput>, Error> {
        self.project(project_id).await?;
        let mut q = phenotype_observation::Entity::find()
            .filter(phenotype_observation::Column::ProjectId.eq(project_id));
        if let Some(tr) = trait_name {
            q = q.filter(phenotype_observation::Column::TraitName.eq(tr));
        }
        let rows = q.all(&self.0.db).await?;
        Ok(rows
            .into_iter()
            .map(|r| breeding::PhenotypeInput {
                accession_code: r.accession_code,
                trial_code: r.trial_code,
                environment_label: r.environment_label,
                trait_name: r.trait_name,
                value: r.value.and_then(|v| v.parse::<f64>().ok()),
                unit: r.unit,
                replicate: r.replicate,
                observation_type: r.observation_type,
                provenance_note: r.provenance_note,
            })
            .collect())
    }

    pub async fn compare_breeding_environments(
        &self,
        project_id: i64,
        trait_name: &str,
    ) -> Result<breeding::TrialEnvironmentComparison, Error> {
        let obs = self
            .load_project_phenotype_inputs(project_id, Some(trait_name))
            .await?;
        breeding::compare_trial_environments(&obs, trait_name)
    }

    pub async fn compute_project_pedigree_a(
        &self,
        project_id: i64,
    ) -> Result<quantgen::PedigreeAMatrixResult, Error> {
        self.project(project_id).await?;
        let rows = pedigree_edge::Entity::find()
            .filter(pedigree_edge::Column::ProjectId.eq(project_id))
            .order_by_asc(pedigree_edge::Column::Id)
            .all(&self.0.db)
            .await?;
        let edges: Vec<breeding::PedigreeInput> = rows
            .into_iter()
            .map(|r| breeding::PedigreeInput {
                child_code: r.child_code,
                sire_code: r.sire_code,
                dam_code: r.dam_code,
                species: r.species,
                sex: r.sex,
                notes: r.notes,
            })
            .collect();
        let res = tokio::task::spawn_blocking(move || quantgen::compute_pedigree_a_matrix(&edges))
            .await
            .map_err(|_| Error::Invalid("Pedigree calculation worker stopped."))??;
        self.record_audit(
            Some(project_id),
            "breeding_pedigree_a_computed",
            &format!("{} individuals", res.individuals.len()),
        )
        .await;
        Ok(res)
    }

    pub async fn run_genotype_summary(
        &self,
        project_id: i64,
        path: &Path,
        ploidy: i64,
    ) -> Result<quantgen::GenotypeSummary, Error> {
        self.project(project_id).await?;
        let owned = path.to_path_buf();
        tokio::task::spawn_blocking(move || {
            let m = quantgen::load_dosage_csv(&owned, ploidy)?;
            Ok(quantgen::summarize_genotype_matrix(&m))
        })
        .await
        .map_err(|_| Error::Invalid("Genotype summary worker stopped."))?
    }

    pub async fn run_breeding_grm(
        &self,
        project_id: i64,
        path: &Path,
        ploidy: i64,
        maf_min: f64,
    ) -> Result<quantgen::GrmResult, Error> {
        self.project(project_id).await?;
        let owned = path.to_path_buf();
        let res = tokio::task::spawn_blocking(move || {
            let m = quantgen::load_dosage_csv(&owned, ploidy)?;
            quantgen::compute_vanraden_grm(&m, maf_min)
        })
        .await
        .map_err(|_| Error::Invalid("GRM computation worker stopped."))??;
        self.record_audit(
            Some(project_id),
            "breeding_grm_computed",
            &format!(
                "{} samples, {} markers",
                res.samples.len(),
                res.retained_marker_count
            ),
        )
        .await;
        Ok(res)
    }

    pub async fn run_breeding_pca(
        &self,
        project_id: i64,
        path: &Path,
        ploidy: i64,
        maf_min: f64,
        components: usize,
    ) -> Result<quantgen::PcaResult, Error> {
        self.project(project_id).await?;
        let owned = path.to_path_buf();
        tokio::task::spawn_blocking(move || {
            let m = quantgen::load_dosage_csv(&owned, ploidy)?;
            quantgen::compute_population_pca(&m, maf_min, components)
        })
        .await
        .map_err(|_| Error::Invalid("PCA computation worker stopped."))?
    }

    pub async fn run_breeding_ld(
        &self,
        project_id: i64,
        path: &Path,
        ploidy: i64,
        max_markers: usize,
        maf_min: f64,
    ) -> Result<quantgen::LdSummaryResult, Error> {
        self.project(project_id).await?;
        let owned = path.to_path_buf();
        tokio::task::spawn_blocking(move || {
            let m = quantgen::load_dosage_csv(&owned, ploidy)?;
            quantgen::compute_ld_r2(&m, max_markers, maf_min)
        })
        .await
        .map_err(|_| Error::Invalid("LD computation worker stopped."))?
    }

    pub async fn run_breeding_gwas(
        &self,
        project_id: i64,
        req: GwasRequest,
    ) -> Result<quantgen::GwasResult, Error> {
        let phenos = self
            .load_project_phenotype_inputs(project_id, Some(&req.trait_name))
            .await?;
        let res = tokio::task::spawn_blocking(move || {
            let m = quantgen::load_dosage_csv(&req.path, req.ploidy)?;
            quantgen::run_gwas_ols(
                &m,
                &phenos,
                &req.trait_name,
                req.env_filter.as_deref(),
                req.include_pcs,
                req.maf_min,
            )
        })
        .await
        .map_err(|_| Error::Invalid("GWAS worker stopped."))??;
        self.record_audit(
            Some(project_id),
            "breeding_gwas_computed",
            &format!(
                "{} markers tested for {}",
                res.markers_tested, res.trait_name
            ),
        )
        .await;
        Ok(res)
    }

    pub async fn run_breeding_gblup(
        &self,
        project_id: i64,
        req: GblupRequest,
    ) -> Result<quantgen::GblupCvResult, Error> {
        let phenos = self
            .load_project_phenotype_inputs(project_id, Some(&req.trait_name))
            .await?;
        let res = tokio::task::spawn_blocking(move || {
            let m = quantgen::load_dosage_csv(&req.path, req.ploidy)?;
            quantgen::evaluate_gblup_cv(
                &m,
                &phenos,
                &req.trait_name,
                req.cv_mode,
                req.k_folds,
                req.lambda_ridge,
                req.maf_min,
            )
        })
        .await
        .map_err(|_| Error::Invalid("GBLUP CV worker stopped."))??;
        self.record_audit(
            Some(project_id),
            "breeding_gblup_cv",
            &format!("{} folds for {}", res.folds.len(), res.trait_name),
        )
        .await;
        Ok(res)
    }

    pub async fn export_project_brapi(&self, project_id: i64) -> Result<String, Error> {
        let ov = self.breeding_overview(project_id).await?;
        let germ: Vec<breeding::BrapiGermplasm> = ov
            .germplasm
            .into_iter()
            .map(|g| breeding::BrapiGermplasm {
                germplasm_db_id: format!("GP-G-{}", g.id),
                germplasm_name: g.name,
                accession_number: g.accession_code,
                species: g.species,
                origin: g.origin,
                ploidy: g.ploidy,
                breeding_program: g.breeding_program,
            })
            .collect();
        let trials: Vec<breeding::BrapiTrial> = ov
            .trials
            .into_iter()
            .map(|t| breeding::BrapiTrial {
                trial_db_id: t.trial_code.clone(),
                trial_name: t.name,
                species: t.species,
                location: t.location,
                season: t.season,
            })
            .collect();
        let phenos = self.load_project_phenotype_inputs(project_id, None).await?;
        let obs: Vec<breeding::BrapiObservation> = phenos
            .into_iter()
            .take(5_000)
            .map(|o| breeding::BrapiObservation {
                germplasm_db_id: o.accession_code,
                trial_db_id: o.trial_code,
                environment_label: o.environment_label,
                trait_name: o.trait_name,
                value: o.value.map(|v| format!("{v:.6}")),
                unit: o.unit,
                observation_type: o.observation_type,
            })
            .collect();
        breeding::export_brapi_v21(&germ, &trials, &obs)
    }

    pub async fn import_project_brapi(
        &self,
        project_id: i64,
        raw_json: &str,
    ) -> Result<(usize, usize), Error> {
        self.project(project_id).await?;
        let bundle = breeding::import_brapi_v21(raw_json)?;
        let g_inputs: Vec<breeding::GermplasmInput> = bundle
            .germplasm
            .into_iter()
            .map(|g| breeding::GermplasmInput {
                accession_code: g.accession_number,
                name: g.germplasm_name,
                species: g.species,
                ploidy: g.ploidy,
                origin: g.origin,
                breeding_program: g.breeding_program,
                catalog_source: "BrAPI-v2.1".to_owned(),
            })
            .collect();
        let p_inputs: Vec<breeding::PhenotypeInput> = bundle
            .observations
            .into_iter()
            .map(|o| breeding::PhenotypeInput {
                accession_code: o.germplasm_db_id,
                trial_code: o.trial_db_id,
                environment_label: o.environment_label,
                trait_name: o.trait_name,
                value: o.value.and_then(|v| v.parse::<f64>().ok()),
                unit: o.unit,
                replicate: "1".to_owned(),
                observation_type: o.observation_type,
                provenance_note: "BrAPI v2.1 import".to_owned(),
            })
            .collect();
        let g_cnt = self.upsert_germplasm_rows(project_id, &g_inputs).await?;
        let p_cnt = self
            .insert_phenotype_rows(project_id, &p_inputs, "Mixed BrAPI")
            .await?;
        Ok((g_cnt, p_cnt))
    }

    pub async fn provision_breeding_demo(
        &self,
        project_id: i64,
        asset_root: &Path,
    ) -> Result<BreedingOverview, Error> {
        self.project(project_id).await?;
        let wheat_germ = asset_root.join("data/breeding/cimmyt_wheat_germplasm.csv");
        if wheat_germ.is_file() {
            let _ = self.import_germplasm_csv(project_id, &wheat_germ).await;
        }
        let wheat_pheno = asset_root.join("data/breeding/cimmyt_wheat_phenotypes.csv");
        if wheat_pheno.is_file() {
            let _ = self
                .import_phenotypes_csv(project_id, &wheat_pheno, "Triticum aestivum")
                .await;
        }
        let cqi_pheno = asset_root.join("data/breeding/coffee_cqi_trials.csv");
        if cqi_pheno.is_file() {
            let _ = self
                .import_phenotypes_csv(project_id, &cqi_pheno, "Coffea arabica")
                .await;
        }
        let fix_pheno = asset_root.join("fixtures/breeding/diploid_phenotypes.csv");
        if fix_pheno.is_file() {
            let _ = self
                .import_phenotypes_csv(project_id, &fix_pheno, "Diploid Reference")
                .await;
        }
        let ped_real = asset_root.join("data/breeding/cattle_pedigree_mrode.csv");
        let ped_fix = asset_root.join("fixtures/breeding/mrode_pedigree.csv");
        let ped_path = if ped_real.is_file() {
            Some(ped_real)
        } else if ped_fix.is_file() {
            Some(ped_fix)
        } else {
            None
        };
        if let Some(pp) = ped_path {
            let _ = self.import_pedigree_csv(project_id, &pp).await;
        }
        let wcr_path = asset_root.join("data/breeding/wcr_coffee_catalog.json");
        if wcr_path.is_file()
            && let Ok(cat) = breeding::load_wcr_catalog(&wcr_path)
        {
            let subset: Vec<breeding::GermplasmInput> = cat
                .entries
                .into_iter()
                .take(24)
                .map(|w| breeding::GermplasmInput {
                    accession_code: format!("WCR-{}", w.slug),
                    name: w.name,
                    species: w.species,
                    ploidy: w.ploidy,
                    origin: "World Coffee Research".to_owned(),
                    breeding_program: "WCR Catalog".to_owned(),
                    catalog_source: "WCR".to_owned(),
                })
                .collect();
            let _ = self.upsert_germplasm_rows(project_id, &subset).await;
        }

        // Seed curated published QTL / gene evidence rows if empty
        let existing_ev = trait_evidence::Entity::find()
            .filter(trait_evidence::Column::ProjectId.eq(project_id))
            .all(&self.0.db)
            .await?;
        if existing_ev.is_empty() {
            let now = timestamp();
            let qtls = [
                (
                    "Oryza sativa",
                    "IRGSP-1.0",
                    "chr1:38382382-38385504",
                    "sd1",
                    "plant_height",
                    "GA20ox-2 semi-dwarfing loss-of-function allele improving harvest index",
                    "Positional cloning / GWAS",
                    "Indica & Japonica varieties",
                    "https://rapdb.dna.affrc.go.jp/",
                    "Lodging resistance depends on nitrogen fertilization and planting density.",
                ),
                (
                    "Oryza sativa",
                    "IRGSP-1.0",
                    "chr9:6240000-6450000",
                    "Sub1A",
                    "submergence_tolerance",
                    "ERF transcription factor conferring 14-day complete submergence survival",
                    "QTL introgression / MAB",
                    "FR13A x Swarna NILs",
                    "https://pubmed.ncbi.nlm.nih.gov/16891378/",
                    "Effective against flash flooding; does not confer deepwater elongation.",
                ),
                (
                    "Triticum aestivum",
                    "IWGSC-RefSeq",
                    "chr4B:30861268-30863723",
                    "Rht-B1",
                    "plant_height",
                    "DELLA domain mutation conferring GA insensitivity & lodging resistance",
                    "CIMMYT GWAS & KASP",
                    "Global wheat lines",
                    "https://pubmed.ncbi.nlm.nih.gov/10400422/",
                    "Shortens coleoptile length under deep dryland sowing.",
                ),
                (
                    "Triticum aestivum",
                    "IWGSC-RefSeq",
                    "chr7D:47412276-47415900",
                    "Lr34",
                    "rust_resistance",
                    "ABC transporter conferring durable adult-plant multi-pathogen resistance",
                    "Positional cloning",
                    "CIMMYT spring wheat",
                    "https://pubmed.ncbi.nlm.nih.gov/19229001/",
                    "Slow-rusting partial effect; requires additive APR loci under high rust pressure.",
                ),
                (
                    "Coffea arabica",
                    "Cara_1.0",
                    "chr2c:SH3-locus",
                    "SH3",
                    "leaf_rust_resistance",
                    "NBS-LRR gene cluster introgressed from C. liberica against Hemileia vastatrix",
                    "Comparative linkage mapping",
                    "Arabica introgression lines",
                    "https://varieties.worldcoffeeresearch.org/",
                    "Race-specific resistance; durable deployment needs pyramiding.",
                ),
                (
                    "Coffea canephora",
                    "CC1.8",
                    "chr4:CcDREB1D",
                    "CcDREB1D",
                    "drought_tolerance",
                    "Dehydration-responsive promoter polymorphism modulated in water-deficit trials",
                    "Transcriptomics & association",
                    "Conilon & Robusta clones",
                    "https://varieties.worldcoffeeresearch.org/",
                    "Validated under controlled deficit; yield trade-offs vary by altitude.",
                ),
                (
                    "Bos taurus",
                    "ARS-UCD1.3",
                    "chr14:611019",
                    "DGAT1 (K232A)",
                    "milk_fat_pct",
                    "Lys232Ala missense variant driving major additive variance in milk fat content",
                    "QTL fine-mapping / GBLUP",
                    "Holstein & Jersey herds",
                    "https://pubmed.ncbi.nlm.nih.gov/11919260/",
                    "Antagonistic pleiotropy on milk volume and protein percentage.",
                ),
                (
                    "Bos taurus",
                    "ARS-UCD1.3",
                    "chr2:6213980-6220190",
                    "MSTN",
                    "muscularity",
                    "Loss-of-function exon variants causing double-muscling hypertrophy",
                    "Candidate gene sequencing",
                    "Belgian Blue & Piedmontese",
                    "https://pubmed.ncbi.nlm.nih.gov/9284512/",
                    "Increases dystocia calving risk if homozygous without sire selection.",
                ),
            ];
            let txn = self.0.db.begin().await?;
            for (sp, asm, loc, gene, tr, eff, meth, pop, url, lim) in qtls {
                trait_evidence::ActiveModel {
                    project_id: Set(project_id),
                    species: Set(sp.to_owned()),
                    assembly: Set(asm.to_owned()),
                    locus: Set(loc.to_owned()),
                    gene_or_qtl: Set(gene.to_owned()),
                    trait_name: Set(tr.to_owned()),
                    effect_summary: Set(eff.to_owned()),
                    method: Set(meth.to_owned()),
                    population: Set(pop.to_owned()),
                    citation_url: Set(url.to_owned()),
                    limitations: Set(lim.to_owned()),
                    created_at: Set(now),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
            txn.commit().await?;
        }
        self.record_audit(
            Some(project_id),
            "breeding_demo_provisioned",
            "Seeded CIMMYT Wheat, Coffee CQI/WCR, Mrode Pedigree & Rice/Crop QTLs",
        )
        .await;
        self.breeding_overview(project_id).await
    }
}

fn clean_text(raw: &str, max_chars: usize, err_msg: &'static str) -> Result<String, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.chars().count() > max_chars
        || trimmed.chars().any(char::is_control)
    {
        return Err(Error::Invalid(err_msg));
    }
    Ok(trimmed.to_owned())
}

fn clean_optional_text(
    raw: &str,
    max_chars: usize,
    err_msg: &'static str,
) -> Result<String, Error> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > max_chars
        || trimmed
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\r')
    {
        return Err(Error::Invalid(err_msg));
    }
    Ok(trimmed.to_owned())
}
