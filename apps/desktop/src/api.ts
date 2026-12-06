import { invoke, isTauri } from '@tauri-apps/api/core';

export type Project = { id: number; name: string; created_at: number };
export type Sample = {
  id: number;
  project_id: number;
  label: string;
  organism: string;
  notes: string;
  created_at: number;
};
export type Reference = {
  id: number;
  project_id: number;
  assembly: string;
  accession: string;
  name: string;
  path: string;
  index_path: string | null;
  sha256: string;
  bytes: number;
  contig_manifest_json: string;
  created_at: number;
};
export type ProjectFile = {
  id: number;
  project_id: number;
  sample_id: number | null;
  kind: string;
  name: string;
  path: string;
  index_path: string | null;
  sha256: string;
  bytes: number;
  reference_id: number | null;
  assembly_declared: string | null;
  metadata_json: string;
  created_at: number;
};
export type Dataset = { id: number; name: string; bytes: number; sha256: string };
export type Run = {
  id: number;
  artifact_id: number;
  state: 'queued' | 'running' | 'completed' | 'failed' | 'cancelled' | 'interrupted';
  created_at: number;
  finished_at: number | null;
  error: string | null;
};
export type WorkflowRun = {
  id: number;
  project_id: number;
  workflow_kind: string;
  workflow_version: string;
  state: 'queued' | 'running' | 'completed' | 'failed' | 'cancelled' | 'interrupted';
  params_json: string;
  progress_current: number;
  progress_total: number;
  stage_label: string;
  created_at: number;
  finished_at: number | null;
  error: string | null;
  result_json: string | null;
  logs_json: string;
};
export type Report = {
  run_id: number;
  method: string;
  software_version: string;
  finished_at_unix: number;
  input: { name: string; sha256: string; bytes: number };
  limitations: string[];
  metrics: {
    reads: number;
    bases: number;
    canonical_bases: number;
    gc_fraction: number | null;
    ambiguous_bases: number;
    n_bases: number;
    mean_phred: number;
    per_position_mean_phred: number[];
    per_position_observations: number[];
    read_lengths: Record<string, number>;
  };
};
export type Format = 'json' | 'csv' | 'html';
export type Model = {
  name: string;
  digest: string;
  size: number;
  details: { format: string; parameter_size?: string; quantization_level?: string };
};
export type EvidenceItem = { id: string; title: string; text: string; source: string | null };
export type Answer = {
  status: 'supported' | 'partial' | 'insufficient';
  answer: string;
  evidence: EvidenceItem[];
  limitations: string[];
  follow_up: string[];
  model: string;
  digest: string;
  latency_ms: number;
};
export type ChatMessage = {
  id: number;
  project_id: number;
  run_id: number | null;
  role: string;
  content: string;
  evidence_json: string;
  model: string;
  digest: string;
  status: string;
  created_at: number;
};
export type VariantSource = { name: string };
export type VariantRow = {
  chromosome: string;
  position: number;
  id: string;
  reference: string;
  alternate: string;
  quality: number | null;
  filter: string;
  info_summary: string;
  is_multiallelic: boolean;
  ref_match: boolean | null;
  expected_ref: string | null;
  genotype: (string | null)[];
};
export type VariantPage = {
  region: string;
  reference: string | null;
  sample_names: string[];
  next_offset: number | null;
  rows: VariantRow[];
};
export type TrackRegionResult = {
  region: string;
  contig: string;
  start_1based: number;
  end_1based: number;
  bed_start_0based: number;
  bed_end_0based: number;
  reference_track: {
    contig_length: number;
    bases: string | null;
    binned_gc: { start_1based: number; end_1based: number; gc_fraction: number | null }[];
  } | null;
  bam_track: {
    mean_depth: number;
    max_depth: number;
    bases_covered_ge_10x_fraction: number;
    qualifying_reads: number;
    filtered_reads: number;
    filter_flag_mask: string;
    bins: { start_1based: number; end_1based: number; mean_depth: number; max_depth: number }[];
    sampled_reads: { qname: string; start_1based: number; end_1based: number; mapq: number; reverse: boolean }[];
  } | null;
  bed_track: {
    intervals: {
      chromosome: string;
      start_0based: number;
      end_0based: number;
      start_1based: number;
      end_1based: number;
      label: string | null;
    }[];
    covered_bases_in_window: number;
  } | null;
  vcf_track: VariantRow[] | null;
};
export type ExternalToolStatus = {
  wsl_available: boolean;
  samtools: string | null;
  bcftools: string | null;
  minimap2: string | null;
  pydeseq2: string | null;
  r_deseq2: string | null;
};
export type StratifiedMetrics = {
  tp: number;
  fp: number;
  fn_count: number;
  precision: number | null;
  recall: number | null;
  f1: number | null;
};
export type GiabBenchmarkResult = {
  region: string;
  assembly: string;
  method: string;
  confident_bases: number;
  snv: StratifiedMetrics;
  indel: StratifiedMetrics;
  calls_total_in_region: number;
  truth_total_in_region: number;
  excluded_complex_records: number;
  input_sha256: Record<string, string>;
  limitations: string[];
};
export type ClinVarAnnotationResult = {
  source: string;
  snapshot_date: string;
  snapshot_sha256: string;
  calls_sha256: string;
  method: string;
  total_calls: number;
  annotated_calls: number;
  conflict_calls: number;
  predictions_available: boolean;
  research_use_only: boolean;
  limitations: string[];
  records: {
    chromosome: string;
    position: number;
    reference: string;
    alternate: string;
    evidence: {
      variation_id: string;
      submitted_significance: string | null;
      review_status: string | null;
      conditions: string | null;
      conflict_details: string | null;
      has_conflict: boolean;
    }[];
    predictions: {
      target: string;
      model_version: string;
      scale: string;
      assembly: string;
      license: string;
      score: string;
      disclaimer: string;
    }[];
    missing_notice: string | null;
  }[];
};
export type RnaDesignValidation = {
  valid: boolean;
  total_genes: number;
  prefiltered_genes: number;
  samples: { sample: string; condition: string; layout: string }[];
  condition_counts: Record<string, number>;
  design_formula: string;
  counts_sha256: string;
  metadata_sha256: string;
};
export type RnaSeqResult = {
  engine: string;
  engine_version: string;
  design: string;
  contrast: string[];
  alpha: number;
  samples: Record<string, number>;
  input_genes: number;
  genes_after_prefilter: number;
  adjusted_p_values: number;
  adjusted_p_below_alpha: number;
  pca_variance_ratio: number[];
  visualization_transform: string;
  input_sha256: Record<string, string>;
  pca_points: { sample: string; pc1: number; pc2: number; condition: string; layout: string }[];
  heatmap_samples: string[];
  heatmap_rows: { gene_id: string; values: number[] }[];
  volcano_points: { gene_id: string; base_mean: number; log2_fold_change: number; pvalue: number | null; padj: number | null }[];
  top_genes: { gene_id: string; base_mean: number; log2_fold_change: number; pvalue: number | null; padj: number | null }[];
  r_deseq2_status: string;
  limitations: string[];
};
export type PedigreeSimulation = {
  mode: string;
  mother_genotype: string;
  father_genotype: string;
  outcomes: { genotype: string; sex: string; phenotype: string; probability: number }[];
  affected_probability: number;
  carrier_probability: number;
  unaffected_probability: number;
  assumptions: string[];
  disclaimer: string;
};
export type PopulationAnalysisResult = {
  input_sha256: string;
  sample_count: number;
  variants_analyzed: number;
  variants_skipped_multiallelic: number;
  loci: {
    chromosome: string;
    position: number;
    id: string;
    reference: string;
    alternate: string;
    n_called: number;
    n_missing: number;
    missing_rate: number;
    n_aa: number;
    n_ab: number;
    n_bb: number;
    ac_ref: number;
    ac_alt: number;
    an: number;
    af: number | null;
    maf: number | null;
    ho: number | null;
    he: number | null;
    chi_square: number | null;
    hwe_exact_p: number | null;
  }[];
  assumptions: string[];
};
export type SingleCellResult = {
  input_sha256: string;
  total_cells: number;
  retained_cells: number;
  total_genes: number;
  hvg_count: number;
  k_clusters: number;
  silhouette_score: number | null;
  explained_variance_ratio: [number, number];
  cells: {
    cell_id: string;
    pc1: number;
    pc2: number;
    cluster: number;
    total_counts: number;
    genes_detected: number;
    mito_pct: number;
  }[];
  clusters: {
    cluster: number;
    cell_count: number;
    mean_counts: number;
    mean_genes: number;
    top_markers: string[];
  }[];
  method: string;
  limitations: string[];
};
export type PangenomeGraphResult = {
  input_sha256: string;
  version: string | null;
  segment_count: number;
  total_bases: number;
  link_count: number;
  path_count: number;
  bubble_junction_count: number;
  has_cycles: boolean;
  segments: {
    id: string;
    length: number;
    sequence_preview: string;
    in_degree: number;
    out_degree: number;
    is_bubble_junction: boolean;
    layer: number;
    lane: number;
  }[];
  links: { from_id: string; from_orient: string; to_id: string; to_orient: string; overlap: string }[];
  paths: { name: string; segments: string[]; total_bases: number }[];
  limitations: string[];
};
export type WorkspaceInfo = {
  root: string;
  sqlite_version: string;
  database_bytes: number;
  fts5_enabled: boolean;
  encryption_status: string;
  audit_event_count: number;
};
export type AuditEvent = {
  id: number;
  project_id: number | null;
  event_type: string;
  occurred_at: number;
  details_redacted: string;
};

