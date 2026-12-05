import { useState } from 'react';
import { api, explain } from './api';
import { MultiQcPanel } from './multiqc-panel';
import type { Dataset, Format, Report, Run, WorkflowRun } from './api';

type Props = {
  projectId: number;
  projectName: string;
  runs: Run[];
  workflowRuns: WorkflowRun[];
  datasets: Dataset[];
};

export function Reports({ projectId, projectName, runs, workflowRuns, datasets }: Props) {
  const [format, setFormat] = useState<Format>('html');
  const [previewQc, setPreviewQc] = useState<Report | null>(null);
  const [previewWf, setPreviewWf] = useState<WorkflowRun | null>(null);
  const [busy, setBusy] = useState('');
  const [error, setError] = useState('');
  const [note, setNote] = useState('');

  const completedQc = runs.filter((r) => r.state === 'completed');
  const completedWf = workflowRuns.filter((w) => w.state === 'completed');

  async function exportQc(runId: number) {
    setError('');
    setNote('');
    setBusy('Exporting QC report…');
    try {
      if (await api.export(projectId, runId, format)) {
        setNote(`Saved QC Run ${runId} report (${format.toUpperCase()}).`);
      }
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  async function inspectQc(runId: number) {
    setError('');
    setPreviewWf(null);
    setBusy('Loading QC provenance…');
    try {
      setPreviewQc(await api.report(projectId, runId));
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  async function exportWf(runId: number) {
    setError('');
    setNote('');
    setBusy('Exporting workflow report…');
    try {
      if (await api.exportWorkflowReport(projectId, runId, format)) {
        setNote(`Saved Workflow Run ${runId} report (${format.toUpperCase()}).`);
      }
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      {busy && <p className="notice" role="status">{busy}</p>}
      {note && <p className="notice" role="status">{note}</p>}
      {error && <p className="notice alert" role="alert">{error}</p>}

      <section className="paper" aria-labelledby="reports-export-heading">
        <header className="panel-head">
          <div>
            <h2 id="reports-export-heading">Completed analyses for {projectName}</h2>
            <p className="muted">Export offline HTML, JSON, or formula-safe CSV reports linked to completed local runs.</p>
          </div>
          <div className="actions" style={{ marginTop: 0 }}>
            <label htmlFor="reports-format">Format</label>
            <select id="reports-format" value={format} onChange={(e) => setFormat(e.target.value as Format)}>
              <option value="html">HTML</option>
              <option value="json">JSON</option>
              <option value="csv">CSV</option>
            </select>
          </div>
        </header>

        {completedQc.length === 0 && completedWf.length === 0 ? (
          <p className="inset">No completed analyses to export yet. Run Quality control or a Workflow first.</p>
        ) : (
          <div className="table-region" style={{ marginTop: 12 }}>
            <table>
              <thead>
                <tr>
                  <th scope="col">Run</th>
                  <th scope="col">Category</th>
                  <th scope="col">Input / stage</th>
                  <th scope="col">Completed</th>
                  <th scope="col">Actions</th>
                </tr>
              </thead>
              <tbody>
                {completedQc.map((run) => {
                  const ds = datasets.find((d) => d.id === run.artifact_id);
                  return (
                    <tr key={`qc-${run.id}`}>
                      <th scope="row" className="num">QC-{run.id}</th>
                      <td><span className="badge ok">FASTQ QC</span></td>
                      <td>{ds?.name ?? `Artifact ${run.artifact_id}`}</td>
                      <td className="num">{run.finished_at ? new Date(run.finished_at * 1000).toLocaleString() : '—'}</td>
                      <td>
                        <div className="actions" style={{ marginTop: 0 }}>
                          <button type="button" onClick={() => void inspectQc(run.id)} disabled={Boolean(busy)}>Inspect</button>
                          <button type="button" className="primary" onClick={() => void exportQc(run.id)} disabled={Boolean(busy)}>Export report</button>
                        </div>
                      </td>
                    </tr>
                  );
                })}
                {completedWf.map((run) => (
                  <tr key={`wf-${run.id}`}>
                    <th scope="row" className="num">WF-{run.id}</th>
                    <td><span className="badge info">{run.workflow_kind.replace(/_/g, ' ')}</span></td>
                    <td>{run.stage_label || run.workflow_version}</td>
                    <td className="num">{run.finished_at ? new Date(run.finished_at * 1000).toLocaleString() : '—'}</td>
                    <td>
                      <div className="actions" style={{ marginTop: 0 }}>
                        <button type="button" onClick={() => { setPreviewQc(null); setPreviewWf(run); }}>Inspect</button>
                        <button type="button" className="primary" onClick={() => void exportWf(run.id)} disabled={Boolean(busy)}>Export report</button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>

      {previewQc && (
        <section className="paper" aria-label="QC report provenance preview">
          <header className="panel-head">
            <h3>QC Run {previewQc.run_id} · {previewQc.input.name}</h3>
            <button type="button" onClick={() => setPreviewQc(null)}>Close preview</button>
          </header>
          <dl className="provenance" style={{ marginTop: 12 }}>
            <dt>Reads</dt><dd className="num">{previewQc.metrics.reads.toLocaleString()}</dd>
            <dt>Bases</dt><dd className="num">{previewQc.metrics.bases.toLocaleString()}</dd>
            <dt>GC fraction</dt><dd className="num">{previewQc.metrics.gc_fraction === null ? 'Undefined' : `${(100 * previewQc.metrics.gc_fraction).toFixed(2)}%`}</dd>
            <dt>Mean Phred</dt><dd className="num">{previewQc.metrics.mean_phred.toFixed(2)}</dd>
            <dt>Method</dt><dd>{previewQc.method} (v{previewQc.software_version})</dd>
            <dt>Input SHA-256</dt><dd className="hash">{previewQc.input.sha256}</dd>
          </dl>
        </section>
      )}

      {previewWf && (
        <section className="paper" aria-label="Workflow report provenance preview">
          <header className="panel-head">
            <h3>Workflow Run {previewWf.id} · {previewWf.workflow_kind.replace(/_/g, ' ')}</h3>
            <button type="button" onClick={() => setPreviewWf(null)}>Close preview</button>
          </header>
          <dl className="provenance" style={{ marginTop: 12 }}>
            <dt>Version</dt><dd>{previewWf.workflow_version}</dd>
            <dt>Parameters</dt><dd className="mono">{previewWf.params_json}</dd>
            <dt>Logs</dt><dd className="mono">{previewWf.logs_json}</dd>
          </dl>
        </section>
      )}

      <MultiQcPanel projectId={projectId} />
    </div>
  );
}
