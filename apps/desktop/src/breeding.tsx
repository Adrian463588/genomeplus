import { useCallback, useEffect, useMemo, useState } from 'react';
import { api, explain } from './api';
import type {
  BreedingOverview,
  BreedingPanelOption,
  Format,
  GblupCvResult,
  GenotypeSummary,
  GrmResult,
  GwasResult,
  LdSummaryResult,
  PcaResult,
  PedigreeAMatrixResult,
  TrialEnvironmentComparison,
  WcrCatalog,
} from './api';

type Props = {
  projectId: number;
  projectName: string;
};

type InnerTab = 'germplasm' | 'quantgen' | 'prediction' | 'crops' | 'pedigree';

function HeatmapSvg({ title, labels, matrix }: { title: string; labels: string[]; matrix: number[][] }) {
  const n = Math.min(labels.length, 32);
  if (n === 0) return null;
  const cell = Math.max(8, Math.min(26, Math.floor(320 / n)));
  const pad = 74;
  const size = pad + n * cell + 16;

  let minV = Infinity;
  let maxV = -Infinity;
  for (let i = 0; i < n; i++) {
    for (let j = 0; j < n; j++) {
      const v = matrix[i]?.[j] ?? 0;
      if (v < minV) minV = v;
      if (v > maxV) maxV = v;
    }
  }
  const span = Math.max(maxV - minV, 1e-9);
  const colorFor = (v: number) => {
    const t = Math.max(0, Math.min(1, (v - minV) / span));
    const r = Math.round(244 - t * 141);
    const g = Math.round(241 - t * 155);
    const b = Math.round(252 - t * 98);
    return `rgb(${r},${g},${b})`;
  };

  return (
    <figure className="paper" style={{ padding: 14 }}>
      <figcaption style={{ fontWeight: 650, marginBottom: 8 }}>
        {title} {labels.length > n ? `(previewing first ${n} of ${labels.length})` : `(${n} × ${n})`}
      </figcaption>
      <svg viewBox={`0 0 ${size} ${size}`} style={{ width: '100%', maxWidth: 420, height: 'auto', display: 'block' }} role="img" aria-label={title}>
        {Array.from({ length: n }, (_, i) => (
          <text key={`row-${i}`} x={pad - 6} y={pad + i * cell + cell * 0.72} textAnchor="end" fontSize={n > 16 ? 7 : 9.5} fill="#263444">
            {labels[i].slice(0, 10)}
          </text>
        ))}
        {Array.from({ length: n }, (_, j) => (
          <text
            key={`col-${j}`}
            x={pad + j * cell + cell * 0.5}
            y={pad - 6}
            textAnchor="start"
            fontSize={n > 16 ? 7 : 9.5}
            fill="#263444"
            transform={`rotate(-45 ${pad + j * cell + cell * 0.5} ${pad - 6})`}
          >
            {labels[j].slice(0, 10)}
          </text>
        ))}
        {Array.from({ length: n }, (_, i) =>
          Array.from({ length: n }, (_, j) => {
            const v = matrix[i]?.[j] ?? 0;
            return (
              <rect
                key={`${i}-${j}`}
                x={pad + j * cell}
                y={pad + i * cell}
                width={cell - 0.5}
                height={cell - 0.5}
                fill={colorFor(v)}
                rx={1.5}
              >
                <title>{`${labels[i]} × ${labels[j]}: ${v.toFixed(4)}`}</title>
              </rect>
            );
          }),
        )}
      </svg>
      <small className="muted num">Scale: {minV.toFixed(3)} to {maxV.toFixed(3)}</small>
    </figure>
  );
}

function PcaScatterSvg({ pca }: { pca: PcaResult }) {
  const pts = pca.coordinates.filter((c) => c.coords.length >= 2);
  if (pts.length === 0) return null;
  const xs = pts.map((p) => p.coords[0]);
  const ys = pts.map((p) => p.coords[1]);
  const minX = Math.min(...xs);
  const maxX = Math.max(...xs);
  const minY = Math.min(...ys);
  const maxY = Math.max(...ys);
  const spanX = Math.max(maxX - minX, 1e-6);
  const spanY = Math.max(maxY - minY, 1e-6);
  const w = 400;
  const h = 240;
  const pad = 34;

  const ev1 = ((pca.explained_variance_ratio[0] ?? 0) * 100).toFixed(1);
  const ev2 = ((pca.explained_variance_ratio[1] ?? 0) * 100).toFixed(1);

  return (
    <figure className="paper" style={{ padding: 14 }}>
      <figcaption style={{ fontWeight: 650, marginBottom: 6 }}>
        Genotype PCA (PC1 {ev1}% · PC2 {ev2}%)
      </figcaption>
      <svg viewBox={`0 0 ${w} ${h}`} style={{ width: '100%', height: 'auto', display: 'block' }} role="img" aria-label="Genotype PCA scatter">
        <rect x={pad} y={14} width={w - pad - 14} height={h - pad - 18} fill="#faf8f3" stroke="#d9d6df" rx={6} />
        {pts.slice(0, 240).map((p) => {
          const cx = pad + ((p.coords[0] - minX) / spanX) * (w - pad - 24) + 5;
          const cy = h - pad - ((p.coords[1] - minY) / spanY) * (h - pad - 28) - 4;
          return (
            <circle key={p.accession_code} cx={cx} cy={cy} r={3.4} fill="#67569A" fillOpacity={0.78}>
              <title>{`${p.accession_code}: (${p.coords[0].toFixed(2)}, ${p.coords[1].toFixed(2)})`}</title>
            </circle>
          );
        })}
        <text x={w / 2} y={h - 6} textAnchor="middle" fontSize={10} fill="#263444">{`PC1 (${ev1}%)`}</text>
        <text x={12} y={h / 2} textAnchor="middle" fontSize={10} fill="#263444" transform={`rotate(-90 12 ${h / 2})`}>{`PC2 (${ev2}%)`}</text>
      </svg>
    </figure>
  );
}

