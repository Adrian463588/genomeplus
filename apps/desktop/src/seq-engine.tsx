import { useEffect, useMemo, useState } from 'react';
import { api, explain } from './api';
import type {
  AlignmentPreset,
  AssemblyMetrics,
  BwaMem3Capability,
  Dataset,
  KmerSummary,
  ProjectFile,
  Reference,
  ReferenceIndexReport,
  SamAlignmentSummary,
  TrimFastqResponse,
  TrimMode,
} from './api';

type Props = {
  projectId: number;
  projectName: string;
  references: Reference[];
  files: ProjectFile[];
  datasets: Dataset[];
  onChanged?: () => Promise<void> | void;
};

type FastaSource = {
  key: string;
  label: string;
  sourceKind: 'reference' | 'project_file';
  sourceId: number;
};

function fmtPct(v: number | null): string {
  if (v === null || Number.isNaN(v)) return 'n/a (0 canonical ACGT)';
  return `${(v * 100).toFixed(2)}%`;
}

function fmtBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function SequenceEngine({
  projectId,
  projectName,
  references,
  files,
  datasets,
  onChanged,
}: Props) {
  const fastaSources = useMemo<FastaSource[]>(() => {
    const out: FastaSource[] = [];
    for (const r of references) {
      out.push({
        key: `ref:${r.id}`,
        label: `Reference: ${r.name} (${r.assembly})`,
        sourceKind: 'reference',
        sourceId: r.id,
      });
    }
    for (const pf of files) {
      const k = pf.kind.toLowerCase();
      if (k === 'fasta' || k === 'fa' || k === 'fna') {
        out.push({
          key: `pf:${pf.id}`,
          label: `Project file: ${pf.name}`,
          sourceKind: 'project_file',
          sourceId: pf.id,
        });
      }
    }
    return out;
  }, [references, files]);

  const samFiles = useMemo(
    () => files.filter((pf) => pf.kind.toLowerCase() === 'sam' || pf.name.toLowerCase().endsWith('.sam')),
    [files],
  );

  const [selectedFastaKey, setSelectedFastaKey] = useState<string>('');
  const [selectedFqId, setSelectedFqId] = useState<number>(datasets[0]?.id ?? 0);
  const [selectedSamId, setSelectedSamId] = useState<number>(samFiles[0]?.id ?? 0);

  const [thresholdBp, setThresholdBp] = useState(500);
  const [kSize, setKSize] = useState(5);
  const [canonicalKmer, setCanonicalKmer] = useState(true);
  const [minPhred, setMinPhred] = useState(20);
  const [minLen, setMinLen] = useState(20);
  const [trimMode, setTrimMode] = useState<TrimMode>('first_low_quality_base');
  const [preset, setPreset] = useState<AlignmentPreset>('default');

  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);

  const [assembly, setAssembly] = useState<AssemblyMetrics | null>(null);
  const [kmers, setKmers] = useState<KmerSummary | null>(null);
  const [trimRes, setTrimRes] = useState<TrimFastqResponse | null>(null);
  const [indexRep, setIndexRep] = useState<ReferenceIndexReport | null>(null);
  const [bwaCap, setBwaCap] = useState<BwaMem3Capability | null>(null);
  const [samSum, setSamSum] = useState<SamAlignmentSummary | null>(null);

  useEffect(() => {
    setSelectedFastaKey((cur) => (cur && fastaSources.some((s) => s.key === cur) ? cur : (fastaSources[0]?.key ?? '')));
  }, [fastaSources]);

  useEffect(() => {
    setSelectedFqId((cur) => (cur && datasets.some((d) => d.id === cur) ? cur : (datasets[0]?.id ?? 0)));
  }, [datasets]);

  useEffect(() => {
    setSelectedSamId((cur) => (cur && samFiles.some((f) => f.id === cur) ? cur : (samFiles[0]?.id ?? 0)));
  }, [samFiles]);

  useEffect(() => {
    setAssembly(null);
    setKmers(null);
    setTrimRes(null);
    setIndexRep(null);
    setSamSum(null);
    setError(null);
    setNote(null);
    api.seqProbeBwaMem3().then(setBwaCap).catch(() => setBwaCap(null));
  }, [projectId]);

  const activeFasta = fastaSources.find((s) => s.key === selectedFastaKey) ?? null;

  async function runOp(label: string, fn: () => Promise<void>) {
    setBusy(label);
    setError(null);
    setNote(null);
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
      <section className="paper" aria-labelledby="se-head">
        <header className="panel-head">
          <div>
            <h2 id="se-head">Sequence Engine · {projectName}</h2>
            <p className="muted">
              Pure-Rust streaming FASTA assembly metrics, canonical k-mer counts, SE FASTQ trimming, and bwa-mem3 companion check.
            </p>
          </div>
          <div className="actions" style={{ marginTop: 0 }}>
            <button
              type="button"
              disabled={Boolean(busy)}
              onClick={() => void runOp('Probing bwa-mem3 runtime…', async () => {
                const cap = await api.seqProbeBwaMem3();
                setBwaCap(cap);
                setNote(cap.available ? `bwa-mem3 active (${cap.runtime}).` : 'bwa-mem3 unavailable; prerequisite details shown below.');
              })}
            >
              Re-probe aligner
            </button>
          </div>
        </header>

        {busy && <p className="notice" role="status">{busy}</p>}
        {note && <p className="notice" role="status">{note}</p>}
        {error && (
          <div className="warn" role="alert">
            <strong>Sequence Engine error:</strong> {error}
          </div>
        )}

        {fastaSources.length === 0 && datasets.length === 0 ? (
          <p className="inset" style={{ marginTop: 12 }}>
            Register a FASTA reference in <strong>Samples &amp; files</strong> or import a FASTQ file in <strong>Quality control</strong> first.
          </p>
        ) : (
          <div className="form-grid" style={{ marginTop: 14, alignItems: 'start' }}>
            <div className="inset" style={{ display: 'grid', gap: 10, marginTop: 0 }}>
              <h3>FASTA assembly, GC &amp; k-mer controls</h3>
              <div className="field">
                <label htmlFor="se-fasta-src">Reference or FASTA file</label>
                <select
                  id="se-fasta-src"
                  value={selectedFastaKey}
                  disabled={fastaSources.length === 0 || Boolean(busy)}
                  onChange={(e) => setSelectedFastaKey(e.target.value)}
                >
                  {fastaSources.length === 0 && <option value="">No FASTA registered</option>}
                  {fastaSources.map((s) => (
                    <option key={s.key} value={s.key}>{s.label}</option>
                  ))}
                </select>
              </div>
              <div className="form-grid">
                <div className="field">
                  <label htmlFor="se-thresh">Large scaffold &gt; bp</label>
                  <input
                    id="se-thresh"
                    type="number"
                    min={0}
                    step={100}
                    value={thresholdBp}
                    onChange={(e) => setThresholdBp(Math.max(0, Number(e.target.value) || 0))}
                  />
                </div>
                <div className="field">
                  <label htmlFor="se-ksize">k-mer length (1–15)</label>
                  <input
                    id="se-ksize"
                    type="number"
                    min={1}
                    max={15}
                    value={kSize}
                    onChange={(e) => setKSize(Math.min(15, Math.max(1, Number(e.target.value) || 5)))}
                  />
                </div>
              </div>
              <label className="filter">
                <input
                  type="checkbox"
                  checked={canonicalKmer}
                  onChange={(e) => setCanonicalKmer(e.target.checked)}
                />
                <span>Fold reverse complements (canonical k-mers)</span>
              </label>
              <div className="actions" style={{ marginTop: 0 }}>
                <button
                  type="button"
                  className="primary"
                  disabled={!activeFasta || Boolean(busy)}
                  onClick={() => activeFasta && void runOp('Streaming FASTA assembly QC…', async () => {
                    const m = await api.seqAnalyzeFasta(
                      projectId,
                      activeFasta.sourceKind,
                      activeFasta.sourceId,
                      thresholdBp,
                    );
                    setAssembly(m);
                  })}
                >
                  Analyze FASTA
                </button>
                <button
                  type="button"
                  disabled={!activeFasta || Boolean(busy)}
                  onClick={() => activeFasta && void runOp(`Counting canonical ${kSize}-mers…`, async () => {
                    const ks = await api.seqKmerFrequency(
                      projectId,
                      activeFasta.sourceKind,
                      activeFasta.sourceId,
                      kSize,
                      canonicalKmer,
                      50,
                    );
                    setKmers(ks);
                  })}
                >
                  Count k-mers
                </button>
                <button
                  type="button"
                  disabled={!activeFasta || Boolean(busy)}
                  onClick={() => activeFasta && void runOp('Checking BWA-MEM3 index companions…', async () => {
                    const rep = await api.seqInspectReferenceIndex(
                      projectId,
                      activeFasta.sourceKind,
                      activeFasta.sourceId,
                    );
                    setIndexRep(rep);
                  })}
                >
                  Check index
                </button>
              </div>
            </div>

            <div className="inset" style={{ display: 'grid', gap: 10, marginTop: 0 }}>
              <h3>Single-end FASTQ trimmer (BioKIT parity)</h3>
              <div className="field">
                <label htmlFor="se-fq-src">Imported FASTQ dataset</label>
                <select
                  id="se-fq-src"
                  value={selectedFqId}
                  disabled={datasets.length === 0 || Boolean(busy)}
                  onChange={(e) => setSelectedFqId(Number(e.target.value))}
                >
                  {datasets.length === 0 && <option value={0}>No FASTQ dataset imported</option>}
                  {datasets.map((d) => (
                    <option key={d.id} value={d.id}>
                      {d.name} ({fmtBytes(d.bytes)})
                    </option>
                  ))}
                </select>
              </div>
              <div className="form-grid">
                <div className="field">
                  <label htmlFor="se-phred">Min Phred (+33)</label>
                  <input
                    id="se-phred"
                    type="number"
                    min={0}
                    max={60}
                    value={minPhred}
                    onChange={(e) => setMinPhred(Math.min(60, Math.max(0, Number(e.target.value) || 0)))}
                  />
                </div>
                <div className="field">
                  <label htmlFor="se-minlen">Min kept length (bp)</label>
                  <input
                    id="se-minlen"
                    type="number"
                    min={1}
                    value={minLen}
                    onChange={(e) => setMinLen(Math.max(1, Number(e.target.value) || 20))}
                  />
                </div>
              </div>
              <div className="field">
                <label htmlFor="se-trim-mode">Trim rule</label>
                <select
                  id="se-trim-mode"
                  value={trimMode}
                  onChange={(e) => setTrimMode(e.target.value as TrimMode)}
                >
                  <option value="first_low_quality_base">Cut at first low-quality base (BioKIT default)</option>
                  <option value="tail_window">Trim trailing low-quality suffix only</option>
                </select>
              </div>
              <div className="actions" style={{ marginTop: 0 }}>
                <button
                  type="button"
                  disabled={!selectedFqId || Boolean(busy)}
                  onClick={() => void runOp('Trimming FASTQ atomically and importing result…', async () => {
                    const res = await api.seqTrimFastq(
                      projectId,
                      'dataset',
                      selectedFqId,
                      minPhred,
                      minLen,
                      trimMode,
                    );
                    setTrimRes(res);
                    await onChanged?.();
                    setNote(`Trimmed ${res.report.reads_kept}/${res.report.reads_processed} reads and registered new FASTQ dataset.`);
                  })}
                >
                  Trim SE FASTQ
                </button>
              </div>
            </div>
          </div>
        )}
      </section>

      {assembly && (
        <section className="paper" aria-labelledby="se-asm-title">
          <header className="panel-head">
            <div>
              <h2 id="se-asm-title">Assembly continuity &amp; base composition · {assembly.input_name}</h2>
              <small className="mono">SHA-256: {assembly.sha256.slice(0, 16)}… · {fmtBytes(assembly.bytes)}</small>
            </div>
          </header>

          <dl className="readouts">
            <div><dt>Scaffolds</dt><dd className="num">{assembly.scaffold_count.toLocaleString()}</dd></div>
            <div><dt>Assembly size</dt><dd className="num">{assembly.assembly_size.toLocaleString()} bp</dd></div>
            <div><dt>N50 / L50</dt><dd className="num">{assembly.n50.toLocaleString()} bp / {assembly.l50}</dd></div>
            <div><dt>N90 / L90</dt><dd className="num">{assembly.n90.toLocaleString()} bp / {assembly.l90}</dd></div>
            <div><dt>Longest / Mean</dt><dd className="num">{assembly.longest_scaffold.toLocaleString()} / {Math.round(assembly.mean_scaffold_length).toLocaleString()} bp</dd></div>
            <div><dt>Strict GC (A+C+G+T)</dt><dd className="num">{fmtPct(assembly.gc_fraction_canonical)}</dd></div>
            <div><dt>Total-base GC (incl. N)</dt><dd className="num">{fmtPct(assembly.gc_fraction_total_bases)}</dd></div>
            <div><dt>N / ambiguous bases</dt><dd className="num">{(assembly.count_n + assembly.other_ambiguous_count).toLocaleString()}</dd></div>
          </dl>

          <p className="notice" style={{ marginTop: 12 }}>{assembly.gc_formula_note}</p>

          {assembly.curve.length > 0 && (
            <div className="inset" style={{ marginTop: 12 }}>
              <h3>Scaffold cumulative assembly curve ({assembly.curve.length} sampled points)</h3>
              <svg
                viewBox="0 0 680 180"
                role="img"
                aria-label="Cumulative assembly length curve across sorted scaffolds"
                style={{ width: '100%', maxHeight: 190, marginTop: 8, display: 'block' }}
              >
                <rect x="0" y="0" width="680" height="180" rx="6" fill="var(--canvas)" />
                {(() => {
                  const maxX = Math.max(1, assembly.scaffold_count);
                  const maxY = Math.max(1, assembly.assembly_size);
                  const pts = assembly.curve.map((pt) => {
                    const x = 36 + (pt.rank / maxX) * 620;
                    const y = 152 - (pt.cumulative_length / maxY) * 124;
                    return `${x.toFixed(1)},${y.toFixed(1)}`;
                  });
                  return (
                    <>
                      <line x1="36" y1="28" x2="36" y2="152" stroke="var(--border)" strokeWidth="1" />
                      <line x1="36" y1="152" x2="656" y2="152" stroke="var(--border)" strokeWidth="1" />
                      <line x1="36" y1="90" x2="656" y2="90" stroke="var(--border)" strokeDasharray="4 4" strokeWidth="1" />
                      <polyline
                        fill="none"
                        stroke="var(--primary)"
                        strokeWidth="2.5"
                        points={pts.join(' ')}
                      />
                    </>
                  );
                })()}
              </svg>
            </div>
          )}
        </section>
      )}

      {kmers && (
        <section className="paper" aria-labelledby="se-kmer-title">
          <header className="panel-head">
            <div>
              <h2 id="se-kmer-title">Top {kmers.k}-mer frequencies ({kmers.canonical ? 'canonical' : 'forward strand'})</h2>
              <p className="muted">
                Total valid {kmers.k}-mers: {kmers.total_valid_kmers.toLocaleString()} · Distinct: {kmers.distinct_kmers.toLocaleString()}
              </p>
            </div>
          </header>
          <div className="table-region" style={{ marginTop: 10 }}>
            <table>
              <thead>
                <tr>
                  <th>Rank</th>
                  <th>K-mer</th>
                  <th>Count</th>
                  <th>Share</th>
                </tr>
              </thead>
              <tbody>
                {kmers.entries.slice(0, 20).map((e, idx) => (
                  <tr key={e.kmer}>
                    <td className="num">{idx + 1}</td>
                    <td className="mono">{e.kmer}</td>
                    <td className="num">{e.count.toLocaleString()}</td>
                    <td className="num">
                      {kmers.total_valid_kmers > 0
                        ? `${((e.count / kmers.total_valid_kmers) * 100).toFixed(3)}%`
                        : '0.000%'}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}

      {trimRes && (
        <section className="paper" aria-labelledby="se-trim-title">
          <h2 id="se-trim-title">Trimmed FASTQ Summary · {trimRes.report.input_name}</h2>
          <dl className="readouts">
            <div><dt>Reads kept / processed</dt><dd className="num">{trimRes.report.reads_kept} / {trimRes.report.reads_processed}</dd></div>
            <div><dt>Reads removed</dt><dd className="num">{trimRes.report.reads_removed}</dd></div>
            <div><dt>Bases kept / input</dt><dd className="num">{trimRes.report.bases_kept.toLocaleString()} / {trimRes.report.bases_in.toLocaleString()}</dd></div>
            <div><dt>Kept length (mean ± SD)</dt><dd className="num">{trimRes.report.mean_kept_length.toFixed(1)} ± {trimRes.report.stdev_kept_length.toFixed(1)} bp</dd></div>
            <div><dt>Output SHA-256</dt><dd className="mono">{trimRes.report.output_sha256.slice(0, 16)}…</dd></div>
            <div><dt>Dataset ID</dt><dd className="num">{trimRes.imported_dataset_id ?? 'not imported'}</dd></div>
          </dl>
        </section>
      )}

      <section className="paper" aria-labelledby="se-bwa-title">
        <header className="panel-head">
          <div>
            <h2 id="se-bwa-title">BWA-MEM3 Runtime, Index Companions &amp; SAM Oracle</h2>
            <p className="muted">
              Checks <code>.bwt.2bit.64</code>, <code>.pac</code>, <code>.ann</code>, <code>.amb</code>, <code>.0123</code> companion readiness and local WSL2/native tool availability without fabricating alignments.
            </p>
          </div>
        </header>

        {bwaCap && (
          <div className={bwaCap.available ? 'notice' : 'warn'} style={{ marginTop: 10 }}>
            <strong>{bwaCap.available ? `Ready (${bwaCap.runtime})` : 'External binary not detected'}:</strong>{' '}
            {bwaCap.prerequisite_note} {bwaCap.version ? `Version: ${bwaCap.version}.` : ''}
            <small>{bwaCap.memory_budget_note}</small>
          </div>
        )}

        {indexRep && (
          <div className="inset" style={{ marginTop: 12 }}>
            <h3>Index companions · {indexRep.index_ready ? 'READY' : 'INCOMPLETE'} (est. {indexRep.estimated_mem_mb} MB working set)</h3>
            {indexRep.memory_warning && <p className="warn" style={{ marginTop: 8 }}>{indexRep.memory_warning}</p>}
            <ul className="data-list" style={{ marginTop: 8 }}>
              {indexRep.companions.map((c) => (
                <li key={c.suffix}>
                  <span className="mono">{c.suffix}</span>
                  <span>{c.present ? `Present (${fmtBytes(c.bytes)})` : 'Missing'}</span>
                </li>
              ))}
            </ul>
          </div>
        )}

        {bwaCap?.available && activeFasta && selectedFqId > 0 && (
          <div className="actions" style={{ marginTop: 12 }}>
            <select
              aria-label="bwa-mem3 compatibility preset"
              value={preset}
              onChange={(e) => setPreset(e.target.value as AlignmentPreset)}
            >
              <option value="default">Default bwa-mem3</option>
              <option value="fast">--fast (disables compat)</option>
              <option value="compat_bwa_mem2">--compat=bwa-mem2</option>
              <option value="compat_bwa_mem">--compat=bwa-mem</option>
            </select>
            <button
              type="button"
              className="primary"
              disabled={!indexRep?.index_ready || Boolean(busy)}
              onClick={() => void runOp('Running bwa-mem3 mem alignment…', async () => {
                const s = await api.seqRunBwaMem3Align(
                  projectId,
                  activeFasta.sourceKind,
                  activeFasta.sourceId,
                  'dataset',
                  selectedFqId,
                  preset,
                  4,
                );
                setSamSum(s);
              })}
            >
              Run bwa-mem3 align
            </button>
          </div>
        )}

        {samFiles.length > 0 && (
          <div className="actions" style={{ marginTop: 12 }}>
            <select
              aria-label="Select SAM file"
              value={selectedSamId}
              onChange={(e) => setSelectedSamId(Number(e.target.value))}
            >
              {samFiles.map((sf) => (
                <option key={sf.id} value={sf.id}>{sf.name}</option>
              ))}
            </select>
            <button
              type="button"
              disabled={!selectedSamId || Boolean(busy)}
              onClick={() => void runOp('Summarizing SAM flags & MAPQ…', async () => {
                const s = await api.seqSummarizeSam(projectId, 'project_file', selectedSamId);
                setSamSum(s);
              })}
            >
              Inspect SAM stats
            </button>
          </div>
        )}

        {samSum && (
          <dl className="readouts">
            <div><dt>Total SAM records</dt><dd className="num">{samSum.total_records.toLocaleString()}</dd></div>
            <div><dt>Primary mapped</dt><dd className="num">{samSum.primary_mapped.toLocaleString()}</dd></div>
            <div><dt>Proper pairs</dt><dd className="num">{samSum.proper_pair.toLocaleString()}</dd></div>
            <div><dt>Unmapped / Secondary</dt><dd className="num">{samSum.unmapped} / {samSum.secondary}</dd></div>
            <div><dt>MAPQ &gt;= 20</dt><dd className="num">{samSum.mapq_ge_20.toLocaleString()}</dd></div>
            <div><dt>Mean MAPQ</dt><dd className="num">{samSum.mean_mapq.toFixed(1)}</dd></div>
          </dl>
        )}
      </section>
    </div>
  );
}
