import { useEffect, useState } from 'react';
import type { FormEvent } from 'react';
import { api, explain } from './api';
import type { ClinVarAnnotationResult, Format, ProjectFile, Reference, VariantPage, VariantRow, VariantSource } from './api';
import { VariantIntelligencePanel } from './hgvs-panel';

type Props = {
  projectId: number;
  files?: ProjectFile[];
  references?: Reference[];
};

export function Variants({ projectId, files = [], references = [] }: Props) {
  const indexedVcfs = files.filter((f) => f.kind === 'vcf' && Boolean(f.index_path));
  const allVcfs = files.filter((f) => f.kind === 'vcf');
  const clinvarFiles = files.filter((f) => f.kind === 'clinvar_vcf');
  const predFiles = files.filter((f) => f.kind === 'prediction_tsv');
  const indexedRefs = references.filter((r) => Boolean(r.index_path));

  const [source, setSource] = useState<VariantSource | null>(null);
  const [vcfFileId, setVcfFileId] = useState<string>(indexedVcfs[0]?.id.toString() ?? '');
  const [refId, setRefId] = useState<string>(indexedRefs[0]?.id.toString() ?? '');
  const [region, setRegion] = useState('');
  const [passOnly, setPassOnly] = useState(false);
  const [minQual, setMinQual] = useState('');
  const [genotypeFilter, setGenotypeFilter] = useState('all');
  const [searchText, setSearchText] = useState('');
  const [exportFormat, setExportFormat] = useState<Format>('csv');
  const [query, setQuery] = useState<{
    region: string;
    offset: number;
    passOnly: boolean;
    vcfFileId: number | null;
    minQual: number | null;
    genotypeFilter: string;
    searchText: string;
    referenceId: number | null;
  } | null>(null);
  const [page, setPage] = useState<VariantPage | null>(null);
  const [selectedRow, setSelectedRow] = useState<VariantRow | null>(null);

  // ClinVar annotation joiner
  const [annotCallsId, setAnnotCallsId] = useState<string>(allVcfs[0]?.id.toString() ?? '');
  const [annotClinvarId, setAnnotClinvarId] = useState<string>(clinvarFiles[0]?.id.toString() ?? '');
  const [annotPredId, setAnnotPredId] = useState<string>(predFiles[0]?.id.toString() ?? '');
  const [clinvarResult, setClinvarResult] = useState<ClinVarAnnotationResult | null>(null);
  const [hgvsQuickExpr, setHgvsQuickExpr] = useState<string | undefined>(undefined);

  const [busy, setBusy] = useState('Checking selected files…');
  const [error, setError] = useState('');
  const [note, setNote] = useState('');

  useEffect(() => {
    setVcfFileId((cur) => (indexedVcfs.some((f) => String(f.id) === cur) ? cur : (indexedVcfs[0]?.id.toString() ?? '')));
    setRefId((cur) => (indexedRefs.some((r) => String(r.id) === cur) ? cur : (indexedRefs[0]?.id.toString() ?? '')));
    setAnnotCallsId((cur) => (allVcfs.some((f) => String(f.id) === cur) ? cur : (allVcfs[0]?.id.toString() ?? '')));
    setAnnotClinvarId((cur) => (clinvarFiles.some((f) => String(f.id) === cur) ? cur : (clinvarFiles[0]?.id.toString() ?? '')));
    setAnnotPredId((cur) => (predFiles.some((f) => String(f.id) === cur) ? cur : (predFiles[0]?.id.toString() ?? '')));
  }, [projectId, files, references]);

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
      if (value) {
        setSource(value);
        setVcfFileId('');
        setPage(null);
        setQuery(null);
      }
    } catch (reason) { setError(explain(reason)); }
    finally { setBusy(''); }
  }

  async function search(selection: NonNullable<typeof query>) {
    setError('');
    setNote('');
    setBusy('Querying indexed variants…');
    setSelectedRow(null);
    try {
      const res = await api.variants(projectId, selection.region, selection.offset, selection.passOnly, {
        vcfFileId: selection.vcfFileId,
        minQual: selection.minQual,
        genotypeFilter: selection.genotypeFilter,
        searchText: selection.searchText || null,
        referenceId: selection.referenceId,
      });
      setPage(res);
      setQuery(selection);
    } catch (reason) { setError(explain(reason)); }
    finally { setBusy(''); }
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    const parsedQual = minQual.trim() ? Number(minQual.trim()) : null;
    void search({
      region: region.trim(),
      offset: 0,
      passOnly,
      vcfFileId: vcfFileId ? Number(vcfFileId) : null,
      minQual: parsedQual !== null && Number.isFinite(parsedQual) ? parsedQual : null,
      genotypeFilter,
      searchText: searchText.trim(),
      referenceId: refId ? Number(refId) : null,
    });
  }

  async function exportCurrent() {
    if (!query) return;
    setError('');
    setNote('');
    setBusy('Exporting variant table…');
    try {
      const saved = await api.exportVariants(projectId, query.region, query.passOnly, exportFormat, {
        vcfFileId: query.vcfFileId,
        minQual: query.minQual,
        genotypeFilter: query.genotypeFilter,
        searchText: query.searchText || null,
        referenceId: query.referenceId,
      });
      if (saved) setNote('Variant table exported.');
    } catch (reason) { setError(explain(reason)); }
    finally { setBusy(''); }
  }

  async function runClinvar() {
    if (!annotCallsId || !annotClinvarId) return;
    setError('');
    setNote('');
    setBusy('Joining ClinVar snapshot by assembly and allele…');
    try {
      const [, res] = await api.runClinvarAnnotation(
        projectId,
        Number(annotCallsId),
        Number(annotClinvarId),
        annotPredId ? Number(annotPredId) : null,
      );
      setClinvarResult(res);
      setNote(`Annotated ${res.annotated_calls} of ${res.total_calls} alleles (${res.conflict_calls} conflicts).`);
    } catch (reason) { setError(explain(reason)); }
    finally { setBusy(''); }
  }

  const hasQuerySource = Boolean(source) || Boolean(vcfFileId);

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      <section className="paper variant-browser" aria-labelledby="variants-heading">
        <header className="panel-head">
          <div>
            <h2 id="variants-heading">Indexed variant track</h2>
            <p className="muted">{vcfFileId ? indexedVcfs.find((v) => v.id === Number(vcfFileId))?.name : source?.name ?? 'Choose a BGZF VCF and its matching .tbi file.'}</p>
          </div>
          <button className="primary" type="button" onClick={() => void pick()} disabled={Boolean(busy)}>Choose VCF and index</button>
        </header>

        {busy && <p className="notice" role="status">{busy}</p>}
        {note && <p className="notice" role="status">{note}</p>}
        {error && <p className="notice alert" role="alert" id="variant-error">{error}</p>}

        {indexedVcfs.length > 0 && (
          <div className="form-grid" style={{ marginTop: 12 }}>
            <div className="field">
              <label htmlFor="registered-vcf">Or use registered project VCF</label>
              <select id="registered-vcf" value={vcfFileId} onChange={(e) => setVcfFileId(e.target.value)}>
                <option value="">Manual file picker selection</option>
                {indexedVcfs.map((v) => <option key={v.id} value={v.id}>{v.name}</option>)}
              </select>
            </div>
            <div className="field">
              <label htmlFor="ref-check">Verify REF allele against reference</label>
              <select id="ref-check" value={refId} onChange={(e) => setRefId(e.target.value)}>
                <option value="">No reference check</option>
                {indexedRefs.map((r) => <option key={r.id} value={r.id}>{r.assembly} ({r.name})</option>)}
              </select>
            </div>
          </div>
        )}

        {hasQuerySource && (
          <form className="region-form" onSubmit={submit}>
            <label htmlFor="region">Region (one-based, inclusive)</label>
            <input id="region" required value={region} maxLength={140} placeholder="chr6:151944357-151944400"
              aria-describedby={error ? 'variant-error' : undefined} onChange={(event) => setRegion(event.target.value)} />
            <div className="form-grid" style={{ gridColumn: '1 / -1' }}>
              <div className="field">
                <label htmlFor="min-qual">Min QUAL</label>
                <input id="min-qual" type="number" step="0.1" value={minQual} onChange={(e) => setMinQual(e.target.value)} placeholder="Any" />
              </div>
              <div className="field">
                <label htmlFor="gt-filter">Genotype / allele</label>
                <select id="gt-filter" value={genotypeFilter} onChange={(e) => setGenotypeFilter(e.target.value)}>
                  <option value="all">All records</option>
                  <option value="het">Heterozygous</option>
                  <option value="hom_alt">Homozygous alt</option>
                  <option value="missing">Missing genotype</option>
                  <option value="multiallelic">Multiallelic</option>
                </select>
              </div>
              <div className="field">
                <label htmlFor="var-search">Search ID / allele / filter</label>
                <input id="var-search" value={searchText} onChange={(e) => setSearchText(e.target.value)} placeholder="e.g. rs1801132" />
              </div>
              <label className="filter">
                <input type="checkbox" checked={passOnly} onChange={(event) => setPassOnly(event.target.checked)} /> PASS calls only
              </label>
            </div>
            <button type="submit" disabled={Boolean(busy)}>Query region</button>
          </form>
        )}

        {page && (
          <div className="variant-results">
            <p><strong>{page.region}</strong> · {page.reference ? 'Reference declared by file: ' + page.reference : 'No reference declared'}</p>
            {page.rows.length === 0 ? (
              <p className="inset">No calls match this interval and filter.</p>
            ) : (
              <div className="split-pane">
                <div className="table-region" tabIndex={0} role="region" aria-label="Variant results">
                  <table>
                    <caption>Indexed source calls</caption>
                    <thead>
                      <tr>
                        <th scope="col">Position</th>
                        <th scope="col">ID</th>
                        <th scope="col">REF</th>
                        <th scope="col">ALT</th>
                        <th scope="col">QUAL</th>
                        <th scope="col">Filter</th>
                        {refId && <th scope="col">REF check</th>}
                        {page.sample_names.map((sample) => <th key={sample} scope="col">{sample} GT</th>)}
                      </tr>
                    </thead>
                    <tbody>
                      {page.rows.map((row, index) => (
                        <tr key={index} onClick={() => setSelectedRow(row)} style={{ cursor: 'pointer' }}>
                          <th scope="row">{row.chromosome}:{row.position}</th>
                          <td>{row.id === '.' ? '—' : row.id}</td>
                          <td className="mono">{row.reference}</td>
                          <td className="mono">{row.alternate}{row.is_multiallelic ? ' (multi)' : ''}</td>
                          <td>{row.quality ?? '—'}</td>
                          <td>{row.filter}</td>
                          {refId && (
                            <td>
                              {row.ref_match === null ? '—' : row.ref_match ? (
                                <span className="badge ok">Match</span>
                              ) : (
                                <span className="badge warn-b">Mismatch ({row.expected_ref})</span>
                              )}
                            </td>
                          )}
                          {row.genotype.map((value, sample) => (
                            <td key={sample}>{value ?? 'Missing (.)'}</td>
                          ))}
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>

                <aside className="paper-subtle" aria-label="Variant row detail">
                  <h3>Variant detail</h3>
                  {!selectedRow ? (
                    <p className="muted" style={{ marginTop: 8 }}>Click any variant row to inspect full alleles, INFO tags, and genotype semantics.</p>
                  ) : (
                    <>
                      <dl className="provenance" style={{ marginTop: 10 }}>
                        <dt>Locus</dt><dd>{selectedRow.chromosome}:{selectedRow.position}</dd>
                        <dt>ID</dt><dd>{selectedRow.id}</dd>
                        <dt>REF / ALT</dt><dd className="mono">{selectedRow.reference} / {selectedRow.alternate}</dd>
                        <dt>Multiallelic</dt><dd>{selectedRow.is_multiallelic ? 'Yes (preserve original ALT)' : 'No'}</dd>
                        <dt>INFO</dt><dd className="mono">{selectedRow.info_summary || '—'}</dd>
                        {selectedRow.expected_ref && (
                          <>
                            <dt>FASTA REF</dt><dd className="mono">{selectedRow.expected_ref}</dd>
                          </>
                        )}
                      </dl>
                      <div className="actions">
                        <button
                          type="button"
                          onClick={() => {
                            const alt = selectedRow.alternate.split(',')[0] ?? selectedRow.alternate;
                            void api
                              .hgvsFromVcf(selectedRow.chromosome, selectedRow.position, selectedRow.reference, alt)
                              .then((gExpr) => setHgvsQuickExpr(gExpr))
                              .catch((e) => setError(explain(e)));
                          }}
                        >
                          Derive g.HGVS
                        </button>
                      </div>
                    </>
                  )}
                </aside>
              </div>
            )}

            <div className="actions">
              {query && (query.offset > 0 || page.next_offset !== null) && (
                <>
                  <button type="button" onClick={() => void search({ ...query, offset: Math.max(0, query.offset - 100) })}
                    disabled={Boolean(busy) || query.offset === 0}>Previous page</button>
                  <button type="button" onClick={() => void search({ ...query, offset: page.next_offset ?? query.offset })}
                    disabled={Boolean(busy) || page.next_offset === null}>Next page</button>
                </>
              )}
              <label htmlFor="var-export-fmt">Export</label>
              <select id="var-export-fmt" value={exportFormat} onChange={(e) => setExportFormat(e.target.value as Format)}>
                <option value="csv">CSV</option>
                <option value="json">JSON</option>
                <option value="html">HTML</option>
              </select>
              <button type="button" onClick={() => void exportCurrent()} disabled={Boolean(busy)}>Export variants</button>
            </div>
            <p className="muted">Source alleles and genotypes are displayed as provided. Missing genotypes (.) are never coerced to homozygous reference.</p>
          </div>
        )}
      </section>

      <section className="paper" aria-labelledby="clinvar-heading">
        <header className="panel-head">
          <div>
            <h2 id="clinvar-heading">ClinVar &amp; predictive evidence</h2>
            <p className="muted">Exact chromosome, 1-based position, REF, and ALT join on local GRCh38 snapshots. Research use only.</p>
          </div>
        </header>
        {allVcfs.length === 0 || clinvarFiles.length === 0 ? (
          <p className="inset">Register both a calls VCF and a ClinVar GRCh38 VCF under Samples &amp; Files (or load the offline demo project) to join variant evidence.</p>
        ) : (
          <>
            <div className="form-grid" style={{ marginTop: 12 }}>
              <div className="field">
                <label htmlFor="cv-calls">Calls VCF</label>
                <select id="cv-calls" value={annotCallsId} onChange={(e) => setAnnotCallsId(e.target.value)}>
                  {allVcfs.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
                </select>
              </div>
              <div className="field">
                <label htmlFor="cv-snap">ClinVar snapshot (GRCh38)</label>
                <select id="cv-snap" value={annotClinvarId} onChange={(e) => setAnnotClinvarId(e.target.value)}>
                  {clinvarFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
                </select>
              </div>
              <div className="field">
                <label htmlFor="cv-pred">Predictive scores (optional)</label>
                <select id="cv-pred" value={annotPredId} onChange={(e) => setAnnotPredId(e.target.value)}>
                  <option value="">None</option>
                  {predFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
                </select>
              </div>
              <div>
                <button type="button" className="primary" onClick={() => void runClinvar()} disabled={Boolean(busy)}>Join ClinVar evidence</button>
              </div>
            </div>

            {clinvarResult && (
              <div style={{ marginTop: 14, display: 'grid', gap: 10 }}>
                <dl className="readouts">
                  <div><dt>Snapshot date</dt><dd>{clinvarResult.snapshot_date}</dd></div>
                  <div><dt>Total alleles</dt><dd>{clinvarResult.total_calls.toLocaleString()}</dd></div>
                  <div><dt>Matched in ClinVar</dt><dd>{clinvarResult.annotated_calls.toLocaleString()}</dd></div>
                  <div><dt>Conflicting submissions</dt><dd>{clinvarResult.conflict_calls.toLocaleString()}</dd></div>
                </dl>
                <div className="table-region">
                  <table>
                    <caption>Matched &amp; missing ClinVar records (showing up to 50)</caption>
                    <thead>
                      <tr>
                        <th scope="col">Allele</th>
                        <th scope="col">Variation ID</th>
                        <th scope="col">Significance</th>
                        <th scope="col">Review status</th>
                        <th scope="col">Conflicts / missingness</th>
                      </tr>
                    </thead>
                    <tbody>
                      {clinvarResult.records
                        .slice()
                        .sort((a, b) => b.evidence.length - a.evidence.length)
                        .slice(0, 50)
                        .map((rec, idx) => (
                          <tr key={idx}>
                            <th scope="row" className="mono">{rec.chromosome}:{rec.position} {rec.reference}→{rec.alternate}</th>
                            <td>{rec.evidence.map((e) => e.variation_id).join(', ') || '—'}</td>
                            <td>{rec.evidence.map((e) => e.submitted_significance ?? '—').join('; ') || 'No record'}</td>
                            <td>{rec.evidence.map((e) => e.review_status ?? '—').join('; ') || '—'}</td>
                            <td>
                              {rec.evidence.some((e) => e.has_conflict) ? (
                                <span className="badge warn-b">
                                  Conflict: {rec.evidence.map((e) => e.conflict_details ?? e.submitted_significance).join('; ')}
                                </span>
                              ) : rec.missing_notice ? (
                                <span className="muted">{rec.missing_notice}</span>
                              ) : (
                                'No conflict flagged'
                              )}
                            </td>
                          </tr>
                        ))}
                    </tbody>
                  </table>
                </div>
                <ul className="muted">
                  {clinvarResult.limitations.map((l) => <li key={l}>{l}</li>)}
                </ul>
              </div>
            )}
          </>
        )}
      </section>

      <VariantIntelligencePanel
        projectId={projectId}
        files={files}
        references={references}
        initialExpression={hgvsQuickExpr}
      />
    </div>
  );
}
