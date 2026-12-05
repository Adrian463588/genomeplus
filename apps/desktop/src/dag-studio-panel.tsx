import { useEffect, useState } from 'react';
import {
  api,
  explain,
  type DagExecutionResult,
  type DagSpec,
  type WorkflowCheckpoint,
} from './api';

const DEFAULT_DAG_SPEC: DagSpec = {
  dag_run_id: 'pipeline-v1',
  title: 'WGS Variant + MultiQC DAG',
  nodes: [
    { id: 'qc', kind: 'fastq_qc', depends_on: [], params: { q_min: '20' }, simulate_cancel: false },
    { id: 'align', kind: 'seq_align', depends_on: ['qc'], params: { preset: 'illumina' }, simulate_cancel: false },
    { id: 'variants', kind: 'call_variants', depends_on: ['align'], params: { model: 'WGS' }, simulate_cancel: false },
    { id: 'multiqc', kind: 'aggregate_report', depends_on: ['variants'], params: {}, simulate_cancel: false },
  ],
};

export function DagStudioPanel({ projectId }: { projectId: number }) {
  const [specJson, setSpecJson] = useState<string>(() => JSON.stringify(DEFAULT_DAG_SPEC, null, 2));
  const [execResult, setExecResult] = useState<DagExecutionResult | null>(null);
  const [checkpoints, setCheckpoints] = useState<WorkflowCheckpoint[]>([]);
  const [busy, setBusy] = useState('');
  const [error, setError] = useState('');

  useEffect(() => {
    setExecResult(null);
    setError('');
    void api.dagListCheckpoints(projectId).then(setCheckpoints).catch(() => {});
  }, [projectId]);

  async function runDag(validateOnly: boolean) {
    setError('');
    setBusy(validateOnly ? 'Validating DAG topology…' : 'Executing / resuming DAG checkpoints…');
    try {
      const parsed = JSON.parse(specJson) as DagSpec;
      if (validateOnly) {
        const val = await api.dagValidateSpec(parsed);
        setExecResult({
          dag_run_id: parsed.dag_run_id,
          title: `${parsed.title} (validated order: ${val.topological_order.join(' -> ')})`,
          topological_order: val.topological_order,
          completed_count: 0,
          reused_count: 0,
          cancelled_count: 0,
          executions: [],
        });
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
    <section className="paper" aria-labelledby="dag-studio-heading">
      <header className="panel-head">
        <div>
          <h2 id="dag-studio-heading">Typed DAG Workflow Studio &amp; Checkpoints</h2>
          <p className="muted">
            Clean-room OwnGenome DAG scheduler · Topological cycle guard, SHA-256 checkpoint resume &amp; descendant cancellation (zero Docker)
          </p>
        </div>
        {busy && <span className="badge">{busy}</span>}
      </header>

      {error && <div className="notice alert" role="alert">{error}</div>}

      <div className="field">
        <label htmlFor="dag-spec-json">DAG Specification JSON</label>
        <textarea id="dag-spec-json" rows={8} value={specJson} onChange={(e) => setSpecJson(e.target.value)} />
      </div>

      <div className="actions">
        <button className="primary" type="button" disabled={Boolean(busy)} onClick={() => void runDag(false)}>
          Execute / Resume DAG
        </button>
        <button type="button" disabled={Boolean(busy)} onClick={() => void runDag(true)}>
          Validate Topology
        </button>
      </div>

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
                  <td>{cp.status}</td>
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
