use crate::{
    Error, formats, local_file, qc,
    report::Report,
    store::{
        Migrator, artifact, audit_event, chat_message, project, project_file, reference, run,
        sample, workflow_run,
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

    async fn project(&self, id: i64) -> Result<project::Model, Error> {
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
