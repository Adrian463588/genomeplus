import { useEffect, useState } from 'react';
import {
  api,
  explain,
  type CachedMcpQueryResponse,
  type EvidenceSnapshot,
  type McpStatusReport,
  type ProjectFile,
  type RegulatoryEvalReport,
} from './api';

type Props = {
  projectId: number;
  projectName: string;
  files: ProjectFile[];
};

export function ScientificAi({ projectId, projectName, files }: Props) {
  const regFiles = files.filter((f) => f.kind === 'regulatory_tsv');
  const [regFileId, setRegFileId] = useState<number>(0);
  const [seed, setSeed] = useState<string>('42');
  const [regReport, setRegReport] = useState<RegulatoryEvalReport | null>(null);

  const [mcpStatus, setMcpStatus] = useState<McpStatusReport | null>(null);
  const [snapshots, setSnapshots] = useState<EvidenceSnapshot[]>([]);
  const [sourceName, setSourceName] = useState<string>('EnsemblPlants');
  const [queryKey, setQueryKey] = useState<string>('AT1G01010');
  const [rawJson, setRawJson] = useState<string>('{"gene":"AT1G01010","symbol":"NAC001"}');
  const [license, setLicense] = useState<string>('CC-BY-4.0');
  const [queryResult, setQueryResult] = useState<CachedMcpQueryResponse | null>(null);
  const [allowEgressOptIn, setAllowEgressOptIn] = useState<boolean>(false);

  const [busy, setBusy] = useState<string>('');
  const [error, setError] = useState<string>('');

  useEffect(() => {
    setRegReport(null);
    setQueryResult(null);
    setError('');
    if (regFiles[0] && !regFiles.some((f) => f.id === regFileId)) setRegFileId(regFiles[0].id);
    void api.sciMcpStatus().then(setMcpStatus).catch(() => {});
    void api.sciMcpListSnapshots(projectId).then(setSnapshots).catch((e) => setError(explain(e)));
  }, [projectId, files.length]);

  async function evalRegulatory() {
    if (!regFileId) {
      setError('Select an imported regulatory_tsv file first.');
      return;
    }
    setBusy('Auditing split & evaluating regulatory model…');
    setError('');
    try {
      const s = Number.parseInt(seed, 10);
      const rep = await api.sciEvalRegulatory(projectId, regFileId, Number.isFinite(s) ? s : 42);
      setRegReport(rep);
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy('');
    }
  }

  async function storeSnapshot() {
    setBusy('Sanitizing & storing MCP evidence snapshot…');
    setError('');
    try {
      await api.sciMcpStoreSnapshot(projectId, sourceName, queryKey, rawJson, license);
      const rows = await api.sciMcpListSnapshots(projectId);
      setSnapshots(rows);
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy('');
    }
  }

  async function runCachedQuery() {
    setBusy('Querying offline MCP cache…');
    setError('');
    try {
      const res = await api.sciMcpQueryCached(projectId, queryKey, allowEgressOptIn, null);
      setQueryResult(res);
    } catch (e) {
      setQueryResult(null);
      setError(explain(e));
    } finally {
      setBusy('');
    }
  }

  return (
    <div className="stack">
      <section className="paper" aria-labelledby="sci-reg-heading">
        <header className="panel-head">
          <div>
            <h2 id="sci-reg-heading">Regulatory Sequence Evaluation &amp; Leakage Audit</h2>
            <p className="muted">
              {projectName} · Held-out chromosome/group disjointness check, naive baseline, GC composition correlation &amp; shuffled null control
            </p>
          </div>
          {busy && <span className="badge">{busy}</span>}
        </header>

        {error && <div className="notice alert" role="alert">{error}</div>}

        <div className="form-grid">
          <div className="field">
            <label htmlFor="sci-reg-file">Regulatory predictions table (regulatory_tsv)</label>
            <select
              id="sci-reg-file"
              value={regFileId}
              onChange={(e) => setRegFileId(Number(e.target.value))}
            >
              {regFiles.length === 0 && <option value={0}>No regulatory_tsv files imported</option>}
              {regFiles.map((f) => (
                <option key={f.id} value={f.id}>
                  {f.name}
                </option>
              ))}
            </select>
          </div>

          <div className="field">
            <label htmlFor="sci-reg-seed">Null-control permutation seed</label>
            <input id="sci-reg-seed" value={seed} onChange={(e) => setSeed(e.target.value)} />
          </div>
        </div>

        <div className="actions">
          <button
            className="primary"
            type="button"
            disabled={Boolean(busy) || regFiles.length === 0}
            onClick={() => void evalRegulatory()}
          >
            Audit Leakage &amp; Evaluate
          </button>
        </div>

        {regReport && (
          <div className="stack">
            <div className="notice" role="status">
              Split audit: <strong>{regReport.leakage_detected ? 'LEAKAGE FAILED' : 'ZERO LEAKAGE PASS'}</strong> · Train n={regReport.train_count} · Held-out n={regReport.heldout_count} ({regReport.heldout_chroms.join(', ')})
            </div>
            <div className="readouts">
              <div className="inset">
                <strong>Pearson r:</strong> {regReport.pearson_r.toFixed(4)} · <strong>R²:</strong> {regReport.r_squared.toFixed(4)} · <strong>RMSE:</strong> {regReport.model_rmse.toFixed(4)} (Naive baseline RMSE: {regReport.naive_baseline_rmse.toFixed(4)}, Skill: {regReport.skill_vs_naive.toFixed(4)})
              </div>
              <div className="inset">
                <strong>Null shuffled control r:</strong> {regReport.null_shuffled_pearson_r.toFixed(4)} · <strong>Null RMSE:</strong> {regReport.null_shuffled_rmse.toFixed(4)}
                {regReport.composition_gc_r !== null && ` · GC baseline r: ${regReport.composition_gc_r.toFixed(4)}`}
              </div>
            </div>
          </div>
        )}
      </section>

      <section className="paper" aria-labelledby="sci-mcp-heading">
        <header className="panel-head">
          <div>
            <h2 id="sci-mcp-heading">Opt-In Read-Only Plant MCP Evidence Cache</h2>
            <p className="muted">Offline-first SQLite evidence snapshots with SHA-256 digest and prompt-injection sanitizer</p>
          </div>
          {mcpStatus && (
            <span className="badge">
              {mcpStatus.default_network_egress ? 'Egress Enabled' : 'Network Egress: OFF (Default)'}
            </span>
          )}
        </header>

        <div className="form-grid">
          <div className="field">
            <label htmlFor="mcp-source">Source registry</label>
            <input id="mcp-source" value={sourceName} onChange={(e) => setSourceName(e.target.value)} />
          </div>
          <div className="field">
            <label htmlFor="mcp-key">Gene / locus key</label>
            <input id="mcp-key" value={queryKey} onChange={(e) => setQueryKey(e.target.value)} />
          </div>
          <div className="field">
            <label htmlFor="mcp-license">License</label>
            <input id="mcp-license" value={license} onChange={(e) => setLicense(e.target.value)} />
          </div>
        </div>

        <div className="field">
          <label htmlFor="mcp-json">Snapshot payload JSON (automatically sanitized)</label>
          <textarea id="mcp-json" rows={2} value={rawJson} onChange={(e) => setRawJson(e.target.value)} />
        </div>

        <label className="inset" style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
          <input
            type="checkbox"
            checked={allowEgressOptIn}
            onChange={(e) => setAllowEgressOptIn(e.target.checked)}
          />
          Allow explicit read-only opt-in egress if missing offline (disabled by default: E_EGRESS_DISABLED)
        </label>

        <div className="actions">
          <button className="primary" type="button" disabled={Boolean(busy)} onClick={() => void storeSnapshot()}>
            Store Sanitized Snapshot
          </button>
          <button type="button" disabled={Boolean(busy)} onClick={() => void runCachedQuery()}>
            Query Evidence Cache
          </button>
        </div>

        {queryResult && (
          <div className="notice" role="status">
            Offline hit: {String(queryResult.offline_hit)} · Key: {queryResult.query_key} · Sanitized: {String(queryResult.sanitized)} · Matches: {queryResult.snapshots.length}
          </div>
        )}

        {snapshots.length === 0 ? (
          <p className="inset">No cached plant genomics MCP snapshots in this project yet.</p>
        ) : (
          <div className="table-region">
            <table>
              <thead>
                <tr>
                  <th>Source</th>
                  <th>Key</th>
                  <th>License</th>
                  <th>SHA-256</th>
                  <th>Sanitized Payload</th>
                </tr>
              </thead>
              <tbody>
                {snapshots.map((s) => (
                  <tr key={s.id}>
                    <td>{s.source}</td>
                    <td>{s.query_key}</td>
                    <td>{s.license}</td>
                    <td><code>{s.content_hash.slice(0, 12)}…</code></td>
                    <td><code>{s.content_json.slice(0, 80)}</code></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
}
