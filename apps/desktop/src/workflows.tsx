import { useEffect, useState } from 'react';
import { api, explain } from './api';
import { DagStudioPanel } from './dag-studio-panel';
import type { Dataset, ExternalToolStatus, Format, GiabBenchmarkResult, ProjectFile, StratifiedMetrics, WorkflowRun } from './api';

type Props = {
  projectId: number;
  datasets: Dataset[];
  files: ProjectFile[];
  workflowRuns: WorkflowRun[];
  onChanged: () => Promise<void>;
};

export function Workflows({ projectId, datasets, files, workflowRuns, onChanged }: Props) {
  const vcfFiles = files.filter((f) => f.kind === 'vcf');
  const bedFiles = files.filter((f) => f.kind === 'bed');

  const defaultCalls = vcfFiles.find((f) => f.name.includes('calls')) ?? vcfFiles[0];
  const defaultTruth = vcfFiles.find((f) => f.name.includes('truth')) ?? vcfFiles[1] ?? vcfFiles[0];
  const [callsId, setCallsId] = useState<string>(defaultCalls?.id.toString() ?? '');
  const [truthId, setTruthId] = useState<string>(defaultTruth?.id.toString() ?? '');
  const [bedId, setBedId] = useState<string>(bedFiles[0]?.id.toString() ?? '');
  const [region, setRegion] = useState('chr20:10100001-10200000');
  const [assembly, setAssembly] = useState('GRCh38 chr20');

  const [benchmarkResult, setBenchmarkResult] = useState<GiabBenchmarkResult | null>(null);
  const [tools, setTools] = useState<ExternalToolStatus | null>(null);
  const [selectedRun, setSelectedRun] = useState<WorkflowRun | null>(null);
  const [exportFormat, setExportFormat] = useState<Format>('html');
  const [busy, setBusy] = useState('');
  const [error, setError] = useState('');
  const [note, setNote] = useState('');

  useEffect(() => {
    setCallsId((cur) => (vcfFiles.some((f) => String(f.id) === cur) ? cur : (defaultCalls?.id.toString() ?? '')));
    setTruthId((cur) => (vcfFiles.some((f) => String(f.id) === cur) ? cur : (defaultTruth?.id.toString() ?? '')));
    setBedId((cur) => (bedFiles.some((f) => String(f.id) === cur) ? cur : (bedFiles[0]?.id.toString() ?? '')));
    void api.detectExternalTools().then(setTools).catch(() => {});
  }, [projectId, files]);

  async function runBenchmark() {
    if (!callsId || !truthId || !bedId) return;
    setError('');
    setNote('');
    setBusy('Running GIAB allele concordance benchmark…');
    try {
      const [run, res] = await api.runGiabBenchmark(
        projectId,
        Number(callsId),
        Number(truthId),
        Number(bedId),
        region.trim(),
        assembly.trim(),
      );
      setBenchmarkResult(res);
      setSelectedRun(run);
      setNote(`Benchmark completed across ${res.confident_bases.toLocaleString()} confident bases.`);
      await onChanged();
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  async function exportRun(runId: number) {
    setError('');
    setNote('');
    setBusy('Exporting workflow report…');
    try {
      if (await api.exportWorkflowReport(projectId, runId, exportFormat)) {
        setNote('Workflow report saved.');
      }
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  const fmtRatio = (val: number | null) => (val === null ? 'Undefined (0/0)' : val.toFixed(4));

  const renderMetricRow = (label: string, m: StratifiedMetrics) => (
    <tr key={label}>
      <th scope="row">{label}</th>
      <td>{m.tp}</td>
      <td>{m.fp}</td>
      <td>{m.fn_count}</td>
      <td>{fmtRatio(m.precision)}</td>
      <td>{fmtRatio(m.recall)}</td>
      <td>{fmtRatio(m.f1)}</td>
    </tr>
  );

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      {busy && <p className="notice" role="status">{busy}</p>}
      {note && <p className="notice" role="status">{note}</p>}
      {error && <p className="notice alert" role="alert">{error}</p>}

      <section className="paper" aria-labelledby="giab-heading">
        <header className="panel-head">
          <div>
            <h2 id="giab-heading">GIAB regional variant benchmark</h2>
            <p className="muted">Compare normalized calls against a separate GIAB truth VCF inside clipped confidence BED regions.</p>
          </div>
        </header>

        {vcfFiles.length < 2 || bedFiles.length === 0 ? (
          <p className="inset">Register a query calls VCF, a separate GIAB truth VCF, and a confidence BED under Samples &amp; Files (or load the offline demo project).</p>
        ) : (
          <div className="form-grid" style={{ marginTop: 12 }}>
            <div className="field">
              <label htmlFor="giab-calls">Query calls VCF</label>
              <select id="giab-calls" value={callsId} onChange={(e) => setCallsId(e.target.value)}>
                {vcfFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
              </select>
            </div>
            <div className="field">
              <label htmlFor="giab-truth">Truth VCF</label>
              <select id="giab-truth" value={truthId} onChange={(e) => setTruthId(e.target.value)}>
                {vcfFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
              </select>
            </div>
            <div className="field">
              <label htmlFor="giab-bed">Confidence BED</label>
              <select id="giab-bed" value={bedId} onChange={(e) => setBedId(e.target.value)}>
                {bedFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
              </select>
            </div>
            <div className="field">
              <label htmlFor="giab-region">Benchmark region</label>
              <input id="giab-region" value={region} onChange={(e) => setRegion(e.target.value)} />
            </div>
            <div className="field">
              <label htmlFor="giab-asm">Assembly</label>
              <input id="giab-asm" value={assembly} onChange={(e) => setAssembly(e.target.value)} />
            </div>
            <div>
              <button type="button" className="primary" onClick={() => void runBenchmark()} disabled={Boolean(busy)}>Run GIAB benchmark</button>
            </div>
          </div>
        )}

        {benchmarkResult && (
          <div style={{ marginTop: 14, display: 'grid', gap: 10 }}>
            <p>
              <strong>{benchmarkResult.region}</strong> ({benchmarkResult.assembly}) ·{' '}
              <strong>{benchmarkResult.confident_bases.toLocaleString()}</strong> confident bases ·{' '}
              {benchmarkResult.excluded_complex_records} complex/symbolic record(s) excluded
            </p>
            <div className="table-region">
              <table>
                <caption>Stratified concordance metrics</caption>
                <thead>
                  <tr>
                    <th scope="col">Variant class</th>
                    <th scope="col">TP</th>
                    <th scope="col">FP</th>
                    <th scope="col">FN</th>
                    <th scope="col">Precision</th>
                    <th scope="col">Recall</th>
                    <th scope="col">F1</th>
                  </tr>
                </thead>
                <tbody>
                  {renderMetricRow('SNV', benchmarkResult.snv)}
                  {renderMetricRow('Indel', benchmarkResult.indel)}
                </tbody>
              </table>
            </div>
            <ul className="muted">
              {benchmarkResult.limitations.map((l) => <li key={l}>{l}</li>)}
            </ul>
          </div>
        )}
      </section>

      <section className="paper" aria-labelledby="wf-history-heading">
        <header className="panel-head">
          <div>
            <h2 id="wf-history-heading">Workflow job queue</h2>
            <p className="muted">Persisted execution history, cancellation state, and logs behind disclosure.</p>
          </div>
          {tools && (
            <span className="badge info">
              Tools: {tools.samtools ? 'samtools ✓' : 'samtools —'} · {tools.minimap2 ? 'minimap2 ✓' : 'minimap2 —'} · {tools.pydeseq2 ? 'PyDESeq2 ✓' : 'PyDESeq2 —'}
            </span>
          )}
        </header>

        {workflowRuns.length === 0 ? (
          <p className="inset">No workflow runs in this project yet.</p>
        ) : (
          <ul className="data-list">
            {workflowRuns.map((run) => (
              <li key={run.id}>
                <div>
                  <strong>{run.workflow_kind.replace(/_/g, ' ')} · Run {run.id}</strong>
                  <small>{run.stage_label} · {run.workflow_version}{run.error ? ` · ${run.error}` : ''}</small>
                </div>
                <div className="actions" style={{ marginTop: 0 }}>
                  <span className={`badge ${run.state === 'completed' ? 'ok' : run.state === 'failed' ? 'warn-b' : 'info'}`}>{run.state}</span>
                  {(run.state === 'queued' || run.state === 'running') && (
                    <button type="button" onClick={() => void api.cancelWorkflow(projectId, run.id).then(onChanged)}>Cancel</button>
                  )}
                  <button type="button" onClick={() => setSelectedRun(run)}>Inspect &amp; export</button>
                </div>
              </li>
            ))}
          </ul>
        )}

        {selectedRun && (
          <div className="paper-subtle" style={{ marginTop: 14 }}>
            <header className="panel-head">
              <h3>Run {selectedRun.id} · {selectedRun.workflow_kind}</h3>
              <div className="actions" style={{ marginTop: 0 }}>
                <label htmlFor="wf-fmt">Format</label>
                <select id="wf-fmt" value={exportFormat} onChange={(e) => setExportFormat(e.target.value as Format)}>
                  <option value="html">HTML</option>
                  <option value="json">JSON</option>
                  <option value="csv">CSV</option>
                </select>
                <button type="button" className="primary" onClick={() => void exportRun(selectedRun.id)} disabled={Boolean(busy)}>Export report</button>
              </div>
            </header>
            <details style={{ marginTop: 8 }}>
              <summary>Execution logs &amp; parameters</summary>
              <p className="mono">{selectedRun.params_json}</p>
              <p className="mono" style={{ marginTop: 6 }}>{selectedRun.logs_json}</p>
            </details>
          </div>
        )}
      </section>

      <DagStudioPanel key={projectId} projectId={projectId} datasets={datasets} onChanged={onChanged} />
    </div>
  );
}
