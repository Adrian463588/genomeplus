import { useEffect, useState } from 'react';
import { api, explain } from './api';
import type {
  H5adRuntimeCapability,
  ProjectFile,
  SparseScConfig,
  SparseSingleCellResult,
} from './api';

type Props = {
  projectId: number;
  files: ProjectFile[];
};

const PALETTE = [
  'var(--primary)',
  'var(--teal)',
  'var(--amber)',
  '#7b68ee',
  '#458b74',
  '#b56576',
  '#4a7c9b',
  '#8c6d46',
];

export function SparseSingleCellPanel({ projectId, files }: Props) {
  const scFiles = files.filter((f) => {
    const n = f.name.toLowerCase();
    return (
      f.kind === 'single_cell_mtx' ||
      f.kind === 'h5ad' ||
      n.endsWith('.mtx') ||
      n.endsWith('.mtx.gz') ||
      n.endsWith('.h5ad') ||
      f.kind === 'counts_tsv'
    );
  });
  const tsvFiles = files.filter((f) => f.name.toLowerCase().endsWith('.tsv') || f.name.toLowerCase().endsWith('.tsv.gz'));

  const [matrixId, setMatrixId] = useState<string>(scFiles[0]?.id.toString() ?? '');
  const [barcodesId, setBarcodesId] = useState<string>('');
  const [featuresId, setFeaturesId] = useState<string>('');
  const [kClusters, setKClusters] = useState(3);
  const [topHvgs, setTopHvgs] = useState(200);
  const [seed, setSeed] = useState(42);
  const [maxMitoPct, setMaxMitoPct] = useState(50);

  const [cap, setCap] = useState<H5adRuntimeCapability | null>(null);
  const [res, setRes] = useState<SparseSingleCellResult | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setMatrixId((c) => (scFiles.some((f) => String(f.id) === c) ? c : (scFiles[0]?.id.toString() ?? '')));
  }, [projectId, files]);

  useEffect(() => {
    setRes(null);
    setError(null);
    api.scProbeH5adRuntime().then(setCap).catch(() => setCap(null));
  }, [projectId]);

  async function runSparse() {
    if (!matrixId) return;
    setBusy('Running bounded CSR single-cell QC, HVG PCA, and k-means…');
    setError(null);
    try {
      const cfg: SparseScConfig = {
        k_clusters: kClusters,
        n_pcs: 4,
        top_hvgs: topHvgs,
        min_genes: 1,
        min_counts: 1,
        max_mito_pct: maxMitoPct,
        seed,
        genes_as_rows: true,
      };
      const out = await api.scRunSparsePipeline(
        projectId,
        Number(matrixId),
        barcodesId ? Number(barcodesId) : null,
        featuresId ? Number(featuresId) : null,
        cfg,
      );
      setRes(out);
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy(null);
    }
  }

  return (
    <section className="paper" aria-labelledby="ag5-sc-head">
      <header className="panel-head">
        <div>
          <h2 id="ag5-sc-head">Bounded Sparse Single-Cell &amp; H5AD Omics (<code>R08 brisc</code> Adaptation)</h2>
          <p className="muted">
            Streams MatrixMarket (<code>.mtx</code>/<code>.mtx.gz</code>) natively in Rust (5M NNZ guard) or <code>.h5ad</code> via local <code>anndata</code>/<code>h5py</code>, computing log1p-CP10K HVG PCA and deterministic pseudobulk.
          </p>
        </div>
      </header>

      {cap && (
        <div className={cap.available ? 'notice' : 'warn'} style={{ marginTop: 10 }}>
          <strong>.h5ad Reader ({cap.available ? 'Active' : 'Unavailable'}):</strong> {cap.note}
          {cap.anndata_version && ` (anndata ${cap.anndata_version}, h5py ${cap.h5py_version ?? '?'})`}
        </div>
      )}

      {busy && <p className="notice" role="status">{busy}</p>}
      {error && (
        <div className="warn" role="alert">
          <strong>Sparse Single-Cell error:</strong> {error}
        </div>
      )}

      {scFiles.length === 0 ? (
        <p className="inset">
          Register a MatrixMarket (<code>.mtx</code> / <code>.mtx.gz</code>) or <code>.h5ad</code> count matrix under <strong>Samples &amp; files</strong> to run sparse single-cell clustering.
        </p>
      ) : (
        <>
          <div className="form-grid" style={{ marginTop: 12 }}>
            <div className="field">
              <label htmlFor="ag5-mtx">Matrix (.mtx / .h5ad)</label>
              <select id="ag5-mtx" value={matrixId} onChange={(e) => setMatrixId(e.target.value)}>
                {scFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
              </select>
            </div>
            <div className="field">
              <label htmlFor="ag5-bc">Barcodes TSV (optional)</label>
              <select id="ag5-bc" value={barcodesId} onChange={(e) => setBarcodesId(e.target.value)}>
                <option value="">Auto-indexed cell IDs</option>
                {tsvFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
              </select>
            </div>
            <div className="field">
              <label htmlFor="ag5-ft">Features TSV (optional)</label>
              <select id="ag5-ft" value={featuresId} onChange={(e) => setFeaturesId(e.target.value)}>
                <option value="">Auto-indexed gene IDs</option>
                {tsvFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
              </select>
            </div>
            <div className="field">
              <label htmlFor="ag5-k">Clusters (k: 2–8)</label>
              <input id="ag5-k" type="number" min={2} max={8} value={kClusters} onChange={(e) => setKClusters(Math.min(8, Math.max(2, Number(e.target.value) || 3)))} />
            </div>
            <div className="field">
              <label htmlFor="ag5-hvg">Top HVGs</label>
              <input id="ag5-hvg" type="number" min={2} max={500} value={topHvgs} onChange={(e) => setTopHvgs(Math.min(500, Math.max(2, Number(e.target.value) || 200)))} />
            </div>
            <div className="field">
              <label htmlFor="ag5-seed">Deterministic seed</label>
              <input id="ag5-seed" type="number" min={1} value={seed} onChange={(e) => setSeed(Math.max(1, Number(e.target.value) || 42))} />
            </div>
            <div className="field">
              <label htmlFor="ag5-mt">Max MT% QC</label>
              <input id="ag5-mt" type="number" min={1} max={100} value={maxMitoPct} onChange={(e) => setMaxMitoPct(Math.min(100, Math.max(1, Number(e.target.value) || 50)))} />
            </div>
          </div>
          <div className="actions">
            <button type="button" className="primary" disabled={!matrixId || Boolean(busy)} onClick={() => void runSparse()}>
              Run Sparse CSR Pipeline
            </button>
          </div>
        </>
      )}

      {res && (
        <div style={{ marginTop: 14, display: 'grid', gap: 12 }}>
          <dl className="readouts">
            <div><dt>Cells retained / raw</dt><dd>{res.n_cells_retained.toLocaleString()} / {res.n_cells_raw.toLocaleString()}</dd></div>
            <div><dt>Genes / Non-zero (NNZ)</dt><dd>{res.n_genes.toLocaleString()} / {res.nnz_raw.toLocaleString()}</dd></div>
            <div><dt>HVGs / PCs</dt><dd>{res.hvg_selected} / {res.n_pcs}</dd></div>
            <div><dt>Format / Seed</dt><dd>{res.input_format} / {res.seed}</dd></div>
          </dl>

          {res.points_preview.length > 0 && (
            <figure className="chart">
              <figcaption>
                <strong>Sparse HVG PCA projection (PC1 vs PC2)</strong>
                <span>{res.points_preview.length} sampled cells across {res.k_clusters} clusters</span>
              </figcaption>
              <svg viewBox="0 0 420 220" role="img" aria-label="Single-cell sparse PCA scatter plot">
                <line x1="40" y1="185" x2="395" y2="185" className="rule" />
                <line x1="40" y1="20" x2="40" y2="185" className="rule" />
                {(() => {
                  const xs = res.points_preview.map((p) => p.pc1);
                  const ys = res.points_preview.map((p) => p.pc2);
                  const minX = Math.min(...xs);
                  const maxX = Math.max(...xs);
                  const minY = Math.min(...ys);
                  const maxY = Math.max(...ys);
                  const spanX = Math.max(1e-6, maxX - minX);
                  const spanY = Math.max(1e-6, maxY - minY);
                  return res.points_preview.map((pt, idx) => {
                    const cx = 48 + ((pt.pc1 - minX) / spanX) * 336;
                    const cy = 178 - ((pt.pc2 - minY) / spanY) * 148;
                    return (
                      <circle key={idx} cx={cx} cy={cy} r="3" fill={PALETTE[pt.cluster % PALETTE.length]} opacity="0.82">
                        <title>{`${pt.cell_id} (C${pt.cluster}): ${pt.genes_detected} genes, MT=${pt.mito_pct.toFixed(1)}%`}</title>
                      </circle>
                    );
                  });
                })()}
                <text x="217" y="208" textAnchor="middle">PC1 ({((res.explained_variance_ratio[0] ?? 0) * 100).toFixed(1)}% var)</text>
              </svg>
            </figure>
          )}

          <div className="table-region">
            <table>
              <caption>Cluster pseudobulk summaries &amp; top variable expression genes</caption>
              <thead>
                <tr>
                  <th scope="col">Cluster</th>
                  <th scope="col">Cells</th>
                  <th scope="col">Mean counts</th>
                  <th scope="col">Mean genes</th>
                  <th scope="col">Pseudobulk total</th>
                  <th scope="col">Top expressed genes</th>
                </tr>
              </thead>
              <tbody>
                {res.clusters.map((c) => (
                  <tr key={c.cluster}>
                    <th scope="row">Cluster {c.cluster}</th>
                    <td className="num">{c.cell_count.toLocaleString()}</td>
                    <td className="num">{c.mean_counts.toFixed(1)}</td>
                    <td className="num">{c.mean_genes.toFixed(1)}</td>
                    <td className="num">{c.pseudobulk_total.toLocaleString()}</td>
                    <td className="mono">{c.top_markers.join(', ') || '—'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <ul className="muted">
            {res.limitations.map((l) => <li key={l}>{l}</li>)}
          </ul>
        </div>
      )}
    </section>
  );
}
