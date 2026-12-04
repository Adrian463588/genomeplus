use crate::{
    Error, local_file, qc,
    report::Report,
    store::{Migrator, artifact, project, run},
};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::Set,
    ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, SqlxSqliteConnector,
    sea_query::Expr,
    sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};
use sea_orm_migration::MigratorTrait;
use serde::Serialize;
use std::{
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
    db: DatabaseConnection,
    objects: PathBuf,
    _lock: File,
    active: Mutex<Option<ActiveRun>>,
    import: Mutex<()>,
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
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(root.join("workspace.sqlite"))
                    .create_if_missing(true)
                    .foreign_keys(true)
                    .journal_mode(SqliteJournalMode::Wal)
                    .busy_timeout(Duration::from_secs(5)),
            )
            .await
            .map_err(|error| Error::Database(sea_orm::DbErr::Custom(error.to_string())))?;
        let db = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
        Migrator::up(&db, None).await?;
        run::Entity::update_many()
            .col_expr(run::Column::State, Expr::value("interrupted"))
            .col_expr(run::Column::FinishedAt, Expr::value(timestamp()))
            .filter(run::Column::State.is_in(["queued", "running"]))
            .exec(&db)
            .await?;
        Ok(Self(Arc::new(Inner {
            db,
            objects,
            _lock: lock,
            active: Mutex::new(None),
            import: Mutex::new(()),
        })))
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
}
