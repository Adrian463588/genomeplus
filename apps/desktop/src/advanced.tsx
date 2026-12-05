import { useEffect, useState } from 'react';
import { api, explain } from './api';
import type { PangenomeGraphResult, PedigreeSimulation, PopulationAnalysisResult, ProjectFile, SingleCellResult } from './api';

type Props = {
  projectId: number;
  files: ProjectFile[];
  onWorkflowDone: () => Promise<void>;
};

export function AdvancedGenetics({ projectId, files, onWorkflowDone }: Props) {
  const [subTab, setSubTab] = useState<'genetics' | 'singlecell' | 'pangenome'>('genetics');
  const [busy, setBusy] = useState('');
  const [error, setError] = useState('');

  // Pedigree
  const [mode, setMode] = useState('autosomal_recessive');
  const [motherGt, setMotherGt] = useState('Aa');
  const [fatherGt, setFatherGt] = useState('Aa');
  const [pedigree, setPedigree] = useState<PedigreeSimulation | null>(null);

  // Population
  const vcfFiles = files.filter((f) => f.kind === 'vcf');
  const [popVcfId, setPopVcfId] = useState<string>((vcfFiles.find((f) => f.name.includes('pop')) ?? vcfFiles[0])?.id.toString() ?? '');
  const [popResult, setPopResult] = useState<PopulationAnalysisResult | null>(null);

  // Single cell
  const scFiles = files.filter((f) => f.kind === 'single_cell_csv');
  const [scFileId, setScFileId] = useState<string>(scFiles[0]?.id.toString() ?? '');
  const [kClusters, setKClusters] = useState(3);
  const [scResult, setScResult] = useState<SingleCellResult | null>(null);

  // Pangenome
  const gfaFiles = files.filter((f) => f.kind === 'gfa');
  const [gfaFileId, setGfaFileId] = useState<string>(gfaFiles[0]?.id.toString() ?? '');
  const [pgResult, setPgResult] = useState<PangenomeGraphResult | null>(null);
  const [highlightPath, setHighlightPath] = useState<string>('');

  useEffect(() => {
    const defPop = (vcfFiles.find((f) => f.name.includes('pop')) ?? vcfFiles[0])?.id.toString() ?? '';
    setPopVcfId((cur) => (vcfFiles.some((f) => String(f.id) === cur) ? cur : defPop));
    setScFileId((cur) => (scFiles.some((f) => String(f.id) === cur) ? cur : (scFiles[0]?.id.toString() ?? '')));
    setGfaFileId((cur) => (gfaFiles.some((f) => String(f.id) === cur) ? cur : (gfaFiles[0]?.id.toString() ?? '')));
  }, [projectId, files]);

  async function runPedigree() {
    setError('');
    setBusy('Simulating Mendelian cross…');
    try {
      setPedigree(await api.simulatePedigree(mode, motherGt, fatherGt));
    } catch (reason) { setError(explain(reason)); }
    finally { setBusy(''); }
  }

  async function runPop() {
    if (!popVcfId) return;
    setError('');
    setBusy('Computing allele frequencies and exact HWE…');
    try {
      const [, res] = await api.runPopulationStats(projectId, Number(popVcfId));
      setPopResult(res);
      await onWorkflowDone();
    } catch (reason) { setError(explain(reason)); }
    finally { setBusy(''); }
  }

  async function runSc() {
    if (!scFileId) return;
    setError('');
    setBusy('Running CP10K normalization, PCA, and k-means…');
    try {
      const [, res] = await api.runSingleCell(projectId, Number(scFileId), kClusters);
      setScResult(res);
      await onWorkflowDone();
    } catch (reason) { setError(explain(reason)); }
    finally { setBusy(''); }
  }

  async function runGfa() {
    if (!gfaFileId) return;
    setError('');
    setBusy('Building pangenome variation graph…');
    try {
      const [, res] = await api.inspectPangenomeGfa(projectId, Number(gfaFileId));
      setPgResult(res);
      setHighlightPath(res.paths[0]?.name ?? '');
      await onWorkflowDone();
    } catch (reason) { setError(explain(reason)); }
    finally { setBusy(''); }
  }

  const handleModeChange = (nextMode: string) => {
    setMode(nextMode);
    if (nextMode.startsWith('x_linked')) {
      setMotherGt('XAXa');
      setFatherGt('XAY');
    } else {
      setMotherGt('Aa');
      setFatherGt('Aa');
    }
  };

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      <nav className="subtabs" aria-label="Advanced modules">
        <button type="button" aria-current={subTab === 'genetics' ? 'page' : undefined} onClick={() => setSubTab('genetics')}>Pedigree &amp; population</button>
        <button type="button" aria-current={subTab === 'singlecell' ? 'page' : undefined} onClick={() => setSubTab('singlecell')}>Single-cell expression</button>
        <button type="button" aria-current={subTab === 'pangenome' ? 'page' : undefined} onClick={() => setSubTab('pangenome')}>Pangenome graph</button>
      </nav>

      {busy && <p className="notice" role="status">{busy}</p>}
      {error && <p className="notice alert" role="alert">{error}</p>}

      {subTab === 'genetics' && (
        <>
          <section className="paper" aria-labelledby="ped-heading">
            <header className="panel-head">
              <div>
                <h2 id="ped-heading">Mendelian pedigree simulator</h2>
                <p className="muted">Single-locus Mendelian cross expectations for research and education only.</p>
              </div>
            </header>
            <div className="form-grid" style={{ marginTop: 12 }}>
              <div className="field">
                <label htmlFor="ped-mode">Inheritance mode</label>
                <select id="ped-mode" value={mode} onChange={(e) => handleModeChange(e.target.value)}>
                  <option value="autosomal_recessive">Autosomal recessive</option>
                  <option value="autosomal_dominant">Autosomal dominant</option>
                  <option value="x_linked_recessive">X-linked recessive</option>
                  <option value="x_linked_dominant">X-linked dominant</option>
                </select>
              </div>
              <div className="field">
                <label htmlFor="ped-m">Mother genotype</label>
                <select id="ped-m" value={motherGt} onChange={(e) => setMotherGt(e.target.value)}>
                  {mode.startsWith('x_linked') ? (
                    <>
                      <option value="XAXA">XAXA</option>
                      <option value="XAXa">XAXa</option>
                      <option value="XaXa">XaXa</option>
                    </>
                  ) : (
                    <>
                      <option value="AA">AA</option>
                      <option value="Aa">Aa</option>
                      <option value="aa">aa</option>
                    </>
                  )}
                </select>
              </div>
              <div className="field">
                <label htmlFor="ped-f">Father genotype</label>
                <select id="ped-f" value={fatherGt} onChange={(e) => setFatherGt(e.target.value)}>
                  {mode.startsWith('x_linked') ? (
                    <>
                      <option value="XAY">XAY</option>
                      <option value="XaY">XaY</option>
                    </>
                  ) : (
                    <>
                      <option value="AA">AA</option>
                      <option value="Aa">Aa</option>
                      <option value="aa">aa</option>
                    </>
                  )}
                </select>
              </div>
              <div>
                <button type="button" className="primary" onClick={() => void runPedigree()} disabled={Boolean(busy)}>Simulate cross</button>
              </div>
            </div>

            {pedigree && (
              <div style={{ marginTop: 14, display: 'grid', gap: 10 }}>
                <dl className="readouts">
                  <div><dt>Affected</dt><dd>{(100 * pedigree.affected_probability).toFixed(1)}%</dd></div>
                  <div><dt>Carrier</dt><dd>{(100 * pedigree.carrier_probability).toFixed(1)}%</dd></div>
                  <div><dt>Unaffected</dt><dd>{(100 * pedigree.unaffected_probability).toFixed(1)}%</dd></div>
                  <div><dt>Mode</dt><dd style={{ fontSize: '1rem' }}>{pedigree.mode.replace(/_/g, ' ')}</dd></div>
                </dl>
                <div className="table-region">
                  <table>
                    <thead><tr><th scope="col">Genotype</th><th scope="col">Sex</th><th scope="col">Classification</th><th scope="col">Probability</th></tr></thead>
                    <tbody>
                      {pedigree.outcomes.map((o, i) => (
                        <tr key={i}><th scope="row" className="mono">{o.genotype}</th><td>{o.sex}</td><td>{o.phenotype}</td><td>{(100 * o.probability).toFixed(1)}%</td></tr>
                      ))}
                    </tbody>
                  </table>
                </div>
                <p className="muted">{pedigree.disclaimer}</p>
              </div>
            )}
          </section>

          <section className="paper" aria-labelledby="pop-heading">
            <header className="panel-head">
              <div>
                <h2 id="pop-heading">Population genetics &amp; Hardy-Weinberg Equilibrium</h2>
                <p className="muted">Compute allele frequency, observed/expected heterozygosity, and Wigginton exact HWE p-values.</p>
              </div>
            </header>
            {vcfFiles.length === 0 ? (
              <p className="inset">Register a multi-sample VCF under Samples &amp; Files (or load the offline demo project).</p>
            ) : (
              <div className="form-grid" style={{ marginTop: 12 }}>
                <div className="field">
                  <label htmlFor="pop-vcf">Sample VCF</label>
                  <select id="pop-vcf" value={popVcfId} onChange={(e) => setPopVcfId(e.target.value)}>
                    {vcfFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
                  </select>
                </div>
                <div>
                  <button type="button" className="primary" onClick={() => void runPop()} disabled={Boolean(busy)}>Compute population stats</button>
                </div>
              </div>
            )}

            {popResult && (
              <div className="table-region" style={{ marginTop: 14 }}>
                <p><strong>{popResult.sample_count} samples</strong> · {popResult.variants_analyzed} biallelic loci analyzed</p>
                <table>
                  <thead>
                    <tr>
                      <th scope="col">Locus</th><th scope="col">ID</th><th scope="col">Called / Missing</th>
                      <th scope="col">AF</th><th scope="col">Ho</th><th scope="col">He</th><th scope="col">Exact HWE p</th>
                    </tr>
                  </thead>
                  <tbody>
                    {popResult.loci.slice(0, 50).map((l, idx) => (
                      <tr key={idx}>
                        <th scope="row" className="mono">{l.chromosome}:{l.position} {l.reference}→{l.alternate}</th>
                        <td>{l.id}</td>
                        <td>{l.n_called} / {l.n_missing}</td>
                        <td>{l.af === null ? '—' : l.af.toFixed(4)}</td>
                        <td>{l.ho === null ? '—' : l.ho.toFixed(4)}</td>
                        <td>{l.he === null ? '—' : l.he.toFixed(4)}</td>
                        <td>{l.hwe_exact_p === null ? '—' : l.hwe_exact_p.toExponential(3)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>
        </>
      )}

      {subTab === 'singlecell' && (
        <section className="paper" aria-labelledby="sc-heading">
          <header className="panel-head">
            <div>
              <h2 id="sc-heading">Single-cell expression clustering</h2>
              <p className="muted">CP10K log-normalization, highly variable genes, 2D PCA, and deterministic k-means clustering.</p>
            </div>
          </header>
          {scFiles.length === 0 ? (
            <p className="inset">Register a single-cell CSV/TSV matrix under Samples &amp; Files (or load the offline demo project).</p>
          ) : (
            <div className="form-grid" style={{ marginTop: 12 }}>
              <div className="field">
                <label htmlFor="sc-file">Cell-by-gene matrix</label>
                <select id="sc-file" value={scFileId} onChange={(e) => setScFileId(e.target.value)}>
                  {scFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
                </select>
              </div>
              <div className="field">
                <label htmlFor="sc-k">Clusters (k)</label>
                <input id="sc-k" type="number" min={2} max={8} value={kClusters} onChange={(e) => setKClusters(Number(e.target.value))} />
              </div>
              <div>
                <button type="button" className="primary" onClick={() => void runSc()} disabled={Boolean(busy)}>Cluster cells</button>
              </div>
            </div>
          )}

          {scResult && (
            <div style={{ marginTop: 14, display: 'grid', gap: 12 }}>
              <dl className="readouts">
                <div><dt>Cells retained</dt><dd>{scResult.retained_cells}</dd></div>
                <div><dt>Genes / HVGs</dt><dd>{scResult.total_genes} / {scResult.hvg_count}</dd></div>
                <div><dt>Silhouette score</dt><dd>{scResult.silhouette_score === null ? 'N/A' : scResult.silhouette_score.toFixed(3)}</dd></div>
                <div><dt>PC1 + PC2 var</dt><dd>{(100 * (scResult.explained_variance_ratio[0] + scResult.explained_variance_ratio[1])).toFixed(1)}%</dd></div>
              </dl>

              <figure className="chart">
                <figcaption>
                  <strong>Single-cell 2D PCA clusters</strong>
                  <span>PC1 {(100 * scResult.explained_variance_ratio[0]).toFixed(1)}% · PC2 {(100 * scResult.explained_variance_ratio[1]).toFixed(1)}%</span>
                </figcaption>
                <SingleCellSvg cells={scResult.cells} />
              </figure>

              <div className="table-region">
                <table>
                  <caption>Cluster summaries &amp; marker genes</caption>
                  <thead><tr><th scope="col">Cluster</th><th scope="col">Cells</th><th scope="col">Mean counts</th><th scope="col">Mean genes</th><th scope="col">Top enriched markers</th></tr></thead>
                  <tbody>
                    {scResult.clusters.map((c) => (
                      <tr key={c.cluster}>
                        <th scope="row">Cluster {c.cluster + 1}</th>
                        <td>{c.cell_count}</td>
                        <td>{c.mean_counts.toFixed(1)}</td>
                        <td>{c.mean_genes.toFixed(1)}</td>
                        <td className="mono">{c.top_markers.join(', ') || '—'}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
          )}
        </section>
      )}

      {subTab === 'pangenome' && (
        <section className="paper" aria-labelledby="pg-heading">
          <header className="panel-head">
            <div>
              <h2 id="pg-heading">Pangenome variation graph (GFA v1.0)</h2>
              <p className="muted">Inspect segment nodes, links, bubble junctions, and haplotype path traversals.</p>
            </div>
          </header>
          {gfaFiles.length === 0 ? (
            <p className="inset">Register a GFA v1.0 graph file under Samples &amp; Files (or load the offline demo project).</p>
          ) : (
            <div className="form-grid" style={{ marginTop: 12 }}>
              <div className="field">
                <label htmlFor="pg-file">GFA graph file</label>
                <select id="pg-file" value={gfaFileId} onChange={(e) => setGfaFileId(e.target.value)}>
                  {gfaFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
                </select>
              </div>
              <div>
                <button type="button" className="primary" onClick={() => void runGfa()} disabled={Boolean(busy)}>Inspect graph</button>
              </div>
            </div>
          )}

          {pgResult && (
            <div style={{ marginTop: 14, display: 'grid', gap: 12 }}>
              <dl className="readouts">
                <div><dt>Segments</dt><dd>{pgResult.segment_count}</dd></div>
                <div><dt>Total bases</dt><dd>{pgResult.total_bases.toLocaleString()}</dd></div>
                <div><dt>Links</dt><dd>{pgResult.link_count}</dd></div>
                <div><dt>Bubble junctions</dt><dd>{pgResult.bubble_junction_count}</dd></div>
              </dl>

              {pgResult.paths.length > 0 && (
                <div className="actions" style={{ marginTop: 0 }}>
                  <span>Highlight haplotype path:</span>
                  {pgResult.paths.map((p) => (
                    <button key={p.name} type="button" aria-pressed={highlightPath === p.name} onClick={() => setHighlightPath(p.name)}>
                      {p.name} ({p.total_bases} bp)
                    </button>
                  ))}
                </div>
              )}

              <figure className="chart">
                <figcaption><strong>Variation graph topology</strong><span>{pgResult.has_cycles ? 'Contains cycles' : 'Acyclic'}</span></figcaption>
                <PangenomeSvg graph={pgResult} activePath={highlightPath} />
              </figure>
            </div>
          )}
        </section>
      )}
    </div>
  );
}

function SingleCellSvg({ cells }: { cells: SingleCellResult['cells'] }) {
  if (cells.length === 0) return null;
  const xs = cells.map((c) => c.pc1);
  const ys = cells.map((c) => c.pc2);
  const minX = Math.min(...xs) - 1;
  const maxX = Math.max(...xs) + 1;
  const minY = Math.min(...ys) - 1;
  const maxY = Math.max(...ys) + 1;
  const colors = ['var(--primary)', 'var(--teal)', 'var(--amber)', '#2b6cb0', '#9b2c2c', '#4a5568', '#6b46c1', '#2c7a7b'];
  const mapX = (x: number) => 45 + ((x - minX) / Math.max(1e-6, maxX - minX)) * 620;
  const mapY = (y: number) => 195 - ((y - minY) / Math.max(1e-6, maxY - minY)) * 165;
  return (
    <svg viewBox="0 0 720 225" role="img" aria-label="Single-cell 2D PCA scatter plot colored and shaped by cluster">
      <line x1="45" y1="195" x2="680" y2="195" className="rule" />
      <line x1="45" y1="20" x2="45" y2="195" className="rule" />
      {cells.map((c) => {
        const cx = mapX(c.pc1);
        const cy = mapY(c.pc2);
        const col = colors[c.cluster % colors.length];
        if (c.cluster % 3 === 1) {
          return (
            <polygon key={c.cell_id} points={`${cx},${cy - 5} ${cx - 4.5},${cy + 4} ${cx + 4.5},${cy + 4}`} fill={col}>
              <title>{c.cell_id} · Cluster {c.cluster + 1}</title>
            </polygon>
          );
        }
        if (c.cluster % 3 === 2) {
          return (
            <rect key={c.cell_id} x={cx - 4} y={cy - 4} width={8} height={8} fill={col}>
              <title>{c.cell_id} · Cluster {c.cluster + 1}</title>
            </rect>
          );
        }
        return (
          <circle key={c.cell_id} cx={cx} cy={cy} r="4.5" fill={col}>
            <title>{c.cell_id} · Cluster {c.cluster + 1}</title>
          </circle>
        );
      })}
      <text x="360" y="216" textAnchor="middle">PC1 (distinct shapes &amp; colors per cluster)</text>
    </svg>
  );
}

function PangenomeSvg({ graph, activePath }: { graph: PangenomeGraphResult; activePath: string }) {
  const activeSet = new Set(graph.paths.find((p) => p.name === activePath)?.segments ?? []);
  const maxLayer = Math.max(1, ...graph.segments.map((s) => s.layer));
  const maxLane = Math.max(1, ...graph.segments.map((s) => s.lane));
  const posMap = new Map<string, { x: number; y: number }>();
  for (const s of graph.segments) {
    const x = 60 + (s.layer / maxLayer) * 580;
    const y = 45 + (s.lane / Math.max(1, maxLane)) * 100;
    posMap.set(s.id, { x, y });
  }
  return (
    <svg viewBox="0 0 720 190" role="img" aria-label="Pangenome GFA variation graph">
      {graph.links.map((l, idx) => {
        const from = posMap.get(l.from_id);
        const to = posMap.get(l.to_id);
        if (!from || !to) return null;
        const active = activeSet.has(l.from_id) && activeSet.has(l.to_id);
        return (
          <line key={idx} x1={from.x + 28} y1={from.y} x2={to.x - 28} y2={to.y}
            stroke={active ? 'var(--primary)' : 'var(--border)'} strokeWidth={active ? 3 : 1.5} />
        );
      })}
      {graph.segments.map((s) => {
        const pt = posMap.get(s.id)!;
        const active = activeSet.has(s.id);
        return (
          <g key={s.id}>
            <rect x={pt.x - 28} y={pt.y - 18} width="56" height="36" rx="8"
              fill={active ? 'var(--lavender)' : 'var(--panel)'}
              stroke={s.is_bubble_junction ? 'var(--primary)' : 'var(--edge)'}
              strokeWidth={s.is_bubble_junction ? 2.5 : 1.5}>
              <title>{s.id} ({s.length} bp): {s.sequence_preview}</title>
            </rect>
            <text x={pt.x} y={pt.y - 2} textAnchor="middle" fontSize="11" fontWeight="600" fill="var(--ink)">{s.id}</text>
            <text x={pt.x} y={pt.y + 12} textAnchor="middle" fontSize="10">{s.length} bp</text>
          </g>
        );
      })}
    </svg>
  );
}
