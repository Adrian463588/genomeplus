import { invoke, isTauri } from '@tauri-apps/api/core';

export type Project = { id: number; name: string; created_at: number };
export type Dataset = { id: number; name: string; bytes: number; sha256: string };
export type Run = {
  id: number;
  artifact_id: number;
  state: 'queued' | 'running' | 'completed' | 'failed' | 'cancelled' | 'interrupted';
  created_at: number;
  finished_at: number | null;
  error: string | null;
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
export type Model = { name: string; digest: string };
export type Answer = {
  status: 'supported' | 'insufficient';
  evidence: { id: string; title: string; text: string; source: string | null }[];
  model: string;
  digest: string;
};
export type VariantSource = { name: string };
export type VariantPage = {
  region: string;
  reference: string | null;
  sample_names: string[];
  next_offset: number | null;
  rows: {
    chromosome: string; position: number; id: string; reference: string; alternate: string;
    quality: number | null; filter: string; genotype: (string | null)[];
  }[];
};
export const desktop = isTauri();

export const api = {
  projects: () => invoke<Project[]>('projects'),
  create: (name: string) => invoke<Project>('create_project', { name }),
  rename: (projectId: number, name: string) => invoke<Project>('rename_project', { projectId, name }),
  datasets: (projectId: number) => invoke<Dataset[]>('datasets', { projectId }),
  import: (projectId: number) => invoke<Dataset | null>('import_fastq', { projectId }),
  runs: (projectId: number) => invoke<Run[]>('runs', { projectId }),
  start: (projectId: number, artifactId: number) => invoke<Run>('start_qc', { projectId, artifactId }),
  cancel: (projectId: number, runId: number) => invoke<void>('cancel_qc', { projectId, runId }),
  report: (projectId: number, runId: number) => invoke<Report>('report', { projectId, runId }),
  export: (projectId: number, runId: number, format: Format) =>
    invoke<boolean>('export_report', { projectId, runId, format }),
  models: () => invoke<Model[]>('assistant_models'),
  ask: (projectId: number, runId: number, model: string, question: string) =>
    invoke<Answer>('assistant_ask', { projectId, runId, model, question }),
  cancelAssistant: () => invoke<void>('assistant_cancel'),
  selectVariants: (projectId: number) => invoke<VariantSource | null>('select_variants', { projectId }),
  variantSource: (projectId: number) => invoke<VariantSource | null>('variant_source', { projectId }),
  variants: (projectId: number, region: string, offset: number, passOnly: boolean) =>
    invoke<VariantPage>('variant_page', { projectId, region, offset, passOnly }),
};

export function explain(error: unknown): string {
  if (typeof error === 'object' && error !== null && 'message' in error && typeof error.message === 'string') {
    return error.message;
  }
  return 'The workspace could not complete this operation. Try again.';
}
