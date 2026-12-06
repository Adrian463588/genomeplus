import { useCallback, useEffect, useState } from 'react';
import { api, explain } from './api';
import type {
  HmmerCapability,
  OrthofisherImportResult,
  OrthologGroupView,
  OrthosnapRunResult,
  ProjectFile,
} from './api';

type Props = {
  projectId: number;
  projectName: string;
  files: ProjectFile[];
};

export function ComparativeGenomics({ projectId, projectName, files }: Props) {
  const treeFiles = files.filter((f) => f.kind === 'newick' || f.name.endsWith('.nwk') || f.name.endsWith('.treefile'));
  const fastaFiles = files.filter((f) => f.kind === 'fasta' || f.name.endsWith('.fa') || f.name.endsWith('.fasta'));
  const tblFiles = files.filter((f) => f.kind === 'hmmer_tblout' || f.name.endsWith('.tbl') || f.name.endsWith('.tblout'));

  const [treeId, setTreeId] = useState<string>(treeFiles[0]?.id.toString() ?? '');
  const [faId, setFaId] = useState<string>(fastaFiles[0]?.id.toString() ?? '');
  const [delim, setDelim] = useState('&');
  const [minOcc, setMinOcc] = useState(3);
  const [supportThresh, setSupportThresh] = useState(70);

  const [tblId, setTblId] = useState<string>(tblFiles[0]?.id.toString() ?? '');
  const [maxEvalue, setMaxEvalue] = useState(1e-5);
  const [minBitscore, setMinBitscore] = useState(50);

  const [hmmerCap, setHmmerCap] = useState<HmmerCapability | null>(null);
  const [groups, setGroups] = useState<OrthologGroupView[]>([]);
  const [snapRes, setSnapRes] = useState<OrthosnapRunResult | null>(null);
  const [fishRes, setFishRes] = useState<OrthofisherImportResult | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setTreeId((c) => (treeFiles.some((f) => String(f.id) === c) ? c : (treeFiles[0]?.id.toString() ?? '')));
    setFaId((c) => (fastaFiles.some((f) => String(f.id) === c) ? c : (fastaFiles[0]?.id.toString() ?? '')));
    setTblId((c) => (tblFiles.some((f) => String(f.id) === c) ? c : (tblFiles[0]?.id.toString() ?? '')));
  }, [projectId, files]);

  const refresh = useCallback(async () => {
    setError(null);
    try {
      const [cap, saved] = await Promise.all([
        api.comparativeProbeHmmer(),
        api.comparativeListGroups(projectId),
      ]);
      setHmmerCap(cap);
      setGroups(saved);
    } catch (e) {
      setError(explain(e));
    }
  }, [projectId]);

  useEffect(() => {
    setSnapRes(null);
    setFishRes(null);
    void refresh();
  }, [refresh]);

  async function runOp(label: string, fn: () => Promise<void>) {
    setBusy(label);
    setError(null);
    try {
      await fn();
      await refresh();
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy(null);
    }
  }

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      <section className="paper" aria-labelledby="ag6-head">
        <header className="panel-head">
          <div>
            <h2 id="ag6-head">Comparative Genomics &amp; Orthology · {projectName}</h2>
            <p className="muted">
              <code>R12 orthosnap</code> single-copy subgroup pruning with paralog ambiguity flagging and <code>R13 orthofisher</code> HMMER tblout import with SHA-256 sequence provenance.
            </p>
          </div>
          <button type="button" disabled={Boolean(busy)} onClick={() => void refresh()}>
            Refresh
          </button>
        </header>

        {hmmerCap && (
          <div className={hmmerCap.available ? 'notice' : 'warn'} style={{ marginTop: 10 }}>
            <strong>HMMER ({hmmerCap.runtime}):</strong> {hmmerCap.prerequisite_note}
          </div>
        )}

        {busy && <p className="notice" role="status">{busy}</p>}
        {error && (
          <div className="warn" role="alert">
            <strong>Comparative genomics error:</strong> {error}
          </div>
        )}

        <div className="form-grid" style={{ marginTop: 12 }}>
          <div className="inset" style={{ marginTop: 0, display: 'grid', gap: 10 }}>
            <h3>Orthosnap Single-Copy Subgroups</h3>
            {treeFiles.length === 0 || fastaFiles.length === 0 ? (
              <p className="muted">Register a Newick gene tree (<code>newick</code>) and matching FASTA proteome (<code>fasta</code>) in Samples &amp; files.</p>
            ) : (
              <>
                <div className="field">
                  <label htmlFor="ag6-tree">Newick gene tree</label>
                  <select id="ag6-tree" value={treeId} onChange={(e) => setTreeId(e.target.value)}>
                    {treeFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
                  </select>
                </div>
                <div className="field">
                  <label htmlFor="ag6-fa">Proteome FASTA</label>
                  <select id="ag6-fa" value={faId} onChange={(e) => setFaId(e.target.value)}>
                    {fastaFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
                  </select>
                </div>
                <div className="form-grid">
                  <div className="field">
                    <label htmlFor="ag6-del">Delimiter</label>
                    <input id="ag6-del" type="text" value={delim} onChange={(e) => setDelim(e.target.value)} />
                  </div>
                  <div className="field">
                    <label htmlFor="ag6-occ">Min taxa</label>
                    <input id="ag6-occ" type="number" min={2} value={minOcc} onChange={(e) => setMinOcc(Math.max(2, Number(e.target.value) || 3))} />
                  </div>
                  <div className="field">
                    <label htmlFor="ag6-sup">Support &gt;=</label>
                    <input id="ag6-sup" type="number" min={0} max={100} value={supportThresh} onChange={(e) => setSupportThresh(Number(e.target.value) || 0)} />
                  </div>
                </div>
                <button
                  type="button"
                  className="primary"
                  disabled={Boolean(busy)}
                  onClick={() => void runOp('Pruning gene tree & hashing ortholog sequences…', async () => {
                    const out = await api.comparativeRunOrthosnap(
                      projectId,
                      Number(treeId),
                      Number(faId),
                      delim,
                      minOcc,
                      supportThresh,
                    );
                    setSnapRes(out);
                  })}
                >
                  Extract Single-Copy OGs
                </button>
              </>
            )}
          </div>

          <div className="inset" style={{ marginTop: 0, display: 'grid', gap: 10 }}>
            <h3>Orthofisher HMMER tblout Import</h3>
            {tblFiles.length === 0 || fastaFiles.length === 0 ? (
              <p className="muted">Register an HMMER <code>--tblout</code> file (<code>hmmer_tblout</code>) and proteome FASTA (<code>fasta</code>) to import filtered ortholog hits.</p>
            ) : (
              <>
                <div className="field">
                  <label htmlFor="ag6-tbl">HMMER tblout</label>
                  <select id="ag6-tbl" value={tblId} onChange={(e) => setTblId(e.target.value)}>
                    {tblFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
                  </select>
                </div>
                <div className="form-grid">
                  <div className="field">
                    <label htmlFor="ag6-ev">Max E-value</label>
                    <input id="ag6-ev" type="number" step="1e-6" value={maxEvalue} onChange={(e) => setMaxEvalue(Number(e.target.value) || 1e-5)} />
                  </div>
                  <div className="field">
                    <label htmlFor="ag6-bs">Min Bitscore</label>
                    <input id="ag6-bs" type="number" min={0} value={minBitscore} onChange={(e) => setMinBitscore(Number(e.target.value) || 50)} />
                  </div>
                </div>
                <button
                  type="button"
                  disabled={Boolean(busy)}
                  onClick={() => void runOp('Importing HMMER tblout & computing SHA-256 provenance…', async () => {
                    const out = await api.comparativeImportHmmerHits(
                      projectId,
                      Number(tblId),
                      Number(faId),
                      maxEvalue,
                      minBitscore,
                    );
                    setFishRes(out);
                  })}
                >
                  Import HMMER tblout
                </button>
              </>
            )}
          </div>
        </div>
      </section>

      {snapRes && (
        <section className="paper" aria-labelledby="ag6-snap-head">
          <h2 id="ag6-snap-head">Latest Orthosnap Run Summary</h2>
          <dl className="readouts">
            <div><dt>Single-copy subgroups</dt><dd>{snapRes.subgroups.length}</dd></div>
            <div><dt>Leaves / Taxa</dt><dd>{snapRes.tree_leaf_count} / {snapRes.distinct_taxa_in_tree}</dd></div>
            <div><dt>Paralog-ambiguous leaves</dt><dd>{snapRes.paralog_ambiguity_count}</dd></div>
            <div><dt>FASTA SHA-256</dt><dd className="mono">{snapRes.source_fasta_sha256.slice(0, 12)}…</dd></div>
          </dl>
        </section>
      )}

      {fishRes && (
        <section className="paper" aria-labelledby="ag6-fish-head">
          <h2 id="ag6-fish-head">HMMER tblout Filter Result</h2>
          <p className="notice">{fishRes.status_summary}</p>
        </section>
      )}

      <section className="paper" aria-labelledby="ag6-db-head">
        <h2 id="ag6-db-head">Persisted Ortholog Groups ({groups.length})</h2>
        {groups.length === 0 ? (
          <p className="inset">No comparative ortholog groups persisted in this project yet.</p>
        ) : (
          <div className="table-region" style={{ marginTop: 10 }}>
            <table>
              <thead>
                <tr>
                  <th scope="col">Group</th>
                  <th scope="col">Status</th>
                  <th scope="col">Members</th>
                  <th scope="col">Paralog Ambiguity</th>
                  <th scope="col">Sample Sequence SHA-256</th>
                </tr>
              </thead>
              <tbody>
                {groups.map((g) => (
                  <tr key={g.group.id}>
                    <th scope="row" className="mono">{g.group.group_code}</th>
                    <td><span className="badge ok">{g.group.status}</span></td>
                    <td className="num">{g.members.length}</td>
                    <td className="num">{g.group.paralog_ambiguity_count}</td>
                    <td className="mono">{g.members[0]?.sequence_sha256.slice(0, 16) || '—'}</td>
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
