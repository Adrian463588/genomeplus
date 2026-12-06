import { useEffect, useState } from 'react';
import { api, explain } from './api';
import type {
  DeepVariantCapability,
  DeepVariantModelProfile,
  DeepVariantPreflightReport,
  GvcfBlockSummary,
  HgvsInspectResult,
  ProjectFile,
  Reference,
} from './api';

type Props = {
  projectId: number;
  files: ProjectFile[];
  references: Reference[];
  initialExpression?: string;
};

export function VariantIntelligencePanel({
  projectId,
  files,
  references,
  initialExpression,
}: Props) {
  const bams = files.filter((f) => f.kind === 'bam');
  const vcfs = files.filter((f) => f.kind === 'vcf' || f.name.toLowerCase().includes('.g.vcf'));
  const indexedRefs = references.filter((r) => Boolean(r.index_path));

  const [expr, setExpr] = useState(initialExpression || 'NC_000020.11:g.10100001A>G');
  const [refId, setRefId] = useState<string>(indexedRefs[0]?.id.toString() ?? '');
  const [contig, setContig] = useState('chr20');
  const [hgvsRes, setHgvsRes] = useState<HgvsInspectResult | null>(null);

  const [models, setModels] = useState<DeepVariantModelProfile[]>([]);
  const [dvCap, setDvCap] = useState<DeepVariantCapability | null>(null);
  const [bamId, setBamId] = useState<string>(bams[0]?.id.toString() ?? '');
  const [dvRefId, setDvRefId] = useState<string>(references[0]?.id.toString() ?? '');
  const [modelType, setModelType] = useState('WGS');
  const [organism, setOrganism] = useState('Homo sapiens');
  const [customCkpt, setCustomCkpt] = useState('');
  const [preflight, setPreflight] = useState<DeepVariantPreflightReport | null>(null);

  const [gvcfId, setGvcfId] = useState<string>(vcfs[0]?.id.toString() ?? '');
  const [gvcfSum, setGvcfSum] = useState<GvcfBlockSummary | null>(null);

  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (initialExpression) setExpr(initialExpression);
  }, [initialExpression]);

  useEffect(() => {
    setRefId((c) => (indexedRefs.some((r) => String(r.id) === c) ? c : (indexedRefs[0]?.id.toString() ?? '')));
    setBamId((c) => (bams.some((b) => String(b.id) === c) ? c : (bams[0]?.id.toString() ?? '')));
    setDvRefId((c) => (references.some((r) => String(r.id) === c) ? c : (references[0]?.id.toString() ?? '')));
    setGvcfId((c) => (vcfs.some((v) => String(v.id) === c) ? c : (vcfs[0]?.id.toString() ?? '')));
  }, [projectId, files, references]);

  useEffect(() => {
    setHgvsRes(null);
    setPreflight(null);
    setGvcfSum(null);
    setError(null);
    api.variantListDeepvariantModels().then(setModels).catch(() => setModels([]));
    api.variantProbeDeepvariant().then(setDvCap).catch(() => setDvCap(null));
  }, [projectId]);

  async function runOp(label: string, fn: () => Promise<void>) {
    setBusy(label);
    setError(null);
    try {
      await fn();
    } catch (e) {
      setError(explain(e));
    } finally {
      setBusy(null);
    }
  }

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      <section className="paper" aria-labelledby="ag3-hgvs-head">
        <header className="panel-head">
          <div>
            <h2 id="ag3-hgvs-head">HGVS Nomenclature Validator &amp; 3&apos; Normalizer</h2>
            <p className="muted">
              Clean-room <code>R07 ferro-hgvs</code> grammar (<code>g.</code>, <code>c.</code>, <code>n.</code>, <code>r.</code>, <code>p.</code>, <code>m.</code>), SPDI/IVS diagnostics, and 3&apos; right-shift against local project FASTA.
            </p>
          </div>
        </header>

        {busy && <p className="notice" role="status">{busy}</p>}
        {error && (
          <div className="warn" role="alert">
            <strong>Variant Intelligence error:</strong> {error}
          </div>
        )}

        <div className="form-grid" style={{ marginTop: 12 }}>
          <div className="field" style={{ gridColumn: 'span 2' }}>
            <label htmlFor="ag3-hgvs-expr">HGVS expression</label>
            <input
              id="ag3-hgvs-expr"
              type="text"
              value={expr}
              onChange={(e) => setExpr(e.target.value)}
              placeholder="e.g. NM_000535.5:c.1_3delATGinsCAT or NC_000020.11:g.10100001A>G"
            />
          </div>
          <div className="field">
            <label htmlFor="ag3-hgvs-ref">Indexed FASTA (optional)</label>
            <select id="ag3-hgvs-ref" value={refId} onChange={(e) => setRefId(e.target.value)}>
              <option value="">Syntax check only</option>
              {indexedRefs.map((r) => (
                <option key={r.id} value={r.id}>{r.name} ({r.assembly})</option>
              ))}
            </select>
          </div>
          <div className="field">
            <label htmlFor="ag3-hgvs-ctg">Contig name</label>
            <input
              id="ag3-hgvs-ctg"
              type="text"
              value={contig}
              disabled={!refId}
              onChange={(e) => setContig(e.target.value)}
            />
          </div>
        </div>

        <div className="actions">
          <button
            type="button"
            className="primary"
            disabled={!expr.trim() || Boolean(busy)}
            onClick={() => void runOp('Parsing & 3\'-normalizing HGVS expression…', async () => {
              const res = await api.hgvsInspect(
                projectId,
                expr,
                refId ? Number(refId) : null,
                refId && contig.trim() ? contig.trim() : null,
              );
              setHgvsRes(res);
            })}
          >
            Validate &amp; Normalize HGVS
          </button>
        </div>

        {hgvsRes && (
          <div className="inset" style={{ marginTop: 12, display: 'grid', gap: 8 }}>
            <div style={{ display: 'flex', gap: 10, alignItems: 'center', flexWrap: 'wrap' }}>
              <span className={`badge ${hgvsRes.valid ? 'ok' : 'warn-b'}`}>
                {hgvsRes.valid ? 'VALID HGVS' : hgvsRes.error?.code ?? 'INVALID'}
              </span>
              {hgvsRes.normalized && (
                <strong className="mono">{hgvsRes.normalized}</strong>
              )}
              {hgvsRes.shifted_steps > 0 && (
                <span className="badge info">Shifted {hgvsRes.shifted_steps} bp 3&apos;</span>
              )}
            </div>
            {hgvsRes.error && (
              <p className="warn" role="alert">
                <strong>{hgvsRes.error.code}:</strong> {hgvsRes.error.message} <small>{hgvsRes.error.hint}</small>
              </p>
            )}
            {hgvsRes.warnings.map((w) => (
              <p key={w} className="muted">{w}</p>
            ))}
          </div>
        )}
      </section>

      <section className="paper" aria-labelledby="ag3-dv-head">
        <header className="panel-head">
          <div>
            <h2 id="ag3-dv-head">DeepVariant Model Registry, Species Guard &amp; gVCF Block Inspector</h2>
            <p className="muted">
              <code>R02 google/deepvariant</code> (BSD-3-Clause) capability detection, published model provenance, non-human species guard, and <code>&lt;*&gt;</code> gVCF summaries.
            </p>
          </div>
          <button
            type="button"
            disabled={Boolean(busy)}
            onClick={() => void runOp('Probing DeepVariant Docker / WSL2 runtime…', async () => {
              setDvCap(await api.variantProbeDeepvariant());
            })}
          >
            Probe caller runtime
          </button>
        </header>

        {dvCap && (
          <div className={dvCap.available ? 'notice' : 'warn'} style={{ marginTop: 10 }}>
            <strong>{dvCap.available ? `Ready (${dvCap.runtime})` : 'DeepVariant runtime unavailable'}:</strong>{' '}
            {dvCap.prerequisite_note}
            <small>{dvCap.hardware_warning}</small>
          </div>
        )}

        {models.length > 0 && (
          <div className="table-region" style={{ marginTop: 12 }}>
            <table>
              <caption>DeepVariant 1.10.0 Release Profiles (Upstream Benchmark Attribution)</caption>
              <thead>
                <tr>
                  <th scope="col">Model</th>
                  <th scope="col">Species</th>
                  <th scope="col">Modality</th>
                  <th scope="col">Pub. HG003 SNP F1</th>
                  <th scope="col">Pub. HG003 INDEL F1</th>
                </tr>
              </thead>
              <tbody>
                {models.map((m) => (
                  <tr key={m.model_type}>
                    <th scope="row" className="mono">{m.model_type}</th>
                    <td>{m.supported_species}</td>
                    <td>{m.modality}</td>
                    <td className="num">{m.published_hg003_snp_f1?.toFixed(4) ?? '—'}</td>
                    <td className="num">{m.published_hg003_indel_f1?.toFixed(4) ?? '—'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}

        {bams.length > 0 && references.length > 0 && (
          <div className="inset" style={{ marginTop: 12, display: 'grid', gap: 10 }}>
            <h3>DeepVariant Preflight &amp; Species Compatibility Check</h3>
            <div className="form-grid">
              <div className="field">
                <label htmlFor="dv-bam">Aligned BAM</label>
                <select id="dv-bam" value={bamId} onChange={(e) => setBamId(e.target.value)}>
                  {bams.map((b) => <option key={b.id} value={b.id}>{b.name}</option>)}
                </select>
              </div>
              <div className="field">
                <label htmlFor="dv-ref">Reference FASTA</label>
                <select id="dv-ref" value={dvRefId} onChange={(e) => setDvRefId(e.target.value)}>
                  {references.map((r) => <option key={r.id} value={r.id}>{r.name}</option>)}
                </select>
              </div>
              <div className="field">
                <label htmlFor="dv-model">Model type</label>
                <select id="dv-model" value={modelType} onChange={(e) => setModelType(e.target.value)}>
                  {models.map((m) => <option key={m.model_type} value={m.model_type}>{m.model_type}</option>)}
                </select>
              </div>
              <div className="field">
                <label htmlFor="dv-org">Sample organism</label>
                <input id="dv-org" type="text" value={organism} onChange={(e) => setOrganism(e.target.value)} />
              </div>
              <div className="field">
                <label htmlFor="dv-ckpt">Custom checkpoint (for non-human)</label>
                <input id="dv-ckpt" type="text" value={customCkpt} onChange={(e) => setCustomCkpt(e.target.value)} placeholder="Optional path" />
              </div>
            </div>
            <div className="actions" style={{ marginTop: 0 }}>
              <button
                type="button"
                disabled={Boolean(busy) || !bamId || !dvRefId}
                onClick={() => void runOp('Validating DeepVariant preflight & species rules…', async () => {
                  const rep = await api.variantValidateDeepvariantPreflight(
                    projectId,
                    Number(bamId),
                    Number(dvRefId),
                    modelType,
                    organism,
                    customCkpt.trim() ? customCkpt.trim() : null,
                  );
                  setPreflight(rep);
                })}
              >
                Run DeepVariant preflight
              </button>
            </div>
            {preflight && (
              <div className={preflight.ready_to_run ? 'notice' : 'warn'}>
                <strong>{preflight.ready_to_run ? 'Preflight READY' : 'Blocked by prerequisite / species guard'}:</strong>{' '}
                {preflight.blocker_reason ?? 'All checks passed.'}
                <div className="mono" style={{ marginTop: 6 }}>{preflight.argv_preview.join(' ')}</div>
              </div>
            )}
          </div>
        )}

        {vcfs.length > 0 && (
          <div className="inset" style={{ marginTop: 12, display: 'grid', gap: 10 }}>
            <h3>gVCF Non-Variant Block &amp; Missingness Inspector</h3>
            <div className="actions" style={{ marginTop: 0 }}>
              <select aria-label="Select VCF or gVCF file" value={gvcfId} onChange={(e) => setGvcfId(e.target.value)}>
                {vcfs.map((v) => <option key={v.id} value={v.id}>{v.name}</option>)}
              </select>
              <button
                type="button"
                disabled={Boolean(busy) || !gvcfId}
                onClick={() => void runOp('Scanning VCF / gVCF ref blocks…', async () => {
                  setGvcfSum(await api.variantInspectGvcf(projectId, Number(gvcfId)));
                })}
              >
                Inspect gVCF blocks
              </button>
            </div>
            {gvcfSum && (
              <dl className="readouts">
                <div><dt>Total records</dt><dd>{gvcfSum.total_records.toLocaleString()}</dd></div>
                <div><dt>Variant calls</dt><dd>{gvcfSum.variant_records.toLocaleString()}</dd></div>
                <div><dt>&lt;*&gt; Ref blocks (span)</dt><dd>{gvcfSum.nonvariant_ref_blocks.toLocaleString()} ({gvcfSum.ref_block_span_bp.toLocaleString()} bp)</dd></div>
                <div><dt>Missing GT / Mean GQ</dt><dd>{gvcfSum.missing_gt_records} / {gvcfSum.mean_gq?.toFixed(1) ?? '—'}</dd></div>
              </dl>
            )}
          </div>
        )}
      </section>
    </div>
  );
}
