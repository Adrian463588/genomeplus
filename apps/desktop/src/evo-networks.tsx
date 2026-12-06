import { useEffect, useState } from 'react';
import type { KeyboardEvent } from 'react';
import {
  api,
  explain,
  type GraphEdge,
  type NetworkExportPayload,
  type NetworkGraphSummary,
  type PhyloTreeInspection,
  type ProjectFile,
} from './api';

type Props = {
  projectId: number;
  projectName: string;
  files: ProjectFile[];
};

export function EvoNetworks({ projectId, projectName, files }: Props) {
  const treeFiles = files.filter((f) => f.kind === 'newick' || f.kind === 'phyloxml');
  const netFiles = files.filter((f) => f.kind === 'network_csv');

  const [treeFileId, setTreeFileId] = useState<number>(0);
  const [netFileId, setNetFileId] = useState<number>(0);
  const [maxDistance, setMaxDistance] = useState<string>('5.0');
  const [graphName, setGraphName] = useState<string>('evidence-network');

  const [treeResult, setTreeResult] = useState<PhyloTreeInspection | null>(null);
  const [selectedTreeNode, setSelectedTreeNode] = useState<number>(0);
  const [treeFilter, setTreeFilter] = useState<string>('');

  const [networkResult, setNetworkResult] = useState<NetworkGraphSummary | null>(null);
  const [selectedNetNode, setSelectedNetNode] = useState<string>('');
  const [savedEdges, setSavedEdges] = useState<GraphEdge[]>([]);
  const [exportPayload, setExportPayload] = useState<NetworkExportPayload | null>(null);

  const [busy, setBusy] = useState<string>('');
  const [error, setError] = useState<string>('');

  useEffect(() => {
    setTreeResult(null);
    setNetworkResult(null);
    setExportPayload(null);
    setError('');
    if (treeFiles[0] && !treeFiles.some((f) => f.id === treeFileId)) setTreeFileId(treeFiles[0].id);
    if (netFiles[0] && !netFiles.some((f) => f.id === netFileId)) setNetFileId(netFiles[0].id);
    void api.evoListGraphEdges(projectId).then(setSavedEdges).catch((e) => setError(explain(e)));
  }, [projectId, files.length]);

  async function inspectTree() {
    if (!treeFileId) {
      setError('Select an imported Newick (.nwk/.treefile) or PhyloXML (.xml) file first.');
      return;
    }
    setBusy('Inspecting phylogenetic tree…');
    setError('');
    try {
      const res = await api.evoInspectTree(projectId, treeFileId);
      setTreeResult(res);
      setSelectedTreeNode(0);
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy('');
    }
  }

  async function buildNetwork() {
    if (!netFileId) {
      setError('Select an imported network edge CSV/TSV file first.');
      return;
    }
    setBusy('Building evidence network…');
    setError('');
    try {
      const dist = Number.parseFloat(maxDistance);
      const res = await api.evoBuildNetwork(
        projectId,
        netFileId,
        Number.isFinite(dist) ? dist : 5.0,
        graphName,
      );
      setNetworkResult(res);
      setSelectedNetNode(res.nodes[0]?.node_id ?? '');
      const edges = await api.evoListGraphEdges(projectId);
      setSavedEdges(edges);
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy('');
    }
  }

  async function exportGraph(fmt: 'csv' | 'json') {
    setBusy(`Exporting ${fmt.toUpperCase()}…`);
    setError('');
    try {
      const res = await api.evoExportNetwork(projectId, fmt);
      setExportPayload(res);
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy('');
    }
  }

  function onTreeKeyDown(e: KeyboardEvent<SVGCircleElement>, nodeIdx: number) {
    if (!treeResult) return;
    const nodes = treeResult.nodes;
    if (e.key === 'ArrowDown' || e.key === 'ArrowRight') {
      e.preventDefault();
      const next = Math.min(nodes.length - 1, nodeIdx + 1);
      setSelectedTreeNode(next);
    } else if (e.key === 'ArrowUp' || e.key === 'ArrowLeft') {
      e.preventDefault();
      const prev = Math.max(0, nodeIdx - 1);
      setSelectedTreeNode(prev);
    } else if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      setSelectedTreeNode(nodeIdx);
    }
  }

  function onNetKeyDown(e: KeyboardEvent<SVGCircleElement>, idx: number) {
    if (!networkResult || networkResult.nodes.length === 0) return;
    const nodes = networkResult.nodes;
    if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
      e.preventDefault();
      setSelectedNetNode(nodes[(idx + 1) % nodes.length].node_id);
    } else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
      e.preventDefault();
      setSelectedNetNode(nodes[(idx - 1 + nodes.length) % nodes.length].node_id);
    }
  }

  const activeTreeNode = treeResult?.nodes.find((n) => n.node_id === selectedTreeNode) ?? null;

  return (
    <div className="stack">
      <section className="paper" aria-labelledby="evo-tree-heading">
        <header className="panel-head">
          <div>
            <h2 id="evo-tree-heading">Phylogenetic Tree Explorer (Newick &amp; PhyloXML)</h2>
            <p className="muted">
              {projectName} · Clean-room topology, branch lengths, and node-identity roundtrip · Keyboard arrow navigation
            </p>
          </div>
          {busy && <span className="badge">{busy}</span>}
        </header>

        {error && <div className="notice alert" role="alert">{error}</div>}

        <div className="form-grid">
          <div className="field">
            <label htmlFor="evo-tree-file">Tree file (Newick / PhyloXML)</label>
            <select
              id="evo-tree-file"
              value={treeFileId}
              onChange={(e) => setTreeFileId(Number(e.target.value))}
            >
              {treeFiles.length === 0 && <option value={0}>No Newick/PhyloXML files imported</option>}
              {treeFiles.map((f) => (
                <option key={f.id} value={f.id}>
                  {f.name} ({f.kind})
                </option>
              ))}
            </select>
          </div>

          <div className="field">
            <label htmlFor="evo-tree-filter">Highlight clade / tip label</label>
            <input
              id="evo-tree-filter"
              value={treeFilter}
              onChange={(e) => setTreeFilter(e.target.value)}
              placeholder="e.g. Gnathostomata"
            />
          </div>
        </div>

        <div className="actions">
          <button
            className="primary"
            type="button"
            disabled={Boolean(busy) || treeFiles.length === 0}
            onClick={() => void inspectTree()}
          >
            Inspect Tree &amp; Roundtrip
          </button>
        </div>

        {treeResult && (
          <div className="stack">
            <div className="readouts">
              <div className="inset">
                <strong>Format:</strong> {treeResult.format} · <strong>Nodes:</strong> {treeResult.node_count} · <strong>Leaves:</strong> {treeResult.leaf_count} · <strong>Total branch len:</strong> {treeResult.total_branch_length.toFixed(6)}
              </div>
              {activeTreeNode && (
                <div className="notice" role="status">
                  Node #{activeTreeNode.node_id}: {activeTreeNode.label || '(internal)'} · Depth {activeTreeNode.depth} · Branch length {activeTreeNode.branch_length ?? 'none'} · Support {activeTreeNode.confidence ?? 'none'}
                </div>
              )}
            </div>

            {treeResult.nodes.length <= 400 && (
              <svg
                viewBox="0 0 760 380"
                role="img"
                aria-label="Phylogenetic tree interactive canvas"
                style={{ width: '100%', maxHeight: 340, background: 'var(--canvas)', borderRadius: 8 }}
              >
                {treeResult.edges.map((e) => {
                  const p = treeResult.nodes[e.parent_id];
                  const c = treeResult.nodes[e.child_id];
                  if (!p || !c) return null;
                  return (
                    <line
                      key={`${e.parent_id}-${e.child_id}`}
                      x1={p.x}
                      y1={p.y}
                      x2={c.x}
                      y2={c.y}
                      stroke="currentColor"
                      strokeOpacity={0.35}
                      strokeWidth={1.5}
                    />
                  );
                })}
                {treeResult.nodes.map((n, idx) => {
                  const hit =
                    treeFilter.trim().length > 0 &&
                    n.label.toLowerCase().includes(treeFilter.trim().toLowerCase());
                  const sel = n.node_id === selectedTreeNode;
                  return (
                    <g key={n.node_id}>
                      <circle
                        cx={n.x}
                        cy={n.y}
                        r={sel ? 6.5 : hit ? 5.5 : 4}
                        fill={sel ? 'var(--primary)' : hit ? '#d97706' : 'currentColor'}
                        tabIndex={0}
                        aria-label={`Tree node ${n.label || n.node_id}`}
                        onClick={() => setSelectedTreeNode(n.node_id)}
                        onFocus={() => setSelectedTreeNode(n.node_id)}
                        onKeyDown={(ev) => onTreeKeyDown(ev, idx)}
                      />
                      {n.is_leaf && treeResult.leaf_count <= 45 && n.label && (
                        <text x={n.x + 8} y={n.y + 4} fontSize={10} fill="currentColor">
                          {n.label}
                        </text>
                      )}
                    </g>
                  );
                })}
              </svg>
            )}
          </div>
        )}
      </section>

      <section className="paper" aria-labelledby="evo-net-heading">
        <header className="panel-head">
          <div>
            <h2 id="evo-net-heading">Evidence-Linked Similarity &amp; Transmission Network</h2>
            <p className="muted">Clean-room MicrobeTrace edge list filtering, components, and CSV/JSON roundtrip</p>
          </div>
        </header>

        <div className="warn" role="note">
          Similarity and distance edges represent observed genetic or metadata proximity only; they do not establish direct transmission or causality.
        </div>

        <div className="form-grid">
          <div className="field">
            <label htmlFor="evo-net-file">Edge list (network_csv)</label>
            <select
              id="evo-net-file"
              value={netFileId}
              onChange={(e) => setNetFileId(Number(e.target.value))}
            >
              {netFiles.length === 0 && <option value={0}>No network CSV files imported</option>}
              {netFiles.map((f) => (
                <option key={f.id} value={f.id}>
                  {f.name}
                </option>
              ))}
            </select>
          </div>
          <div className="field">
            <label htmlFor="evo-net-dist">Max distance threshold</label>
            <input
              id="evo-net-dist"
              value={maxDistance}
              onChange={(e) => setMaxDistance(e.target.value)}
            />
          </div>
          <div className="field">
            <label htmlFor="evo-net-name">Graph label</label>
            <input
              id="evo-net-name"
              value={graphName}
              onChange={(e) => setGraphName(e.target.value)}
            />
          </div>
        </div>

        <div className="actions">
          <button
            className="primary"
            type="button"
            disabled={Boolean(busy) || netFiles.length === 0}
            onClick={() => void buildNetwork()}
          >
            Build &amp; Persist Network
          </button>
          <button type="button" disabled={Boolean(busy) || savedEdges.length === 0} onClick={() => void exportGraph('csv')}>
            Export CSV
          </button>
          <button type="button" disabled={Boolean(busy) || savedEdges.length === 0} onClick={() => void exportGraph('json')}>
            Export JSON
          </button>
        </div>

        {networkResult && (
          <div className="stack">
            <div className="inset">
              <strong>Raw edges:</strong> {networkResult.total_raw_edges} · <strong>Filtered:</strong> {networkResult.filtered_edge_count} · <strong>Nodes:</strong> {networkResult.node_count} · <strong>Components:</strong> {networkResult.component_count} · <strong>Focused:</strong> {selectedNetNode || 'none'}
            </div>
            {networkResult.nodes.length <= 200 && (
              <svg
                viewBox="0 0 760 380"
                role="img"
                aria-label="Evidence network graph"
                style={{ width: '100%', maxHeight: 340, background: 'var(--canvas)', borderRadius: 8 }}
              >
                {networkResult.edges.slice(0, 600).map((ed, i) => {
                  const s = networkResult.nodes.find((n) => n.node_id === ed.source_node);
                  const t = networkResult.nodes.find((n) => n.node_id === ed.target_node);
                  if (!s || !t) return null;
                  return (
                    <line
                      key={`${ed.source_node}-${ed.target_node}-${i}`}
                      x1={s.x}
                      y1={s.y}
                      x2={t.x}
                      y2={t.y}
                      stroke="currentColor"
                      strokeOpacity={0.35}
                      strokeWidth={1.3}
                    />
                  );
                })}
                {networkResult.nodes.map((nd, idx) => {
                  const sel = nd.node_id === selectedNetNode;
                  return (
                    <circle
                      key={nd.node_id}
                      cx={nd.x}
                      cy={nd.y}
                      r={sel ? 7 : 4.5}
                      fill={sel ? 'var(--primary)' : 'currentColor'}
                      tabIndex={0}
                      aria-label={`Graph node ${nd.node_id} degree ${nd.degree}`}
                      onClick={() => setSelectedNetNode(nd.node_id)}
                      onFocus={() => setSelectedNetNode(nd.node_id)}
                      onKeyDown={(ev) => onNetKeyDown(ev, idx)}
                    />
                  );
                })}
              </svg>
            )}
          </div>
        )}

        {exportPayload && (
          <pre className="inset" style={{ maxHeight: 180, overflow: 'auto' }}>
            {exportPayload.content.slice(0, 2000)}
          </pre>
        )}

        {savedEdges.length === 0 ? (
          <p className="inset">No persisted network edges yet. Import a <code>network_csv</code> file and run Build &amp; Persist Network.</p>
        ) : (
          <div className="table-region">
            <table>
              <thead>
                <tr>
                  <th>Graph</th>
                  <th>Source</th>
                  <th>Target</th>
                  <th>Distance</th>
                  <th>Evidence</th>
                  <th>Relation</th>
                </tr>
              </thead>
              <tbody>
                {savedEdges.slice(0, 50).map((e) => (
                  <tr key={e.id}>
                    <td>{e.graph_name}</td>
                    <td>{e.source_node}</td>
                    <td>{e.target_node}</td>
                    <td>{e.distance}</td>
                    <td>{e.evidence_id || '—'}</td>
                    <td>{e.relation}</td>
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