export const desktop = isTauri();

export const api = {
  projects: () => invoke<Project[]>('projects'),
  create: (name: string) => invoke<Project>('create_project', { name }),
  rename: (projectId: number, name: string) => invoke<Project>('rename_project', { projectId, name }),
  deleteProject: (projectId: number) => invoke<void>('delete_project', { projectId }),
  provisionDemo: () => invoke<Project>('provision_demo'),
  samples: (projectId: number) => invoke<Sample[]>('samples', { projectId }),
  createSample: (projectId: number, label: string, organism: string, notes: string) =>
    invoke<Sample>('create_sample', { projectId, label, organism, notes }),
  renameSample: (projectId: number, sampleId: number, label: string, organism: string, notes: string) =>
    invoke<Sample>('rename_sample', { projectId, sampleId, label, organism, notes }),
  deleteSample: (projectId: number, sampleId: number) => invoke<void>('delete_sample', { projectId, sampleId }),
  references: (projectId: number) => invoke<Reference[]>('references', { projectId }),
  registerReference: (projectId: number, assembly: string, accession: string, withIndex: boolean) =>
    invoke<Reference | null>('register_reference', { projectId, assembly, accession, withIndex }),
  projectFiles: (projectId: number) => invoke<ProjectFile[]>('project_files', { projectId }),
  importGenomicFile: (
    projectId: number,
    kind: string,
    sampleId: number | null,
    referenceId: number | null,
    withIndex: boolean,
  ) => invoke<ProjectFile | null>('import_genomic_file', { projectId, kind, sampleId, referenceId, withIndex }),
  datasets: (projectId: number) => invoke<Dataset[]>('datasets', { projectId }),
  import: (projectId: number) => invoke<Dataset | null>('import_fastq', { projectId }),
  runs: (projectId: number) => invoke<Run[]>('runs', { projectId }),
  start: (projectId: number, artifactId: number) => invoke<Run>('start_qc', { projectId, artifactId }),
  cancel: (projectId: number, runId: number) => invoke<void>('cancel_qc', { projectId, runId }),
  report: (projectId: number, runId: number) => invoke<Report>('report', { projectId, runId }),
  export: (projectId: number, runId: number, format: Format) =>
    invoke<boolean>('export_report', { projectId, runId, format }),
  workflowRuns: (projectId: number) => invoke<WorkflowRun[]>('workflow_runs', { projectId }),
  workflowRunDetail: (projectId: number, runId: number) =>
    invoke<WorkflowRun>('workflow_run_detail', { projectId, runId }),
  cancelWorkflow: (projectId: number, runId: number) => invoke<void>('cancel_workflow', { projectId, runId }),
  exportWorkflowReport: (projectId: number, runId: number, format: Format) =>
    invoke<boolean>('export_workflow_report', { projectId, runId, format }),
  models: () => invoke<Model[]>('assistant_models'),
  ask: (
    projectId: number,
    runId: number | null,
    model: string,
    question: string,
    workflowRunId?: number | null,
    saveHistory?: boolean,
  ) =>
    invoke<Answer>('assistant_ask', {
      projectId,
      runId,
      workflowRunId: workflowRunId ?? null,
      saveHistory: saveHistory ?? false,
      model,
      question,
    }),
  cancelAssistant: () => invoke<void>('assistant_cancel'),
  assistantHistory: (projectId: number) => invoke<ChatMessage[]>('assistant_history', { projectId }),
  clearAssistantHistory: (projectId: number) => invoke<void>('assistant_clear_history', { projectId }),
  selectVariants: (projectId: number) => invoke<VariantSource | null>('select_variants', { projectId }),
  variantSource: (projectId: number) => invoke<VariantSource | null>('variant_source', { projectId }),
  variants: (
    projectId: number,
    region: string,
    offset: number,
    passOnly: boolean,
    opts?: {
      vcfFileId?: number | null;
      minQual?: number | null;
      genotypeFilter?: string | null;
      searchText?: string | null;
      referenceId?: number | null;
    },
  ) =>
    invoke<VariantPage>('variant_page', {
      projectId,
      region,
      offset,
      passOnly,
      vcfFileId: opts?.vcfFileId ?? null,
      minQual: opts?.minQual ?? null,
      genotypeFilter: opts?.genotypeFilter ?? null,
      searchText: opts?.searchText ?? null,
      referenceId: opts?.referenceId ?? null,
    }),
  exportVariants: (
    projectId: number,
    region: string,
    passOnly: boolean,
    format: Format,
    opts?: {
      vcfFileId?: number | null;
      minQual?: number | null;
      genotypeFilter?: string | null;
      searchText?: string | null;
      referenceId?: number | null;
    },
  ) =>
    invoke<boolean>('export_variants', {
      projectId,
      region,
      passOnly,
      vcfFileId: opts?.vcfFileId ?? null,
      minQual: opts?.minQual ?? null,
      genotypeFilter: opts?.genotypeFilter ?? null,
      searchText: opts?.searchText ?? null,
      referenceId: opts?.referenceId ?? null,
      format,
    }),
  trackRegion: (
    projectId: number,
    region: string,
    tracks: {
      referenceId?: number | null;
      bamFileId?: number | null;
      bedFileId?: number | null;
      vcfFileId?: number | null;
    },
  ) =>
    invoke<TrackRegionResult>('track_region', {
      projectId,
      region,
      referenceId: tracks.referenceId ?? null,
      bamFileId: tracks.bamFileId ?? null,
      bedFileId: tracks.bedFileId ?? null,
      vcfFileId: tracks.vcfFileId ?? null,
    }),
  detectExternalTools: () => invoke<ExternalToolStatus>('detect_external_tools'),
  runGiabBenchmark: (
    projectId: number,
    callsFileId: number,
    truthFileId: number,
    bedFileId: number,
    region: string,
    assembly: string,
  ) =>
    invoke<[WorkflowRun, GiabBenchmarkResult]>('run_giab_benchmark', {
      projectId,
      callsFileId,
      truthFileId,
      bedFileId,
      region,
      assembly,
    }),
  runClinvarAnnotation: (
    projectId: number,
    callsFileId: number,
    clinvarFileId: number,
    predictionFileId: number | null,
  ) =>
    invoke<[WorkflowRun, ClinVarAnnotationResult]>('run_clinvar_annotation', {
      projectId,
      callsFileId,
      clinvarFileId,
      predictionFileId,
    }),
  validateRnaseq: (projectId: number, countsFileId: number, sampleSheetFileId: number) =>
    invoke<RnaDesignValidation>('validate_rnaseq', { projectId, countsFileId, sampleSheetFileId }),
  runRnaseq: (projectId: number, countsFileId: number, sampleSheetFileId: number) =>
    invoke<[WorkflowRun, RnaSeqResult]>('run_rnaseq', { projectId, countsFileId, sampleSheetFileId }),
  simulatePedigree: (mode: string, motherGenotype: string, fatherGenotype: string) =>
    invoke<PedigreeSimulation>('simulate_pedigree', { mode, motherGenotype, fatherGenotype }),
  runPopulationStats: (projectId: number, vcfFileId: number) =>
    invoke<[WorkflowRun, PopulationAnalysisResult]>('run_population_stats', { projectId, vcfFileId }),
  runSingleCell: (projectId: number, matrixFileId: number, kClusters: number) =>
    invoke<[WorkflowRun, SingleCellResult]>('run_single_cell', { projectId, matrixFileId, kClusters }),
  inspectPangenomeGfa: (projectId: number, gfaFileId: number) =>
    invoke<[WorkflowRun, PangenomeGraphResult]>('inspect_pangenome_gfa', { projectId, gfaFileId }),
  workspaceInfo: () => invoke<WorkspaceInfo>('workspace_info'),
  backupWorkspace: () => invoke<number | null>('backup_workspace'),
  auditEvents: () => invoke<AuditEvent[]>('audit_events'),

  // Computational Genomics & Precision Breeding (GP-RFC-013)
  breedingPanels: () => invoke<BreedingPanelOption[]>('breeding_panels'),
  breedingPickGenotypeCsv: () => invoke<string | null>('breeding_pick_genotype_csv'),
  breedingOverview: (projectId: number) => invoke<BreedingOverview>('breeding_overview', { projectId }),
  breedingProvisionDemo: (projectId: number) => invoke<BreedingOverview>('breeding_provision_demo', { projectId }),
  breedingImportCsv: (projectId: number, kind: 'germplasm' | 'phenotypes' | 'pedigree', defaultSpecies?: string) =>
    invoke<number | null>('breeding_import_csv', { projectId, kind, defaultSpecies: defaultSpecies ?? null }),
  breedingCompareEnvironments: (projectId: number, traitName: string) =>
    invoke<TrialEnvironmentComparison>('breeding_compare_environments', { projectId, traitName }),
  breedingRunGenotypeSummary: (projectId: number, panelKey: string, ploidy: number) =>
    invoke<GenotypeSummary>('breeding_run_genotype_summary', { projectId, panelKey, ploidy }),
  breedingRunGrm: (projectId: number, panelKey: string, ploidy: number, mafMin: number) =>
    invoke<GrmResult>('breeding_run_grm', { projectId, panelKey, ploidy, mafMin }),
  breedingRunPca: (projectId: number, panelKey: string, ploidy: number, mafMin: number, components: number) =>
    invoke<PcaResult>('breeding_run_pca', { projectId, panelKey, ploidy, mafMin, components }),
  breedingRunLd: (projectId: number, panelKey: string, ploidy: number, maxMarkers: number, mafMin: number) =>
    invoke<LdSummaryResult>('breeding_run_ld', { projectId, panelKey, ploidy, maxMarkers, mafMin }),
  breedingRunGwas: (
    projectId: number,
    panelKey: string,
    ploidy: number,
    traitName: string,
    envFilter: string | null,
    includePcs: number,
    mafMin: number,
  ) =>
    invoke<GwasResult>('breeding_run_gwas', {
      projectId,
      panelKey,
      ploidy,
      traitName,
      envFilter,
      includePcs,
      mafMin,
    }),
  breedingRunGblupCv: (
    projectId: number,
    panelKey: string,
    ploidy: number,
    traitName: string,
    cvMode: 'grouped_k_fold' | 'leave_one_environment_out',
    kFolds: number,
    lambdaRidge: number,
    mafMin: number,
  ) =>
    invoke<GblupCvResult>('breeding_run_gblup_cv', {
      projectId,
      panelKey,
      ploidy,
      traitName,
      cvMode,
      kFolds,
      lambdaRidge,
      mafMin,
    }),
  breedingComputePedigreeA: (projectId: number) =>
    invoke<PedigreeAMatrixResult>('breeding_compute_pedigree_a', { projectId }),
  breedingLoadWcrCatalog: () => invoke<WcrCatalog | null>('breeding_load_wcr_catalog'),
  breedingImportBrapi: (projectId: number) =>
    invoke<{ accessions: number; trials: number; observations: number } | null>('breeding_import_brapi', { projectId }),
  breedingExportBrapi: (projectId: number) => invoke<boolean>('breeding_export_brapi', { projectId }),
  breedingExportReport: (
    projectId: number,
    title: string,
    summaryRows: [string, string][],
    limitations: string[],
    format: Format,
  ) =>
    invoke<boolean>('breeding_export_report', {
      projectId,
      title,
      summaryRows,
      limitations,
      format,
    }),
  pbCheckCompatibility: (projectId: number, parentACode: string, parentBCode: string) =>
    invoke<CompatibilityResult>('pb_check_compatibility', { projectId, parentACode, parentBCode }),
  pbCompareParents: (projectId: number, parentACode: string, parentBCode: string) =>
    invoke<ParentComparisonResult>('pb_compare_parents', { projectId, parentACode, parentBCode }),
  pbPedigreeTimeline: (projectId: number) =>
    invoke<PedigreeTimelineResult>('pb_pedigree_timeline', { projectId }),
  pbRunSyntheticSandbox: (projectId: number, request: SandboxRequest) =>
    invoke<SandboxResult>('pb_run_synthetic_sandbox', { projectId, request }),
  pbEvaluateModelCard: (
    projectId: number,
    panelKey: string,
    species: string,
    ploidy: number,
    traitName: string,
    cvMode: 'grouped_k_fold' | 'leave_one_environment_out',
    kFolds: number,
    lambdaRidge: number,
    mafMin: number,
  ) =>
    invoke<ModelCardResult>('pb_evaluate_model_card', {
      projectId,
      panelKey,
      species,
      ploidy,
      traitName,
      cvMode,
      kFolds,
      lambdaRidge,
      mafMin,
    }),
  pbCoffeeOriginSummary: () =>
    invoke<CoffeeOriginCultivarSummary | null>('pb_coffee_origin_summary'),
  pbDomainEvents: (projectId: number) =>
    invoke<DomainEvent[]>('pb_domain_events', { projectId }),
  pbScenarios: (projectId: number) =>
    invoke<PbSyntheticScenario[]>('pb_scenarios', { projectId }),
  pbModelCards: (projectId: number) =>
    invoke<PbModelCard[]>('pb_model_cards', { projectId }),

  // AG1 — Offline Dataset Hub
  datasetHubList: (projectId: number) =>
    invoke<DatasetReleaseView[]>('dataset_hub_list', { projectId }),
  datasetHubPickManifest: () =>
    invoke<string | null>('dataset_hub_pick_manifest'),
  datasetHubPickFile: () =>
    invoke<string | null>('dataset_hub_pick_file'),
  datasetHubImportManifest: (projectId: number, manifestPath: string, offlineCacheOnly: boolean) =>
    invoke<DatasetReleaseView>('dataset_hub_import_manifest', { projectId, manifestPath, offlineCacheOnly }),
  datasetHubRegisterLocal: (
    projectId: number,
    name: string,
    version: string,
    accession: string,
    sourceUri: string,
    license: string,
    sourcePath: string,
    expectedSha256: string | null,
  ) =>
    invoke<DatasetReleaseView>('dataset_hub_register_local', {
      projectId,
      name,
      version,
      accession,
      sourceUri,
      license,
      sourcePath,
      expectedSha256,
    }),
  datasetHubVerifyRelease: (projectId: number, releaseId: number) =>
    invoke<DatasetVerificationReport>('dataset_hub_verify_release', { projectId, releaseId }),
  datasetHubExportLock: (projectId: number, releaseId: number) =>
    invoke<boolean>('dataset_hub_export_lock', { projectId, releaseId }),
  datasetHubProvisionDemo: (projectId: number) =>
    invoke<DatasetReleaseView>('dataset_hub_provision_demo', { projectId }),

  // AG2 — Sequence Engine (BioKIT-parity FASTA/FASTQ/k-mer + bwa-mem3 companion check)
  seqAnalyzeFasta: (
    projectId: number,
    sourceKind: 'reference' | 'project_file',
    sourceId: number,
    largeScaffoldThresholdBp: number,
  ) =>
    invoke<AssemblyMetrics>('seq_analyze_fasta', {
      projectId,
      sourceKind,
      sourceId,
      largeScaffoldThresholdBp,
    }),
  seqKmerFrequency: (
    projectId: number,
    sourceKind: 'reference' | 'project_file' | 'dataset',
    sourceId: number,
    k: number,
    canonical: boolean,
    topLimit: number,
  ) =>
    invoke<KmerSummary>('seq_kmer_frequency', {
      projectId,
      sourceKind,
      sourceId,
      k,
      canonical,
      topLimit,
    }),
  seqTrimFastq: (
    projectId: number,
    sourceKind: 'dataset' | 'project_file',
    sourceId: number,
    minPhred: number,
    minLength: number,
    mode: TrimMode,
  ) =>
    invoke<TrimFastqResponse>('seq_trim_fastq', {
      projectId,
      sourceKind,
      sourceId,
      minPhred,
      minLength,
      mode,
    }),
  seqInspectReferenceIndex: (
    projectId: number,
    sourceKind: 'reference' | 'project_file',
    sourceId: number,
  ) =>
    invoke<ReferenceIndexReport>('seq_inspect_reference_index', {
      projectId,
      sourceKind,
      sourceId,
    }),
  seqProbeBwaMem3: () => invoke<BwaMem3Capability>('seq_probe_bwa_mem3'),
  seqSummarizeSam: (projectId: number, sourceKind: 'project_file', sourceId: number) =>
    invoke<SamAlignmentSummary>('seq_summarize_sam', { projectId, sourceKind, sourceId }),
  seqRunBwaMem3Align: (
    projectId: number,
    referenceKind: 'reference' | 'project_file',
    referenceId: number,
    readsKind: 'dataset' | 'project_file',
    readsId: number,
    preset: AlignmentPreset,
    threads: number,
  ) =>
    invoke<SamAlignmentSummary>('seq_run_bwa_mem3_align', {
      projectId,
      referenceKind,
      referenceId,
      readsKind,
      readsId,
      preset,
      threads,
    }),

  // AG3 — Variant Intelligence (R07 clean-room HGVS + R02 DeepVariant registry & gVCF inspector)
  hgvsInspect: (
    projectId: number,
    expression: string,
    referenceId: number | null,
    contig: string | null,
  ) =>
    invoke<HgvsInspectResult>('hgvs_inspect', {
      projectId,
      expression,
      referenceId,
      contig,
    }),
  hgvsFromVcf: (
    accessionOrChrom: string,
    pos1Based: number,
    refAllele: string,
    altAllele: string,
  ) =>
    invoke<string>('hgvs_from_vcf', {
      accessionOrChrom,
      pos1Based,
      refAllele,
      altAllele,
    }),
  variantProbeDeepvariant: () => invoke<DeepVariantCapability>('variant_probe_deepvariant'),
  variantListDeepvariantModels: () => invoke<DeepVariantModelProfile[]>('variant_list_deepvariant_models'),
  variantValidateDeepvariantPreflight: (
    projectId: number,
    bamFileId: number,
    referenceId: number,
    modelType: string,
    organism: string,
    customCheckpoint: string | null,
  ) =>
    invoke<DeepVariantPreflightReport>('variant_validate_deepvariant_preflight', {
      projectId,
      bamFileId,
      referenceId,
      modelType,
      organism,
      customCheckpoint,
    }),
  variantInspectGvcf: (projectId: number, fileId: number) =>
    invoke<GvcfBlockSummary>('variant_inspect_gvcf', { projectId, fileId }),

  // AG4 — Cohort Genotype–Phenotype Explorer (`R05 gpf` clean-room adaptation)
  cohortQueryPhenotypes: (projectId: number, filter: CohortPhenotypeFilter) =>
    invoke<CohortPhenotypeReport>('cohort_query_phenotypes', { projectId, filter }),
  cohortAuditPedigree: (projectId: number) =>
    invoke<PedigreeAuditReport>('cohort_audit_pedigree', { projectId }),
  cohortQueryTrioGenotypes: (
    projectId: number,
    vcfFileId: number,
    filterChrom: string | null,
    maxRows: number,
  ) =>
    invoke<CohortTrioGenotypeReport>('cohort_query_trio_genotypes', {
      projectId,
      vcfFileId,
      filterChrom,
      maxRows,
    }),

  // AG5 — Bounded Sparse Single-Cell CSR & H5AD Pipeline (`R08 brisc` adaptation)
  scProbeH5adRuntime: () => invoke<H5adRuntimeCapability>('sc_probe_h5ad_runtime'),
  scRunSparsePipeline: (
    projectId: number,
    matrixFileId: number,
    barcodesFileId: number | null,
    featuresFileId: number | null,
    config: SparseScConfig,
  ) =>
    invoke<SparseSingleCellResult>('sc_run_sparse_pipeline', {
      projectId,
      matrixFileId,
      barcodesFileId,
      featuresFileId,
      config,
    }),

  // AG6 — Comparative Genomics (`R12 orthosnap` + `R13 orthofisher` + schema 000006)
  comparativeProbeHmmer: () => invoke<HmmerCapability>('comparative_probe_hmmer'),
  comparativeListGroups: (projectId: number) =>
    invoke<OrthologGroupView[]>('comparative_list_groups', { projectId }),
  comparativeRunOrthosnap: (
    projectId: number,
    treeFileId: number,
    fastaFileId: number,
    delimiter: string,
    minOccupancy: number,
    supportThreshold: number,
  ) =>
    invoke<OrthosnapRunResult>('comparative_run_orthosnap', {
      projectId,
      treeFileId,
      fastaFileId,
      delimiter,
      minOccupancy,
      supportThreshold,
    }),
  comparativeImportHmmerHits: (
    projectId: number,
    tbloutFileId: number,
    fastaFileId: number,
    maxEvalue: number,
    minBitscore: number,
  ) =>
    invoke<OrthofisherImportResult>('comparative_import_hmmer_hits', {
      projectId,
      tbloutFileId,
      fastaFileId,
      maxEvalue,
      minBitscore,
    }),

  // AG7 — Evolution & Networks (`R10 forester` + `R14 MicrobeTrace` clean-room + schema 000007)
  evoInspectTree: (projectId: number, treeFileId: number) =>
    invoke<PhyloTreeInspection>('evo_inspect_tree', { projectId, treeFileId }),
  evoBuildNetwork: (
    projectId: number,
    networkFileId: number,
    maxDistance: number,
    graphName: string,
  ) =>
    invoke<NetworkGraphSummary>('evo_build_network', {
      projectId,
      networkFileId,
      maxDistance,
      graphName,
    }),
  evoListGraphEdges: (projectId: number) =>
    invoke<GraphEdge[]>('evo_list_graph_edges', { projectId }),
  evoExportNetwork: (projectId: number, format: 'csv' | 'json') =>
    invoke<NetworkExportPayload>('evo_export_network', { projectId, format }),

  // AG8 — Scientific AI (`R04` Regulatory Evaluation + `R03` Offline-First MCP Cache + schema 000008)
  sciEvalRegulatory: (projectId: number, fileId: number, seed: number) =>
    invoke<RegulatoryEvalReport>('sci_eval_regulatory', { projectId, fileId, seed }),
  sciMcpStatus: () => invoke<McpStatusReport>('sci_mcp_status'),
  sciMcpStoreSnapshot: (
    projectId: number,
    source: string,
    queryKey: string,
    rawContentJson: string,
    license: string,
  ) =>
    invoke<EvidenceSnapshot>('sci_mcp_store_snapshot', {
      projectId,
      source,
      queryKey,
      rawContentJson,
      license,
    }),
  sciMcpListSnapshots: (projectId: number) =>
    invoke<EvidenceSnapshot[]>('sci_mcp_list_snapshots', { projectId }),
  sciMcpQueryCached: (
    projectId: number,
    queryKey: string,
    allowNetworkEgress: boolean,
    targetHost: string | null,
  ) =>
    invoke<CachedMcpQueryResponse>('sci_mcp_query_cached', {
      projectId,
      queryKey,
      allowNetworkEgress,
      targetHost,
    }),

  // AG9 — Typed DAG Workflow Studio & MultiQC (`R09 OwnGenome` clean-room + schema 000009)
  dagValidateSpec: (spec: DagSpec) =>
    invoke<DagValidationReport>('dag_validate_spec', { spec }),
  dagExecuteOrResume: (projectId: number, spec: DagSpec) =>
    invoke<DagExecutionResult>('dag_execute_or_resume', { projectId, spec }),
  dagActiveRun: (projectId: number) => invoke<DagActiveRun | null>('dag_active_run', { projectId }),
  dagCancelRun: (projectId: number, attemptId: number) => invoke<boolean>('dag_cancel_run', { projectId, attemptId }),
  dagListCheckpoints: (projectId: number) =>
    invoke<WorkflowCheckpoint[]>('dag_list_checkpoints', { projectId }),
  dagExportMultiqcReport: (projectId: number, format: 'html' | 'json' | 'csv') =>
    invoke<MultiQcReportPayload>('dag_export_multiqc_report', { projectId, format }),
};

