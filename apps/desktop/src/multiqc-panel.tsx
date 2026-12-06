import { useState } from 'react';
import { api, explain, type MultiQcReportPayload } from './api';

export function MultiQcPanel({ projectId }: { projectId: number }) {
  const [fmt, setFmt] = useState<'html' | 'json' | 'csv'>('html');
  const [payload, setPayload] = useState<MultiQcReportPayload | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  async function generateReport(nextFmt: 'html' | 'json' | 'csv') {
    setFmt(nextFmt);
    setBusy(true);
    setError('');
    try {
      const res = await api.dagExportMultiqcReport(projectId, nextFmt);
      setPayload(res);
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="paper" aria-labelledby="multiqc-heading">
      <header className="panel-head">
        <div>
          <h2 id="multiqc-heading">Unified MultiQC Checkpoint Report</h2>
          <p className="muted">Consistent HTML, JSON, and CSV provenance digest bundle across persisted workflow checkpoints</p>
        </div>
        {busy && <span className="badge">Building {fmt.toUpperCase()}…</span>}
      </header>

      {error && <div className="notice alert" role="alert">{error}</div>}

      <div className="actions">
        <button className="primary" type="button" disabled={busy} onClick={() => void generateReport('html')}>
          Synthesize HTML
        </button>
        <button type="button" disabled={busy} onClick={() => void generateReport('json')}>
          Synthesize JSON
        </button>
        <button type="button" disabled={busy} onClick={() => void generateReport('csv')}>
          Synthesize CSV
        </button>
      </div>

      {payload && (
        <div className="stack">
          <div className="inset">
            Format: <strong>{payload.format.toUpperCase()}</strong> · Checkpoints included: {payload.node_count}
          </div>
          <pre className="inset" style={{ maxHeight: 200, overflow: 'auto' }}>
            {payload.content.slice(0, 32768)}
          </pre>
        </div>
      )}
    </section>
  );
}
