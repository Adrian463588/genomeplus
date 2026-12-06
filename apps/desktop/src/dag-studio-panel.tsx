import { useEffect, useRef, useState } from 'react';
import {
  api,
  explain,
  type DagActiveRun,
  type DagExecutionResult,
  type DagSpec,
  type Dataset,
  type WorkflowCheckpoint,
} from './api';

type WorkflowTemplate = 'fastq_qc' | 'hg002_chr20';

const DEFAULT_DAG_SPEC: DagSpec = {
  dag_run_id: 'pipeline-v1',
  title: 'FASTQ QC and summary',
  nodes: [
    { id: 'qc', kind: 'fastq_qc', depends_on: [], params: {}, simulate_cancel: false },
    { id: 'multiqc', kind: 'aggregate_report', depends_on: ['qc'], params: {}, simulate_cancel: false },
  ],
};

const HG002_DAG_SPEC: DagSpec = {
  dag_run_id: 'hg002-chr20',
  title: 'HG002 chr20 alignment and variant calling',
  nodes: [
    { id: 'align', kind: 'seq_align', depends_on: [], params: { profile: 'hg002_chr20' }, simulate_cancel: false },
    { id: 'variants', kind: 'call_variants', depends_on: ['align'], params: {}, simulate_cancel: false },
  ],
};

function runtimeStatusLabel(activeRun: DagActiveRun | null, busy: string): string {
  if (activeRun) {
    if (activeRun.state === 'cancelling') return 'Cancelling workflow…';
    if (activeRun.state === 'committing') return 'Committing workflow…';
    return 'Running workflow…';
  }
  return busy;
}

function isCancelledMessage(message: string): boolean {
  const lower = message.toLowerCase();
  return lower.includes('cancelled') || lower.includes('canceled');
}