export type DagActiveRun = {
  attempt_id: number;
  dag_run_id: string;
  state: 'running' | 'cancelling' | 'committing';
};

export type DagNodeSpec = {
  id: string;
  kind: string;
  depends_on: string[];
  params: Record<string, string>;
  simulate_cancel: boolean;
};

export type DagSpec = {
  dag_run_id: string;
  title: string;
  nodes: DagNodeSpec[];
};

export type DagValidationReport = {
  valid: boolean;
  node_count: number;
  topological_order: string[];
};

export type DagNodeExecution = {
  node_id: string;
  kind: string;
  status: string;
  reused_from_checkpoint: boolean;
  input_digest: string;
  output_digest: string;
  output_json: string;
};

export type DagExecutionResult = {
  dag_run_id: string;
  title: string;
  topological_order: string[];
  completed_count: number;
  reused_count: number;
  cancelled_count: number;
  executions: DagNodeExecution[];
};

export type WorkflowCheckpoint = {
  id: number;
  project_id: number;
  dag_run_id: string;
  node_id: string;
  status: string;
  input_digest: string;
  output_json: string;
  output_digest: string;
  created_at: number;
};

export type MultiQcReportPayload = {
  format: string;
  node_count: number;
  content: string;
};

export type RegulatoryAttribution = {
  sample_id: string;
  chrom: string;
  group_id: string;
  y_true: number;
  y_pred: number;
  motif_score: number | null;
};

