import { useEffect, useState } from 'react';
import { api, explain } from './api';
import type { AuditEvent, ExternalToolStatus, WorkspaceInfo } from './api';

type Props = {
  theme: 'system' | 'light' | 'dark';
  onThemeChange: (next: 'system' | 'light' | 'dark') => void;
};

export function Settings({ theme, onThemeChange }: Props) {
  const [info, setInfo] = useState<WorkspaceInfo | null>(null);
  const [tools, setTools] = useState<ExternalToolStatus | null>(null);
  const [toolsLoading, setToolsLoading] = useState(true);
  const [events, setEvents] = useState<AuditEvent[]>([]);
  const [busy, setBusy] = useState('');
  const [error, setError] = useState('');
  const [note, setNote] = useState('');

  async function refresh() {
    setError('');
    try {
      const [ws, ev] = await Promise.all([api.workspaceInfo(), api.auditEvents()]);
      setInfo(ws);
      setEvents(ev);
    } catch (reason) {
      setError(explain(reason));
    }
    setToolsLoading(true);
    try {
      setTools(await api.detectExternalTools());
    } catch {
      // Optional tool probe failure leaves tool status empty without blocking settings.
    } finally {
      setToolsLoading(false);
    }
  }

  useEffect(() => { void refresh(); }, []);

  async function backup() {
    setError('');
    setNote('');
    setBusy('Creating workspace backup…');
    try {
      const bytes = await api.backupWorkspace();
      if (bytes !== null) {
        setNote(`Workspace backup saved (${bytes.toLocaleString()} bytes).`);
        await refresh();
      }
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      {error && <p className="notice alert" role="alert">{error}</p>}
      {busy && <p className="notice" role="status">{busy}</p>}
      {note && <p className="notice" role="status">{note}</p>}

      <section className="paper" aria-labelledby="appearance-heading">
        <h2 id="appearance-heading">Appearance &amp; local assistant setup</h2>
        <div className="form-grid" style={{ marginTop: 12 }}>
          <div className="field">
            <label htmlFor="theme-select">Color theme</label>
            <select id="theme-select" value={theme} onChange={(e) => onThemeChange(e.target.value as Props['theme'])}>
              <option value="system">Match Windows system setting</option>
              <option value="light">Light (Pastel Scientific)</option>
              <option value="dark">Dark</option>
            </select>
          </div>
          <div className="paper-subtle">
            <strong>Ollama local-only requirement</strong>
            <small>GenomePlus restricts the assistant to http://127.0.0.1:11434 and blocks cloud models. Set <code>OLLAMA_NO_CLOUD=1</code> before launching Ollama.</small>
          </div>
        </div>
      </section>

      <section className="paper" aria-labelledby="storage-heading">
        <header className="panel-head">
          <div>
            <h2 id="storage-heading">Workspace storage &amp; backup</h2>
            <p className="muted">Local SQLite database, full-text index status, and point-in-time snapshot backup.</p>
          </div>
          <button type="button" className="primary" onClick={() => void backup()} disabled={Boolean(busy)}>Back up workspace</button>
        </header>
        {info && (
          <dl className="provenance" style={{ marginTop: 12 }}>
            <dt>Workspace folder</dt><dd className="hash">{info.root.replace(/([A-Za-z]:\\Users\\)([^\\]+)/gi, '$1<user>')}</dd>
            <dt>SQLite version</dt><dd>{info.sqlite_version}</dd>
            <dt>Database size</dt><dd className="num">{info.database_bytes.toLocaleString()} bytes</dd>
            <dt>Full-text search</dt><dd>{info.fts5_enabled ? 'SQLite FTS5 active' : 'Keyword fallback'}</dd>
            <dt>Encryption status</dt><dd>{info.encryption_status}</dd>
          </dl>
        )}
      </section>

      <section className="paper" aria-labelledby="tools-heading">
        <h2 id="tools-heading">Local scientific tools</h2>
        {toolsLoading && !tools && <p role="status" style={{ marginTop: 8 }}>Checking local scientific tools…</p>}
        {tools && (
          <dl className="provenance" style={{ marginTop: 12 }}>
            <dt>WSL2</dt><dd>{tools.wsl_available ? 'Available' : 'Not detected'}</dd>
            <dt>SAMtools</dt><dd>{tools.samtools ?? 'Not detected (built-in Rust BAM/BAI reader remains active)'}</dd>
            <dt>BCFtools</dt><dd>{tools.bcftools ?? 'Not detected'}</dd>
            <dt>Minimap2</dt><dd>{tools.minimap2 ?? 'Not detected'}</dd>
            <dt>PyDESeq2</dt><dd>{tools.pydeseq2 ?? 'Not detected'}</dd>
            <dt>R DESeq2</dt><dd>{tools.r_deseq2 ?? 'Not installed (optional cross-check)'}</dd>
          </dl>
        )}
      </section>

      <section className="paper" aria-labelledby="audit-heading">
        <h2 id="audit-heading">Recent workspace activity log</h2>
        {events.length === 0 ? (
          <p className="inset">No events recorded yet.</p>
        ) : (
          <ul className="data-list">
            {events.slice(0, 20).map((ev) => (
              <li key={ev.id}>
                <div>
                  <strong>{ev.event_type}</strong>
                  <small>{ev.details_redacted}</small>
                </div>
                <small>{new Date(ev.occurred_at * 1000).toLocaleString()}</small>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
