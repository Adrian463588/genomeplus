import { useEffect, useState } from 'react';
import { api, explain } from './api';
import type { ProjectFile, RnaDesignValidation, RnaSeqResult } from './api';
import { SparseSingleCellPanel } from './sc-sparse-panel';

type Props = {
  projectId: number;
  files: ProjectFile[];
  onWorkflowDone: () => Promise<void>;
};

export function Expression({ projectId, files, onWorkflowDone }: Props) {
  const countsFiles = files.filter((f) => f.kind === 'counts_tsv');
  const sheetFiles = files.filter((f) => f.kind === 'sample_sheet_csv');

  const [countsId, setCountsId] = useState<string>(countsFiles[0]?.id.toString() ?? '');
  const [sheetId, setSheetId] = useState<string>(sheetFiles[0]?.id.toString() ?? '');
  const [validation, setValidation] = useState<RnaDesignValidation | null>(null);
  const [result, setResult] = useState<RnaSeqResult | null>(null);
  const [busy, setBusy] = useState('');
  const [error, setError] = useState('');

  useEffect(() => {
    setCountsId((cur) => (countsFiles.some((f) => String(f.id) === cur) ? cur : (countsFiles[0]?.id.toString() ?? '')));
    setSheetId((cur) => (sheetFiles.some((f) => String(f.id) === cur) ? cur : (sheetFiles[0]?.id.toString() ?? '')));
  }, [projectId, files]);

  async function validateDesign() {
    if (!countsId || !sheetId) return;
    setError('');
    setBusy('Checking count matrix and experimental design…');
    try {
      setValidation(await api.validateRnaseq(projectId, Number(countsId), Number(sheetId)));
    } catch (reason) {
      setValidation(null);
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  async function runDe() {
    if (!countsId || !sheetId) return;
    setError('');
    setBusy('Running differential expression model (PyDESeq2)…');
    try {
      const [, res] = await api.runRnaseq(projectId, Number(countsId), Number(sheetId));
      setResult(res);
      await onWorkflowDone();
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      <section className="paper" aria-labelledby="expr-heading">
      <header className="panel-head">
        <div>
          <h2 id="expr-heading">Gene expression (RNA-seq)</h2>
          <p className="muted">Validate sample replicates and sequencing layout before running differential expression.</p>
        </div>
      </header>

      {busy && <p className="notice" role="status" style={{ marginTop: 12 }}>{busy}</p>}
      {error && <p className="notice alert" role="alert" style={{ marginTop: 12 }}>{error}</p>}

      {countsFiles.length === 0 || sheetFiles.length === 0 ? (
        <p className="inset">Register a counts matrix (TSV) and a sample sheet (CSV) under Samples &amp; Files, or load the offline demo project.</p>
      ) : (
        <div className="form-grid" style={{ marginTop: 12 }}>
          <div className="field">
            <label htmlFor="rna-counts">Gene count matrix</label>
            <select id="rna-counts" value={countsId} onChange={(e) => setCountsId(e.target.value)}>
              {countsFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
            </select>
          </div>
          <div className="field">
            <label htmlFor="rna-sheet">Sample metadata sheet</label>
            <select id="rna-sheet" value={sheetId} onChange={(e) => setSheetId(e.target.value)}>
              {sheetFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
            </select>
          </div>
          <div className="actions" style={{ marginTop: 0 }}>
            <button type="button" onClick={() => void validateDesign()} disabled={Boolean(busy)}>Check design</button>
            <button type="button" className="primary" onClick={() => void runDe()} disabled={Boolean(busy)}>Run differential expression</button>
          </div>
        </div>
      )}

      {validation && (
        <div className="table-region" style={{ marginTop: 14 }}>
          <p><strong>Design formula:</strong> <code>{validation.design_formula}</code> · {validation.total_genes.toLocaleString()} input genes ({validation.prefiltered_genes.toLocaleString()} with ≥10 reads)</p>
          <table>
            <caption>Sample design</caption>
            <thead><tr><th scope="col">Sample</th><th scope="col">Condition</th><th scope="col">Layout / batch</th></tr></thead>
            <tbody>
              {validation.samples.map((s) => (
                <tr key={s.sample}><th scope="row">{s.sample}</th><td>{s.condition}</td><td>{s.layout}</td></tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {result && (
        <div style={{ marginTop: 16, display: 'grid', gap: 14 }}>
          <dl className="readouts">
            <div><dt>Input genes</dt><dd>{result.input_genes.toLocaleString()}</dd></div>
            <div><dt>After prefilter</dt><dd>{result.genes_after_prefilter.toLocaleString()}</dd></div>
            <div><dt>Adjusted p tested</dt><dd>{result.adjusted_p_values.toLocaleString()}</dd></div>
            <div><dt>Adjusted p &lt; {result.alpha}</dt><dd>{result.adjusted_p_below_alpha.toLocaleString()}</dd></div>
          </dl>

          <p className="muted">
            Engine: {result.engine} {result.engine_version} · Transform: {result.visualization_transform} · R DESeq2 cross-check: {result.r_deseq2_status}
          </p>

          <div className="bento-grid">
            <figure className="chart span-6" style={{ marginTop: 0 }}>
              <figcaption>
                <strong>Sample PCA</strong>
                <span>PC1 {(100 * (result.pca_variance_ratio[0] ?? 0)).toFixed(1)}% · PC2 {(100 * (result.pca_variance_ratio[1] ?? 0)).toFixed(1)}%</span>
              </figcaption>
              <PcaSvg points={result.pca_points} />
            </figure>

            <figure className="chart span-6" style={{ marginTop: 0 }}>
              <figcaption>
                <strong>Volcano plot</strong>
                <span>Log₂ fold change vs −log₁₀ adjusted p (dashed line: padj = {result.alpha})</span>
              </figcaption>
              <VolcanoSvg points={result.volcano_points} alpha={result.alpha} />
            </figure>
          </div>

          <figure className="chart">
            <figcaption>
              <strong>Highest-variance genes (z-score)</strong>
              <span>{result.heatmap_rows.length} genes × {result.heatmap_samples.length} samples</span>
            </figcaption>
            <HeatmapSvg samples={result.heatmap_samples} rows={result.heatmap_rows} />
          </figure>

          <div className="table-region">
            <table>
              <caption>Top differentially expressed genes (lowest adjusted p-value)</caption>
              <thead>
                <tr>
                  <th scope="col">Gene</th>
                  <th scope="col">Base mean</th>
                  <th scope="col">Log₂ fold change</th>
                  <th scope="col">p-value</th>
                  <th scope="col">Adjusted p</th>
                </tr>
              </thead>
              <tbody>
                {result.top_genes.slice(0, 20).map((g) => (
                  <tr key={g.gene_id}>
                    <th scope="row" className="mono">{g.gene_id}</th>
                    <td>{g.base_mean.toFixed(1)}</td>
                    <td>{g.log2_fold_change.toFixed(3)}</td>
                    <td>{g.pvalue !== null ? g.pvalue.toExponential(2) : '—'}</td>
                    <td>{g.padj !== null ? g.padj.toExponential(2) : '—'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          <ul className="muted">{result.limitations.map((l) => <li key={l}>{l}</li>)}</ul>
        </div>
      )}
      </section>

      <SparseSingleCellPanel projectId={projectId} files={files} />
    </div>
  );
}

function PcaSvg({ points }: { points: RnaSeqResult['pca_points'] }) {
  if (points.length === 0) return null;
  const xs = points.map((p) => p.pc1);
  const ys = points.map((p) => p.pc2);
  const minX = Math.min(...xs) - 2;
  const maxX = Math.max(...xs) + 2;
  const minY = Math.min(...ys) - 2;
  const maxY = Math.max(...ys) + 2;
  const mapX = (x: number) => 45 + ((x - minX) / Math.max(1e-6, maxX - minX)) * 245;
  const mapY = (y: number) => 175 - ((y - minY) / Math.max(1e-6, maxY - minY)) * 145;
  return (
    <svg viewBox="0 0 380 215" role="img" aria-label="Sample PCA scatter plot">
      <line x1="45" y1="175" x2="355" y2="175" className="rule" />
      <line x1="45" y1="20" x2="45" y2="175" className="rule" />
      {points.map((pt, idx) => {
        const cx = mapX(pt.pc1);
        const cy = mapY(pt.pc2);
        const treated = pt.condition === 'treated';
        const dy = idx % 2 === 0 ? -8 : 13;
        const flipLeft = cx > 235;
        return (
          <g key={pt.sample}>
            {treated ? (
              <circle cx={cx} cy={cy} r="5" fill="var(--primary)" />
            ) : (
              <polygon points={`${cx},${cy - 6} ${cx - 5},${cy + 4} ${cx + 5},${cy + 4}`} fill="var(--teal)" />
            )}
            <text x={flipLeft ? cx - 8 : cx + 7} y={cy + dy} textAnchor={flipLeft ? 'end' : 'start'} fontSize="10">{pt.sample}</text>
          </g>
        );
      })}
      <text x="200" y="202" textAnchor="middle">PC1 (● treated, ▲ untreated)</text>
    </svg>
  );
}

function VolcanoSvg({ points, alpha }: { points: RnaSeqResult['volcano_points']; alpha: number }) {
  if (points.length === 0) return null;
  const lfcMax = Math.max(4, ...points.map((p) => Math.abs(p.log2_fold_change)));
  const negLogs = points.map((p) => -Math.log10(Math.max(p.padj ?? 1, 1e-30)));
  const yMax = Math.max(5, ...negLogs);
  const thrY = 175 - ((-Math.log10(alpha)) / yMax) * 145;
  return (
    <svg viewBox="0 0 380 215" role="img" aria-label="Differential expression volcano plot">
      <line x1="45" y1="175" x2="355" y2="175" className="rule" />
      <line x1="200" y1="20" x2="200" y2="175" className="rule" />
      <line x1="45" y1={thrY} x2="355" y2={thrY} stroke="var(--amber)" strokeDasharray="4 3" />
      {points.map((pt, idx) => {
        const cx = 200 + (pt.log2_fold_change / lfcMax) * 145;
        const nl = -Math.log10(Math.max(pt.padj ?? 1, 1e-30));
        const cy = 175 - (nl / yMax) * 145;
        const sig = pt.padj !== null && pt.padj < alpha;
        return (
          <circle key={idx} cx={cx} cy={cy} r={sig ? 2.6 : 1.8} fill={sig ? 'var(--primary)' : 'var(--muted)'} opacity={sig ? 0.85 : 0.45}>
            <title>{pt.gene_id}: log2FC={pt.log2_fold_change.toFixed(2)}, padj={pt.padj?.toExponential(2)}</title>
          </circle>
        );
      })}
      <text x="200" y="202" textAnchor="middle">Log₂ fold change (treated / untreated)</text>
    </svg>
  );
}

function HeatmapSvg({ samples, rows }: { samples: string[]; rows: RnaSeqResult['heatmap_rows'] }) {
  if (rows.length === 0 || samples.length === 0) return null;
  const cellW = Math.min(72, Math.floor(540 / samples.length));
  const cellH = 15;
  const height = 56 + rows.length * cellH;
  const colorFor = (z: number) => {
    const clamped = Math.max(-2, Math.min(2, z));
    if (clamped >= 0) {
      const t = clamped / 2;
      return `rgba(103, 86, 154, ${(0.12 + t * 0.85).toFixed(2)})`;
    }
    const t = -clamped / 2;
    return `rgba(37, 97, 84, ${(0.12 + t * 0.85).toFixed(2)})`;
  };
  return (
    <svg viewBox={`0 0 720 ${height}`} role="img" aria-label="Heatmap of top 24 variable genes across samples">
      {samples.map((s, c) => (
        <text key={s} x={156 + c * cellW + cellW / 2} y={c % 2 === 0 ? 16 : 30} textAnchor="middle" fontSize="10">{s}</text>
      ))}
      {rows.map((row, r) => (
        <g key={row.gene_id}>
          <text x="146" y={50 + r * cellH} textAnchor="end" fontSize="10">{row.gene_id}</text>
          {row.values.map((v, c) => (
            <rect key={c} x={156 + c * cellW} y={40 + r * cellH} width={cellW - 3} height={cellH - 2} fill={colorFor(v)} rx="2">
              <title>{row.gene_id} · {samples[c]}: z={v.toFixed(2)}</title>
            </rect>
          ))}
        </g>
      ))}
    </svg>
  );
}