export type RegulatoryEvalReport = {
  source_sha256: string;
  train_count: number;
  heldout_count: number;
  heldout_chroms: string[];
  leakage_audited: boolean;
  leakage_detected: boolean;
  pearson_r: number;
  r_squared: number;
  model_rmse: number;
  model_mae: number;
  naive_baseline_rmse: number;
  skill_vs_naive: number;
  null_shuffled_pearson_r: number;
  null_shuffled_rmse: number;
  composition_gc_r: number | null;
  top_attributions: RegulatoryAttribution[];
};

export type McpStatusReport = {
  default_network_egress: boolean;
  mode: string;
  allowed_readonly_hosts: string[];
  prerequisite_note: string;
};

export type EvidenceSnapshot = {
  id: number;
  project_id: number;
  source: string;
  query_key: string;
  content_json: string;
  content_hash: string;
  license: string;
  retrieved_at: number;
};

export type CachedMcpQueryResponse = {
  query_key: string;
  offline_hit: boolean;
  sanitized: boolean;
  sanitizer_flags: string[];
  snapshots: EvidenceSnapshot[];
};

export type PhyloNodeView = {
  node_id: number;
  parent_id: number | null;
  label: string;
  branch_length: number | null;
  confidence: number | null;
  depth: number;
  is_leaf: boolean;
  x: number;
  y: number;
};

