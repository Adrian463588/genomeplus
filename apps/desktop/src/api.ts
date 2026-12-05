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
};

export function explain(error: unknown): string {
  if (typeof error === 'object' && error !== null && 'message' in error && typeof error.message === 'string') {
    return error.message;
  }
  return 'The workspace could not complete this operation. Try again.';
}
