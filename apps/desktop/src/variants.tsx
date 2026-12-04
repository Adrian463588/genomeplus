import { useEffect, useState } from 'react';
import type { FormEvent } from 'react';
import { api, explain } from './api';
import type { VariantPage, VariantSource } from './api';

export function Variants({ projectId }: { projectId: number }) {
  const [source, setSource] = useState<VariantSource | null>(null);
  const [region, setRegion] = useState('');
  const [passOnly, setPassOnly] = useState(false);
  const [query, setQuery] = useState<{ region: string; offset: number; passOnly: boolean } | null>(null);
  const [page, setPage] = useState<VariantPage | null>(null);
  const [busy, setBusy] = useState('Checking selected files…');
  const [error, setError] = useState('');

  useEffect(() => {
    let current = true;
    api.variantSource(projectId).then((value) => { if (current) setSource(value); })
      .catch((reason) => { if (current) setError(explain(reason)); })
      .finally(() => { if (current) setBusy(''); });
    return () => { current = false; };
  }, [projectId]);

  async function pick() {
    setError('');
    setBusy('Checking VCF and Tabix index…');
    try {
      const value = await api.selectVariants(projectId);
      if (value) { setSource(value); setPage(null); setQuery(null); }
    } catch (reason) { setError(explain(reason)); }
    finally { setBusy(''); }
  }

  async function search(selection: { region: string; offset: number; passOnly: boolean }) {
    setError('');
    setBusy('Querying indexed variants…');
    try {
      setPage(await api.variants(projectId, selection.region, selection.offset, selection.passOnly));
      setQuery(selection);
    } catch (reason) { setError(explain(reason)); }
    finally { setBusy(''); }
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    void search({ region: region.trim(), offset: 0, passOnly });
  }

  return (
    <section className="paper variant-browser" aria-labelledby="variants-heading">
      <header className="panel-head"><div><h2 id="variants-heading">Indexed variant track</h2>
        <p className="muted">{source?.name ?? 'Choose a BGZF VCF and its matching .tbi file.'}</p></div>
        <button className="primary" type="button" onClick={() => void pick()} disabled={Boolean(busy)}>Choose VCF and index</button>
      </header>
      {busy && <p className="notice" role="status">{busy}</p>}
      {error && <p className="notice alert" role="alert" id="variant-error">{error}</p>}
      {source && <form className="region-form" onSubmit={submit}>
        <label htmlFor="region">Region (one-based, inclusive)</label>
        <input id="region" required value={region} maxLength={140} placeholder="chr6:151944357-151944400"
          aria-describedby={error ? 'variant-error' : undefined} onChange={(event) => setRegion(event.target.value)} />
        <label className="filter"><input type="checkbox" checked={passOnly} onChange={(event) => setPassOnly(event.target.checked)} /> PASS calls only</label>
        <button type="submit" disabled={Boolean(busy)}>Query region</button>
      </form>}
      {page && <div className="variant-results">
        <p><strong>{page.region}</strong> · {page.reference ? 'Reference declared by file: ' + page.reference : 'No reference declared'}</p>
        {page.rows.length === 0 ? <p className="inset">No calls match this interval and filter.</p> : <div className="table-region" tabIndex={0} role="region" aria-label="Variant results">
          <table><caption>Indexed source calls</caption><thead><tr>
            <th scope="col">Position</th><th scope="col">ID</th><th scope="col">REF</th><th scope="col">ALT</th>
            <th scope="col">QUAL</th><th scope="col">Filter</th>
            {page.sample_names.map((sample) => <th key={sample} scope="col">{sample} GT</th>)}
          </tr></thead><tbody>{page.rows.map((row, index) => <tr key={index}>
            <th scope="row">{row.chromosome}:{row.position}</th><td>{row.id === '.' ? '—' : row.id}</td>
            <td>{row.reference}</td><td>{row.alternate}</td><td>{row.quality ?? '—'}</td><td>{row.filter}</td>
            {row.genotype.map((value, sample) => <td key={sample}>{value ?? '—'}</td>)}
          </tr>)}</tbody></table>
        </div>}
        {query && (query.offset > 0 || page.next_offset !== null) && <div className="actions">
          <button type="button" onClick={() => void search({ ...query, offset: Math.max(0, query.offset - 100) })}
            disabled={Boolean(busy) || query.offset === 0}>Previous page</button>
          <button type="button" onClick={() => void search({ ...query, offset: page.next_offset ?? query.offset })}
            disabled={Boolean(busy) || page.next_offset === null}>Next page</button>
        </div>}
        <p className="muted">Source alleles and genotypes are displayed as provided. Reference compatibility requires a separate reference comparison.</p>
      </div>}
    </section>
  );
}