export type PhyloEdgeView = {
  parent_id: number;
  child_id: number;
  branch_length: number | null;
};

export type PhyloTreeInspection = {
  format: string;
  source_sha256: string;
  node_count: number;
  leaf_count: number;
  max_depth: number;
  total_branch_length: number;
  nodes: PhyloNodeView[];
  edges: PhyloEdgeView[];
  canonical_newick: string;
  canonical_phyloxml: string;
};

export type NetworkNodeView = {
  node_id: string;
  degree: number;
  component_id: number;
  x: number;
  y: number;
};

export type NetworkEdgeRecord = {
  source_node: string;
  target_node: string;
  distance: number;
  evidence_id: string;
  relation: string;
};

export type NetworkGraphSummary = {
  graph_name: string;
  source_sha256: string;
  max_distance_threshold: number;
  total_raw_edges: number;
  filtered_edge_count: number;
  node_count: number;
  component_count: number;
  non_causal_notice: string;
  nodes: NetworkNodeView[];
  edges: NetworkEdgeRecord[];
};

export type GraphEdge = {
  id: number;
  project_id: number;
  graph_name: string;
  source_node: string;
  target_node: string;
  distance: string;
  evidence_id: string;
  relation: string;
  source_sha256: string;
  created_at: number;
};

export type NetworkExportPayload = {
  format: string;
  non_causal_notice: string;
  edge_count: number;
  content: string;
};

