import { useCallback, useEffect, useState } from 'react';
import { api, explain } from './api';
import type {
  DatasetReleaseView,
  DatasetVerificationReport,
} from './api';

type Props = {
  projectId: number;
  projectName: string;
  onChanged?: () => Promise<void> | void;
};

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

function badgeClass(state: string): string {
  if (state === 'verified') return 'badge ok';
  if (state === 'tampered' || state === 'missing' || state === 'cancelled') return 'badge warn-b';
  return 'badge info';
}

export function DatasetHub({ projectId, projectName, onChanged }: Props) {
  const [releases, setReleases] = useState<DatasetReleaseView[]>([]);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const [manifestPath, setManifestPath] = useState('');
  const [offlineCacheOnly, setOfflineCacheOnly] = useState(false);

  const [sourcePath, setSourcePath] = useState('');
  const [name, setName] = useState('');
  const [version, setVersion] = useState('1.0.0');
  const [accession, setAccession] = useState('');
  const [license, setLicense] = useState('CC0-1.0');
  const [sourceUri, setSourceUri] = useState('local://workbench');
  const [expectedSha256, setExpectedSha256] = useState('');

  const [selectedReport, setSelectedReport] = useState<DatasetVerificationReport | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const items = await api.datasetHubList(projectId);
      setReleases(items);
    } catch (e) {
      setError(explain(e));
    } finally {
      setLoading(false);
    }
  }, [projectId]);

  useEffect(() => {
    setSelectedReport(null);
    setNote(null);
    void refresh();
  }, [refresh]);

  async function runAction(label: string, fn: () => Promise<void>) {
    setBusy(label);
    setError(null);
    setNote(null);
    try {
      await fn();
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy(null);
    }
  }

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      <section className="paper" aria-labelledby="dh-actions-title">
        <header className="panel-head">
          <div>
            <h2 id="dh-actions-title">Offline Dataset Hub · {projectName}</h2>
            <p className="muted">
              Content-addressed SHA-256 dataset cache (<code>genome.toml</code> / <code>.json</code> Schema v4), URL secret redaction, and reproducible <code>genome.lock.json</code> provenance.
            </p>
          </div>
          <div className="actions" style={{ marginTop: 0 }}>
            <button
              type="button"
              className="primary"
              disabled={Boolean(busy)}
              onClick={() => void runAction('Staging offline bundled fixtures…', async () => {
                const view = await api.datasetHubProvisionDemo(projectId);
                await refresh();
                await onChanged?.();
                setNote(`Registered ${view.release.name} v${view.release.version} (${view.files.length} files, ${formatBytes(view.release.size_bytes)}).`);
              })}
            >
              Provision offline fixtures
            </button>
            <button
              type="button"
              disabled={Boolean(busy) || loading}
              onClick={() => void refresh()}
            >
              Refresh
            </button>
          </div>
        </header>

        {busy && <p className="notice" role="status">{busy}</p>}
        {note && <p className="notice" role="status">{note}</p>}
        {error && (
          <div className="warn" role="alert">
            <strong>Dataset Hub error:</strong> {error}
          </div>
        )}

        <div className="split-pane" style={{ marginTop: 14 }}>
          <div className="inset" style={{ display: 'grid', gap: 10 }}>
            <h3>Import manifest (<code>genome.toml</code> / <code>.json</code> / <code>.lock</code>)</h3>
            <div className="field">
              <label htmlFor="dh-manifest-path">Manifest or lockfile path</label>
              <div className="actions" style={{ marginTop: 0 }}>
                <input
                  id="dh-manifest-path"
                  type="text"
                  value={manifestPath}
                  placeholder="Select genome.toml, manifest.json, or genome.lock.json"
                  onChange={(e) => setManifestPath(e.target.value)}
                  style={{ flex: 1 }}
                />
                <button
                  type="button"
                  disabled={Boolean(busy)}
                  onClick={() => void runAction('Opening manifest picker…', async () => {
                    const picked = await api.datasetHubPickManifest();
                    if (picked) setManifestPath(picked);
                  })}
                >
                  Browse
                </button>
              </div>
            </div>
            <label className="filter">
              <input
                type="checkbox"
                checked={offlineCacheOnly}
                onChange={(e) => setOfflineCacheOnly(e.target.checked)}
              />
              <span>Resolve strictly from local offline CAS cache (no external path reads)</span>
            </label>
            <div className="actions" style={{ marginTop: 0 }}>
              <button
                type="button"
                disabled={Boolean(busy) || !manifestPath.trim()}
                onClick={() => void runAction('Validating manifest and staging files…', async () => {
                  const view = await api.datasetHubImportManifest(projectId, manifestPath.trim(), offlineCacheOnly);
                  await refresh();
                  await onChanged?.();
                  setNote(`Imported ${view.release.name} v${view.release.version} (${view.files.length} verified files).`);
                })}
              >
                Import &amp; verify manifest
              </button>
            </div>
          </div>

          <div className="inset" style={{ display: 'grid', gap: 10 }}>
            <h3>Register local file release</h3>
            <div className="form-grid">
              <div className="field">
                <label htmlFor="dh-file-path">Local dataset file</label>
                <div className="actions" style={{ marginTop: 0 }}>
                  <input
                    id="dh-file-path"
                    type="text"
                    value={sourcePath}
                    placeholder="Choose FASTQ, VCF, CSV, GFA, MTX, or NWK file"
                    onChange={(e) => setSourcePath(e.target.value)}
                    style={{ flex: 1 }}
                  />
                  <button
                    type="button"
                    disabled={Boolean(busy)}
                    onClick={() => void runAction('Selecting local dataset file…', async () => {
                      const picked = await api.datasetHubPickFile();
                      if (picked) {
                        setSourcePath(picked);
                        if (!name.trim()) {
                          const base = picked.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, '') ?? '';
                          setName(base);
                        }
                      }
                    })}
                  >
                    Choose file
                  </button>
                </div>
              </div>
              <div className="field">
                <label htmlFor="dh-name">Dataset name</label>
                <input id="dh-name" type="text" value={name} onChange={(e) => setName(e.target.value)} placeholder="e.g. rice-3k-chr01" />
              </div>
              <div className="field">
                <label htmlFor="dh-version">Version</label>
                <input id="dh-version" type="text" value={version} onChange={(e) => setVersion(e.target.value)} />
              </div>
              <div className="field">
                <label htmlFor="dh-accession">Accession (optional)</label>
                <input id="dh-accession" type="text" value={accession} onChange={(e) => setAccession(e.target.value)} placeholder="PRJNA / GIAB / DOI" />
              </div>
              <div className="field">
                <label htmlFor="dh-license">License</label>
                <input id="dh-license" type="text" value={license} onChange={(e) => setLicense(e.target.value)} placeholder="CC0-1.0 / CC-BY-4.0 / MIT" />
              </div>
              <div className="field">
                <label htmlFor="dh-uri">Source URI (tokens auto-redacted)</label>
                <input id="dh-uri" type="text" value={sourceUri} onChange={(e) => setSourceUri(e.target.value)} />
              </div>
              <div className="field">
                <label htmlFor="dh-sha">Expected SHA-256 (optional)</label>
                <input id="dh-sha" type="text" value={expectedSha256} onChange={(e) => setExpectedSha256(e.target.value)} placeholder="64-hex digest" />
              </div>
            </div>
            <div className="actions" style={{ marginTop: 0 }}>
              <button
                type="button"
                disabled={Boolean(busy) || !sourcePath.trim() || !name.trim() || !version.trim()}
                onClick={() => void runAction('Hashing and staging local dataset…', async () => {
                  const view = await api.datasetHubRegisterLocal(
                    projectId,
                    name.trim(),
                    version.trim(),
                    accession.trim(),
                    sourceUri.trim(),
                    license.trim(),
                    sourcePath.trim(),
                    expectedSha256.trim() || null,
                  );
                  await refresh();
                  await onChanged?.();
                  setNote(`Registered ${view.release.name} v${view.release.version} (SHA-256 ${view.release.sha256.slice(0, 12)}…).`);
                })}
              >
                Register release
              </button>
            </div>
          </div>
        </div>
      </section>

      <section className="paper" aria-labelledby="dh-releases-title" aria-busy={loading}>
        <header className="panel-head">
          <div>
            <h2 id="dh-releases-title">Registered dataset releases</h2>
            <p className="muted">Project-isolated CAS entries verified before analysis and lockfile export.</p>
          </div>
        </header>

        {loading ? (
          <p role="status">Loading Dataset Hub registry…</p>
        ) : releases.length === 0 ? (
          <div className="inset" style={{ marginTop: 12 }}>
            <p>No Dataset Hub releases registered in this project yet.</p>
            <p className="muted">
              Click <strong>Provision offline fixtures</strong> to stage verified sample genomic files, or import a Schema v4 <code>genome.toml</code> manifest.
            </p>
          </div>
        ) : (
          <div className="table-region" style={{ marginTop: 12 }}>
            <table>
              <caption>Project dataset releases ({releases.length})</caption>
              <thead>
                <tr>
                  <th scope="col">Release</th>
                  <th scope="col">Provenance &amp; License</th>
                  <th scope="col">Release SHA-256</th>
                  <th scope="col" className="num">Files / Size</th>
                  <th scope="col">Integrity</th>
                  <th scope="col">Actions</th>
                </tr>
              </thead>
              <tbody>
                {releases.map(({ release, files }) => (
                  <tr key={release.id}>
                    <td>
                      <strong>{release.name}</strong>
                      <small className="mono">v{release.version}{release.accession ? ` · ${release.accession}` : ''}</small>
                    </td>
                    <td>
                      <span>{release.license || 'Unspecified'}</span>
                      <small className="mono">{release.source_uri || 'local://workbench'}</small>
                    </td>
                    <td className="mono hash">{release.sha256.slice(0, 16)}…</td>
                    <td className="num">{files.length} / {formatBytes(release.size_bytes)}</td>
                    <td><span className={badgeClass(release.state)}>{release.state}</span></td>
                    <td>
                      <div className="actions" style={{ marginTop: 0 }}>
                        <button
                          type="button"
                          disabled={Boolean(busy)}
                          onClick={() => void runAction(`Verifying SHA-256 blobs for ${release.name}…`, async () => {
                            const report = await api.datasetHubVerifyRelease(projectId, release.id);
                            setSelectedReport(report);
                            await refresh();
                            if (report.tampered_count > 0 || report.missing_count > 0) {
                              setNote(`Integrity check flagged ${report.tampered_count} tampered and ${report.missing_count} missing file(s).`);
                            } else {
                              setNote(`Verified all ${report.verified_count} cached blobs for ${report.release_name} v${report.release_version}.`);
                            }
                          })}
                        >
                          Verify SHA-256
                        </button>
                        <button
                          type="button"
                          disabled={Boolean(busy) || release.state === 'tampered'}
                          title={release.state === 'tampered' ? 'Export blocked until tampered blob is replaced or re-imported.' : 'Export deterministic genome.lock.json'}
                          onClick={() => void runAction(`Exporting lockfile for ${release.name}…`, async () => {
                            if (await api.datasetHubExportLock(projectId, release.id)) {
                              setNote(`Saved lockfile for ${release.name} v${release.version}.`);
                            }
                          })}
                        >
                          Export lock
                        </button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>

      {selectedReport && (
        <section className="paper" aria-labelledby="dh-verify-title">
          <header className="panel-head">
            <div>
              <h2 id="dh-verify-title">
                Integrity verification: {selectedReport.release_name} v{selectedReport.release_version}
              </h2>
              <p className="muted">
                Overall state: <strong>{selectedReport.overall_state}</strong> · Verified: {selectedReport.verified_count} · Tampered: {selectedReport.tampered_count} · Missing: {selectedReport.missing_count}
              </p>
            </div>
            <button type="button" className="ghost" onClick={() => setSelectedReport(null)}>Close report</button>
          </header>

          {(selectedReport.tampered_count > 0 || selectedReport.missing_count > 0) && (
            <div className="warn" role="alert" style={{ marginTop: 10 }}>
              <strong>Cache integrity mismatch:</strong> Re-import the original unmodified file or clean-reprovision before trusting downstream analysis or exporting lockfiles.
            </div>
          )}

          <div className="table-region" style={{ marginTop: 10 }}>
            <table>
              <caption>Cached file blob verification</caption>
              <thead>
                <tr>
                  <th scope="col">Relative path</th>
                  <th scope="col">Expected SHA-256</th>
                  <th scope="col">Observed SHA-256</th>
                  <th scope="col" className="num">Bytes</th>
                  <th scope="col">Status</th>
                </tr>
              </thead>
              <tbody>
                {selectedReport.files.map((item) => (
                  <tr key={item.relative_path}>
                    <td className="mono">{item.relative_path}</td>
                    <td className="mono hash">{item.expected_sha256.slice(0, 16)}…</td>
                    <td className="mono hash">{item.observed_sha256 ? `${item.observed_sha256.slice(0, 16)}…` : 'missing'}</td>
                    <td className="num">{formatBytes(item.observed_bytes ?? item.expected_bytes)}</td>
                    <td><span className={badgeClass(item.status)}>{item.status}</span></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
    </div>
  );
}
