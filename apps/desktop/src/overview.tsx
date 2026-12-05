import type { Project, ProjectFile, Reference, Run, Sample, WorkflowRun } from './api';

type Props = {
  project: Project;
  samples: Sample[];
  references: Reference[];
  files: ProjectFile[];
  fastqCount: number;
  runs: Run[];
  workflowRuns: WorkflowRun[];
  onNavigate: (
    tab:
      | 'samples'
      | 'dataset_hub'
      | 'qc'
      | 'seq_engine'
      | 'browser'
      | 'variants'
      | 'expression'
      | 'advanced'
      | 'breeding'
      | 'cohort'
      | 'comparative'
      | 'evo_networks'
      | 'sci_ai'
      | 'workflows'
      | 'reports'
      | 'assistant',
  ) => void;
  onProvisionDemo: () => void;
  demoBusy: boolean;
};

export function Overview({
  project,
  samples,
  references,
  files,
  fastqCount,
  runs,
  workflowRuns,
  onNavigate,
  onProvisionDemo,
  demoBusy,
}: Props) {
  const completedQc = runs.filter((r) => r.state === 'completed').length;
  const completedWf = workflowRuns.filter((r) => r.state === 'completed').length;
  const recentRuns = [
    ...runs.map((r) => ({
      id: `qc-${r.id}`,
      label: `FASTQ quality control · Run ${r.id}`,
      state: r.state,
      created: r.created_at,
      tab: 'qc' as const,
    })),
    ...workflowRuns.map((w) => ({
      id: `wf-${w.id}`,
      label: `${w.workflow_kind.replace(/_/g, ' ')} · Run ${w.id}`,
      state: w.state,
      created: w.created_at,
      tab: 'workflows' as const,
    })),
  ]
    .sort((a, b) => b.created - a.created)
    .slice(0, 6);

  return (
    <div className="bento-grid" aria-label="Project overview">
      <article className="bento-stat sage span-3">
        <span>Samples</span>
        <strong>{samples.length}</strong>
        <small>Registered biological samples</small>
      </article>
      <article className="bento-stat blue span-3">
        <span>Files &amp; sequences</span>
        <strong>{fastqCount + files.length}</strong>
        <small>{fastqCount} FASTQ · {files.length} indexed or tabular</small>
      </article>
      <article className="bento-stat lavender span-3">
        <span>Reference genomes</span>
        <strong>{references.length}</strong>
        <small>{references.map((r) => r.assembly).join(', ') || 'None registered'}</small>
      </article>
      <article className="bento-stat peach span-3">
        <span>Completed analyses</span>
        <strong>{completedQc + completedWf > 0 ? completedQc + completedWf : '—'}</strong>
        <small>{completedQc} QC · {completedWf} scientific workflows</small>
      </article>

      <section className="paper span-8" aria-labelledby="overview-actions-heading">
        <header className="panel-head">
          <div>
            <h2 id="overview-actions-heading">{project.name}</h2>
            <p className="muted">Offline research workstation · all calculations run locally on your machine.</p>
          </div>
          <button type="button" onClick={onProvisionDemo} disabled={demoBusy}>
            {demoBusy ? 'Loading demo…' : 'Load offline demo project'}
          </button>
        </header>
        <div className="actions">
          <button type="button" className="primary" onClick={() => onNavigate('samples')}>Manage samples &amp; files</button>
          <button type="button" onClick={() => onNavigate('dataset_hub')}>Dataset Hub</button>
          <button type="button" onClick={() => onNavigate('qc')}>Quality control</button>
          <button type="button" onClick={() => onNavigate('seq_engine')}>Sequence engine</button>
          <button type="button" onClick={() => onNavigate('browser')}>Genome browser</button>
          <button type="button" onClick={() => onNavigate('variants')}>Variants &amp; ClinVar</button>
          <button type="button" onClick={() => onNavigate('expression')}>Gene expression</button>
          <button type="button" onClick={() => onNavigate('advanced')}>Advanced genetics</button>
          <button type="button" onClick={() => onNavigate('breeding')}>Precision breeding</button>
          <button type="button" onClick={() => onNavigate('cohort')}>Cohort explorer</button>
          <button type="button" onClick={() => onNavigate('comparative')}>Comparative genomics</button>
          <button type="button" onClick={() => onNavigate('evo_networks')}>Evolution &amp; networks</button>
          <button type="button" onClick={() => onNavigate('sci_ai')}>Scientific AI</button>
          <button type="button" onClick={() => onNavigate('workflows')}>Workflows</button>
          <button type="button" onClick={() => onNavigate('reports')}>Reports</button>
          <button type="button" onClick={() => onNavigate('assistant')}>Ask research assistant</button>
        </div>
      </section>

      <section className="paper span-4" aria-labelledby="overview-refs-heading">
        <h2 id="overview-refs-heading">Reference assemblies</h2>
        {references.length === 0 ? (
          <p className="inset">Register a reference FASTA under Samples &amp; Files to validate coordinates and alleles.</p>
        ) : (
          <ul className="data-list">
            {references.map((ref) => (
              <li key={ref.id}>
                <div>
                  <strong>{ref.assembly}</strong>
                  <small>{ref.name}{ref.accession ? ` · ${ref.accession}` : ''}</small>
                </div>
                <span className="badge ok">{ref.index_path ? 'Indexed' : 'Unindexed'}</span>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="paper span-12" aria-labelledby="overview-activity-heading">
        <header className="panel-head">
          <h2 id="overview-activity-heading">Recent analysis runs</h2>
        </header>
        {recentRuns.length === 0 ? (
          <p className="inset">No analysis runs recorded in this project yet. Import a dataset or run a workflow to see results here.</p>
        ) : (
          <ul className="data-list">
            {recentRuns.map((item) => (
              <li key={item.id}>
                <div>
                  <strong>{item.label}</strong>
                  <small>Started {new Date(item.created * 1000).toLocaleString()}</small>
                </div>
                <div className="actions" style={{ marginTop: 0 }}>
                  <span className={`badge ${item.state === 'completed' ? 'ok' : item.state === 'failed' ? 'warn-b' : 'info'}`}>
                    {item.state}
                  </span>
                  <button type="button" onClick={() => onNavigate(item.tab)}>Open</button>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