export type HmmerCapability = {
  available: boolean;
  runtime: string;
  binary_path: string | null;
  version: string | null;
  prerequisite_note: string;
};

export type OrthologMemberRecord = {
  taxon: string;
  gene_id: string;
  full_label: string;
  sequence_sha256: string;
  seq_len: number;
  status: string;
};

export type OrthologSubgroupSummary = {
  subgroup_code: string;
  taxa_count: number;
  support: number | null;
  members: OrthologMemberRecord[];
};

export type OrthosnapRunResult = {
  source_tree_sha256: string;
  source_fasta_sha256: string;
  delimiter: string;
  tree_leaf_count: number;
  distinct_taxa_in_tree: number;
  min_occupancy: number;
  support_threshold: number;
  subgroups: OrthologSubgroupSummary[];
  paralog_ambiguous_leaves: OrthologMemberRecord[];
  paralog_ambiguity_count: number;
};

export type OrthofisherHit = {
  target_name: string;
  query_hmm: string;
  evalue: number;
  bitscore: number;
  sequence_sha256: string;
  status: string;
};

export type OrthofisherImportResult = {
  tblout_sha256: string;
  fasta_sha256: string;
  max_evalue: number;
  min_bitscore: number;
  total_raw_hits: number;
  passed_hits: number;
  status_summary: string;
  hits: OrthofisherHit[];
};

export type OrthologGroupView = {
  group: {
    id: number;
    project_id: number;
    group_code: string;
    source_tree_sha256: string;
    source_fasta_sha256: string;
    min_occupancy: number;
    support_threshold: string;
    status: string;
    paralog_ambiguity_count: number;
    created_at: number;
  };
  members: {
    id: number;
    group_id: number;
    taxon: string;
    gene_id: string;
    sequence_sha256: string;
    bitscore: string | null;
    evalue: string | null;
    status: string;
  }[];
};

export type SparseScConfig = {
  k_clusters: number;
  n_pcs: number;
  top_hvgs: number;
  min_genes: number;
  min_counts: number;
  max_mito_pct: number;
  seed: number;
  genes_as_rows: boolean;
};

export type H5adRuntimeCapability = {
  available: boolean;
  python_path: string | null;
  anndata_version: string | null;
  h5py_version: string | null;
  brisc_installed: boolean;
  note: string;
};

export type SparseCellPoint = {
  cell_id: string;
  pc1: number;
  pc2: number;
  cluster: number;
  total_counts: number;
  genes_detected: number;
  mito_pct: number;
};

export type SparseClusterSummary = {
  cluster: number;
  cell_count: number;
  mean_counts: number;
  mean_genes: number;
  pseudobulk_total: number;
  top_markers: string[];
};

export type SparseSingleCellResult = {
  input_sha256: string;
  input_format: string;
  n_cells_raw: number;
  n_cells_retained: number;
  n_genes: number;
  nnz_raw: number;
  hvg_selected: number;
  n_pcs: number;
  k_clusters: number;
  seed: number;
  explained_variance_ratio: number[];
  points_preview: SparseCellPoint[];
  clusters: SparseClusterSummary[];
  top_hvg_genes: string[];
  limitations: string[];
};

export type CohortPhenotypeFilter = {
  species: string | null;
  ploidy: number | null;
  origin: string | null;
  trait_name: string | null;
  environment_label: string | null;
};

export type CohortTraitGroup = {
  trait_name: string;
  unit: string;
  accession_count: number;
  observed_count: number;
  missing_count: number;
  mean_value: number | null;
  min_value: number | null;
  max_value: number | null;
  environments: string[];
  catalog_sources: string[];
  observation_types: string[];
};

export type CohortPhenotypeReport = {
  matched_accessions: number;
  total_matched_records: number;
  distinct_trait_unit_groups: number;
  mixed_unit_traits: string[];
  groups: CohortTraitGroup[];
  limitations: string[];
};

export type PedigreeMismatchWarning = {
  child_code: string;
  parent_code: string;
  parent_role: string;
  reason: string;
};

export type PedigreeAuditReport = {
  total_edges: number;
  distinct_nodes: number;
  root_founders: string[];
  has_cycle: boolean;
  cycle_nodes: string[];
  self_parent_nodes: string[];
  mismatch_warnings: PedigreeMismatchWarning[];
};

export type TrioInheritanceClass =
  | 'de_novo_candidate'
  | 'transmitted_sire'
  | 'transmitted_dam'
  | 'shared_biparental'
  | 'mendelian_violation'
  | 'ambiguous_missing'
  | 'reference_match';

export type TrioVariantRow = {
  chromosome: string;
  position: number;
  id: string;
  reference: string;
  alternate: string;
  child_code: string;
  child_gt: string | null;
  sire_code: string;
  sire_gt: string | null;
  dam_code: string;
  dam_gt: string | null;
  classification: TrioInheritanceClass;
};

export type CohortTrioGenotypeReport = {
  vcf_name: string;
  matched_trios: number;
  scanned_loci: number;
  missing_child_calls: number;
  missing_parent_calls: number;
  classification_counts: Record<string, number>;
  rows: TrioVariantRow[];
  truncated: boolean;
  limitations: string[];
};

export type HgvsDiagnosticError = {
  code: string;
  message: string;
  hint: string;
};

export type HgvsInspectResult = {
  input: string;
  valid: boolean;
  parsed: {
    accession: string;
    coord_type: string;
    canonical_syntax: string;
  } | null;
  normalized: string | null;
  shifted_steps: number;
  reference_checked: boolean;
  warnings: string[];
  error: HgvsDiagnosticError | null;
};