export function DagStudioPanel({
  projectId,
  datasets,
  onChanged,
}: {
  projectId: number;
  datasets: Dataset[];
  onChanged?: () => void | Promise<void>;
}) {
  const [template, setTemplate] = useState<WorkflowTemplate>('fastq_qc');
  const [artifactId, setArtifactId] = useState('');
  const [customSpec, setCustomSpec] = useState<string | null>(null);
  const [validatedOrder, setValidatedOrder] = useState<string[]>([]);
  const [execResult, setExecResult] = useState<DagExecutionResult | null>(null);
  const [checkpoints, setCheckpoints] = useState<WorkflowCheckpoint[]>([]);
  const [activeRun, setActiveRun] = useState<DagActiveRun | null>(null);
  const [busy, setBusy] = useState('');
  const [statusNotice, setStatusNotice] = useState('');
  const [error, setError] = useState('');

  const inFlightRef = useRef(false);
  const cancelRequestedRef = useRef(false);
  const prevActiveRef = useRef<DagActiveRun | null>(null);

  const selectedId = datasets.some((dataset) => String(dataset.id) === artifactId) ? artifactId : '';
  const templateSpec: DagSpec = template === 'hg002_chr20'
    ? HG002_DAG_SPEC
    : {
      ...DEFAULT_DAG_SPEC,
      dag_run_id: selectedId ? `fastq-qc-${selectedId}` : DEFAULT_DAG_SPEC.dag_run_id,
      nodes: DEFAULT_DAG_SPEC.nodes.map((node) => (node.kind === 'fastq_qc' && selectedId
        ? { ...node, params: { artifact_id: selectedId } }
        : node)),
    };
  const specJson = customSpec ?? JSON.stringify(templateSpec, null, 2);

  const running = Boolean(busy) || activeRun !== null;
  const canExecute = !running && (customSpec !== null || template === 'hg002_chr20' || Boolean(selectedId));
  const statusBadge = runtimeStatusLabel(activeRun, busy);

  useEffect(() => {
    setExecResult(null);
    setValidatedOrder([]);
    setStatusNotice('');
    setError('');
    setBusy('');
    setActiveRun(null);
    inFlightRef.current = false;
    cancelRequestedRef.current = false;
    prevActiveRef.current = null;
    let current = true;

    void Promise.all([api.dagListCheckpoints(projectId), api.dagActiveRun(projectId)])
      .then(([rows, active]) => {
        if (!current) return;
        setCheckpoints(rows);
        setActiveRun(active);
        if (active) {
          setTemplate((prev) => (active.dag_run_id === 'hg002-chr20' ? 'hg002_chr20' : prev));
        }
      })
      .catch((reason: unknown) => {
        if (current) setError(explain(reason));
      });

    return () => {
      current = false;
    };
  }, [projectId]);

  useEffect(() => {
    const previous = prevActiveRef.current;
    prevActiveRef.current = activeRun;
    if (previous !== null && activeRun === null && !inFlightRef.current) {
      const wasCancelled = previous.state === 'cancelling' || cancelRequestedRef.current;
      cancelRequestedRef.current = false;
      void api.dagListCheckpoints(projectId)
        .then((rows) => {
          setCheckpoints(rows);
          setStatusNotice(wasCancelled
            ? 'Workflow cancelled. Completed checkpoints stay available.'
            : 'Workflow finished. Checkpoints updated.');
          void onChanged?.();
        })
        .catch((reason: unknown) => setError(explain(reason)));
    }
  }, [activeRun, onChanged, projectId]);

  const shouldPoll = activeRun !== null || busy.startsWith('Running');
  useEffect(() => {
    if (!shouldPoll) return undefined;
    let current = true;
    const poll = () => {
      void api.dagActiveRun(projectId)
        .then((next) => {
          if (current) setActiveRun(next);
        })
        .catch(() => {
          // Transient polling failures resolve on the next tick or outer command completion.
        });
    };
    poll();
    const timer = window.setInterval(poll, 250);
    return () => {
      current = false;
      window.clearInterval(timer);
    };
  }, [projectId, shouldPoll]);

  async function runDag(validateOnly: boolean) {
    setError('');
    setStatusNotice('');
    setExecResult(null);
    setValidatedOrder([]);
    if (validateOnly) {
      setBusy('Validating DAG topology…');
      try {
        const parsed = JSON.parse(specJson) as DagSpec;
        const val = await api.dagValidateSpec(parsed);
        setValidatedOrder(val.topological_order);
      } catch (reason) {
        setError(explain(reason));
      } finally {
        setBusy('');
      }
      return;
    }

    inFlightRef.current = true;
    cancelRequestedRef.current = false;
    setBusy('Running workflow…');
    try {
      const parsed = JSON.parse(specJson) as DagSpec;
      const res = await api.dagExecuteOrResume(projectId, parsed);
      setExecResult(res);
      setCheckpoints(await api.dagListCheckpoints(projectId));
      await onChanged?.();
    } catch (reason) {
      const message = explain(reason);
      if (cancelRequestedRef.current || isCancelledMessage(message)) {
        setStatusNotice('Workflow cancelled. Completed checkpoints stay available.');
        try {
          setCheckpoints(await api.dagListCheckpoints(projectId));
        } catch {
          // Ignore secondary list error after cancellation.
        }
      } else {
        setError(message);
      }
    } finally {
      inFlightRef.current = false;
      cancelRequestedRef.current = false;
      setBusy('');
      try {
        setActiveRun(await api.dagActiveRun(projectId));
      } catch {
        setActiveRun(null);
      }
    }
  }

  async function cancelActiveRun() {
    if (!activeRun || activeRun.state !== 'running') return;
    setError('');
    cancelRequestedRef.current = true;
    try {
      const cancelled = await api.dagCancelRun(projectId, activeRun.attempt_id);
      if (cancelled) {
        setActiveRun((prev) => (prev && prev.attempt_id === activeRun.attempt_id
          ? { ...prev, state: 'cancelling' }
          : prev));
        setStatusNotice('Cancelling workflow… Completed checkpoints stay available.');
      }
    } catch (reason) {
      setError(explain(reason));
    }
  }

  return (
    <section className="paper dag-studio" aria-labelledby="dag-studio-heading">
      <header className="panel-head">
        <div>
          <h2 id="dag-studio-heading">Typed DAG Workflow Studio &amp; Checkpoints</h2>
          <p className="muted">
            Run quality control on an imported FASTQ or HG002 chr20 alignment and variant calling, and resume from verified checkpoints.
          </p>
        </div>
        {statusBadge && <span className="badge" role="status">{statusBadge}</span>}
      </header>

      {error && <div id="dag-error" className="notice alert" role="alert">{error}</div>}
      {statusNotice && !error && <div className="notice" role="status">{statusNotice}</div>}

      <div className="field">
        <label htmlFor="dag-template">Workflow template</label>
        <select
          id="dag-template"
          value={template}
          disabled={running || customSpec !== null}
          onChange={(event) => {
            setTemplate(event.target.value as WorkflowTemplate);
            setError('');
            setStatusNotice('');
            setExecResult(null);
          }}
        >
          <option value="fastq_qc">FASTQ QC and summary</option>
          <option value="hg002_chr20">HG002 chr20 alignment and variant calling</option>
        </select>
      </div>

      {template === 'fastq_qc' ? (
        <div className="field">
          <label htmlFor="dag-fastq">Project FASTQ</label>
          <select
            id="dag-fastq"
            value={selectedId}
            disabled={running || datasets.length === 0 || customSpec !== null}
            aria-describedby="dag-fastq-help"
            onChange={(event) => setArtifactId(event.target.value)}
          >
            <option value="">Choose an imported FASTQ</option>
            {datasets.map((dataset) => <option key={dataset.id} value={dataset.id}>{dataset.name}</option>)}
          </select>
          <p id="dag-fastq-help" className="muted">
            {datasets.length === 0 ? 'Import a FASTQ in Samples & Files to run QC.' : 'The selected file populates the workflow template.'}
          </p>
        </div>
      ) : (
        <p className="muted">
          Aligns the verified public HG002 GRCh38 chr20 subset and calls small variants with pinned local HTS tools. Outputs publish only on commit.
        </p>
      )}

      <details>
        <summary>Advanced DAG specification</summary>
        <div className="field">
          <label htmlFor="dag-spec-json">DAG Specification JSON</label>
          <textarea
            id="dag-spec-json"
            rows={8}
            disabled={running}
            value={specJson}
            aria-describedby={error ? 'dag-error' : undefined}
            onChange={(event) => setCustomSpec(event.target.value)}
          />
        </div>
        {customSpec !== null && (
          <button type="button" disabled={running} onClick={() => setCustomSpec(null)}>
            Use workflow template
          </button>
        )}
      </details>

      <div className="actions">
        <button className="primary" type="button" disabled={!canExecute} onClick={() => void runDag(false)}>
          Execute / Resume DAG
        </button>
        <button type="button" disabled={running} onClick={() => void runDag(true)}>
          Validate Topology
        </button>
        {activeRun && (
          <button
            type="button"
            disabled={activeRun.state !== 'running'}
            onClick={() => void cancelActiveRun()}
          >
            Cancel workflow
          </button>
        )}
      </div>

      {activeRun && (
        <p className="muted">
          Attempt #{activeRun.attempt_id} ({activeRun.dag_run_id}). Completed checkpoints stay available.
        </p>
      )}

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
