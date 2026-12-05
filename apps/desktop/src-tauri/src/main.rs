#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use genomeplus_workbench::{
    Artifact, AuditEvent, ChatMessage, Error, Project, ProjectFile, Reference, Run, Sample,
    WorkflowRunView, Workspace, WorkspaceInfo,
    annotation::{self, ClinVarAnnotationResult},
    assistant::{Answer, AssistantContext, ContextMetric, Model, Ollama},
    benchmark::{self, ExternalToolStatus, GiabBenchmarkResult},
    browser::{self, TrackRegionResult},
    genetics::{self, PedigreeSimulation, PopulationAnalysisResult},
    pangenome::{self, PangenomeGraphResult},
    report::{self, Format, Report},
    rnaseq::{self, RnaDesignValidation, RnaSeqResult},
    serde_json,
    single_cell::{self, SingleCellResult},
    variants::{self, VariantFilter, VariantPage},
};
use serde::Serialize;
use std::{
    collections::HashMap,
    io::Write,
    path::{Path, PathBuf},
};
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

struct AppPaths {
    asset_root: PathBuf,
}

fn find_asset_root(app: &tauri::AppHandle) -> PathBuf {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(env_root) = std::env::var("GENOMEPLUS_ASSET_ROOT") {
        candidates.push(PathBuf::from(env_root));
    }
    if let Ok(cwd) = std::env::current_dir() {
        for anc in cwd.ancestors().take(4) {
            candidates.push(anc.to_path_buf());
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors().take(6) {
            candidates.push(anc.to_path_buf());
        }
    }
    if let Ok(res) = app.path().resource_dir() {
        candidates.push(res);
    }
    if let Some(manifest) = option_env!("CARGO_MANIFEST_DIR")
        && let Some(root) = Path::new(manifest)
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
    {
        candidates.push(root.to_path_buf());
    }
    candidates
        .into_iter()
        .find(|p| p.join("data").is_dir() || p.join("fixtures").is_dir())
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

async fn pick_file_filters(
    app: &tauri::AppHandle,
    title: &str,
    filters: &[(&str, &[&str])],
) -> Reply<Option<PathBuf>> {
    let (send, receive) = tokio::sync::oneshot::channel();
    let mut dialog = app.dialog().file().set_title(title);
    for &(label, exts) in filters {
        dialog = dialog.add_filter(label, exts);
    }
    dialog.pick_file(move |result| {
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

async fn pick_file(app: &tauri::AppHandle, title: &str, extension: &str) -> Reply<Option<PathBuf>> {
    pick_file_filters(app, title, &[(title, &[extension])]).await
}

async fn save_text_via_dialog(
    app: &tauri::AppHandle,
    default_name: String,
    filter_name: &str,
    extension: &str,
    body: String,
) -> Reply<bool> {
    let (send, receive) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_file_name(default_name)
        .add_filter(filter_name, &[extension])
        .save_file(move |result| {
            let _ = send.send(result);
        });
    let Some(destination) = receive.await.unwrap_or_default() else {
        return Ok(false);
    };
    let path = destination
        .into_path()
        .map_err(|_| Error::Invalid("Choose a local destination path."))?;
    tauri::async_runtime::spawn_blocking(move || -> Result<(), Error> {
        let parent = path
            .parent()
            .ok_or(Error::Invalid("Choose a destination folder."))?;
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
        temporary.write_all(body.as_bytes())?;
        temporary.as_file().sync_all()?;
        temporary
            .persist(&path)
            .map_err(|error| Error::Io(error.error))?;
        Ok(())
    })
    .await
    .map_err(|_| Error::Invalid("The file write was interrupted."))??;
    Ok(true)
}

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
async fn delete_project(workspace: State<'_, Workspace>, project_id: i64) -> Reply<()> {
    Ok(workspace.delete_project(project_id).await?)
}

#[tauri::command]
async fn samples(workspace: State<'_, Workspace>, project_id: i64) -> Reply<Vec<Sample>> {
    Ok(workspace.samples(project_id).await?)
}

#[tauri::command]
async fn create_sample(
    workspace: State<'_, Workspace>,
    project_id: i64,
    label: String,
    organism: String,
    notes: String,
) -> Reply<Sample> {
    Ok(workspace
        .create_sample(project_id, &label, &organism, &notes)
        .await?)
}

#[tauri::command]
async fn rename_sample(
    workspace: State<'_, Workspace>,
    project_id: i64,
    sample_id: i64,
    label: String,
    organism: String,
    notes: String,
) -> Reply<Sample> {
    Ok(workspace
        .rename_sample(project_id, sample_id, &label, &organism, &notes)
        .await?)
}

#[tauri::command]
async fn delete_sample(
    workspace: State<'_, Workspace>,
    project_id: i64,
    sample_id: i64,
) -> Reply<()> {
    Ok(workspace.delete_sample(project_id, sample_id).await?)
}

#[tauri::command]
async fn references(workspace: State<'_, Workspace>, project_id: i64) -> Reply<Vec<Reference>> {
    Ok(workspace.references(project_id).await?)
}

#[tauri::command]
async fn register_reference(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
    assembly: String,
    accession: String,
    with_index: bool,
) -> Reply<Option<Reference>> {
    workspace.artifacts(project_id).await?;
    let Some(fasta) = pick_file_filters(
        &app,
        "Choose reference FASTA",
        &[("FASTA files", &["fa", "fasta", "fna", "gz"])],
    )
    .await?
    else {
        return Ok(None);
    };
    let fai = if with_index {
        let Some(idx) = pick_file(&app, "Choose FASTA .fai index", "fai").await? else {
            return Ok(None);
        };
        Some(idx)
    } else {
        None
    };
    Ok(Some(
        workspace
            .register_reference(project_id, &assembly, &accession, &fasta, fai.as_deref())
            .await?,
    ))
}

#[tauri::command]
async fn project_files(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<ProjectFile>> {
    Ok(workspace.project_files(project_id).await?)
}

#[tauri::command]
async fn import_genomic_file(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
    kind: String,
    sample_id: Option<i64>,
    reference_id: Option<i64>,
    with_index: bool,
) -> Reply<Option<ProjectFile>> {
    workspace.artifacts(project_id).await?;
    let exts: &[&str] = match kind.as_str() {
        "fasta" => &["fa", "fasta", "fna", "gz"],
        "bed" => &["bed", "gz"],
        "sam" => &["sam"],
        "bam" => &["bam"],
        "vcf" | "clinvar_vcf" => &["vcf", "gz"],
        "counts_tsv" | "prediction_tsv" => &["tsv", "txt", "gz"],
        "sample_sheet_csv" | "single_cell_csv" => &["csv", "tsv", "gz"],
        "gfa" => &["gfa", "gz"],
        _ => return Err(Error::Invalid("Unsupported genomic file kind.").into()),
    };
    let Some(main_file) = pick_file_filters(
        &app,
        &format!("Choose {kind} file"),
        &[(kind.as_str(), exts)],
    )
    .await?
    else {
        return Ok(None);
    };
    let index_file = if with_index {
        let idx_ext = match kind.as_str() {
            "bam" => "bai",
            "vcf" | "clinvar_vcf" => "tbi",
            "fasta" => "fai",
            _ => return Err(Error::Invalid("Index not supported for this file kind.").into()),
        };
        let Some(idx) = pick_file(&app, &format!("Choose .{idx_ext} index"), idx_ext).await? else {
            return Ok(None);
        };
        Some(idx)
    } else {
        None
    };
    Ok(Some(
        workspace
            .register_project_file(
                project_id,
                sample_id,
                reference_id,
                &kind,
                &main_file,
                index_file.as_deref(),
            )
            .await?,
    ))
}

#[tauri::command]
async fn provision_demo(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
) -> Reply<Project> {
    Ok(workspace.provision_demo_project(&paths.asset_root).await?)
}

#[tauri::command]
async fn workspace_info(workspace: State<'_, Workspace>) -> Reply<WorkspaceInfo> {
    Ok(workspace.workspace_info().await?)
}

#[tauri::command]
async fn backup_workspace(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
) -> Reply<Option<u64>> {
    let (send, receive) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_file_name("genomeplus-workspace-backup.sqlite")
        .add_filter("SQLite database", &["sqlite", "db"])
        .save_file(move |result| {
            let _ = send.send(result);
        });
    let Some(destination) = receive.await.unwrap_or_default() else {
        return Ok(None);
    };
    let path = destination
        .into_path()
        .map_err(|_| Error::Invalid("Choose a local backup destination."))?;
    Ok(Some(workspace.backup_workspace(&path).await?))
}

#[tauri::command]
async fn audit_events(workspace: State<'_, Workspace>) -> Reply<Vec<AuditEvent>> {
    Ok(workspace.audit_events(60).await?)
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
        variants::verify_sources(&check.vcf, &check.index)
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

#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn variant_page(
    workspace: State<'_, Workspace>,
    sources: State<'_, VariantSources>,
    project_id: i64,
    region: String,
    offset: usize,
    pass_only: bool,
    vcf_file_id: Option<i64>,
    min_qual: Option<f32>,
    genotype_filter: Option<String>,
    search_text: Option<String>,
    reference_id: Option<i64>,
) -> Reply<VariantPage> {
    let (vcf_path, index_path) = if let Some(fid) = vcf_file_id {
        let f = workspace.project_file(project_id, fid).await?;
        let idx = f
            .index_path
            .ok_or(Error::Invalid("This VCF file has no paired .tbi index."))?;
        (PathBuf::from(f.path), PathBuf::from(idx))
    } else {
        let source = sources
            .0
            .lock()
            .await
            .get(&project_id)
            .cloned()
            .ok_or(Error::Invalid("Choose a VCF and its index first."))?;
        (source.vcf, source.index)
    };

    let ref_paths = if let Some(rid) = reference_id {
        workspace
            .references(project_id)
            .await?
            .into_iter()
            .find(|r| r.id == rid)
            .and_then(|r| {
                r.index_path
                    .map(|idx| (PathBuf::from(r.path), PathBuf::from(idx)))
            })
    } else {
        None
    };

    let page = tauri::async_runtime::spawn_blocking(move || {
        variants::query_filtered(
            &vcf_path,
            &index_path,
            &region,
            offset,
            VariantFilter {
                pass_only,
                min_qual,
                genotype_filter: genotype_filter.as_deref(),
                search_text: search_text.as_deref(),
                fasta_path: ref_paths.as_ref().map(|(fa, _)| fa.as_path()),
                fai_path: ref_paths.as_ref().map(|(_, fai)| fai.as_path()),
            },
        )
    })
    .await
    .map_err(|_| Error::Invalid("The variant query was interrupted."))??;
    Ok(page)
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn export_variants(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    sources: State<'_, VariantSources>,
    project_id: i64,
    region: String,
    pass_only: bool,
    vcf_file_id: Option<i64>,
    min_qual: Option<f32>,
    genotype_filter: Option<String>,
    search_text: Option<String>,
    reference_id: Option<i64>,
    format: Format,
) -> Reply<bool> {
    let page = variant_page(
        workspace,
        sources,
        project_id,
        region,
        0,
        pass_only,
        vcf_file_id,
        min_qual,
        genotype_filter,
        search_text,
        reference_id,
    )
    .await?;
    let (ext, body) = match format {
        Format::Csv => ("csv", variants::export_variants_csv(&page)),
        Format::Json => ("json", variants::export_variants_json(&page)?),
        Format::Html => (
            "html",
            report::render_workflow_report(
                "GenomePlus Variant Query Export",
                &format!("Project {project_id}"),
                0,
                "variant_query",
                env!("CARGO_PKG_VERSION"),
                "completed",
                0,
                None,
                &serde_json::to_value(&page).map_err(Error::from)?,
                Format::Html,
            )?,
        ),
    };
    save_text_via_dialog(
        &app,
        format!("genomeplus-variants.{ext}"),
        "Variant export",
        ext,
        body,
    )
    .await
}

#[tauri::command]
async fn track_region(
    workspace: State<'_, Workspace>,
    project_id: i64,
    region: String,
    reference_id: Option<i64>,
    bam_file_id: Option<i64>,
    bed_file_id: Option<i64>,
    vcf_file_id: Option<i64>,
) -> Reply<TrackRegionResult> {
    let ref_paths = if let Some(rid) = reference_id {
        workspace
            .references(project_id)
            .await?
            .into_iter()
            .find(|r| r.id == rid)
            .and_then(|r| {
                r.index_path
                    .map(|idx| (PathBuf::from(r.path), PathBuf::from(idx)))
            })
    } else {
        None
    };
    let bam_paths = if let Some(fid) = bam_file_id {
        let f = workspace.project_file(project_id, fid).await?;
        f.index_path
            .map(|idx| (PathBuf::from(f.path), PathBuf::from(idx)))
    } else {
        None
    };
    let bed_path = if let Some(fid) = bed_file_id {
        Some(PathBuf::from(
            workspace.project_file(project_id, fid).await?.path,
        ))
    } else {
        None
    };
    let vcf_paths = if let Some(fid) = vcf_file_id {
        let f = workspace.project_file(project_id, fid).await?;
        f.index_path
            .map(|idx| (PathBuf::from(f.path), PathBuf::from(idx)))
    } else {
        None
    };

    let res = tauri::async_runtime::spawn_blocking(move || {
        browser::query_tracks(
            &region,
            ref_paths.as_ref().map(|(a, _)| a.as_path()),
            ref_paths.as_ref().map(|(_, b)| b.as_path()),
            bam_paths.as_ref().map(|(a, _)| a.as_path()),
            bam_paths.as_ref().map(|(_, b)| b.as_path()),
            bed_path.as_deref(),
            vcf_paths.as_ref().map(|(a, _)| a.as_path()),
            vcf_paths.as_ref().map(|(_, b)| b.as_path()),
        )
    })
    .await
    .map_err(|_| Error::Invalid("Track query was interrupted."))??;
    Ok(res)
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
    save_text_via_dialog(
        &app,
        format!("genomeplus-qc-{run_id}.{extension}"),
        "QC report",
        extension,
        body,
    )
    .await
}

#[tauri::command]
async fn workflow_runs(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<WorkflowRunView>> {
    Ok(workspace.workflow_runs(project_id).await?)
}

#[tauri::command]
async fn workflow_run_detail(
    workspace: State<'_, Workspace>,
    project_id: i64,
    run_id: i64,
) -> Reply<WorkflowRunView> {
    Ok(workspace.workflow_run(project_id, run_id).await?)
}

#[tauri::command]
async fn cancel_workflow(
    workspace: State<'_, Workspace>,
    project_id: i64,
    run_id: i64,
) -> Reply<()> {
    Ok(workspace.cancel_workflow_run(project_id, run_id).await?)
}

#[tauri::command]
async fn export_workflow_report(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
    run_id: i64,
    format: Format,
) -> Reply<bool> {
    let run = workspace.workflow_run(project_id, run_id).await?;
    let project = workspace
        .projects()
        .await?
        .into_iter()
        .find(|p| p.id == project_id)
        .map(|p| p.name)
        .unwrap_or_else(|| format!("Project {project_id}"));
    let payload: serde_json::Value = match run.result_json.as_deref() {
        Some(raw) => serde_json::from_str(raw).unwrap_or(serde_json::Value::Null),
        None => serde_json::Value::Null,
    };
    let ext = match format {
        Format::Json => "json",
        Format::Csv => "csv",
        Format::Html => "html",
    };
    let body = report::render_workflow_report(
        &format!("GenomePlus {} Report", run.workflow_kind),
        &project,
        run.id,
        &run.workflow_kind,
        &run.workflow_version,
        &run.state,
        run.created_at,
        run.finished_at,
        &payload,
        format,
    )?;
    save_text_via_dialog(
        &app,
        format!("genomeplus-{}-{}.{ext}", run.workflow_kind, run.id),
        "Workflow report",
        ext,
        body,
    )
    .await
}

#[tauri::command]
async fn detect_external_tools(paths: State<'_, AppPaths>) -> Reply<ExternalToolStatus> {
    let root = paths.asset_root.clone();
    Ok(
        tauri::async_runtime::spawn_blocking(move || benchmark::detect_external_tools(&root))
            .await
            .map_err(|_| Error::Invalid("Tool inspection was interrupted."))?,
    )
}

#[tauri::command]
async fn run_giab_benchmark(
    workspace: State<'_, Workspace>,
    project_id: i64,
    calls_file_id: i64,
    truth_file_id: i64,
    bed_file_id: i64,
    region: String,
    assembly: String,
) -> Reply<(WorkflowRunView, GiabBenchmarkResult)> {
    let calls = workspace.project_file(project_id, calls_file_id).await?;
    let truth = workspace.project_file(project_id, truth_file_id).await?;
    let bed = workspace.project_file(project_id, bed_file_id).await?;
    let params = serde_json::json!({
        "calls": calls.name,
        "truth": truth.name,
        "bed": bed.name,
        "region": region,
        "assembly": assembly
    })
    .to_string();
    let (run, _) = workspace
        .create_workflow_run(
            project_id,
            "giab_benchmark",
            env!("CARGO_PKG_VERSION"),
            params,
            3,
            "Comparing alleles against GIAB truth",
        )
        .await?;
    let calls_p = PathBuf::from(&calls.path);
    let truth_p = PathBuf::from(&truth.path);
    let bed_p = PathBuf::from(&bed.path);
    let r_clone = region.clone();
    let a_clone = assembly.clone();
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        benchmark::run_giab_concordance(&calls_p, &truth_p, &bed_p, &r_clone, &a_clone)
    })
    .await
    .map_err(|_| Error::Invalid("Benchmark worker stopped unexpectedly."))?;
    match outcome {
        Ok(res) => {
            let result_json = serde_json::to_string(&res).map_err(Error::from)?;
            let updated = workspace
                .finish_workflow_run(
                    run.id,
                    "completed",
                    3,
                    "Completed",
                    None,
                    Some(result_json),
                    vec![
                        format!(
                            "Clipped BED to {region} ({} confident bases)",
                            res.confident_bases
                        ),
                        format!(
                            "SNV TP={} FP={} FN={}",
                            res.snv.tp, res.snv.fp, res.snv.fn_count
                        ),
                        format!(
                            "Indel TP={} FP={} FN={}",
                            res.indel.tp, res.indel.fp, res.indel.fn_count
                        ),
                    ],
                )
                .await?;
            Ok((updated, res))
        }
        Err(err) => {
            let _ = workspace
                .finish_workflow_run(
                    run.id,
                    "failed",
                    1,
                    "Failed",
                    Some(err.to_string()),
                    None,
                    vec![err.to_string()],
                )
                .await;
            Err(err.into())
        }
    }
}

#[tauri::command]
async fn run_clinvar_annotation(
    workspace: State<'_, Workspace>,
    project_id: i64,
    calls_file_id: i64,
    clinvar_file_id: i64,
    prediction_file_id: Option<i64>,
) -> Reply<(WorkflowRunView, ClinVarAnnotationResult)> {
    let calls = workspace.project_file(project_id, calls_file_id).await?;
    let clinvar = workspace.project_file(project_id, clinvar_file_id).await?;
    let pred = match prediction_file_id {
        Some(id) => Some(workspace.project_file(project_id, id).await?),
        None => None,
    };
    let params = serde_json::json!({
        "calls": calls.name,
        "clinvar": clinvar.name,
        "prediction": pred.as_ref().map(|p| &p.name),
    })
    .to_string();
    let (run, _) = workspace
        .create_workflow_run(
            project_id,
            "clinvar_annotation",
            env!("CARGO_PKG_VERSION"),
            params,
            2,
            "Joining ClinVar evidence",
        )
        .await?;
    let cp = PathBuf::from(&calls.path);
    let cvp = PathBuf::from(&clinvar.path);
    let pp = pred.map(|p| PathBuf::from(p.path));
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        annotation::annotate_with_clinvar(&cp, &cvp, pp.as_deref())
    })
    .await
    .map_err(|_| Error::Invalid("Annotation worker stopped unexpectedly."))?;
    match outcome {
        Ok(res) => {
            let json = serde_json::to_string(&res).map_err(Error::from)?;
            let updated = workspace
                .finish_workflow_run(
                    run.id,
                    "completed",
                    2,
                    "Completed",
                    None,
                    Some(json),
                    vec![format!(
                        "Joined {} calls against ClinVar {} ({} annotated, {} conflicts)",
                        res.total_calls, res.snapshot_date, res.annotated_calls, res.conflict_calls
                    )],
                )
                .await?;
            Ok((updated, res))
        }
        Err(err) => {
            let _ = workspace
                .finish_workflow_run(
                    run.id,
                    "failed",
                    1,
                    "Failed",
                    Some(err.to_string()),
                    None,
                    vec![err.to_string()],
                )
                .await;
            Err(err.into())
        }
    }
}

#[tauri::command]
async fn validate_rnaseq(
    workspace: State<'_, Workspace>,
    project_id: i64,
    counts_file_id: i64,
    sample_sheet_file_id: i64,
) -> Reply<RnaDesignValidation> {
    let counts = workspace.project_file(project_id, counts_file_id).await?;
    let meta = workspace
        .project_file(project_id, sample_sheet_file_id)
        .await?;
    let cp = PathBuf::from(counts.path);
    let mp = PathBuf::from(meta.path);
    let res =
        tauri::async_runtime::spawn_blocking(move || rnaseq::validate_rnaseq_inputs(&cp, &mp))
            .await
            .map_err(|_| Error::Invalid("Validation worker stopped unexpectedly."))??;
    Ok(res)
}

#[tauri::command]
async fn run_rnaseq(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
    project_id: i64,
    counts_file_id: i64,
    sample_sheet_file_id: i64,
) -> Reply<(WorkflowRunView, RnaSeqResult)> {
    let counts = workspace.project_file(project_id, counts_file_id).await?;
    let meta = workspace
        .project_file(project_id, sample_sheet_file_id)
        .await?;
    let params = serde_json::json!({
        "counts": counts.name,
        "sample_sheet": meta.name,
    })
    .to_string();
    let (run, _) = workspace
        .create_workflow_run(
            project_id,
            "rnaseq_deseq2",
            "PyDESeq2-0.5.4",
            params,
            3,
            "Fitting negative binomial model",
        )
        .await?;
    let root = paths.asset_root.clone();
    let cp = PathBuf::from(counts.path);
    let mp = PathBuf::from(meta.path);
    let outcome =
        tauri::async_runtime::spawn_blocking(move || rnaseq::run_pydeseq2(&root, &cp, &mp))
            .await
            .map_err(|_| Error::Invalid("RNA-seq worker stopped unexpectedly."))?;
    match outcome {
        Ok(res) => {
            let json = serde_json::to_string(&res).map_err(Error::from)?;
            let updated = workspace
                .finish_workflow_run(
                    run.id,
                    "completed",
                    3,
                    "Completed",
                    None,
                    Some(json),
                    vec![format!(
                        "Input genes: {}, prefiltered: {}, adjusted p < {}: {}",
                        res.input_genes,
                        res.genes_after_prefilter,
                        res.alpha,
                        res.adjusted_p_below_alpha
                    )],
                )
                .await?;
            Ok((updated, res))
        }
        Err(err) => {
            let _ = workspace
                .finish_workflow_run(
                    run.id,
                    "failed",
                    1,
                    "Failed",
                    Some(err.to_string()),
                    None,
                    vec![err.to_string()],
                )
                .await;
            Err(err.into())
        }
    }
}

#[tauri::command]
async fn simulate_pedigree(
    mode: String,
    mother_genotype: String,
    father_genotype: String,
) -> Reply<PedigreeSimulation> {
    Ok(genetics::simulate_pedigree(
        &mode,
        &mother_genotype,
        &father_genotype,
    )?)
}

#[tauri::command]
async fn run_population_stats(
    workspace: State<'_, Workspace>,
    project_id: i64,
    vcf_file_id: i64,
) -> Reply<(WorkflowRunView, PopulationAnalysisResult)> {
    let f = workspace.project_file(project_id, vcf_file_id).await?;
    let (run, _) = workspace
        .create_workflow_run(
            project_id,
            "population_hwe",
            env!("CARGO_PKG_VERSION"),
            serde_json::json!({ "vcf": f.name }).to_string(),
            1,
            "Computing allele frequencies and exact HWE",
        )
        .await?;
    let p = PathBuf::from(f.path);
    let outcome =
        tauri::async_runtime::spawn_blocking(move || genetics::analyze_vcf_population(&p))
            .await
            .map_err(|_| Error::Invalid("Population worker stopped unexpectedly."))?;
    match outcome {
        Ok(res) => {
            let json = serde_json::to_string(&res).map_err(Error::from)?;
            let updated = workspace
                .finish_workflow_run(
                    run.id,
                    "completed",
                    1,
                    "Completed",
                    None,
                    Some(json),
                    vec![format!(
                        "Analyzed {} biallelic loci across {} samples",
                        res.variants_analyzed, res.sample_count
                    )],
                )
                .await?;
            Ok((updated, res))
        }
        Err(err) => {
            let _ = workspace
                .finish_workflow_run(
                    run.id,
                    "failed",
                    0,
                    "Failed",
                    Some(err.to_string()),
                    None,
                    vec![err.to_string()],
                )
                .await;
            Err(err.into())
        }
    }
}

#[tauri::command]
async fn run_single_cell(
    workspace: State<'_, Workspace>,
    project_id: i64,
    matrix_file_id: i64,
    k_clusters: usize,
) -> Reply<(WorkflowRunView, SingleCellResult)> {
    let f = workspace.project_file(project_id, matrix_file_id).await?;
    let (run, _) = workspace
        .create_workflow_run(
            project_id,
            "single_cell_pca",
            env!("CARGO_PKG_VERSION"),
            serde_json::json!({ "matrix": f.name, "k": k_clusters }).to_string(),
            2,
            "Running CP10K normalization, PCA, and k-means",
        )
        .await?;
    let p = PathBuf::from(f.path);
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        single_cell::analyze_single_cell(&p, k_clusters)
    })
    .await
    .map_err(|_| Error::Invalid("Single-cell worker stopped unexpectedly."))?;
    match outcome {
        Ok(res) => {
            let json = serde_json::to_string(&res).map_err(Error::from)?;
            let updated = workspace
                .finish_workflow_run(
                    run.id,
                    "completed",
                    2,
                    "Completed",
                    None,
                    Some(json),
                    vec![format!(
                        "Clustered {} cells into {} clusters (silhouette={})",
                        res.retained_cells,
                        res.k_clusters,
                        res.silhouette_score
                            .map_or_else(|| "N/A".into(), |s| format!("{s:.3}"))
                    )],
                )
                .await?;
            Ok((updated, res))
        }
        Err(err) => {
            let _ = workspace
                .finish_workflow_run(
                    run.id,
                    "failed",
                    1,
                    "Failed",
                    Some(err.to_string()),
                    None,
                    vec![err.to_string()],
                )
                .await;
            Err(err.into())
        }
    }
}

#[tauri::command]
async fn inspect_pangenome_gfa(
    workspace: State<'_, Workspace>,
    project_id: i64,
    gfa_file_id: i64,
) -> Reply<(WorkflowRunView, PangenomeGraphResult)> {
    let f = workspace.project_file(project_id, gfa_file_id).await?;
    let (run, _) = workspace
        .create_workflow_run(
            project_id,
            "pangenome_gfa",
            env!("CARGO_PKG_VERSION"),
            serde_json::json!({ "gfa": f.name }).to_string(),
            1,
            "Building GFA variation graph layout",
        )
        .await?;
    let p = PathBuf::from(f.path);
    let outcome = tauri::async_runtime::spawn_blocking(move || pangenome::inspect_gfa(&p))
        .await
        .map_err(|_| Error::Invalid("Pangenome worker stopped unexpectedly."))?;
    match outcome {
        Ok(res) => {
            let json = serde_json::to_string(&res).map_err(Error::from)?;
            let updated = workspace
                .finish_workflow_run(
                    run.id,
                    "completed",
                    1,
                    "Completed",
                    None,
                    Some(json),
                    vec![format!(
                        "Segments: {}, Links: {}, Paths: {}, Bubble junctions: {}",
                        res.segment_count,
                        res.link_count,
                        res.path_count,
                        res.bubble_junction_count
                    )],
                )
                .await?;
            Ok((updated, res))
        }
        Err(err) => {
            let _ = workspace
                .finish_workflow_run(
                    run.id,
                    "failed",
                    0,
                    "Failed",
                    Some(err.to_string()),
                    None,
                    vec![err.to_string()],
                )
                .await;
            Err(err.into())
        }
    }
}

#[derive(Default)]
struct AssistantRequests(tokio::sync::Mutex<Option<tokio::sync::oneshot::Sender<()>>>);

#[tauri::command]
async fn assistant_models() -> Reply<Vec<Model>> {
    Ok(Ollama::local()?.models().await?)
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn assistant_ask(
    workspace: State<'_, Workspace>,
    requests: State<'_, AssistantRequests>,
    project_id: i64,
    run_id: Option<i64>,
    workflow_run_id: Option<i64>,
    save_history: Option<bool>,
    model: String,
    question: String,
) -> Reply<Answer> {
    let mut ctx = AssistantContext::default();
    if let Some(rid) = run_id {
        let rep = workspace.report(project_id, rid).await?;
        ctx.title = Some(format!("QC Run {rid}"));
        ctx.report = Some(rep);
    }
    if let Some(wrid) = workflow_run_id {
        let wf = workspace.workflow_run(project_id, wrid).await?;
        ctx.title = Some(format!("{} (Run {})", wf.workflow_kind, wrid));
        if let Some(raw) = wf.result_json {
            ctx.extra_metrics.push(ContextMetric {
                id: format!("wf-{wrid}"),
                title: format!("Workflow {} result", wf.workflow_kind),
                text: raw.chars().take(1800).collect(),
                keywords: vec![wf.workflow_kind.clone(), "workflow".into(), "result".into()],
            });
        }
    }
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
        answer = ollama.answer_with_context(&question, &model, &ctx, Some(workspace.db())) => answer,
        _ = receive => Err(Error::Cancelled),
    };
    requests.0.lock().await.take();
    let ans = answer?;
    if save_history.unwrap_or(false) {
        let _ = workspace
            .add_chat_message(
                project_id,
                run_id.or(workflow_run_id),
                "user",
                &question,
                "[]",
                &model,
                &ans.digest,
                &ans.status,
            )
            .await;
        let _ = workspace
            .add_chat_message(
                project_id,
                run_id.or(workflow_run_id),
                "assistant",
                &ans.answer,
                &serde_json::to_string(&ans.evidence).unwrap_or_else(|_| "[]".into()),
                &ans.model,
                &ans.digest,
                &ans.status,
            )
            .await;
    }
    Ok(ans)
}

#[tauri::command]
async fn assistant_cancel(requests: State<'_, AssistantRequests>) -> Reply<()> {
    let mut current = requests.0.lock().await;
    if let Some(sender) = current.take() {
        let _ = sender.send(());
        *current = Some(tokio::sync::oneshot::channel().0);
    }
    Ok(())
}

#[tauri::command]
async fn assistant_history(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<ChatMessage>> {
    Ok(workspace.chat_history(project_id).await?)
}

#[tauri::command]
async fn assistant_clear_history(workspace: State<'_, Workspace>, project_id: i64) -> Reply<()> {
    Ok(workspace.clear_chat_history(project_id).await?)
}

fn main() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let directory = app.path().app_local_data_dir()?;
            let workspace = tauri::async_runtime::block_on(Workspace::open(&directory))?;
            let asset_root = find_asset_root(app.handle());
            app.manage(workspace);
            app.manage(AppPaths { asset_root });
            app.manage(AssistantRequests::default());
            app.manage(VariantSources::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            projects,
            create_project,
            rename_project,
            delete_project,
            samples,
            create_sample,
            rename_sample,
            delete_sample,
            references,
            register_reference,
            project_files,
            import_genomic_file,
            provision_demo,
            workspace_info,
            backup_workspace,
            audit_events,
            datasets,
            import_fastq,
            runs,
            start_qc,
            cancel_qc,
            report,
            export_report,
            workflow_runs,
            workflow_run_detail,
            cancel_workflow,
            export_workflow_report,
            assistant_models,
            assistant_ask,
            assistant_cancel,
            assistant_history,
            assistant_clear_history,
            select_variants,
            variant_source,
            variant_page,
            export_variants,
            track_region,
            detect_external_tools,
            run_giab_benchmark,
            run_clinvar_annotation,
            validate_rnaseq,
            run_rnaseq,
            simulate_pedigree,
            run_population_stats,
            run_single_cell,
            inspect_pangenome_gfa
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("GenomePlus startup failed: {error}");
    }
}
