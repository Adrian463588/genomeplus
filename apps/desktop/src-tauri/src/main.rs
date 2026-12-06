#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use genomeplus_workbench::{
    Artifact, AuditEvent, BrapiImportSummary, BreedingOverview, BwaMem3AlignRequest,
    CachedMcpQueryResponse, ChatMessage, DatasetReleaseView, DeepVariantPreflightRequest,
    DomainEvent, Error, EvidenceSnapshot, GblupRequest, GraphEdge, GwasRequest,
    MultiQcReportPayload, NetworkExportPayload, OrthologGroupView, PbModelCard,
    PbSyntheticScenario, Project, ProjectFile, Reference, RegisterDatasetRequest, Run, Sample,
    TrimFastqResponse, WorkflowCheckpoint, WorkflowRunView, Workspace, WorkspaceInfo,
    annotation::{self, ClinVarAnnotationResult},
    assistant::{Answer, AssistantContext, ContextMetric, Model, Ollama},
    benchmark::{self, ExternalToolStatus, GiabBenchmarkResult},
    breeding::{self, TrialEnvironmentComparison, WcrCatalog},
    browser::{self, TrackRegionResult},
    cohort_query::{
        CohortPhenotypeFilter, CohortPhenotypeReport, CohortTrioGenotypeReport, PedigreeAuditReport,
    },
    comparative::{HmmerCapability, OrthofisherImportResult, OrthosnapRunResult},
    dag_workflow::{DagExecutionResult, DagSpec, DagValidationReport},
    dataset_hub::DatasetVerificationReport,
    deepvariant::{
        self, DeepVariantCapability, DeepVariantModelProfile, DeepVariantPreflightReport,
        GvcfBlockSummary,
    },
    genetics::{self, PedigreeSimulation, PopulationAnalysisResult},
    hgvs::{self, HgvsInspectResult},
    mcp_cache::McpStatusReport,
    network::NetworkGraphSummary,
    pangenome::{self, PangenomeGraphResult},
    pb::{
        self, CoffeeOriginCultivarSummary, CompatibilityResult, ModelCardResult,
        ParentComparisonResult, PedigreeTimelineResult, SandboxRequest, SandboxResult,
    },
    phylo::PhyloTreeInspection,
    quantgen::{
        CvMode, GblupCvResult, GenotypeSummary, GrmResult, GwasResult, LdSummaryResult, PcaResult,
        PedigreeAMatrixResult,
    },
    regulatory::RegulatoryEvalReport,
    report::{self, Format, Report},
    rnaseq::{self, RnaDesignValidation, RnaSeqResult},
    sc_sparse::{H5adRuntimeCapability, SparseScConfig, SparseSingleCellResult},
    seq_engine::{
        AlignmentPreset, AssemblyMetrics, BwaMem3Capability, KmerSummary, ReferenceIndexReport,
        SamAlignmentSummary, TrimMode,
    },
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
        "single_cell_mtx" => &["mtx", "gz"],
        "h5ad" => &["h5ad"],
        "newick" => &["nwk", "newick", "tree", "treefile"],
        "phyloxml" => &["xml", "phyloxml"],
        "hmmer_tblout" => &["tblout", "tbl", "txt"],
        "network_csv" => &["csv", "tsv"],
        "regulatory_tsv" => &["tsv", "csv", "txt"],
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

#[derive(Serialize)]
struct BreedingPanelOption {
    key: String,
    label: String,
    species: String,
    ploidy: i64,
    available: bool,
    description: String,
}

fn resolve_breeding_panel_path(asset_root: &Path, key: &str) -> Result<PathBuf, Error> {
    let rel = match key {
        "equus_diploid" => "data/breeding/dryad_equus_diploid_genotypes.csv",
        "rice_sanchez" => "data/breeding/rice_sanchez_genotypes_220x200.csv",
        "wheat_cimmyt" => "data/breeding/cimmyt_wheat_genotypes_120x400.csv",
        "fixture_diploid" => "fixtures/breeding/diploid_genotypes.csv",
        _ => {
            let candidate = PathBuf::from(key);
            if candidate.is_absolute()
                && candidate.is_file()
                && candidate.extension().and_then(|e| e.to_str()) == Some("csv")
            {
                return Ok(candidate);
            }
            return Err(Error::Invalid(
                "Unknown or inaccessible genotype panel key.",
            ));
        }
    };
    let path = asset_root.join(rel);
    if !path.is_file() {
        return Err(Error::Invalid(
            "Requested bundled genotype panel is missing on disk.",
        ));
    }
    Ok(path)
}

