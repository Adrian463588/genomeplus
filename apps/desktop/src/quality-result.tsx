import type { ReactNode } from 'react';
import type { Report } from './api';

export function QualityResult({ report, children }: { report: Report; children: ReactNode }) {
  const { metrics } = report;
  const values = metrics.per_position_mean_phred;
  const first = values[0];
  const last = values.at(-1) ?? first;
  const maximum = values.reduce((previous, value) => Math.max(previous, value), 40);
  const ceiling = Math.ceil(maximum / 10) * 10;
  const step = Math.max(1, Math.ceil(values.length / 650));
  const graphValues = values.filter((_, index) => index % step === 0);
  const coordinates = graphValues.map((quality, index) =>
    `${50 + 645 * index * step / Math.max(values.length - 1, 1)},${162 - 140 * quality / ceiling}`);
  if ((values.length - 1) % step !== 0) coordinates.push(`695,${162 - 140 * last / ceiling}`);
  const lengthRows = Object.entries(metrics.read_lengths).sort(([left], [right]) => Number(left) - Number(right));

  return (
    <section className="paper result" aria-labelledby="result-title">
      <header className="panel-head"><div><h2 id="result-title">Quality control result</h2>
        <p className="muted">{report.input.name} · run {report.run_id}</p></div></header>
      <dl className="readouts">
        <div><dt>Reads</dt><dd>{metrics.reads.toLocaleString()}</dd></div>
        <div><dt>Total bases</dt><dd>{metrics.bases.toLocaleString()}</dd></div>
        <div><dt>GC among A, C, G, T</dt><dd>{metrics.gc_fraction === null ? 'Undefined' : `${(100 * metrics.gc_fraction).toFixed(2)}%`}</dd></div>
        <div><dt>Mean Phred</dt><dd>{metrics.mean_phred.toFixed(2)}</dd></div>
      </dl>
      <figure className="chart">
        <figcaption><strong>Mean quality by base position</strong><span>Phred+33</span></figcaption>
        <svg viewBox="0 0 720 197" role="img" aria-label="Line plot showing mean Phred score by one-based position">
          {[0, 0.25, 0.5, 0.75, 1].map((ratio) => {
            const y = 162 - ratio * 140;
            return <g key={ratio}><line x1="50" y1={y} x2="695" y2={y} className="rule" />
              <text x="35" y={y + 4} textAnchor="end">{ceiling * ratio}</text></g>;
          })}
          {coordinates.length > 1 ? <polyline points={coordinates.join(' ')} className="trace" /> :
            <circle cx="50" cy={162 - 140 * first / ceiling} r="4" className="point" />}
          <text x="50" y="186">1</text>
          <text x="695" y="186" textAnchor="end">{values.length.toLocaleString()}</text>
          <text x="368" y="186" textAnchor="middle">Base position</text>
        </svg>
        <p className="muted">Position 1 averaged {first.toFixed(2)} Phred. Position {values.length.toLocaleString()} averaged {last.toFixed(2)} Phred.</p>
      </figure>
      <details><summary>Read lengths and provenance</summary>
        <dl className="provenance">
          <dt>Ambiguous bases</dt><dd>{metrics.ambiguous_bases.toLocaleString()} ({metrics.n_bases.toLocaleString()} N)</dd>
          <dt>Method</dt><dd>{report.method}</dd><dt>Software</dt><dd>{report.software_version}</dd>
          <dt>Completed</dt><dd>{new Date(report.finished_at_unix * 1000).toLocaleString()}</dd>
          <dt>Input SHA-256</dt><dd className="hash">{report.input.sha256}</dd>
        </dl>
        <p>Read length in bases × number of reads</p>
        <ul className="lengths">{lengthRows.slice(0, 24).map(([length, count]) => <li key={length}>{length} × {count.toLocaleString()}</li>)}</ul>
        {lengthRows.length > 24 && <p className="muted">Export the report for all {lengthRows.length.toLocaleString()} lengths.</p>}
        <ul>{report.limitations.map((limitation) => <li key={limitation}>{limitation}</li>)}</ul>
      </details>
      <div className="actions export">{children}</div>
    </section>
  );
}