export type DeepVariantModelProfile = {
  model_type: string;
  version: string;
  supported_species: string;
  modality: string;
  published_hg003_snp_f1: number | null;
  published_hg003_indel_f1: number | null;
  provenance_note: string;
};

export type DeepVariantCapability = {
  available: boolean;
  runtime: string;
  docker_image: string | null;
  binary_path: string | null;
  hardware_warning: string;
  prerequisite_note: string;
};

export type DeepVariantPreflightReport = {
  ready_to_run: boolean;
  model_type: string;
  organism: string;
  species_guard_passed: boolean;
  custom_checkpoint_supplied: boolean;
  runtime: string;
  fai_present: boolean;
  bai_present: boolean;
  argv_preview: string[];
  blocker_reason: string | null;
};

export type GvcfBlockSummary = {
  file_name: string;
  sample_names: string[];
  has_unspecified_alt_header: boolean;
  has_end_info_header: boolean;
  total_records: number;
  variant_records: number;
  nonvariant_ref_blocks: number;
  ref_block_span_bp: number;
  missing_gt_records: number;
  mean_gq: number | null;
};

export type AssemblyCurvePoint = {
  rank: number;
  scaffold_length: number;
  cumulative_length: number;
};

export type AssemblyMetrics = {
  input_name: string;
  sha256: string;
  bytes: number;
  scaffold_count: number;
  large_scaffold_threshold_bp: number;
  large_scaffold_count: number;
  large_scaffold_sum_bp: number;
  assembly_size: number;
  longest_scaffold: number;
  shortest_scaffold: number;
  mean_scaffold_length: number;
  n50: number;
  l50: number;
  n90: number;
  l90: number;
  count_a: number;
  count_t: number;
  count_c: number;
  count_g: number;
  count_n: number;
  other_ambiguous_count: number;
  canonical_bases: number;
  gc_fraction_canonical: number | null;
  gc_fraction_total_bases: number | null;
  a_freq_total: number;
  t_freq_total: number;
  c_freq_total: number;
  g_freq_total: number;
  gc_formula_note: string;
  curve: AssemblyCurvePoint[];
};

export type KmerCount = {
  kmer: string;
  count: number;
};

export type KmerSummary = {
  k: number;
  canonical: boolean;
  total_valid_kmers: number;
  distinct_kmers: number;
  truncated_to_limit: number;
  entries: KmerCount[];
};

export type TrimMode = 'first_low_quality_base' | 'tail_window';

export type FastqTrimResult = {
  input_name: string;
  output_path: string;
  output_sha256: string;
  output_bytes: number;
  min_phred: number;
  min_length: number;
  mode: TrimMode;
  reads_processed: number;
  reads_kept: number;
  reads_removed: number;
  bases_in: number;
  bases_kept: number;
  mean_kept_length: number;
  stdev_kept_length: number;
};

export type TrimFastqResponse = {
  report: FastqTrimResult;
  imported_dataset_id: number | null;
};

export type BwaMem3Capability = {
  available: boolean;
  runtime: string;
  binary_path: string | null;
  version: string | null;
  required_index_suffixes: string[];
  memory_budget_note: string;
  prerequisite_note: string;
};

export type IndexCompanionStatus = {
  suffix: string;
  present: boolean;
  bytes: number;
};

export type ReferenceIndexReport = {
  fasta_path: string;
  fasta_bytes: number;
  index_ready: boolean;
  fai_present: boolean;
  estimated_mem_mb: number;
  memory_warning: string | null;
  companions: IndexCompanionStatus[];
};

export type AlignmentPreset = 'default' | 'compat_bwa_mem2' | 'compat_bwa_mem' | 'fast';

export type SamAlignmentSummary = {
  total_records: number;
  primary_mapped: number;
  unmapped: number;
  secondary: number;
  supplementary: number;
  proper_pair: number;
  mapq_ge_20: number;
  mapq_0: number;
  mean_mapq: number;
  header_sq_count: number;
  has_pg_header: boolean;
};

export type DatasetFileRecord = {
  id: number;
  release_id: number;
  project_id: number;
  artifact_id: number | null;
  relative_path: string;
  sha256: string;
  size_bytes: number;
  cached_path: string;
  status: string;
  created_at: number;
};

export type DatasetReleaseRecord = {
  id: number;
  project_id: number;
  name: string;
  version: string;
  accession: string;
  source_uri: string;
  license: string;
  sha256: string;
  size_bytes: number;
  state: string;
  lock_json: string;
  created_at: number;
};

export type DatasetReleaseView = {
  release: DatasetReleaseRecord;
  files: DatasetFileRecord[];
};

export type CachedFileCheck = {
  relative_path: string;
  expected_sha256: string;
  observed_sha256: string | null;
  expected_bytes: number;
  observed_bytes: number | null;
  status: string;
};

export type DatasetVerificationReport = {
  release_id: number;
  release_name: string;
  release_version: string;
  overall_state: string;
  verified_count: number;
  tampered_count: number;
  missing_count: number;
  files: CachedFileCheck[];
};

export type BreedingPanelOption = {
  key: string;
  label: string;
  species: string;
  ploidy: number;
  available: boolean;
  description: string;
};

export type GermplasmAccession = {
  id: number;
  project_id: number;
  accession_code: string;
  name: string;
  species: string;
  ploidy: number;
  origin: string;
  breeding_program: string;
  catalog_source: string;
  metadata_json: string;
  created_at: number;
};

export type BreedingTrial = {
  id: number;
  project_id: number;
  trial_code: string;
  name: string;
  species: string;
  location: string;
  season: string;
  environment_label: string;
  design_type: string;
};

export type PhenotypeObservation = {
  id: number;
  accession_code: string;
  trial_code: string;
  environment_label: string;
  trait_name: string;
  value: string | null;
  unit: string;
  observation_type: string;
};

export type PedigreeEdge = {
  id: number;
  child_code: string;
  sire_code: string;
  dam_code: string;
  species: string;
  sex: string;
  notes: string;
};

export type TraitEvidence = {
  id: number;
  species: string;
  assembly: string;
  locus: string;
  gene_or_qtl: string;
  trait_name: string;
  effect_summary: string;
  method: string;
  population: string;
  citation_url: string;
  limitations: string;
};

export type BreedingOverview = {
  project_id: number;
  germplasm: GermplasmAccession[];
  trials: BreedingTrial[];
  phenotypes_preview: PhenotypeObservation[];
  phenotype_count: number;
  trait_names: string[];
  pedigree_edges: PedigreeEdge[];
  trait_evidence: TraitEvidence[];
};

export type TrialEnvironmentComparison = {
  method: string;
  trait_name: string;
  unit: string;
  grand_mean: number;
  environments: { environment_label: string; n_observations: number; n_accessions: number; mean: number; std_dev: number; min: number; max: number }[];
  stability_rows: { accession_code: string; n_envs: number; grand_mean: number; env_spread: number; finlay_wilkinson_slope: number | null }[];
  limitations: string[];
};

export type GenotypeSummary = {
  method: string;
  ploidy: number;
  input_sha256: string;
  sample_count: number;
  marker_count: number;
  missing_rate: number;
  mean_maf: number;
  mean_observed_het: number;
  mean_expected_het: number;
  polymorphic_markers: number;
  memory_bytes_2bit: number;
  memory_bytes_i8: number;
  memory_bytes_f32: number;
  memory_bytes_f64: number;
  warnings: string[];
  limitations: string[];
};