#[tauri::command]
async fn breeding_panels(paths: State<'_, AppPaths>) -> Reply<Vec<BreedingPanelOption>> {
    let defs = [
        (
            "fixture_diploid",
            "Diploid Reference Panel (12 x 6 + Phenotypes)",
            "Diploid Reference",
            2,
            "fixtures/breeding/diploid_genotypes.csv",
            "Checked-in multi-environment diploid benchmark for VanRaden GRM, GWAS & GBLUP LOEO.",
        ),
        (
            "equus_diploid",
            "Dryad Equus Diploid SNPs (36 x 250)",
            "Equus caballus",
            2,
            "data/breeding/dryad_equus_diploid_genotypes.csv",
            "Real CC0 diploid SNP dosages (Dryad doi:10.5061/dryad.b6d0r / Zenodo 4951007).",
        ),
        (
            "rice_sanchez",
            "Oryza sativa Rice Panel (220 x 200)",
            "Oryza sativa",
            2,
            "data/breeding/rice_sanchez_genotypes_220x200.csv",
            "Real CC0 diploid rice accessions (Zenodo 5842795 / Dryad 10.5061/dryad.4qrfj6qbs).",
        ),
        (
            "wheat_cimmyt",
            "CIMMYT Hexaploid Wheat (120 x 400)",
            "Triticum aestivum",
            6,
            "data/breeding/cimmyt_wheat_genotypes_120x400.csv",
            "Real hexaploid DArT panel (ploidy=6; blocks diploid-only VanRaden GRM by guard).",
        ),
    ];
    Ok(defs
        .into_iter()
        .map(|(k, lbl, sp, pl, rel, desc)| BreedingPanelOption {
            key: k.to_owned(),
            label: lbl.to_owned(),
            species: sp.to_owned(),
            ploidy: pl,
            available: paths.asset_root.join(rel).is_file(),
            description: desc.to_owned(),
        })
        .collect())
}

#[tauri::command]
async fn breeding_pick_genotype_csv(app: tauri::AppHandle) -> Reply<Option<String>> {
    let picked = pick_file(&app, "Choose dosage genotype CSV", "csv").await?;
    Ok(picked.map(|p| p.to_string_lossy().into_owned()))
}

