import { useCallback, useEffect, useState } from 'react';
import { api, explain } from './api';
import type {
  CohortPhenotypeReport,
  CohortTrioGenotypeReport,
  PedigreeAuditReport,
  ProjectFile,
} from './api';

type Props = {
  projectId: number;
  projectName: string;
  files: ProjectFile[];
};

export function CohortExplorer({ projectId, projectName, files }: Props) {
  const vcfFiles = files.filter((f) => f.kind === 'vcf');

  const [species, setSpecies] = useState('');
  const [ploidy, setPloidy] = useState('');
  const [origin, setOrigin] = useState('');
  const [traitName, setTraitName] = useState('');
  const [envLabel, setEnvLabel] = useState('');

  const [vcfId, setVcfId] = useState<string>(vcfFiles[0]?.id.toString() ?? '');
  const [chrom, setChrom] = useState('');

  const [phenoReport, setPhenoReport] = useState<CohortPhenotypeReport | null>(null);
  const [pedAudit, setPedAudit] = useState<PedigreeAuditReport | null>(null);
  const [trioReport, setTrioReport] = useState<CohortTrioGenotypeReport | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setVcfId((c) => (vcfFiles.some((v) => String(v.id) === c) ? c : (vcfFiles[0]?.id.toString() ?? '')));
  }, [projectId, files]);

  const runInitial = useCallback(async () => {
    setBusy('Loading cohort accessions and pedigree graph…');
    setError(null);
    try {
      const [ph, ped] = await Promise.all([
        api.cohortQueryPhenotypes(projectId, {
          species: null,
          ploidy: null,
          origin: null,
          trait_name: null,
          environment_label: null,
        }),
        api.cohortAuditPedigree(projectId),
      ]);
      setPhenoReport(ph);
      setPedAudit(ped);
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy(null);
    }
  }, [projectId]);

  useEffect(() => {
    setTrioReport(null);
    void runInitial();
  }, [runInitial]);

  async function queryPhenotypes() {
    setBusy('Querying unit-separated cohort traits…');
    setError(null);
    try {
      const parsedPloidy = ploidy.trim() ? Number(ploidy.trim()) : null;
      const rep = await api.cohortQueryPhenotypes(projectId, {
        species: species.trim() || null,
        ploidy: parsedPloidy !== null && Number.isFinite(parsedPloidy) ? parsedPloidy : null,
        origin: origin.trim() || null,
        trait_name: traitName.trim() || null,
        environment_label: envLabel.trim() || null,
      });
      setPhenoReport(rep);
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy(null);
    }
  }

  async function queryTrios() {
    if (!vcfId) return;
    setBusy('Scanning project VCF trios and missingness…');
    setError(null);
    try {
      const rep = await api.cohortQueryTrioGenotypes(
        projectId,
        Number(vcfId),
        chrom.trim() || null,
        200,
      );
      setTrioReport(rep);
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy(null);
    }
  }

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      <section className="paper" aria-labelledby="ag4-head">
        <header className="panel-head">
          <div>
            <h2 id="ag4-head">Cohort Genotype–Phenotype Explorer · {projectName}</h2>
            <p className="muted">
              GPF-adapted (<code>R05</code>) typed queries across project germplasm, unit-isolated trait observations, pedigree cycles, and trio VCF inheritance.
            </p>
          </div>
          <button type="button" disabled={Boolean(busy)} onClick={() => void runInitial()}>
            Refresh cohort
          </button>
        </header>

        {busy && <p className="notice" role="status">{busy}</p>}
        {error && (
          <div className="warn" role="alert">
            <strong>Cohort query notice:</strong> {error}
          </div>
        )}

        <div className="form-grid" style={{ marginTop: 12 }}>
          <div className="field">
            <label htmlFor="ag4-sp">Species</label>
            <input id="ag4-sp" type="text" value={species} onChange={(e) => setSpecies(e.target.value)} placeholder="e.g. Coffea arabica" />
          </div>
          <div className="field">
            <label htmlFor="ag4-pl">Ploidy</label>
            <input id="ag4-pl" type="number" min={1} max={12} value={ploidy} onChange={(e) => setPloidy(e.target.value)} placeholder="Any" />
          </div>
          <div className="field">
            <label htmlFor="ag4-orig">Origin substring</label>
            <input id="ag4-orig" type="text" value={origin} onChange={(e) => setOrigin(e.target.value)} placeholder="e.g. Ethiopia" />
          </div>
          <div className="field">
            <label htmlFor="ag4-tr">Trait name</label>
            <input id="ag4-tr" type="text" value={traitName} onChange={(e) => setTraitName(e.target.value)} placeholder="Any trait" />
          </div>
          <div className="field">
            <label htmlFor="ag4-env">Environment</label>
            <input id="ag4-env" type="text" value={envLabel} onChange={(e) => setEnvLabel(e.target.value)} placeholder="Any environment" />
          </div>
        </div>
        <div className="actions">
          <button type="button" className="primary" disabled={Boolean(busy)} onClick={() => void queryPhenotypes()}>
            Query cohort traits
          </button>
        </div>

        {phenoReport && (
          phenoReport.matched_accessions === 0 && phenoReport.total_matched_records === 0 ? (
            <p className="inset">
              No germplasm or phenotype records matched in this project yet. Import records in <strong>Precision breeding</strong> (or load the demo dataset) to query cohorts.
            </p>
          ) : (
            <div style={{ marginTop: 14, display: 'grid', gap: 10 }}>
              <dl className="readouts">
                <div><dt>Matched accessions</dt><dd>{phenoReport.matched_accessions.toLocaleString()}</dd></div>
                <div><dt>Matched observations</dt><dd>{phenoReport.total_matched_records.toLocaleString()}</dd></div>
                <div><dt>(Trait, Unit) groups</dt><dd>{phenoReport.distinct_trait_unit_groups}</dd></div>
                <div><dt>Mixed-unit alerts</dt><dd>{phenoReport.mixed_unit_traits.length}</dd></div>
              </dl>
              <div className="table-region">
                <table>
                  <caption>Cohort phenotype groups (units strictly separated)</caption>
                  <thead>
                    <tr>
                      <th scope="col">Trait</th>
                      <th scope="col">Unit</th>
                      <th scope="col">Accessions</th>
                      <th scope="col">Observed</th>
                      <th scope="col">Missing / NA</th>
                      <th scope="col">Mean (Min..Max)</th>
                      <th scope="col">Sources</th>
                    </tr>
                  </thead>
                  <tbody>
                    {phenoReport.groups.map((g) => (
                      <tr key={`${g.trait_name}::${g.unit}`}>
                        <th scope="row">{g.trait_name}</th>
                        <td className="mono">{g.unit}</td>
                        <td className="num">{g.accession_count}</td>
                        <td className="num">{g.observed_count}</td>
                        <td className="num">{g.missing_count}</td>
                        <td className="num">
                          {g.mean_value !== null
                            ? `${g.mean_value.toFixed(2)} (${g.min_value?.toFixed(2)}..${g.max_value?.toFixed(2)})`
                            : '—'}
                        </td>
                        <td>{g.catalog_sources.join(', ') || '—'}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              <ul className="muted">
                {phenoReport.limitations.map((l) => <li key={l}>{l}</li>)}
              </ul>
            </div>
          )
        )}
      </section>

      {pedAudit && (
        <section className="paper" aria-labelledby="ag4-ped-head">
          <header className="panel-head">
            <div>
              <h2 id="ag4-ped-head">Pedigree Graph Cycle &amp; Taxon/Ploidy Audit</h2>
              <p className="muted">Verifies directed acyclicity and parent-offspring species/ploidy consistency across <code>pedigree_edges</code>.</p>
            </div>
            <span className={`badge ${pedAudit.has_cycle || pedAudit.mismatch_warnings.length > 0 ? 'warn-b' : 'ok'}`}>
              {pedAudit.has_cycle ? 'CYCLE DETECTED' : pedAudit.total_edges === 0 ? 'NO EDGES' : 'ACYCLIC'}
            </span>
          </header>
          <dl className="readouts">
            <div><dt>Pedigree edges</dt><dd>{pedAudit.total_edges}</dd></div>
            <div><dt>Distinct nodes</dt><dd>{pedAudit.distinct_nodes}</dd></div>
            <div><dt>Root founders</dt><dd>{pedAudit.root_founders.length}</dd></div>
            <div><dt>Taxon/ploidy alerts</dt><dd>{pedAudit.mismatch_warnings.length}</dd></div>
          </dl>
          {pedAudit.has_cycle && (
            <p className="warn" role="alert">
              Cycle nodes: {pedAudit.cycle_nodes.join(', ') || pedAudit.self_parent_nodes.join(', ')}
            </p>
          )}
          {pedAudit.mismatch_warnings.length > 0 && (
            <ul className="data-list">
              {pedAudit.mismatch_warnings.map((w, idx) => (
                <li key={idx}>
                  <span className="badge warn-b">{w.parent_role}</span>
                  <span>{w.reason}</span>
                </li>
              ))}
            </ul>
          )}
        </section>
      )}

      <section className="paper" aria-labelledby="ag4-trio-head">
        <header className="panel-head">
          <div>
            <h2 id="ag4-trio-head">Pedigree-Linked VCF Trio Inheritance Query</h2>
            <p className="muted">Joins VCF sample genotypes onto project pedigree trios (<code>child, sire, dam</code>) without coercing missing (<code>./.</code>) calls to reference.</p>
          </div>
        </header>
        {vcfFiles.length === 0 ? (
          <p className="inset">Register a cohort VCF in <strong>Samples &amp; files</strong> alongside matching project pedigree edges to scan trio segregation.</p>
        ) : (
          <>
            <div className="form-grid" style={{ marginTop: 12 }}>
              <div className="field">
                <label htmlFor="ag4-vcf">Cohort VCF file</label>
                <select id="ag4-vcf" value={vcfId} onChange={(e) => setVcfId(e.target.value)}>
                  {vcfFiles.map((f) => <option key={f.id} value={f.id}>{f.name}</option>)}
                </select>
              </div>
              <div className="field">
                <label htmlFor="ag4-chr">Chromosome filter (optional)</label>
                <input id="ag4-chr" type="text" value={chrom} onChange={(e) => setChrom(e.target.value)} placeholder="e.g. chr20" />
              </div>
            </div>
            <div className="actions">
              <button type="button" className="primary" disabled={!vcfId || Boolean(busy)} onClick={() => void queryTrios()}>
                Query trio segregation
              </button>
            </div>
            {trioReport && (
              <div style={{ marginTop: 14, display: 'grid', gap: 10 }}>
                <dl className="readouts">
                  <div><dt>Matched trios</dt><dd>{trioReport.matched_trios}</dd></div>
                  <div><dt>Loci scanned</dt><dd>{trioReport.scanned_loci.toLocaleString()}</dd></div>
                  <div><dt>Missing child GT</dt><dd>{trioReport.missing_child_calls}</dd></div>
                  <div><dt>Missing parent GT</dt><dd>{trioReport.missing_parent_calls}</dd></div>
                </dl>
                <div className="table-region">
                  <table>
                    <caption>Trio segregation rows ({trioReport.rows.length}{trioReport.truncated ? '+' : ''})</caption>
                    <thead>
                      <tr>
                        <th scope="col">Locus</th>
                        <th scope="col">Alleles</th>
                        <th scope="col">Child</th>
                        <th scope="col">Sire</th>
                        <th scope="col">Dam</th>
                        <th scope="col">Classification</th>
                      </tr>
                    </thead>
                    <tbody>
                      {trioReport.rows.slice(0, 100).map((r, i) => (
                        <tr key={i}>
                          <th scope="row" className="mono">{r.chromosome}:{r.position}</th>
                          <td className="mono">{r.reference}→{r.alternate}</td>
                          <td className="mono">{r.child_code}: {r.child_gt ?? 'Missing (./.)'}</td>
                          <td className="mono">{r.sire_code}: {r.sire_gt ?? 'Missing (./.)'}</td>
                          <td className="mono">{r.dam_code}: {r.dam_gt ?? 'Missing (./.)'}</td>
                          <td><span className="badge info">{r.classification}</span></td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
                <ul className="muted">
                  {trioReport.limitations.map((l) => <li key={l}>{l}</li>)}
                </ul>
              </div>
            )}
          </>
        )}
      </section>
    </div>
  );
}