function PredScatterSvg({ result }: { result: GblupCvResult }) {
  const pts = result.predictions;
  if (pts.length === 0) return null;
  const vals = [...pts.map((p) => p.observed), ...pts.map((p) => p.predicted)];
  const lo = Math.min(...vals);
  const hi = Math.max(...vals);
  const span = Math.max(hi - lo, 1e-6);
  const w = 400;
  const h = 230;
  const pad = 38;
  const toX = (v: number) => pad + ((v - lo) / span) * (w - pad - 18);
  const toY = (v: number) => h - pad - ((v - lo) / span) * (h - pad - 16);

  return (
    <figure className="paper" style={{ padding: 14 }}>
      <figcaption style={{ fontWeight: 650, marginBottom: 6 }}>
        Observed vs Predicted ({result.trait_name})
      </figcaption>
      <svg viewBox={`0 0 ${w} ${h}`} style={{ width: '100%', height: 'auto', display: 'block' }} role="img" aria-label="GBLUP Observed vs Predicted scatter">
        <rect x={pad} y={12} width={w - pad - 14} height={h - pad - 12} fill="#faf8f3" stroke="#d9d6df" rx={6} />
        <line x1={toX(lo)} y1={toY(lo)} x2={toX(hi)} y2={toY(hi)} stroke="#5b7a68" strokeDasharray="4 4" strokeWidth={1.5} />
        {pts.map((p, i) => (
          <circle key={i} cx={toX(p.observed)} cy={toY(p.predicted)} r={3.6} fill="#67569A" fillOpacity={0.82}>
            <title>{`${p.accession_code} (${p.environment_label}): obs=${p.observed.toFixed(3)}, pred=${p.predicted.toFixed(3)}`}</title>
          </circle>
        ))}
        <text x={w / 2} y={h - 6} textAnchor="middle" fontSize={10} fill="#263444">Observed trait value</text>
        <text x={12} y={h / 2} textAnchor="middle" fontSize={10} fill="#263444" transform={`rotate(-90 12 ${h / 2})`}>GEBV predicted</text>
      </svg>
    </figure>
  );
}

function ManhattanSvg({ gwas }: { gwas: GwasResult }) {
  if (gwas.hits.length === 0) return null;
  const sorted = [...gwas.hits].sort((a, b) => a.marker_index - b.marker_index);
  const maxY = Math.max(3, ...sorted.map((h) => h.neg_log10_p));
  const w = 480;
  const h = 210;
  const pad = 36;
  const bonfY = -Math.log10(0.05 / Math.max(1, gwas.markers_tested));

  return (
    <figure className="paper" style={{ padding: 14 }}>
      <figcaption style={{ fontWeight: 650, marginBottom: 6 }}>
        Manhattan Plot · lambda_GC = {gwas.lambda_gc.toFixed(3)} ({gwas.markers_tested} markers)
      </figcaption>
      <svg viewBox={`0 0 ${w} ${h}`} style={{ width: '100%', height: 'auto', display: 'block' }} role="img" aria-label="GWAS Manhattan plot">
        <rect x={pad} y={12} width={w - pad - 14} height={h - pad - 12} fill="#faf8f3" stroke="#d9d6df" rx={6} />
        {bonfY <= maxY && (
          <line
            x1={pad}
            x2={w - 14}
            y1={h - pad - (bonfY / maxY) * (h - pad - 18)}
            y2={h - pad - (bonfY / maxY) * (h - pad - 18)}
            stroke="#c1644b"
            strokeDasharray="4 4"
            strokeWidth={1.3}
          />
        )}
        {sorted.map((hit, i) => {
          const cx = pad + ((i + 0.5) / sorted.length) * (w - pad - 18);
          const cy = h - pad - (hit.neg_log10_p / maxY) * (h - pad - 18);
          return (
            <circle key={hit.marker} cx={cx} cy={cy} r={hit.fdr_q < 0.05 ? 4.5 : 3} fill={hit.fdr_q < 0.05 ? '#c1644b' : '#67569A'}>
              <title>{`${hit.marker}: p=${hit.p_value.toExponential(2)}, FDR=${hit.fdr_q.toFixed(4)}, beta=${hit.beta.toFixed(3)}`}</title>
            </circle>
          );
        })}
        <text x={w / 2} y={h - 6} textAnchor="middle" fontSize={10} fill="#263444">Marker index</text>
        <text x={12} y={h / 2} textAnchor="middle" fontSize={10} fill="#263444" transform={`rotate(-90 12 ${h / 2})`}>-log10(p)</text>
      </svg>
    </figure>
  );
}

