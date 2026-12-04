#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use genomeplus_workbench::{
    Artifact, Error, Project, Run, Workspace,
    assistant::{Answer, Model, Ollama},
    report::{Format, Report},
};
use serde::Serialize;
use std::{collections::HashMap, io::Write, path::PathBuf};
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Serialize)]
struct CommandError {
    code: &'static str,
    message: String,
    retryable: bool,
}

impl From<Error> for CommandError {
    fn from(error: Error) -> Self {
        let (code, retryable) = match error {
            Error::Invalid(_) | Error::Record(..) => ("invalid_input", false),
            Error::Cancelled => ("cancelled", false),
            Error::Io(_) => ("file_io", true),
            Error::Database(_) => ("database", true),
            Error::Json(_) => ("result", false),
        };
        Self {
            code,
            message: error.to_string(),
            retryable,
        }
    }
}

type Reply<T> = Result<T, CommandError>;

#[tauri::command]
async fn projects(workspace: State<'_, Workspace>) -> Reply<Vec<Project>> {
    Ok(workspace.projects().await?)
}

#[tauri::command]
async fn create_project(workspace: State<'_, Workspace>, name: String) -> Reply<Project> {
    Ok(workspace.create_project(&name).await?)
}

#[tauri::command]
async fn rename_project(
    workspace: State<'_, Workspace>,
    project_id: i64,
    name: String,
) -> Reply<Project> {
    Ok(workspace.rename_project(project_id, &name).await?)
}

#[tauri::command]
async fn datasets(workspace: State<'_, Workspace>, project_id: i64) -> Reply<Vec<Artifact>> {
    Ok(workspace.artifacts(project_id).await?)
}

