import { useEffect, useState } from 'react';
import {
  api,
  explain,
  type Dataset,
  type DagExecutionResult,
  type DagSpec,
  type WorkflowCheckpoint,
} from './api';

const DEFAULT_DAG_SPEC: DagSpec = {
  dag_run_id: 'pipeline-v1',
  title: 'FASTQ QC and summary',
  nodes: [
    { id: 'qc', kind: 'fastq_qc', depends_on: [], params: {}, simulate_cancel: false },
    { id: 'multiqc', kind: 'aggregate_report', depends_on: ['qc'], params: {}, simulate_cancel: false },
  ],
};

export function DagStudioPanel({ projectId, datasets }: { projectId: number; datasets: Dataset[] }) {
  const [artifactId, setArtifactId] = useState('');
  const [customSpec, setCustomSpec] = useState<string | null>(null);
  const [validatedOrder, setValidatedOrder] = useState<string[]>([]);
  const [execResult, setExecResult] = useState<DagExecutionResult | null>(null);
  const [checkpoints, setCheckpoints] = useState<WorkflowCheckpoint[]>([]);
  const [busy, setBusy] = useState('');
  const [error, setError] = useState('');
  const selectedId = datasets.some((dataset) => String(dataset.id) === artifactId) ? artifactId : '';
  const specJson = customSpec ?? JSON.stringify({
    ...DEFAULT_DAG_SPEC,
    dag_run_id: selectedId ? `fastq-qc-${selectedId}` : DEFAULT_DAG_SPEC.dag_run_id,
    nodes: DEFAULT_DAG_SPEC.nodes.map((node) => node.kind === 'fastq_qc' && selectedId
      ? { ...node, params: { artifact_id: selectedId } }
      : node),
  }, null, 2);

  useEffect(() => {
    setExecResult(null);
    setError('');
    let current = true;
    void api.dagListCheckpoints(projectId)
      .then((rows) => { if (current) setCheckpoints(rows); })
      .catch((reason: unknown) => { if (current) setError(explain(reason)); });
    return () => { current = false; };
  }, [projectId]);

  async function runDag(validateOnly: boolean) {
    setError('');
    setExecResult(null);
    setValidatedOrder([]);
    setBusy(validateOnly ? 'Validating DAG topology…' : 'Executing / resuming DAG checkpoints…');
    try {
      const parsed = JSON.parse(specJson) as DagSpec;
      if (validateOnly) {
        const val = await api.dagValidateSpec(parsed);
        setValidatedOrder(val.topological_order);
      } else {
        const res = await api.dagExecuteOrResume(projectId, parsed);
        setExecResult(res);
        setCheckpoints(await api.dagListCheckpoints(projectId));
      }
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy('');
    }
  }

  return (
    <section className="paper dag-studio" aria-labelledby="dag-studio-heading">
      <header className="panel-head">
        <div>
          <h2 id="dag-studio-heading">Typed DAG Workflow Studio &amp; Checkpoints</h2>
          <p className="muted">
            Run quality control on an imported FASTQ and resume from verified checkpoints.
          </p>
        </div>
        {busy && <span className="badge">{busy}</span>}
      </header>

      {error && <div id="dag-error" className="notice alert" role="alert">{error}</div>}

      <div className="field">
        <label htmlFor="dag-fastq">Project FASTQ</label>
        <select id="dag-fastq" value={selectedId} disabled={Boolean(busy) || datasets.length === 0 || customSpec !== null}
          aria-describedby="dag-fastq-help" onChange={(event) => setArtifactId(event.target.value)}>
          <option value="">Choose an imported FASTQ</option>
          {datasets.map((dataset) => <option key={dataset.id} value={dataset.id}>{dataset.name}</option>)}
        </select>
        <p id="dag-fastq-help" className="muted">
          {datasets.length === 0 ? 'Import a FASTQ in Samples & Files to run QC.' : 'The selected file populates the workflow template.'}
        </p>
      </div>

      <details>
        <summary>Advanced DAG specification</summary>
        <div className="field">
          <label htmlFor="dag-spec-json">DAG Specification JSON</label>
          <textarea id="dag-spec-json" rows={8} disabled={Boolean(busy)} value={specJson}
            aria-describedby={error ? 'dag-error' : undefined} onChange={(e) => setCustomSpec(e.target.value)} />
        </div>
        {customSpec !== null && <button type="button" disabled={Boolean(busy)} onClick={() => setCustomSpec(null)}>Use project FASTQ template</button>}
      </details>

      <div className="actions">
        <button className="primary" type="button" disabled={Boolean(busy) || (!selectedId && customSpec === null)} onClick={() => void runDag(false)}>
          Execute / Resume DAG
        </button>
        <button type="button" disabled={Boolean(busy)} onClick={() => void runDag(true)}>
          Validate Topology
        </button>
      </div>

      {validatedOrder.length > 0 && <div className="notice" role="status">Validated order: {validatedOrder.join(' → ')}</div>}

      {execResult && (
        <div className="notice" role="status">
          Run: <strong>{execResult.dag_run_id}</strong> · Order: {execResult.topological_order.join(' -> ')} · Completed: {execResult.completed_count} · Reused checkpoints: {execResult.reused_count} · Cancelled: {execResult.cancelled_count}
        </div>
      )}

      {checkpoints.length === 0 ? (
        <p className="inset">No persisted DAG checkpoints yet. Execute a DAG run above to store SHA-256 checkpoints.</p>
      ) : (
        <div className="table-region">
          <table>
            <thead>
              <tr>
                <th>DAG Run</th>
                <th>Node</th>
                <th>Status</th>
                <th>Input SHA-256</th>
                <th>Output SHA-256</th>
              </tr>
            </thead>
            <tbody>
              {checkpoints.map((cp) => (
                <tr key={cp.id}>
                  <td>{cp.dag_run_id}</td>
                  <td>{cp.node_id}</td>
                  <td>{cp.status === 'plan_only' ? 'Plan only' : cp.status}</td>
                  <td><code>{cp.input_digest.slice(0, 12)}…</code></td>
                  <td><code>{cp.output_digest ? `${cp.output_digest.slice(0, 12)}…` : '—'}</code></td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </section>
  );
}
