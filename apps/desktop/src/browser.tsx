import { useEffect, useRef, useState } from 'react';
import type { FormEvent } from 'react';
import { api, explain } from './api';
import type { ProjectFile, Reference, TrackRegionResult, VariantRow } from './api';

type Props = {
  projectId: number;
  references: Reference[];
  files: ProjectFile[];
  trackPickerOpen: boolean;
  onToggleTrackPicker: () => void;
};

export function GenomeBrowser({
  projectId,
  references,
  files,
  trackPickerOpen,
  onToggleTrackPicker,
}: Props) {
  const indexedRefs = references.filter((r) => Boolean(r.index_path));
  const bamFiles = files.filter((f) => f.kind === 'bam' && Boolean(f.index_path));
  const bedFiles = files.filter((f) => f.kind === 'bed');
  const vcfFiles = files.filter((f) => f.kind === 'vcf' && Boolean(f.index_path));

  const [refId, setRefId] = useState<string>(indexedRefs[0]?.id.toString() ?? '');
  const [bamId, setBamId] = useState<string>(bamFiles[0]?.id.toString() ?? '');
  const [bedId, setBedId] = useState<string>(bedFiles[0]?.id.toString() ?? '');
  const [vcfId, setVcfId] = useState<string>(vcfFiles[0]?.id.toString() ?? '');
  const [region, setRegion] = useState('chr20:10100001-10105000');

  const [result, setResult] = useState<TrackRegionResult | null>(null);
  const [selectedVariant, setSelectedVariant] = useState<VariantRow | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const requestSeqRef = useRef(0);

  // Keep track defaults synchronized if files load after mount or project changes.
  useEffect(() => {
    setRefId((cur) => (indexedRefs.some((r) => String(r.id) === cur) ? cur : (indexedRefs[0]?.id.toString() ?? '')));
    setBamId((cur) => (bamFiles.some((f) => String(f.id) === cur) ? cur : (bamFiles[0]?.id.toString() ?? '')));
    setBedId((cur) => (bedFiles.some((f) => String(f.id) === cur) ? cur : (bedFiles[0]?.id.toString() ?? '')));
    setVcfId((cur) => (vcfFiles.some((f) => String(f.id) === cur) ? cur : (vcfFiles[0]?.id.toString() ?? '')));
  }, [projectId, references, files]);

  useEffect(() => {
    requestSeqRef.current += 1;
    setResult(null);
    setSelectedVariant(null);
    setError('');
  }, [projectId]);

  async function query(targetRegion: string) {
    const seq = ++requestSeqRef.current;
    setError('');
    setBusy(true);
    setSelectedVariant(null);
    try {
      const normalized = targetRegion.trim().replace(/[–—]/g, '-');
      const data = await api.trackRegion(projectId, normalized, {
        referenceId: refId ? Number(refId) : null,
        bamFileId: bamId ? Number(bamId) : null,
        bedFileId: bedId ? Number(bedId) : null,
        vcfFileId: vcfId ? Number(vcfId) : null,
      });
      if (seq !== requestSeqRef.current) return;
      setResult(data);
      setRegion(data.region);
    } catch (reason) {
      if (seq !== requestSeqRef.current) return;
      setError(explain(reason));
    } finally {
      if (seq === requestSeqRef.current) {
        setBusy(false);
      }
    }
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    void query(region);
  }

  function shift(factor: number, zoomFactor = 1) {
    if (!result) return;
    const width = result.end_1based - result.start_1based + 1;
    const mid = Math.floor((result.start_1based + result.end_1based) / 2);
    const newWidth = Math.max(50, Math.min(200_000, Math.round(width * zoomFactor)));
    const delta = Math.round(width * factor);
    const newStart = Math.max(1, Math.round(mid - newWidth / 2) + delta);
    const newEnd = newStart + newWidth - 1;
    void query(`${result.contig}:${newStart}-${newEnd}`);
  }

  const windowSpan = result ? result.end_1based - result.start_1based + 1 : 0;
  const windowLabel = result
    ? windowSpan >= 1000
      ? `${(windowSpan / 1000).toFixed(windowSpan % 1000 === 0 ? 0 : 1)} kb window`
      : `${windowSpan} bp window`
    : '';

  const rulerTicks = result
    ? [0, 0.25, 0.5, 0.75, 1].map((t) => ({
        x: t * 800,
        label: Math.round(result.start_1based + t * Math.max(0, windowSpan - 1)).toLocaleString(),
        anchor: (t === 0 ? 'start' : t === 1 ? 'end' : 'middle') as 'start' | 'end' | 'middle',
      }))
    : [];

  return (
    <div className="gb-shell">
      <form className="gb-toolbar" onSubmit={submit} aria-label="Genomic coordinate navigation">
        <div className="gb-ref-block">
          <span className="gb-ref-caption">Reference</span>
          <select id="gb-ref" aria-label="Reference assembly" value={refId} onChange={(e) => setRefId(e.target.value)}>
            <option value="">None</option>
            {indexedRefs.map((r) => (
              <option key={r.id} value={r.id}>
                {r.assembly}
              </option>
            ))}
          </select>
        </div>

        <input
          id="gb-region"
          className="gb-coord-input"
          aria-label="Genomic region (1-based inclusive)"
          required
          value={region}
          onChange={(e) => setRegion(e.target.value)}
          placeholder="chr20:10100001-10105000"
        />

        <button type="submit" className="primary" disabled={busy}>
          {busy ? 'Loading…' : 'Go'}
        </button>

        <div className="gb-nav-group" role="group" aria-label="Pan and zoom controls">
          <button
            type="button"
            className="compact"
            onClick={() => shift(-0.5)}
            disabled={busy || !result}
            aria-label="Pan left"
            title="Pan left 50%"
          >
            &lt;
          </button>
          <button
            type="button"
            className="compact"
            onClick={() => shift(0, 2)}
            disabled={busy || !result}
            aria-label="Zoom out"
            title="Zoom out 2x"
          >
            &minus;
          </button>
          <button
            type="button"
            className="compact"
            onClick={() => shift(0, 0.5)}
            disabled={busy || !result}
            aria-label="Zoom in"
            title="Zoom in 2x"
          >
            +
          </button>
          <button
            type="button"
            className="compact"
            onClick={() => shift(0.5)}
            disabled={busy || !result}
            aria-label="Pan right"
            title="Pan right 50%"
          >
            &gt;
          </button>
        </div>
      </form>

      {trackPickerOpen && (
        <section className="gb-track-picker" aria-label="Track source configuration">
          <header className="panel-head" style={{ marginBottom: 10 }}>
            <h3>Active local tracks</h3>
            <button type="button" onClick={onToggleTrackPicker}>
              Done
            </button>
          </header>
          <div className="form-grid">
            <div className="field">
              <label htmlFor="gb-bam">Alignment track (BAM + .bai)</label>
              <select id="gb-bam" value={bamId} onChange={(e) => setBamId(e.target.value)}>
                <option value="">None</option>
                {bamFiles.map((f) => (
                  <option key={f.id} value={f.id}>
                    {f.name}
                  </option>
                ))}
              </select>
            </div>
            <div className="field">
              <label htmlFor="gb-bed">Intervals track (BED)</label>
              <select id="gb-bed" value={bedId} onChange={(e) => setBedId(e.target.value)}>
                <option value="">None</option>
                {bedFiles.map((f) => (
                  <option key={f.id} value={f.id}>
                    {f.name}
                  </option>
                ))}
              </select>
            </div>
            <div className="field">
              <label htmlFor="gb-vcf">Variants track (VCF + .tbi)</label>
              <select id="gb-vcf" value={vcfId} onChange={(e) => setVcfId(e.target.value)}>
                <option value="">None</option>
                {vcfFiles.map((f) => (
                  <option key={f.id} value={f.id}>
                    {f.name}
                  </option>
                ))}
              </select>
            </div>
            <div>
              <button
                type="button"
                className="primary"
                disabled={busy}
                onClick={() => void query(region)}
              >
                Reload tracks
              </button>
            </div>
          </div>
        </section>
      )}

      {error && (
        <p className="notice alert" role="alert">
          {error}
        </p>
      )}

      {!result && !error && (
        <section className="paper">
          <p className="inset" style={{ marginTop: 0 }}>
            Select tracks with Add track and press Go to inspect aligned local FASTA GC, BAM coverage, BED intervals, and VCF variants.
          </p>
        </section>
      )}

      {result && (
        <div className={selectedVariant ? 'gb-workspace with-inspector' : 'gb-workspace'}>
          <section className="gb-tracks-card" aria-labelledby="tracks-heading">
            <header className="panel-head">
              <h2 id="tracks-heading">Genomic tracks</h2>
              <span className="muted num" style={{ fontSize: '0.84rem' }}>
                {windowLabel} · BED [{result.bed_start_0based.toLocaleString()}, {result.bed_end_0based.toLocaleString()})
              </span>
            </header>

            <div className="gb-row" aria-hidden="true">
              <div />
              <div className="gb-track-canvas">
                <svg viewBox="0 0 800 28">
                  <line x1="0" y1="22" x2="800" y2="22" className="rule" />
                  {rulerTicks.map((tick) => (
                    <g key={tick.x}>
                      <line x1={tick.x} y1="18" x2={tick.x} y2="26" className="rule" />
                      <text x={tick.x} y="12" textAnchor={tick.anchor}>
                        {tick.label}
                      </text>
                    </g>
                  ))}
                </svg>
              </div>
            </div>

            {result.reference_track && (
              <div className="gb-row">
                <div className="gb-track-meta">
                  <strong>Reference GC</strong>
                  <small>FASTA · {result.reference_track.contig_length.toLocaleString()} bp contig</small>
                </div>
                <div className="gb-track-canvas">
                  <svg viewBox="0 0 800 54" role="img" aria-label="Reference GC fraction track">
                    <line x1="0" y1="50" x2="800" y2="50" className="rule" />
                    {result.reference_track.binned_gc.map((bin, i, arr) => {
                      const x = (i * 800) / Math.max(arr.length, 1);
                      const w = Math.max(2, 800 / Math.max(arr.length, 1) - 1.5);
                      const h = Math.max(2, (bin.gc_fraction ?? 0) * 44);
                      return (
                        <rect key={bin.start_1based} x={x} y={50 - h} width={w} height={h} rx="1.5" className="bar-fill">
                          <title>
                            {bin.start_1based.toLocaleString()}-{bin.end_1based.toLocaleString()}:{' '}
                            {bin.gc_fraction === null ? 'N/A' : `${(bin.gc_fraction * 100).toFixed(1)}% GC`}
                          </title>
                        </rect>
                      );
                    })}
                  </svg>
                  {result.reference_track.bases && (
                    <p className="mono" style={{ marginTop: 6 }}>
                      {result.reference_track.bases}
                    </p>
                  )}
                </div>
              </div>
            )}

            {result.bam_track && (
              <div className="gb-row">
                <div className="gb-track-meta">
                  <strong>Read coverage</strong>
                  <small className="num">
                    BAM · Mean {result.bam_track.mean_depth.toFixed(2)}× · Max {result.bam_track.max_depth}× · ≥10×{' '}
                    {(100 * result.bam_track.bases_covered_ge_10x_fraction).toFixed(1)}% ·{' '}
                    {result.bam_track.qualifying_reads.toLocaleString()} reads
                  </small>
                </div>
                <div className="gb-track-canvas">
                  <svg viewBox="0 0 800 66" role="img" aria-label="BAM read coverage depth track">
                    <line x1="0" y1="62" x2="800" y2="62" className="rule" />
                    {result.bam_track.bins.map((bin) => {
                      const maxD = Math.max(result.bam_track!.max_depth, 1);
                      const sOff = (bin.start_1based - result.start_1based) / Math.max(1, windowSpan);
                      const eOff = (bin.end_1based - result.start_1based + 1) / Math.max(1, windowSpan);
                      const x = sOff * 800;
                      const w = Math.max(2, (eOff - sOff) * 800 - 1.5);
                      const h = Math.max(2, (bin.mean_depth / maxD) * 56);
                      return (
                        <rect key={bin.start_1based} x={x} y={62 - h} width={w} height={h} rx="1.5" className="bar-cov">
                          <title>
                            {bin.start_1based.toLocaleString()}-{bin.end_1based.toLocaleString()}: mean{' '}
                            {bin.mean_depth.toFixed(1)}× (max {bin.max_depth}×)
                          </title>
                        </rect>
                      );
                    })}
                  </svg>
                </div>
              </div>
            )}

            {result.bed_track && (
              <div className="gb-row">
                <div className="gb-track-meta">
                  <strong>Intervals</strong>
                  <small className="num">
                    BED · {result.bed_track.intervals.length} interval(s) ·{' '}
                    {result.bed_track.covered_bases_in_window.toLocaleString()} bp
                  </small>
                </div>
                <div className="gb-track-canvas">
                  <svg viewBox="0 0 800 28" role="img" aria-label="BED genomic intervals track">
                    <line x1="0" y1="14" x2="800" y2="14" className="rule" />
                    {result.bed_track.intervals.map((iv, idx) => {
                      const s = Math.max(result.start_1based, iv.start_1based);
                      const e = Math.min(result.end_1based, iv.end_1based);
                      const x = ((s - result.start_1based) / Math.max(1, windowSpan)) * 800;
                      const w = Math.max(4, ((e - s + 1) / Math.max(1, windowSpan)) * 800);
                      return (
                        <rect key={idx} x={x} y={5} width={w} height={18} rx="5" className="bar-fill">
                          <title>
                            BED [{iv.start_0based.toLocaleString()}, {iv.end_0based.toLocaleString()})
                            {iv.label ? ` · ${iv.label}` : ''}
                          </title>
                        </rect>
                      );
                    })}
                  </svg>
                </div>
              </div>
            )}

            {result.vcf_track && (
              <div className="gb-row">
                <div className="gb-track-meta">
                  <strong>Variants</strong>
                  <small className="num">VCF · {result.vcf_track.length} call(s)</small>
                </div>
                <div className="gb-track-canvas">
                  {result.vcf_track.length === 0 ? (
                    <span className="muted" style={{ fontSize: '0.84rem' }}>
                      No VCF records in this window.
                    </span>
                  ) : (
                    <svg viewBox="0 0 800 54" role="img" aria-label="VCF variant markers track">
                      <line x1="0" y1="48" x2="800" y2="48" className="rule" />
                      {result.vcf_track.slice(0, 80).map((v, idx) => {
                        const x = ((v.position - result.start_1based) / Math.max(1, windowSpan)) * 800;
                        const active = selectedVariant === v;
                        return (
                          <g
                            key={`${v.position}-${idx}`}
                            className="gb-lollipop"
                            role="button"
                            tabIndex={0}
                            aria-label={`Variant ${v.chromosome}:${v.position} ${v.reference} to ${v.alternate}`}
                            aria-pressed={active}
                            onClick={() => setSelectedVariant(v)}
                            onKeyDown={(e) => {
                              if (e.key === 'Enter' || e.key === ' ') {
                                e.preventDefault();
                                setSelectedVariant(v);
                              }
                            }}
                          >
                            <line
                              x1={x}
                              y1="14"
                              x2={x}
                              y2="48"
                              stroke={active ? 'var(--focus)' : 'var(--primary)'}
                              strokeWidth={active ? 2.5 : 1.8}
                            />
                            <circle
                              cx={x}
                              cy="12"
                              r={active ? 5.5 : 4}
                              fill={active ? 'var(--teal)' : 'var(--primary)'}
                              stroke="var(--panel)"
                              strokeWidth="1.5"
                            >
                              <title>
                                {v.chromosome}:{v.position.toLocaleString()} {v.reference}→{v.alternate} ({v.filter})
                              </title>
                            </circle>
                          </g>
                        );
                      })}
                    </svg>
                  )}
                </div>
              </div>
            )}

            <div className="panel-head" style={{ paddingTop: 4 }}>
              <span className="muted" style={{ fontSize: '0.82rem' }}>
                Select a marker to inspect its details.
              </span>
              {result.bam_track && (
                <details>
                  <summary>Methods &amp; filter policy</summary>
                  <p className="muted" style={{ fontSize: '0.82rem', marginTop: 4 }}>
                    BAM filter mask: {result.bam_track.filter_flag_mask} ({result.bam_track.filtered_reads.toLocaleString()} excluded reads). Coordinates are displayed as 1-based inclusive windows alongside 0-based half-open BED spans.
                  </p>
                </details>
              )}
            </div>
          </section>

          {selectedVariant && (
            <aside className="paper" aria-label="Details inspector">
              <header className="panel-head">
                <h3>Details</h3>
                <button type="button" onClick={() => setSelectedVariant(null)} aria-label="Close variant details">
                  Close
                </button>
              </header>
              <dl className="provenance" style={{ marginTop: 12 }}>
                <dt>Position</dt>
                <dd className="num">
                  {selectedVariant.chromosome}:{selectedVariant.position.toLocaleString()}
                </dd>
                <dt>ID</dt>
                <dd>{selectedVariant.id}</dd>
                <dt>Alleles</dt>
                <dd className="mono">
                  {selectedVariant.reference} → {selectedVariant.alternate}
                </dd>
                <dt>QUAL</dt>
                <dd className="num">{selectedVariant.quality ?? '—'}</dd>
                <dt>Filter</dt>
                <dd>{selectedVariant.filter}</dd>
                <dt>INFO</dt>
                <dd className="mono">{selectedVariant.info_summary || '—'}</dd>
              </dl>
              <small className="muted">Source call record from selected VCF track (not de novo calling).</small>
            </aside>
          )}
        </div>
      )}
    </div>
  );
}