#[tauri::command]
async fn breeding_overview(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<BreedingOverview> {
    Ok(workspace.breeding_overview(project_id).await?)
}

#[tauri::command]
async fn breeding_provision_demo(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
    project_id: i64,
) -> Reply<BreedingOverview> {
    Ok(workspace
        .provision_breeding_demo(project_id, &paths.asset_root)
        .await?)
}

#[tauri::command]
async fn breeding_import_csv(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
    kind: String,
    default_species: Option<String>,
) -> Reply<Option<usize>> {
    let label = match kind.as_str() {
        "germplasm" => "Choose germplasm accessions CSV",
        "phenotypes" => "Choose phenotype trial observations CSV",
        "pedigree" => "Choose pedigree edges CSV",
        _ => return Err(Error::Invalid("Unsupported breeding CSV kind.").into()),
    };
    let Some(path) = pick_file(&app, label, "csv").await? else {
        return Ok(None);
    };
    let count = match kind.as_str() {
        "germplasm" => workspace.import_germplasm_csv(project_id, &path).await?,
        "phenotypes" => {
            let sp = default_species.as_deref().unwrap_or("Mixed Species");
            workspace
                .import_phenotypes_csv(project_id, &path, sp)
                .await?
        }
        "pedigree" => workspace.import_pedigree_csv(project_id, &path).await?,
        _ => unreachable!(),
    };
    Ok(Some(count))
}

#[tauri::command]
async fn breeding_compare_environments(
    workspace: State<'_, Workspace>,
    project_id: i64,
    trait_name: String,
) -> Reply<TrialEnvironmentComparison> {
    Ok(workspace
        .compare_breeding_environments(project_id, &trait_name)
        .await?)
}

#[tauri::command]
async fn breeding_run_genotype_summary(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
    project_id: i64,
    panel_key: String,
    ploidy: i64,
) -> Reply<GenotypeSummary> {
    let path = resolve_breeding_panel_path(&paths.asset_root, &panel_key)?;
    Ok(workspace
        .run_genotype_summary(project_id, &path, ploidy)
        .await?)
}

#[tauri::command]
async fn breeding_run_grm(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
    project_id: i64,
    panel_key: String,
    ploidy: i64,
    maf_min: f64,
) -> Reply<GrmResult> {
    let path = resolve_breeding_panel_path(&paths.asset_root, &panel_key)?;
    Ok(workspace
        .run_breeding_grm(project_id, &path, ploidy, maf_min)
        .await?)
}

#[tauri::command]
async fn breeding_run_pca(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
    project_id: i64,
    panel_key: String,
    ploidy: i64,
    maf_min: f64,
    components: usize,
) -> Reply<PcaResult> {
    let path = resolve_breeding_panel_path(&paths.asset_root, &panel_key)?;
    Ok(workspace
        .run_breeding_pca(project_id, &path, ploidy, maf_min, components)
        .await?)
}

#[tauri::command]
async fn breeding_run_ld(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
    project_id: i64,
    panel_key: String,
    ploidy: i64,
    max_markers: usize,
    maf_min: f64,
) -> Reply<LdSummaryResult> {
    let path = resolve_breeding_panel_path(&paths.asset_root, &panel_key)?;
    Ok(workspace
        .run_breeding_ld(project_id, &path, ploidy, max_markers, maf_min)
        .await?)
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn breeding_run_gwas(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
    project_id: i64,
    panel_key: String,
    ploidy: i64,
    trait_name: String,
    env_filter: Option<String>,
    include_pcs: usize,
    maf_min: f64,
) -> Reply<GwasResult> {
    let path = resolve_breeding_panel_path(&paths.asset_root, &panel_key)?;
    Ok(workspace
        .run_breeding_gwas(
            project_id,
            GwasRequest {
                path,
                ploidy,
                trait_name,
                env_filter,
                include_pcs,
                maf_min,
            },
        )
        .await?)
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn breeding_run_gblup_cv(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
    project_id: i64,
    panel_key: String,
    ploidy: i64,
    trait_name: String,
    cv_mode: CvMode,
    k_folds: usize,
    lambda_ridge: f64,
    maf_min: f64,
) -> Reply<GblupCvResult> {
    let path = resolve_breeding_panel_path(&paths.asset_root, &panel_key)?;
    Ok(workspace
        .run_breeding_gblup(
            project_id,
            GblupRequest {
                path,
                ploidy,
                trait_name,
                cv_mode,
                k_folds,
                lambda_ridge,
                maf_min,
            },
        )
        .await?)
}

#[tauri::command]
async fn breeding_compute_pedigree_a(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<PedigreeAMatrixResult> {
    Ok(workspace.compute_project_pedigree_a(project_id).await?)
}

#[tauri::command]
async fn breeding_load_wcr_catalog(paths: State<'_, AppPaths>) -> Reply<Option<WcrCatalog>> {
    let wcr_path = paths
        .asset_root
        .join("data/breeding/wcr_coffee_catalog.json");
    if !wcr_path.is_file() {
        return Ok(None);
    }
    let cat = tauri::async_runtime::spawn_blocking(move || breeding::load_wcr_catalog(&wcr_path))
        .await
        .map_err(|_| Error::Invalid("WCR catalog reader stopped."))??;
    Ok(Some(cat))
}

#[tauri::command]
async fn breeding_import_brapi(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Option<BrapiImportSummary>> {
    let Some(source) = pick_file(&app, "Choose breeding bundle", "json").await? else {
        return Ok(None);
    };
    Ok(Some(
        workspace
            .import_project_brapi_file(project_id, &source)
            .await?,
    ))
}

#[tauri::command]
async fn breeding_export_brapi(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<bool> {
    let body = workspace.export_project_brapi(project_id).await?;
    save_text_via_dialog(
        &app,
        format!("genomeplus-breeding-project-{project_id}.brapi.json"),
        "BrAPI v2.1 JSON",
        "json",
        body,
    )
    .await
}

#[tauri::command]
async fn breeding_export_report(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
    title: String,
    summary_rows: Vec<(String, String)>,
    limitations: Vec<String>,
    format: Format,
) -> Reply<bool> {
    let project = workspace.project(project_id).await?;
    let refs: Vec<(&str, String)> = summary_rows
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect();
    let body =
        breeding::render_breeding_report(&project.name, &title, &refs, &limitations, format)?;
    let (ext, filter_name) = match format {
        Format::Html => ("html", "HTML Breeding Report"),
        Format::Json => ("json", "JSON Breeding Report"),
        Format::Csv => ("csv", "CSV Breeding Report"),
    };
    save_text_via_dialog(
        &app,
        format!("genomeplus-breeding-report-{project_id}.{ext}"),
        filter_name,
        ext,
        body,
    )
    .await
}

#[tauri::command]
async fn pb_check_compatibility(
    workspace: State<'_, Workspace>,
    project_id: i64,
    parent_a_code: String,
    parent_b_code: String,
) -> Reply<CompatibilityResult> {
    Ok(workspace
        .pb_check_compatibility(project_id, &parent_a_code, &parent_b_code)
        .await?)
}

#[tauri::command]
async fn pb_compare_parents(
    workspace: State<'_, Workspace>,
    project_id: i64,
    parent_a_code: String,
    parent_b_code: String,
) -> Reply<ParentComparisonResult> {
    Ok(workspace
        .pb_compare_parents(project_id, &parent_a_code, &parent_b_code)
        .await?)
}

#[tauri::command]
async fn pb_pedigree_timeline(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<PedigreeTimelineResult> {
    Ok(workspace.pb_pedigree_timeline(project_id).await?)
}

#[tauri::command]
async fn pb_run_synthetic_sandbox(
    workspace: State<'_, Workspace>,
    project_id: i64,
    request: SandboxRequest,
) -> Reply<SandboxResult> {
    Ok(workspace
        .pb_run_synthetic_sandbox(project_id, request)
        .await?)
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn pb_evaluate_model_card(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
    project_id: i64,
    panel_key: String,
    species: String,
    ploidy: i64,
    trait_name: String,
    cv_mode: CvMode,
    k_folds: usize,
    lambda_ridge: f64,
    maf_min: f64,
) -> Reply<ModelCardResult> {
    let path = resolve_breeding_panel_path(&paths.asset_root, &panel_key)?;
    Ok(workspace
        .pb_evaluate_model_card(
            project_id,
            &species,
            GblupRequest {
                path,
                ploidy,
                trait_name,
                cv_mode,
                k_folds,
                lambda_ridge,
                maf_min,
            },
        )
        .await?)
}

#[tauri::command]
async fn pb_coffee_origin_summary(
    paths: State<'_, AppPaths>,
) -> Reply<Option<CoffeeOriginCultivarSummary>> {
    let cqi = paths.asset_root.join("data/breeding/coffee_cqi_trials.csv");
    if !cqi.is_file() {
        return Ok(None);
    }
    let summary =
        tauri::async_runtime::spawn_blocking(move || pb::summarize_coffee_origin_vs_cultivar(&cqi))
            .await
            .map_err(|_| Error::Invalid("Coffee origin summary worker stopped."))??;
    Ok(Some(summary))
}

#[tauri::command]
async fn pb_domain_events(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<DomainEvent>> {
    Ok(workspace.list_domain_events(project_id, 60).await?)
}

#[tauri::command]
async fn pb_scenarios(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<PbSyntheticScenario>> {
    Ok(workspace.list_pb_scenarios(project_id).await?)
}

#[tauri::command]
async fn pb_model_cards(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<PbModelCard>> {
    Ok(workspace.list_pb_model_cards(project_id).await?)
}

#[tauri::command]
async fn dataset_hub_list(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<DatasetReleaseView>> {
    Ok(workspace.dataset_hub_list(project_id).await?)
}

#[tauri::command]
async fn dataset_hub_pick_manifest(app: tauri::AppHandle) -> Reply<Option<String>> {
    let picked = pick_file_filters(
        &app,
        "Choose genome manifest (.toml or .json)",
        &[("Dataset manifest", &["toml", "json"])],
    )
    .await?;
    Ok(picked.map(|p| p.to_string_lossy().into_owned()))
}

#[tauri::command]
async fn dataset_hub_pick_file(app: tauri::AppHandle) -> Reply<Option<String>> {
    let picked = pick_file_filters(
        &app,
        "Choose local dataset file",
        &[(
            "Genomic datasets",
            &[
                "fastq", "fq", "gz", "fasta", "fa", "vcf", "bcf", "bed", "gfa", "csv", "tsv",
                "mtx", "h5ad", "nwk", "xml", "json", "txt",
            ],
        )],
    )
    .await?;
    Ok(picked.map(|p| p.to_string_lossy().into_owned()))
}

#[tauri::command]
async fn dataset_hub_import_manifest(
    workspace: State<'_, Workspace>,
    project_id: i64,
    manifest_path: String,
    offline_cache_only: bool,
) -> Reply<DatasetReleaseView> {
    Ok(workspace
        .dataset_hub_import_manifest(
            project_id,
            std::path::Path::new(&manifest_path),
            offline_cache_only,
            None,
        )
        .await?)
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn dataset_hub_register_local(
    workspace: State<'_, Workspace>,
    project_id: i64,
    name: String,
    version: String,
    accession: String,
    source_uri: String,
    license: String,
    source_path: String,
    expected_sha256: Option<String>,
) -> Reply<DatasetReleaseView> {
    let req = RegisterDatasetRequest {
        name,
        version,
        accession,
        source_uri,
        license,
        source_paths: vec![PathBuf::from(source_path)],
        expected_sha256: expected_sha256.filter(|s| !s.trim().is_empty()),
    };
    Ok(workspace
        .dataset_hub_register_local(project_id, req, None)
        .await?)
}

#[tauri::command]
async fn dataset_hub_verify_release(
    workspace: State<'_, Workspace>,
    project_id: i64,
    release_id: i64,
) -> Reply<DatasetVerificationReport> {
    Ok(workspace
        .dataset_hub_verify_release(project_id, release_id)
        .await?)
}

#[tauri::command]
async fn dataset_hub_export_lock(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
    release_id: i64,
) -> Reply<bool> {
    let lock = workspace
        .dataset_hub_export_lock(project_id, release_id)
        .await?;
    let body = genomeplus_workbench::serde_json::to_string_pretty(&lock)
        .map_err(|e| Error::Invalid(Box::leak(e.to_string().into_boxed_str())))?;
    save_text_via_dialog(
        &app,
        format!("{}-{}.genome-lock.json", lock.name, lock.version),
        "GenomePlus Lockfile JSON",
        "json",
        body,
    )
    .await
}

#[tauri::command]
async fn dataset_hub_provision_demo(
    workspace: State<'_, Workspace>,
    paths: State<'_, AppPaths>,
    project_id: i64,
) -> Reply<DatasetReleaseView> {
    Ok(workspace
        .dataset_hub_provision_demo(project_id, &paths.asset_root)
        .await?)
}

#[tauri::command]
async fn seq_analyze_fasta(
    workspace: State<'_, Workspace>,
    project_id: i64,
    source_kind: String,
    source_id: i64,
    large_scaffold_threshold_bp: u64,
) -> Reply<AssemblyMetrics> {
    Ok(workspace
        .seq_analyze_fasta(
            project_id,
            &source_kind,
            source_id,
            large_scaffold_threshold_bp,
        )
        .await?)
}

#[tauri::command]
async fn seq_kmer_frequency(
    workspace: State<'_, Workspace>,
    project_id: i64,
    source_kind: String,
    source_id: i64,
    k: usize,
    canonical: bool,
    top_limit: usize,
) -> Reply<KmerSummary> {
    Ok(workspace
        .seq_kmer_frequency(project_id, &source_kind, source_id, k, canonical, top_limit)
        .await?)
}

#[tauri::command]
async fn seq_trim_fastq(
    workspace: State<'_, Workspace>,
    project_id: i64,
    source_kind: String,
    source_id: i64,
    min_phred: u8,
    min_length: usize,
    mode: TrimMode,
) -> Reply<TrimFastqResponse> {
    Ok(workspace
        .seq_trim_fastq(
            project_id,
            &source_kind,
            source_id,
            min_phred,
            min_length,
            mode,
        )
        .await?)
}

#[tauri::command]
async fn seq_inspect_reference_index(
    workspace: State<'_, Workspace>,
    project_id: i64,
    source_kind: String,
    source_id: i64,
) -> Reply<ReferenceIndexReport> {
    Ok(workspace
        .seq_inspect_reference_index(project_id, &source_kind, source_id)
        .await?)
}

#[tauri::command]
async fn seq_probe_bwa_mem3(workspace: State<'_, Workspace>) -> Reply<BwaMem3Capability> {
    Ok(workspace.seq_probe_bwa_mem3().await)
}

#[tauri::command]
async fn seq_summarize_sam(
    workspace: State<'_, Workspace>,
    project_id: i64,
    source_kind: String,
    source_id: i64,
) -> Reply<SamAlignmentSummary> {
    Ok(workspace
        .seq_summarize_sam(project_id, &source_kind, source_id)
        .await?)
}

#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn seq_run_bwa_mem3_align(
    workspace: State<'_, Workspace>,
    project_id: i64,
    reference_kind: String,
    reference_id: i64,
    reads_kind: String,
    reads_id: i64,
    preset: AlignmentPreset,
    threads: u8,
) -> Reply<SamAlignmentSummary> {
    Ok(workspace
        .seq_run_bwa_mem3_align(
            project_id,
            BwaMem3AlignRequest {
                reference_kind,
                reference_id,
                reads_kind,
                reads_id,
                preset,
                threads,
            },
        )
        .await?)
}

#[tauri::command]
async fn hgvs_inspect(
    workspace: State<'_, Workspace>,
    project_id: i64,
    expression: String,
    reference_id: Option<i64>,
    contig: Option<String>,
) -> Reply<HgvsInspectResult> {
    Ok(workspace
        .hgvs_inspect_and_normalize(project_id, expression, reference_id, contig)
        .await?)
}

#[tauri::command]
fn hgvs_from_vcf(
    accession_or_chrom: String,
    pos_1based: u64,
    ref_allele: String,
    alt_allele: String,
) -> Reply<String> {
    Ok(hgvs::vcf_allele_to_hgvs(
        &accession_or_chrom,
        pos_1based,
        &ref_allele,
        &alt_allele,
    )?)
}

#[tauri::command]
async fn variant_probe_deepvariant() -> Reply<DeepVariantCapability> {
    Ok(tokio::task::spawn_blocking(deepvariant::detect_deepvariant)
        .await
        .map_err(|_| Error::Invalid("DeepVariant probe interrupted."))?)
}

#[tauri::command]
fn variant_list_deepvariant_models() -> Vec<DeepVariantModelProfile> {
    deepvariant::list_deepvariant_models()
}

#[tauri::command]
async fn variant_validate_deepvariant_preflight(
    workspace: State<'_, Workspace>,
    project_id: i64,
    bam_file_id: i64,
    reference_id: i64,
    model_type: String,
    organism: String,
    custom_checkpoint: Option<String>,
) -> Reply<DeepVariantPreflightReport> {
    Ok(workspace
        .variant_validate_deepvariant_preflight(
            project_id,
            DeepVariantPreflightRequest {
                bam_file_id,
                reference_id,
                model_type,
                organism,
                custom_checkpoint,
            },
        )
        .await?)
}

#[tauri::command]
async fn variant_inspect_gvcf(
    workspace: State<'_, Workspace>,
    project_id: i64,
    file_id: i64,
) -> Reply<GvcfBlockSummary> {
    Ok(workspace.variant_inspect_gvcf(project_id, file_id).await?)
}

#[tauri::command]
async fn cohort_query_phenotypes(
    workspace: State<'_, Workspace>,
    project_id: i64,
    filter: CohortPhenotypeFilter,
) -> Reply<CohortPhenotypeReport> {
    Ok(workspace
        .cohort_query_phenotypes(project_id, filter)
        .await?)
}

#[tauri::command]
async fn cohort_audit_pedigree(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<PedigreeAuditReport> {
    Ok(workspace.cohort_audit_pedigree(project_id).await?)
}

#[tauri::command]
async fn cohort_query_trio_genotypes(
    workspace: State<'_, Workspace>,
    project_id: i64,
    vcf_file_id: i64,
    filter_chrom: Option<String>,
    max_rows: usize,
) -> Reply<CohortTrioGenotypeReport> {
    Ok(workspace
        .cohort_query_trio_genotypes(project_id, vcf_file_id, filter_chrom, max_rows)
        .await?)
}

#[tauri::command]
async fn sc_probe_h5ad_runtime(workspace: State<'_, Workspace>) -> Reply<H5adRuntimeCapability> {
    Ok(workspace.sc_probe_h5ad_runtime().await)
}

#[tauri::command]
async fn sc_run_sparse_pipeline(
    workspace: State<'_, Workspace>,
    project_id: i64,
    matrix_file_id: i64,
    barcodes_file_id: Option<i64>,
    features_file_id: Option<i64>,
    config: SparseScConfig,
) -> Reply<SparseSingleCellResult> {
    Ok(workspace
        .sc_run_sparse_pipeline(
            project_id,
            matrix_file_id,
            barcodes_file_id,
            features_file_id,
            config,
        )
        .await?)
}

#[tauri::command]
async fn comparative_probe_hmmer(workspace: State<'_, Workspace>) -> Reply<HmmerCapability> {
    Ok(workspace.comparative_probe_hmmer().await)
}

#[tauri::command]
async fn comparative_list_groups(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<OrthologGroupView>> {
    Ok(workspace.comparative_list_groups(project_id).await?)
}

#[tauri::command]
async fn comparative_run_orthosnap(
    workspace: State<'_, Workspace>,
    project_id: i64,
    tree_file_id: i64,
    fasta_file_id: i64,
    delimiter: String,
    min_occupancy: usize,
    support_threshold: f64,
) -> Reply<OrthosnapRunResult> {
    Ok(workspace
        .comparative_run_orthosnap(
            project_id,
            tree_file_id,
            fasta_file_id,
            delimiter,
            min_occupancy,
            support_threshold,
        )
        .await?)
}

#[tauri::command]
async fn comparative_import_hmmer_hits(
    workspace: State<'_, Workspace>,
    project_id: i64,
    tblout_file_id: i64,
    fasta_file_id: i64,
    max_evalue: f64,
    min_bitscore: f64,
) -> Reply<OrthofisherImportResult> {
    Ok(workspace
        .comparative_import_hmmer_hits(
            project_id,
            tblout_file_id,
            fasta_file_id,
            max_evalue,
            min_bitscore,
        )
        .await?)
}

#[tauri::command]
async fn evo_inspect_tree(
    workspace: State<'_, Workspace>,
    project_id: i64,
    tree_file_id: i64,
) -> Reply<PhyloTreeInspection> {
    Ok(workspace.evo_inspect_tree(project_id, tree_file_id).await?)
}

#[tauri::command]
async fn evo_build_network(
    workspace: State<'_, Workspace>,
    project_id: i64,
    network_file_id: i64,
    max_distance: f64,
    graph_name: String,
) -> Reply<NetworkGraphSummary> {
    Ok(workspace
        .evo_build_network(project_id, network_file_id, max_distance, graph_name)
        .await?)
}

#[tauri::command]
async fn evo_list_graph_edges(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<GraphEdge>> {
    Ok(workspace.evo_list_graph_edges(project_id).await?)
}

#[tauri::command]
async fn evo_export_network(
    workspace: State<'_, Workspace>,
    project_id: i64,
    format: String,
) -> Reply<NetworkExportPayload> {
    Ok(workspace.evo_export_network(project_id, format).await?)
}

#[tauri::command]
async fn sci_eval_regulatory(
    workspace: State<'_, Workspace>,
    project_id: i64,
    file_id: i64,
    seed: u64,
) -> Reply<RegulatoryEvalReport> {
    Ok(workspace
        .sci_eval_regulatory(project_id, file_id, seed)
        .await?)
}

#[tauri::command]
async fn sci_mcp_status(workspace: State<'_, Workspace>) -> Reply<McpStatusReport> {
    Ok(workspace.sci_mcp_status().await)
}

#[tauri::command]
async fn sci_mcp_store_snapshot(
    workspace: State<'_, Workspace>,
    project_id: i64,
    source: String,
    query_key: String,
    raw_content_json: String,
    license: String,
) -> Reply<EvidenceSnapshot> {
    Ok(workspace
        .sci_mcp_store_snapshot(project_id, source, query_key, raw_content_json, license)
        .await?)
}

#[tauri::command]
async fn sci_mcp_list_snapshots(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<EvidenceSnapshot>> {
    Ok(workspace.sci_mcp_list_snapshots(project_id).await?)
}

#[tauri::command]
async fn sci_mcp_query_cached(
    workspace: State<'_, Workspace>,
    project_id: i64,
    query_key: String,
    allow_network_egress: bool,
    target_host: Option<String>,
) -> Reply<CachedMcpQueryResponse> {
    Ok(workspace
        .sci_mcp_query_cached(project_id, query_key, allow_network_egress, target_host)
        .await?)
}

#[tauri::command]
async fn dag_validate_spec(
    workspace: State<'_, Workspace>,
    spec: DagSpec,
) -> Reply<DagValidationReport> {
    Ok(workspace.dag_validate_spec(spec)?)
}

#[tauri::command]
async fn dag_execute_or_resume(
    app: tauri::AppHandle,
    workspace: State<'_, Workspace>,
    project_id: i64,
    spec: DagSpec,
) -> Reply<DagExecutionResult> {
    Ok(workspace
        .dag_execute_with_assets(project_id, spec, Some(find_asset_root(&app)))
        .await?)
}

#[tauri::command]
fn dag_active_run(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Option<genomeplus_workbench::DagActiveRun> {
    workspace.dag_active_run(project_id)
}

#[tauri::command]
fn dag_cancel_run(workspace: State<'_, Workspace>, project_id: i64, attempt_id: u32) -> bool {
    workspace.dag_cancel_run(project_id, attempt_id)
}

#[tauri::command]
async fn dag_list_checkpoints(
    workspace: State<'_, Workspace>,
    project_id: i64,
) -> Reply<Vec<WorkflowCheckpoint>> {
    Ok(workspace.dag_list_checkpoints(project_id).await?)
}

#[tauri::command]
async fn dag_export_multiqc_report(
    workspace: State<'_, Workspace>,
    project_id: i64,
    format: String,
) -> Reply<MultiQcReportPayload> {
    Ok(workspace
        .dag_export_multiqc_report(project_id, format)
        .await?)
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
            inspect_pangenome_gfa,
            breeding_panels,
            breeding_pick_genotype_csv,
            breeding_overview,
            breeding_provision_demo,
            breeding_import_csv,
            breeding_compare_environments,
            breeding_run_genotype_summary,
            breeding_run_grm,
            breeding_run_pca,
            breeding_run_ld,
            breeding_run_gwas,
            breeding_run_gblup_cv,
            breeding_compute_pedigree_a,
            breeding_load_wcr_catalog,
            breeding_import_brapi,
            breeding_export_brapi,
            breeding_export_report,
            pb_check_compatibility,
            pb_compare_parents,
            pb_pedigree_timeline,
            pb_run_synthetic_sandbox,
            pb_evaluate_model_card,
            pb_coffee_origin_summary,
            pb_domain_events,
            pb_scenarios,
            pb_model_cards,
            dataset_hub_list,
            dataset_hub_pick_manifest,
            dataset_hub_pick_file,
            dataset_hub_import_manifest,
            dataset_hub_register_local,
            dataset_hub_verify_release,
            dataset_hub_export_lock,
            dataset_hub_provision_demo,
            seq_analyze_fasta,
            seq_kmer_frequency,
            seq_trim_fastq,
            seq_inspect_reference_index,
            seq_probe_bwa_mem3,
            seq_summarize_sam,
            seq_run_bwa_mem3_align,
            hgvs_inspect,
            hgvs_from_vcf,
            variant_probe_deepvariant,
            variant_list_deepvariant_models,
            variant_validate_deepvariant_preflight,
            variant_inspect_gvcf,
            cohort_query_phenotypes,
            cohort_audit_pedigree,
            cohort_query_trio_genotypes,
            sc_probe_h5ad_runtime,
            sc_run_sparse_pipeline,
            comparative_probe_hmmer,
            comparative_list_groups,
            comparative_run_orthosnap,
            comparative_import_hmmer_hits,
            evo_inspect_tree,
            evo_build_network,
            evo_list_graph_edges,
            evo_export_network,
            sci_eval_regulatory,
            sci_mcp_status,
            sci_mcp_store_snapshot,
            sci_mcp_list_snapshots,
            sci_mcp_query_cached,
            dag_validate_spec,
            dag_execute_or_resume,
            dag_active_run,
            dag_cancel_run,
            dag_list_checkpoints,
            dag_export_multiqc_report
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("GenomePlus startup failed: {error}");
    }
}