#[tauri::command]
async fn import_fastq(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Option<Artifact>> {
    let (send, receive) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("FASTQ sequences", &["fastq", "fq", "gz"])
        .pick_file(move |result| {
            let _ = send.send(result);
        });
    let Some(file) = receive.await.unwrap_or_default() else {
        return Ok(None);
    };
    let path = file
        .into_path()
        .map_err(|_| Error::Invalid("Choose a local FASTQ file."))?;
    Ok(Some(workspace.import_fastq(project_id, &path).await?))
}

#[derive(Clone, Serialize)]
struct VariantSource {
    name: String,
    #[serde(skip)]
    vcf: PathBuf,
    #[serde(skip)]
    index: PathBuf,
}

#[derive(Default)]
struct VariantSources(tokio::sync::Mutex<HashMap<i64, VariantSource>>);

async fn pick_file(app: &tauri::AppHandle, title: &str, extension: &str) -> Reply<Option<PathBuf>> {
    let (send, receive) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title(title)
        .add_filter(title, &[extension])
        .pick_file(move |result| {
            let _ = send.send(result);
        });
    receive
        .await
        .unwrap_or_default()
        .map(|file| {
            file.into_path()
                .map_err(|_| Error::Invalid("Choose a local file.").into())
        })
        .transpose()
}

#[tauri::command]
async fn select_variants(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    sources: State<'_, VariantSources>,
    project_id: i64,
) -> Reply<Option<VariantSource>> {
    workspace.artifacts(project_id).await?;
    let Some(vcf) = pick_file(&app, "Choose BGZF VCF", "gz").await? else {
        return Ok(None);
    };
    let Some(index) = pick_file(&app, "Choose matching Tabix index", "tbi").await? else {
        return Ok(None);
    };
    let name = vcf
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(Error::Invalid("Choose a local VCF file."))?
        .to_owned();
    if index.file_name().and_then(|name| name.to_str()) != Some(format!("{name}.tbi").as_str()) {
        return Err(
            Error::Invalid("The index name must match the VCF name with .tbi appended.").into(),
        );
    }
    let source = VariantSource { name, vcf, index };
    let check = source.clone();
    tauri::async_runtime::spawn_blocking(move || {
        genomeplus_workbench::variants::verify_sources(&check.vcf, &check.index)
    })
    .await
    .map_err(|_| Error::Invalid("The VCF check was interrupted."))??;
    sources.0.lock().await.insert(project_id, source.clone());
    Ok(Some(source))
}

#[tauri::command]
async fn variant_source(
    sources: State<'_, VariantSources>,
    project_id: i64,
) -> Reply<Option<VariantSource>> {
    Ok(sources.0.lock().await.get(&project_id).cloned())
}

#[tauri::command]
async fn variant_page(
    sources: State<'_, VariantSources>,
    project_id: i64,
    region: String,
    offset: usize,
    pass_only: bool,
) -> Reply<genomeplus_workbench::variants::VariantPage> {
    let source = sources
        .0
        .lock()
        .await
        .get(&project_id)
        .cloned()
        .ok_or(Error::Invalid("Choose a VCF and its index first."))?;
    let page = tauri::async_runtime::spawn_blocking(move || {
        genomeplus_workbench::variants::query(
            &source.vcf,
            &source.index,
            &region,
            offset,
            pass_only,
        )
    })
    .await
    .map_err(|_| Error::Invalid("The variant query was interrupted."))??;
    Ok(page)
}

#[tauri::command]
async fn runs(workspace: State<'_, Workspace>, project_id: i64) -> Reply<Vec<Run>> {
    Ok(workspace.runs(project_id).await?)
}

#[tauri::command]
async fn start_qc(
    workspace: State<'_, Workspace>,
    project_id: i64,
    artifact_id: i64,
) -> Reply<Run> {
    Ok(workspace.start_qc(project_id, artifact_id).await?)
}

#[tauri::command]
async fn cancel_qc(workspace: State<'_, Workspace>, project_id: i64, run_id: i64) -> Reply<()> {
    Ok(workspace.cancel(project_id, run_id).await?)
}

#[tauri::command]
async fn report(workspace: State<'_, Workspace>, project_id: i64, run_id: i64) -> Reply<Report> {
    Ok(workspace.report(project_id, run_id).await?)
}

#[tauri::command]
async fn export_report(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
    run_id: i64,
    format: Format,
) -> Reply<bool> {
    let report = workspace.report(project_id, run_id).await?;
    let extension = match format {
        Format::Json => "json",
        Format::Csv => "csv",
        Format::Html => "html",
    };
    let body = report.render(format)?;
    let (send, receive) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_file_name(format!("genomeplus-qc-{run_id}.{extension}"))
        .add_filter("QC report", &[extension])
        .save_file(move |result| {
            let _ = send.send(result);
        });
    let Some(destination) = receive.await.unwrap_or_default() else {
        return Ok(false);
    };
    let path = destination
        .into_path()
        .map_err(|_| Error::Invalid("Choose a local report destination."))?;
    tauri::async_runtime::spawn_blocking(move || -> Result<(), Error> {
        let parent = path
            .parent()
            .ok_or(Error::Invalid("Choose a report folder."))?;
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
        temporary.write_all(body.as_bytes())?;
        temporary.as_file().sync_all()?;
        temporary
            .persist(&path)
            .map_err(|error| Error::Io(error.error))?;
        Ok(())
    })
    .await
    .map_err(|_| Error::Invalid("The report write was interrupted."))??;
    Ok(true)
}

fn main() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let directory = app.path().app_local_data_dir()?;
            let workspace = tauri::async_runtime::block_on(Workspace::open(&directory))?;
            app.manage(workspace);
            app.manage(AssistantRequests::default());
            app.manage(VariantSources::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            projects,
            create_project,
            rename_project,
            datasets,
            import_fastq,
            runs,
            start_qc,
            cancel_qc,
            report,
            export_report,
            assistant_models,
            assistant_ask,
            assistant_cancel,
            select_variants,
            variant_source,
            variant_page
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("GenomePlus startup failed: {error}");
    }
}

#[derive(Default)]
struct AssistantRequests(tokio::sync::Mutex<Option<tokio::sync::oneshot::Sender<()>>>);

#[tauri::command]
async fn assistant_models() -> Reply<Vec<Model>> {
    Ok(Ollama::local()?.models().await?)
}

#[tauri::command]
async fn assistant_ask(
    workspace: State<'_, Workspace>,
    requests: State<'_, AssistantRequests>,
    project_id: i64,
    run_id: i64,
    model: String,
    question: String,
) -> Reply<Answer> {
    let report = workspace.report(project_id, run_id).await?;
    let ollama = Ollama::local()?;
    let (send, receive) = tokio::sync::oneshot::channel();
    {
        let mut current = requests.0.lock().await;
        if current.is_some() {
            return Err(Error::Invalid("An assistant request is already running.").into());
        }
        *current = Some(send);
    }
    let answer = tokio::select! {
        answer = ollama.answer(&question, &model, &report) => answer,
        _ = receive => Err(Error::Cancelled),
    };
    requests.0.lock().await.take();
    Ok(answer?)
}

#[tauri::command]
async fn assistant_cancel(requests: State<'_, AssistantRequests>) -> Reply<()> {
    let mut current = requests.0.lock().await;
    if let Some(sender) = current.take() {
        let _ = sender.send(());
        // Retain an occupied slot until the cancelled request exits.
        *current = Some(tokio::sync::oneshot::channel().0);
    }
    Ok(())
}