export type GrmResult = {
  method: string;
  ploidy: number;
  input_sha256: string;
  samples: string[];
  retained_marker_count: number;
  filtered_marker_count: number;
  denominator: number;
  matrix: number[][];
  diag_min: number;
  diag_mean: number;
  diag_max: number;
  offdiag_min: number;
  offdiag_mean: number;
  offdiag_max: number;
  warnings: string[];
  limitations: string[];
};

export type PcaResult = {
  method: string;
  ploidy: number;
  input_sha256: string;
  retained_marker_count: number;
  components_computed: number;
  eigenvalues: number[];
  explained_variance_ratio: number[];
  coordinates: { accession_code: string; coords: number[] }[];
  warnings: string[];
  limitations: string[];
};

export type LdSummaryResult = {
  method: string;
  ploidy: number;
  markers_evaluated: number;
  pair_count: number;
  mean_r2: number;
  median_r2: number;
  p90_r2: number;
  bins: { lag_label: string; pair_count: number; mean_r2: number; median_r2: number; p90_r2: number }[];
  top_pairs: { marker_a: string; marker_b: string; index_lag: number; r2: number }[];
  warnings: string[];
  limitations: string[];
};

export type GwasResult = {
  method: string;
  trait_name: string;
  ploidy: number;
  n_samples: number;
  pc_covariates: number;
  markers_tested: number;
  lambda_gc: number;
  hits: {
    marker_index: number;
    marker: string;
    n_obs: number;
    maf: number;
    beta: number;
    se: number;
    t_stat: number;
    p_value: number;
    neg_log10_p: number;
    bonferroni_p: number;
    fdr_q: number;
  }[];
  warnings: string[];
  limitations: string[];
};

export type GblupCvResult = {
  method: string;
  trait_name: string;
  cv_mode: string;
  ploidy: number;
  lambda_ridge: number;
  total_observations: number;
  folds: {
    fold_label: string;
    train_obs: number;
    test_obs: number;
    retained_markers: number;
    pearson_r: number | null;
    rmse: number;
    mae: number;
  }[];
  overall_pearson_r: number | null;
  overall_spearman_rho: number | null;
  overall_rmse: number;
  overall_mae: number;
  predictions: { fold_label: string; accession_code: string; environment_label: string; observed: number; predicted: number }[];
  warnings: string[];
  limitations: string[];
};

export type PedigreeAMatrixResult = {
  method: string;
  individuals: string[];
  matrix: number[][];
  individual_stats: { accession_code: string; sire_code: string; dam_code: string; inbreeding_f: number; diagonal_a: number; is_founder: boolean }[];
  founder_count: number;
  mean_inbreeding: number;
  max_inbreeding: number;
  warnings: string[];
  limitations: string[];
};

export type WcrCatalog = {
  source: string;
  entries: { slug: string; name: string; species: string; ploidy: number; summary: string; url: string }[];
};

export type AccessionProfile = {
  accession_code: string;
  name: string;
  species: string;
  ploidy: number;
  origin: string;
  cultivar_or_breed: string;
  aliases: string[];
};

export type CompatibilityResult = {
  compatible: boolean;
  status: 'compatible_species' | 'species_mismatch' | 'ploidy_mismatch' | 'ambiguous_identity';
  parent_a: string;
  parent_b: string;
  species_a: string;
  species_b: string;
  ploidy_a: number;
  ploidy_b: number;
  reason: string;
  disclaimer: string;
};

export type ParentComparisonResult = {
  parent_a: AccessionProfile;
  parent_b: AccessionProfile;
  compatibility: CompatibilityResult;
  trait_rows: {
    trait_name: string;
    unit: string;
    parent_a_n: number;
    parent_a_mean: number | null;
    parent_a_min: number | null;
    parent_a_max: number | null;
    parent_b_n: number;
    parent_b_mean: number | null;
    parent_b_min: number | null;
    parent_b_max: number | null;
    missing_note: string | null;
  }[];
  limitations: string[];
};

export type PedigreeTimelineResult = {
  total_individuals: number;
  founder_count: number;
  max_generation: number;
  nodes: {
    accession_code: string;
    sire_code: string;
    dam_code: string;
    species: string;
    sex: string;
    generation: number;
    generation_label: string;
    is_founder: boolean;
    observed: boolean;
  }[];
  limitations: string[];
};

export type SandboxRequest = {
  seed: number;
  parent_a_dosages: number[];
  parent_b_dosages: number[];
  additive_effects: number[];
  dominance_effects: number[];
  env_sd: number;
  n_progeny: number;
};

export type SandboxResult = {
  scenario_id: string;
  observed: boolean;
  seed: number;
  loci_count: number;
  n_progeny: number;
  expected_mean: number;
  expected_std: number;
  simulated_mean: number;
  simulated_std: number;
  simulated_p10: number;
  simulated_p50: number;
  simulated_p90: number;
  histogram_bins: { label: string; lower: number; upper: number; count: number }[];
  locus_details: {
    locus_id: string;
    parent_a_dosage: number;
    parent_b_dosage: number;
    expected_prob: number[];
    simulated_freq: number[];
  }[];
  method: string;
  assumptions: string[];
  limitations: string[];
};

export type ModelCardResult = {
  trait_name: string;
  cv_mode: string;
  ploidy: number;
  lambda_ridge: number;
  n_observations: number;
  n_folds: number;
  model_rmse: number;
  model_mae: number;
  pearson_r: number | null;
  spearman_rho: number | null;
  baseline_rmse: number;
  baseline_mae: number;
  skill_score: number;
  mean_bias: number;
  calibration_slope: number | null;
  coverage_90: number;
  method: string;
  limitations: string[];
};

export type CoffeeOriginCultivarSummary = {
  total_records: number;
  distinct_origins: number;
  distinct_cultivars: number;
  unspecified_cultivar_count: number;
  missing_altitude_count: number;
  missing_processing_note: string;
  top_groups: {
    geographic_origin: string;
    cultivar: string;
    species: string;
    n_samples: number;
    mean_cup_points: number;
    mean_altitude_m: number | null;
    missing_altitude_count: number;
  }[];
};

export type DomainEvent = {
  id: number;
  project_id: number;
  correlation_id: string;
  event_type: string;
  aggregate_id: string;
  payload_json: string;
  occurred_at: number;
};

export type PbSyntheticScenario = {
  id: number;
  project_id: number;
  scenario_code: string;
  seed: number;
  loci_count: number;
  offspring_count: number;
  expected_mean: string;
  expected_std: string;
  simulated_mean: string;
  simulated_std: string;
  summary_json: string;
  created_at: number;
};

export type PbModelCard = {
  id: number;
  project_id: number;
  trait_name: string;
  species: string;
  cv_mode: string;
  sample_count: number;
  baseline_rmse: string;
  model_rmse: string;
  skill_score: string;
  bias: string;
  coverage_90: string;
  card_json: string;
  created_at: number;
};

export function explain(error: unknown): string {
  if (typeof error === 'object' && error !== null && 'message' in error && typeof error.message === 'string') {
    return error.message;
  }
  return 'The workspace could not complete this operation. Try again.';
}