export function PrecisionBreeding({ projectId, projectName }: Props) {
  const [innerTab, setInnerTab] = useState<InnerTab>('germplasm');
  const [overview, setOverview] = useState<BreedingOverview | null>(null);
  const [panels, setPanels] = useState<BreedingPanelOption[]>([]);
  const [selectedPanel, setSelectedPanel] = useState<string>('fixture_diploid');
  const [ploidyInput, setPloidyInput] = useState<number>(2);
  const [mafMin, setMafMin] = useState<number>(0.05);
  const [traitName, setTraitName] = useState<string>('grain_yield');
  const [cvMode, setCvMode] = useState<'grouped_k_fold' | 'leave_one_environment_out'>('leave_one_environment_out');
  const [lambdaRidge, setLambdaRidge] = useState<number>(1.0);
  const [envFilter, setEnvFilter] = useState<string>('');
  const [reportFmt, setReportFmt] = useState<Format>('html');

  const [busy, setBusy] = useState('');
  const [error, setError] = useState('');
  const [note, setNote] = useState('');

  const [genoSummary, setGenoSummary] = useState<GenotypeSummary | null>(null);
  const [grm, setGrm] = useState<GrmResult | null>(null);
  const [pca, setPca] = useState<PcaResult | null>(null);
  const [ld, setLd] = useState<LdSummaryResult | null>(null);
  const [gwas, setGwas] = useState<GwasResult | null>(null);
  const [gblup, setGblup] = useState<GblupCvResult | null>(null);
  const [envComp, setEnvComp] = useState<TrialEnvironmentComparison | null>(null);
  const [pedA, setPedA] = useState<PedigreeAMatrixResult | null>(null);
  const [wcr, setWcr] = useState<WcrCatalog | null>(null);
  const [wcrQuery, setWcrQuery] = useState('');
  const [wcrSpeciesFilter, setWcrSpeciesFilter] = useState('all');

  const loadOverview = useCallback(async () => {
    setError('');
    try {
      const [ov, pnl, cat] = await Promise.all([
        api.breedingOverview(projectId),
        api.breedingPanels(),
        api.breedingLoadWcrCatalog().catch(() => null),
      ]);
      setOverview(ov);
      setPanels(pnl);
      if (cat) setWcr(cat);
      if (ov.trait_names.length > 0 && !ov.trait_names.includes(traitName)) {
        setTraitName(ov.trait_names[0]);
      }
    } catch (reason) {
      setError(explain(reason));
    }
  }, [projectId, traitName]);

  useEffect(() => {
    void loadOverview();
  }, [projectId]);

  const handlePanelSelect = (key: string) => {
    setSelectedPanel(key);
    const match = panels.find((p) => p.key === key);
    if (match) setPloidyInput(match.ploidy);
    setGrm(null);
    setPca(null);
    setLd(null);
    setGwas(null);
    setGblup(null);
  };

  async function runBusy<T>(label: string, fn: () => Promise<T>): Promise<T | null> {
    setError('');
    setNote('');
    setBusy(label);
    try {
      return await fn();
    } catch (reason) {
      setError(explain(reason));
      return null;
    } finally {
      setBusy('');
    }
  }

  const filteredWcr = useMemo(() => {
    if (!wcr) return [];
    const q = wcrQuery.trim().toLowerCase();
    return wcr.entries.filter((e) => {
      if (wcrSpeciesFilter !== 'all' && !e.species.toLowerCase().includes(wcrSpeciesFilter)) return false;
      if (!q) return true;
      return e.name.toLowerCase().includes(q) || e.summary.toLowerCase().includes(q);
    });
  }, [wcr, wcrQuery, wcrSpeciesFilter]);

  const summaryRowsForExport: [string, string][] = useMemo(() => {
    const rows: [string, string][] = [
      ['Project', projectName],
      ['Germplasm accessions', String(overview?.germplasm.length ?? 0)],
      ['Breeding trials', String(overview?.trials.length ?? 0)],
      ['Phenotype observations', String(overview?.phenotype_count ?? 0)],
      ['Pedigree edges', String(overview?.pedigree_edges.length ?? 0)],
    ];
    if (grm) rows.push(['VanRaden GRM', `${grm.samples.length} samples, ${grm.retained_marker_count} markers, mean diag ${grm.diag_mean.toFixed(4)}`]);
    if (gblup) rows.push(['GBLUP CV', `${gblup.cv_mode}, r=${gblup.overall_pearson_r?.toFixed(4) ?? 'NA'}, RMSE=${gblup.overall_rmse.toFixed(4)}`]);
    if (pedA) rows.push(['Henderson Pedigree A', `${pedA.individuals.length} individuals, mean F=${pedA.mean_inbreeding.toFixed(4)}`]);
    return rows;
  }, [projectName, overview, grm, gblup, pedA]);

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      <section className="paper" aria-labelledby="breeding-title">
        <header className="panel-head">
          <div>
            <h2 id="breeding-title">Computational genomics &amp; precision breeding</h2>
            <p className="muted">Offline-first germplasm registry, VanRaden GRM (diploid guard), PCA/LD/GWAS, leakage-free GBLUP, G×E stability, coffee/crop evidence &amp; Henderson A-matrix.</p>
          </div>
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: 8 }}>
            <button
              type="button"
              className="primary"
              disabled={Boolean(busy)}
              onClick={() =>
                void runBusy('Loading CIMMYT wheat, WCR/CQI coffee, Mrode pedigree & crop QTLs…', async () => {
                  const ov = await api.breedingProvisionDemo(projectId);
                  setOverview(ov);
                  if (ov.pedigree_edges.length > 0) {
                    setPedA(await api.breedingComputePedigreeA(projectId));
                  }
                  setNote(`Loaded ${ov.germplasm.length} germplasm accessions, ${ov.phenotype_count} trial observations, ${ov.pedigree_edges.length} pedigree edges, and ${ov.trait_evidence.length} QTL evidence records.`);
                })
              }
            >
              Load real breeding demo
            </button>
            <button
              type="button"
              disabled={Boolean(busy)}
              onClick={() =>
                void runBusy('Exporting BrAPI v2.1 JSON…', async () => {
                  if (await api.breedingExportBrapi(projectId)) setNote('BrAPI v2.1 bundle exported.');
                })
              }
            >
              Export BrAPI v2.1
            </button>
            <select aria-label="Breeding report format" value={reportFmt} onChange={(e) => setReportFmt(e.target.value as Format)}>
              <option value="html">HTML</option>
              <option value="json">JSON</option>
              <option value="csv">CSV</option>
            </select>
            <button
              type="button"
              disabled={Boolean(busy)}
              onClick={() =>
                void runBusy('Exporting breeding report…', async () => {
                  if (
                    await api.breedingExportReport(
                      projectId,
                      'GenomePlus Precision Breeding Verification Summary',
                      summaryRowsForExport,
                      [
                        'Research use only; all genomic prediction accuracies depend on LD structure and marker density.',
                        'Diploid VanRaden GRM and GBLUP explicitly reject polyploid matrices (ploidy != 2).',
                      ],
                      reportFmt,
                    )
                  ) {
                    setNote('Breeding report saved.');
                  }
                })
              }
            >
              Export report
            </button>
          </div>
        </header>

        <dl className="readouts" style={{ marginTop: 12 }}>
          <div><dt>Accessions</dt><dd className="num">{overview?.germplasm.length ?? 0}</dd></div>
          <div><dt>Trials</dt><dd className="num">{overview?.trials.length ?? 0}</dd></div>
          <div><dt>Phenotypes</dt><dd className="num">{overview?.phenotype_count ?? 0}</dd></div>
          <div><dt>Pedigree</dt><dd className="num">{overview?.pedigree_edges.length ?? 0}</dd></div>
          <div><dt>QTL Evidence</dt><dd className="num">{overview?.trait_evidence.length ?? 0}</dd></div>
        </dl>
      </section>

      <nav className="subtabs" aria-label="Precision breeding modules">
        <button type="button" aria-current={innerTab === 'germplasm' ? 'page' : undefined} onClick={() => setInnerTab('germplasm')}>Germplasm &amp; trials</button>
        <button type="button" aria-current={innerTab === 'quantgen' ? 'page' : undefined} onClick={() => setInnerTab('quantgen')}>Quantitative genetics</button>
        <button type="button" aria-current={innerTab === 'prediction' ? 'page' : undefined} onClick={() => setInnerTab('prediction')}>Prediction &amp; G×E</button>
        <button type="button" aria-current={innerTab === 'crops' ? 'page' : undefined} onClick={() => setInnerTab('crops')}>Coffee &amp; crops</button>
        <button type="button" aria-current={innerTab === 'pedigree' ? 'page' : undefined} onClick={() => setInnerTab('pedigree')}>Livestock pedigree</button>
      </nav>

      {busy && <p className="notice" role="status">{busy}</p>}
      {note && <p className="notice" role="status">{note}</p>}
      {error && <p className="notice alert" role="alert">{error}</p>}

      {innerTab === 'germplasm' && (
        <div style={{ display: 'grid', gap: 16 }}>
          <section className="paper">
            <header className="panel-head">
              <div>
                <h3>Germplasm accessions ({overview?.germplasm.length ?? 0})</h3>
                <p className="muted">Species-resolved accessions with declared ploidy level and program provenance.</p>
              </div>
              <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                <button type="button" disabled={Boolean(busy)} onClick={() => void runBusy('Importing germplasm CSV…', async () => {
                  const n = await api.breedingImportCsv(projectId, 'germplasm');
                  if (n !== null) { await loadOverview(); setNote(`Imported ${n} germplasm accessions.`); }
                })}>Import germplasm CSV</button>
                <button type="button" disabled={Boolean(busy)} onClick={() => void runBusy('Importing phenotypes CSV…', async () => {
                  const n = await api.breedingImportCsv(projectId, 'phenotypes');
                  if (n !== null) { await loadOverview(); setNote(`Imported ${n} phenotype observations.`); }
                })}>Import phenotypes CSV</button>
              </div>
            </header>
            {(!overview || overview.germplasm.length === 0) ? (
              <p className="inset" style={{ marginTop: 12 }}>No germplasm rows yet. Use “Load real breeding demo” or import a MIAPPE/CSV file.</p>
            ) : (
              <div className="table-region" style={{ marginTop: 12, maxHeight: 320 }}>
                <table>
                  <thead><tr><th scope="col">Code</th><th scope="col">Name</th><th scope="col">Species</th><th scope="col">Ploidy</th><th scope="col">Origin / Program</th></tr></thead>
                  <tbody>
                    {overview.germplasm.slice(0, 80).map((g) => (
                      <tr key={g.id}>
                        <th scope="row" className="mono">{g.accession_code}</th>
                        <td>{g.name}</td>
                        <td><em>{g.species}</em></td>
                        <td className="num">{g.ploidy}x</td>
                        <td>{g.origin || g.breeding_program}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>

          <section className="paper">
            <header className="panel-head">
              <div>
                <h3>Trials ({overview?.trials.length ?? 0})</h3>
                <p className="muted">Multi-environment test sites linked to phenotype observations.</p>
              </div>
            </header>
            {overview && overview.trials.length > 0 ? (
              <div className="table-region" style={{ marginTop: 12, maxHeight: 260 }}>
                <table>
                  <thead><tr><th scope="col">Trial code</th><th scope="col">Species</th><th scope="col">Environment</th><th scope="col">Season</th><th scope="col">Design</th></tr></thead>
                  <tbody>
                    {overview.trials.slice(0, 60).map((t) => (
                      <tr key={t.id}>
                        <th scope="row" className="mono">{t.trial_code}</th>
                        <td><em>{t.species}</em></td>
                        <td>{t.environment_label || t.location}</td>
                        <td>{t.season}</td>
                        <td>{t.design_type}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            ) : (
              <p className="inset" style={{ marginTop: 12 }}>No breeding trials registered yet.</p>
            )}
          </section>
        </div>
      )}

      {innerTab === 'quantgen' && (
        <div style={{ display: 'grid', gap: 16 }}>
          <section className="paper">
            <header className="panel-head">
              <div>
                <h3>Genotype dosage panel &amp; ploidy control</h3>
                <p className="muted">Select a bundled real dataset or custom dosage CSV. VanRaden Method 1 strictly blocks ploidy ≠ 2.</p>
              </div>
              <button type="button" onClick={() => void runBusy('Picking CSV…', async () => {
                const picked = await api.breedingPickGenotypeCsv();
                if (picked) { setSelectedPanel(picked); setNote(`Selected custom CSV: ${picked}`); }
              })}>Choose CSV file…</button>
            </header>
            <div className="form-grid" style={{ marginTop: 12 }}>
              <div className="field">
                <label htmlFor="panel-select">Genotype panel</label>
                <select id="panel-select" value={selectedPanel} onChange={(e) => handlePanelSelect(e.target.value)}>
                  {panels.map((p) => (
                    <option key={p.key} value={p.key} disabled={!p.available}>
                      {p.label} {p.available ? '' : '(not downloaded)'}
                    </option>
                  ))}
                  {!panels.some((p) => p.key === selectedPanel) && <option value={selectedPanel}>{selectedPanel}</option>}
                </select>
              </div>
              <div className="field">
                <label htmlFor="ploidy-input">Declared ploidy</label>
                <input id="ploidy-input" type="number" min={2} max={12} value={ploidyInput} onChange={(e) => setPloidyInput(Number(e.target.value) || 2)} />
              </div>
              <div className="field">
                <label htmlFor="maf-input">MAF threshold</label>
                <input id="maf-input" type="number" step={0.01} min={0} max={0.45} value={mafMin} onChange={(e) => setMafMin(Number(e.target.value) || 0)} />
              </div>
              <div className="field">
                <label htmlFor="gwas-trait">GWAS trait</label>
                <input id="gwas-trait" value={traitName} onChange={(e) => setTraitName(e.target.value)} placeholder="grain_yield" />
              </div>
            </div>
            <div style={{ display: 'flex', flexWrap: 'wrap', gap: 8, marginTop: 12 }}>
              <button type="button" disabled={Boolean(busy)} onClick={() => void runBusy('Computing Genotype QC & Memory sizing…', async () => {
                setGenoSummary(await api.breedingRunGenotypeSummary(projectId, selectedPanel, ploidyInput));
              })}>Run QC &amp; Memory</button>
              <button type="button" className="primary" disabled={Boolean(busy)} onClick={() => void runBusy('Computing VanRaden Method 1 GRM…', async () => {
                setGrm(await api.breedingRunGrm(projectId, selectedPanel, ploidyInput, mafMin));
              })}>Compute VanRaden GRM</button>
              <button type="button" disabled={Boolean(busy)} onClick={() => void runBusy('Computing Population PCA (Jacobi)…', async () => {
                setPca(await api.breedingRunPca(projectId, selectedPanel, ploidyInput, mafMin, 4));
              })}>Run PCA</button>
              <button type="button" disabled={Boolean(busy)} onClick={() => void runBusy('Computing Pairwise LD r²…', async () => {
                setLd(await api.breedingRunLd(projectId, selectedPanel, ploidyInput, 60, mafMin));
              })}>Compute LD Decay</button>
              <button type="button" disabled={Boolean(busy)} onClick={() => void runBusy('Running OLS GWAS + 2 PCs…', async () => {
                setGwas(await api.breedingRunGwas(projectId, selectedPanel, ploidyInput, traitName, envFilter || null, 2, mafMin));
              })}>Run OLS GWAS</button>
            </div>
          </section>

          {genoSummary && (
            <section className="paper">
              <h3>Genotype QC &amp; Bit-Packed Memory Profile</h3>
              <dl className="readouts" style={{ marginTop: 8 }}>
                <div><dt>Samples</dt><dd className="num">{genoSummary.sample_count}</dd></div>
                <div><dt>Markers</dt><dd className="num">{genoSummary.marker_count}</dd></div>
                <div><dt>Missingness</dt><dd className="num">{(genoSummary.missing_rate * 100).toFixed(2)}%</dd></div>
                <div><dt>Mean MAF</dt><dd className="num">{genoSummary.mean_maf.toFixed(4)}</dd></div>
                <div><dt>2-bit / i8 / f64</dt><dd className="num">{`${genoSummary.memory_bytes_2bit} B / ${genoSummary.memory_bytes_i8} B / ${genoSummary.memory_bytes_f64} B`}</dd></div>
              </dl>
              {genoSummary.warnings.map((w, i) => <p key={i} className="notice" style={{ marginTop: 8 }}>{w}</p>)}
            </section>
          )}

          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(340px, 1fr))', gap: 16 }}>
            {grm && <HeatmapSvg title={grm.method} labels={grm.samples} matrix={grm.matrix} />}
            {pca && <PcaScatterSvg pca={pca} />}
          </div>

          {ld && (
            <section className="paper">
              <h3>Pairwise Dosage LD r² (mean {ld.mean_r2.toFixed(4)} · p90 {ld.p90_r2.toFixed(4)})</h3>
              <div className="table-region" style={{ marginTop: 8 }}>
                <table>
                  <thead><tr><th scope="col">Index lag bin</th><th scope="col">Pairs</th><th scope="col">Mean r²</th><th scope="col">Median r²</th><th scope="col">P90 r²</th></tr></thead>
                  <tbody>
                    {ld.bins.map((b) => (
                      <tr key={b.lag_label}><th scope="row">{b.lag_label}</th><td className="num">{b.pair_count}</td><td className="num">{b.mean_r2.toFixed(4)}</td><td className="num">{b.median_r2.toFixed(4)}</td><td className="num">{b.p90_r2.toFixed(4)}</td></tr>
                    ))}
                  </tbody>
                </table>
              </div>
              {ld.limitations.map((l, i) => <small key={i} className="muted" style={{ marginTop: 6 }}>{l}</small>)}
            </section>
          )}

          {gwas && (
            <div style={{ display: 'grid', gap: 12 }}>
              <ManhattanSvg gwas={gwas} />
              <section className="paper">
                <h3>Top GWAS Loci ({gwas.method})</h3>
                <div className="table-region" style={{ marginTop: 8 }}>
                  <table>
                    <thead><tr><th scope="col">Marker</th><th scope="col">MAF</th><th scope="col">Beta</th><th scope="col">SE</th><th scope="col">p-value</th><th scope="col">FDR q</th></tr></thead>
                    <tbody>
                      {gwas.hits.slice(0, 15).map((h) => (
                        <tr key={h.marker}>
                          <th scope="row" className="mono">{h.marker}</th>
                          <td className="num">{h.maf.toFixed(3)}</td>
                          <td className="num">{h.beta.toFixed(4)}</td>
                          <td className="num">{h.se.toFixed(4)}</td>
                          <td className="num">{h.p_value.toExponential(3)}</td>
                          <td className="num">{h.fdr_q.toFixed(4)}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </section>
            </div>
          )}
        </div>
      )}

      {innerTab === 'prediction' && (
        <div style={{ display: 'grid', gap: 16 }}>
          <section className="paper">
            <header className="panel-head">
              <div>
                <h3>Leakage-free GBLUP Cross-Validation &amp; G×E Stability</h3>
                <p className="muted">Training-fold-only allele frequencies and GLS intercept; LOEO holds out complete environments.</p>
              </div>
            </header>
            <div className="form-grid" style={{ marginTop: 12 }}>
              <div className="field">
                <label htmlFor="cv-trait">Target trait</label>
                <select id="cv-trait" value={traitName} onChange={(e) => setTraitName(e.target.value)}>
                  {(overview?.trait_names.length ? overview.trait_names : ['grain_yield', 'grain_yield_std', 'total_cup_points']).map((t) => (
                    <option key={t} value={t}>{t}</option>
                  ))}
                </select>
              </div>
              <div className="field">
                <label htmlFor="cv-mode">Validation scheme</label>
                <select id="cv-mode" value={cvMode} onChange={(e) => setCvMode(e.target.value as 'grouped_k_fold' | 'leave_one_environment_out')}>
                  <option value="leave_one_environment_out">Leave-One-Environment-Out (LOEO)</option>
                  <option value="grouped_k_fold">Grouped K-Fold (by accession)</option>
                </select>
              </div>
              <div className="field">
                <label htmlFor="cv-lambda">Ridge lambda</label>
                <input id="cv-lambda" type="number" step={0.1} min={0.01} value={lambdaRidge} onChange={(e) => setLambdaRidge(Number(e.target.value) || 1.0)} />
              </div>
              <div className="field">
                <label htmlFor="env-filter-in">Env filter (optional)</label>
                <input id="env-filter-in" value={envFilter} onChange={(e) => setEnvFilter(e.target.value)} placeholder="All environments" />
              </div>
            </div>
            <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', marginTop: 12 }}>
              <button type="button" className="primary" disabled={Boolean(busy)} onClick={() => void runBusy('Running leakage-free GBLUP CV…', async () => {
                setGblup(await api.breedingRunGblupCv(projectId, selectedPanel, ploidyInput, traitName, cvMode, 3, lambdaRidge, mafMin));
              })}>Evaluate GBLUP CV</button>
              <button type="button" disabled={Boolean(busy)} onClick={() => void runBusy('Computing Finlay-Wilkinson G×E stability…', async () => {
                setEnvComp(await api.breedingCompareEnvironments(projectId, traitName));
              })}>Run G×E Environment Stability</button>
            </div>
          </section>

          {gblup && (
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(340px, 1fr))', gap: 16 }}>
              <section className="paper">
                <h3>GBLUP Cross-Validation Accuracy</h3>
                <dl className="readouts" style={{ marginTop: 8 }}>
                  <div><dt>Pearson r</dt><dd className="num">{gblup.overall_pearson_r?.toFixed(4) ?? 'NA'}</dd></div>
                  <div><dt>Spearman ρ</dt><dd className="num">{gblup.overall_spearman_rho?.toFixed(4) ?? 'NA'}</dd></div>
                  <div><dt>RMSE</dt><dd className="num">{gblup.overall_rmse.toFixed(4)}</dd></div>
                  <div><dt>MAE</dt><dd className="num">{gblup.overall_mae.toFixed(4)}</dd></div>
                </dl>
                <div className="table-region" style={{ marginTop: 10 }}>
                  <table>
                    <thead><tr><th scope="col">Fold</th><th scope="col">Train/Test</th><th scope="col">r</th><th scope="col">RMSE</th></tr></thead>
                    <tbody>
                      {gblup.folds.map((f) => (
                        <tr key={f.fold_label}><th scope="row">{f.fold_label}</th><td className="num">{f.train_obs} / {f.test_obs}</td><td className="num">{f.pearson_r?.toFixed(4) ?? 'NA'}</td><td className="num">{f.rmse.toFixed(4)}</td></tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </section>
              <PredScatterSvg result={gblup} />
            </div>
          )}

          {envComp && (
            <section className="paper">
              <h3>Environment Stability ({envComp.trait_name} · grand mean {envComp.grand_mean.toFixed(3)} {envComp.unit})</h3>
              <div className="table-region" style={{ marginTop: 10 }}>
                <table>
                  <thead><tr><th scope="col">Environment</th><th scope="col">N obs</th><th scope="col">Accessions</th><th scope="col">Mean</th><th scope="col">SD</th><th scope="col">Min / Max</th></tr></thead>
                  <tbody>
                    {envComp.environments.map((e) => (
                      <tr key={e.environment_label}><th scope="row">{e.environment_label}</th><td className="num">{e.n_observations}</td><td className="num">{e.n_accessions}</td><td className="num">{e.mean.toFixed(3)}</td><td className="num">{e.std_dev.toFixed(3)}</td><td className="num">{e.min.toFixed(2)} / {e.max.toFixed(2)}</td></tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>
          )}
        </div>
      )}

      {innerTab === 'crops' && (
        <div style={{ display: 'grid', gap: 16 }}>
          <section className="paper">
            <header className="panel-head">
              <div>
                <h3>World Coffee Research Catalog ({filteredWcr.length} varieties)</h3>
                <p className="muted">Real WCR Arabica (allotetraploid, 4x) &amp; Robusta (diploid, 2x) reference varieties.</p>
              </div>
              <div style={{ display: 'flex', gap: 8 }}>
                <input aria-label="Filter WCR coffee varieties" value={wcrQuery} onChange={(e) => setWcrQuery(e.target.value)} placeholder="Search Geisha, Bourbon, Catimor…" />
                <select aria-label="Filter coffee species" value={wcrSpeciesFilter} onChange={(e) => setWcrSpeciesFilter(e.target.value)}>
                  <option value="all">All species</option>
                  <option value="arabica">Coffea arabica (4x)</option>
                  <option value="canephora">Coffea canephora (2x)</option>
                </select>
              </div>
            </header>
            {filteredWcr.length === 0 ? (
              <p className="inset" style={{ marginTop: 10 }}>No WCR catalog loaded in this bundle or no varieties match your filter.</p>
            ) : (
              <div className="table-region" style={{ marginTop: 10, maxHeight: 280 }}>
                <table>
                  <thead><tr><th scope="col">Variety</th><th scope="col">Species</th><th scope="col">Ploidy</th><th scope="col">Summary</th></tr></thead>
                  <tbody>
                    {filteredWcr.slice(0, 50).map((e) => (
                      <tr key={e.slug}><th scope="row">{e.name}</th><td><em>{e.species}</em></td><td className="num">{e.ploidy}x</td><td>{e.summary}</td></tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>

          <section className="paper">
            <h3>Published QTL &amp; Trait Evidence Registry ({overview?.trait_evidence.length ?? 0})</h3>
            {(!overview || overview.trait_evidence.length === 0) ? (
              <p className="inset" style={{ marginTop: 10 }}>Click “Load real breeding demo” to populate curated Rice, Wheat, Coffee &amp; Cattle literature loci.</p>
            ) : (
              <div className="table-region" style={{ marginTop: 10 }}>
                <table>
                  <thead><tr><th scope="col">Species / Assembly</th><th scope="col">Gene / QTL</th><th scope="col">Trait</th><th scope="col">Effect summary</th><th scope="col">Explicit limitations</th></tr></thead>
                  <tbody>
                    {overview.trait_evidence.map((ev) => (
                      <tr key={ev.id}>
                        <th scope="row"><em>{ev.species}</em><small className="mono">{ev.assembly} · {ev.locus}</small></th>
                        <td className="mono">{ev.gene_or_qtl}</td>
                        <td>{ev.trait_name}</td>
                        <td>{ev.effect_summary}</td>
                        <td>{ev.limitations}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>
        </div>
      )}

      {innerTab === 'pedigree' && (
        <div style={{ display: 'grid', gap: 16 }}>
          <section className="paper">
            <header className="panel-head">
              <div>
                <h3>Livestock &amp; Crop Pedigree Numerator Matrix (Henderson 1976)</h3>
                <p className="muted">Acyclic pedigree verification, topological ordering, tabular A-matrix &amp; Wright inbreeding F.</p>
              </div>
              <div style={{ display: 'flex', gap: 8 }}>
                <button type="button" disabled={Boolean(busy)} onClick={() => void runBusy('Importing pedigree CSV…', async () => {
                  const n = await api.breedingImportCsv(projectId, 'pedigree');
                  if (n !== null) { await loadOverview(); setPedA(await api.breedingComputePedigreeA(projectId)); setNote(`Imported ${n} pedigree edges.`); }
                })}>Import pedigree CSV</button>
                <button type="button" className="primary" disabled={Boolean(busy)} onClick={() => void runBusy('Computing Henderson tabular A-matrix…', async () => {
                  setPedA(await api.breedingComputePedigreeA(projectId));
                })}>Compute A-Matrix &amp; Inbreeding F</button>
              </div>
            </header>

            {pedA && (
              <div style={{ display: 'grid', gap: 14, marginTop: 12 }}>
                <dl className="readouts">
                  <div><dt>Individuals</dt><dd className="num">{pedA.individuals.length}</dd></div>
                  <div><dt>Founders</dt><dd className="num">{pedA.founder_count}</dd></div>
                  <div><dt>Mean F</dt><dd className="num">{pedA.mean_inbreeding.toFixed(4)}</dd></div>
                  <div><dt>Max F</dt><dd className="num">{pedA.max_inbreeding.toFixed(4)}</dd></div>
                </dl>
                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(340px, 1fr))', gap: 16 }}>
                  <HeatmapSvg title="Pedigree Numerator Relationship Matrix A" labels={pedA.individuals} matrix={pedA.matrix} />
                  <div className="table-region">
                    <table>
                      <thead><tr><th scope="col">ID</th><th scope="col">Sire</th><th scope="col">Dam</th><th scope="col">A_ii</th><th scope="col">Inbreeding F</th></tr></thead>
                      <tbody>
                        {pedA.individual_stats.map((s) => (
                          <tr key={s.accession_code}>
                            <th scope="row" className="mono">{s.accession_code}</th>
                            <td className="mono">{s.sire_code}</td>
                            <td className="mono">{s.dam_code}</td>
                            <td className="num">{s.diagonal_a.toFixed(4)}</td>
                            <td className="num">{s.inbreeding_f.toFixed(4)}</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </div>
              </div>
            )}
          </section>
        </div>
      )}
    </div>
  );
}
