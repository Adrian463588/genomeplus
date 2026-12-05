import { useState } from 'react';
import type { FormEvent } from 'react';
import { api, explain } from './api';
import type { ProjectFile, Reference, Sample } from './api';

const FILE_KINDS: { value: string; label: string; supportsIndex: boolean; indexLabel?: string }[] = [
  { value: 'vcf', label: 'Variant calls (VCF / BGZF VCF)', supportsIndex: true, indexLabel: 'Include .tbi Tabix index' },
  { value: 'bam', label: 'Aligned reads (BAM)', supportsIndex: true, indexLabel: 'Include .bai BAM index' },
  { value: 'bed', label: 'Genomic intervals (BED)', supportsIndex: false },
  { value: 'sam', label: 'Textual alignments (SAM)', supportsIndex: false },
  { value: 'fasta', label: 'Sequence file (FASTA)', supportsIndex: true, indexLabel: 'Include .fai FASTA index' },
  { value: 'clinvar_vcf', label: 'ClinVar snapshot (GRCh38 VCF)', supportsIndex: true, indexLabel: 'Include .tbi index' },
  { value: 'counts_tsv', label: 'RNA-seq count matrix (TSV)', supportsIndex: false },
  { value: 'sample_sheet_csv', label: 'RNA-seq sample sheet (CSV)', supportsIndex: false },
  { value: 'prediction_tsv', label: 'Predictive scores (TSV)', supportsIndex: false },
  { value: 'single_cell_csv', label: 'Single-cell counts (CSV/TSV)', supportsIndex: false },
  { value: 'single_cell_mtx', label: 'Single-cell MatrixMarket (.mtx / .mtx.gz)', supportsIndex: false },
  { value: 'h5ad', label: 'Single-cell AnnData (.h5ad)', supportsIndex: false },
  { value: 'newick', label: 'Phylogenetic tree (Newick / .treefile)', supportsIndex: false },
  { value: 'phyloxml', label: 'Phylogenetic tree (PhyloXML)', supportsIndex: false },
  { value: 'hmmer_tblout', label: 'HMMER table hits (--tblout)', supportsIndex: false },
  { value: 'network_csv', label: 'Evidence network edges (CSV/TSV)', supportsIndex: false },
  { value: 'regulatory_tsv', label: 'Regulatory split table (TSV/CSV)', supportsIndex: false },
  { value: 'gfa', label: 'Pangenome graph (GFA v1.0)', supportsIndex: false },
];

type Props = {
  projectId: number;
  samples: Sample[];
  references: Reference[];
  files: ProjectFile[];
  onChanged: () => Promise<void>;
};

export function SamplesAndFiles({ projectId, samples, references, files, onChanged }: Props) {
  const [label, setLabel] = useState('');
  const [organism, setOrganism] = useState('Homo sapiens');
  const [notes, setNotes] = useState('');
  const [editingSample, setEditingSample] = useState<Sample | null>(null);
  const [confirmDeleteSample, setConfirmDeleteSample] = useState<number | null>(null);

  const [assembly, setAssembly] = useState('GRCh38');
  const [accession, setAccession] = useState('');
  const [refWithIndex, setRefWithIndex] = useState(true);

  const [fileKind, setFileKind] = useState('vcf');
  const [fileSampleId, setFileSampleId] = useState<string>('');
  const [fileRefId, setFileRefId] = useState<string>('');
  const [fileWithIndex, setFileWithIndex] = useState(true);
  const [search, setSearch] = useState('');
  const [selectedFile, setSelectedFile] = useState<ProjectFile | null>(null);

  const [busy, setBusy] = useState('');
  const [error, setError] = useState('');
  const [note, setNote] = useState('');

  const kindMeta = FILE_KINDS.find((k) => k.value === fileKind) ?? FILE_KINDS[0];

  async function saveSample(event: FormEvent) {
    event.preventDefault();
    setError('');
    setNote('');
    setBusy('Saving sample…');
    try {
      if (editingSample) {
        await api.renameSample(projectId, editingSample.id, label, organism, notes);
        setNote('Sample updated.');
      } else {
        await api.createSample(projectId, label, organism, notes);
        setNote('Sample added.');
      }
      setLabel('');
      setNotes('');
      setEditingSample(null);
      await onChanged();
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  async function removeSample(sampleId: number) {
    setError('');
    setBusy('Removing sample…');
    try {
      await api.deleteSample(projectId, sampleId);
      setConfirmDeleteSample(null);
      setNote('Sample removed.');
      await onChanged();
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  async function addReference(event: FormEvent) {
    event.preventDefault();
    setError('');
    setNote('');
    setBusy('Checking reference FASTA…');
    try {
      const saved = await api.registerReference(projectId, assembly, accession, refWithIndex);
      if (saved) {
        setAccession('');
        setNote(`Registered reference ${saved.assembly}.`);
        await onChanged();
      }
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  async function addFile() {
    setError('');
    setNote('');
    setBusy('Validating selected file…');
    try {
      const saved = await api.importGenomicFile(
        projectId,
        fileKind,
        fileSampleId ? Number(fileSampleId) : null,
        fileRefId ? Number(fileRefId) : null,
        kindMeta.supportsIndex && fileWithIndex,
      );
      if (saved) {
        setSelectedFile(saved);
        setNote(`Registered ${saved.name}.`);
        await onChanged();
      }
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  const filteredFiles = files.filter((f) => {
    const q = search.trim().toLowerCase();
    return !q || f.name.toLowerCase().includes(q) || f.kind.toLowerCase().includes(q);
  });

  return (
    <div style={{ display: 'grid', gap: 16 }}>
      {error && <p className="notice alert" role="alert">{error}</p>}
      {busy && <p className="notice" role="status">{busy}</p>}
      {note && <p className="notice" role="status">{note}</p>}

      <section className="paper" aria-labelledby="samples-heading">
        <header className="panel-head">
          <div>
            <h2 id="samples-heading">Biological samples</h2>
            <p className="muted">Track sample identifiers, organism, and experimental notes.</p>
          </div>
        </header>
        <form className="form-grid" style={{ marginTop: 12 }} onSubmit={saveSample}>
          <div className="field">
            <label htmlFor="sample-label">Sample label</label>
            <input id="sample-label" required maxLength={80} value={label} onChange={(e) => setLabel(e.target.value)} placeholder="e.g. HG002_chr20" />
          </div>
          <div className="field">
            <label htmlFor="sample-org">Organism</label>
            <input id="sample-org" maxLength={100} value={organism} onChange={(e) => setOrganism(e.target.value)} />
          </div>
          <div className="field">
            <label htmlFor="sample-notes">Notes</label>
            <input id="sample-notes" maxLength={400} value={notes} onChange={(e) => setNotes(e.target.value)} placeholder="Optional assay details" />
          </div>
          <div className="actions" style={{ marginTop: 0 }}>
            <button type="submit" className="primary" disabled={Boolean(busy)}>{editingSample ? 'Update sample' : 'Add sample'}</button>
            {editingSample && (
              <button type="button" onClick={() => { setEditingSample(null); setLabel(''); setNotes(''); }}>Cancel</button>
            )}
          </div>
        </form>
        {samples.length === 0 ? (
          <p className="inset">No samples recorded yet.</p>
        ) : (
          <ul className="data-list">
            {samples.map((s) => (
              <li key={s.id}>
                <div>
                  <strong>{s.label}</strong>
                  <small>{s.organism || 'Organism not specified'}{s.notes ? ` · ${s.notes}` : ''}</small>
                </div>
                <div className="actions" style={{ marginTop: 0 }}>
                  <button type="button" onClick={() => { setEditingSample(s); setLabel(s.label); setOrganism(s.organism); setNotes(s.notes); }}>Edit</button>
                  {confirmDeleteSample === s.id ? (
                    <>
                      <button type="button" className="danger" onClick={() => void removeSample(s.id)}>Confirm delete</button>
                      <button type="button" onClick={() => setConfirmDeleteSample(null)}>Keep</button>
                    </>
                  ) : (
                    <button type="button" onClick={() => setConfirmDeleteSample(s.id)}>Delete sample</button>
                  )}
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="paper" aria-labelledby="refs-heading">
        <header className="panel-head">
          <div>
            <h2 id="refs-heading">Reference genomes</h2>
            <p className="muted">Register local FASTA + .fai references to check assembly and allele compatibility.</p>
          </div>
        </header>
        <form className="form-grid" style={{ marginTop: 12 }} onSubmit={addReference}>
          <div className="field">
            <label htmlFor="ref-assembly">Assembly</label>
            <input id="ref-assembly" required maxLength={60} value={assembly} onChange={(e) => setAssembly(e.target.value)} placeholder="GRCh38" />
          </div>
          <div className="field">
            <label htmlFor="ref-accession">Accession (optional)</label>
            <input id="ref-accession" maxLength={80} value={accession} onChange={(e) => setAccession(e.target.value)} placeholder="GCA_000001405.15" />
          </div>
          <label className="filter">
            <input type="checkbox" checked={refWithIndex} onChange={(e) => setRefWithIndex(e.target.checked)} />
            Pair with .fai index
          </label>
          <div>
            <button type="submit" disabled={Boolean(busy)}>Choose reference FASTA</button>
          </div>
        </form>
        {references.length > 0 && (
          <ul className="data-list">
            {references.map((r) => (
              <li key={r.id}>
                <div>
                  <strong>{r.assembly} · {r.name}</strong>
                  <small className="hash">{r.sha256.slice(0, 16)}… · {(r.bytes / 1024).toFixed(1)} KB</small>
                </div>
                <span className="badge ok">{r.index_path ? 'FAI paired' : 'FASTA only'}</span>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="paper split-pane" aria-labelledby="files-heading">
        <div>
          <header className="panel-head">
            <div>
              <h2 id="files-heading">Genomic &amp; tabular files</h2>
              <p className="muted">Validated read-only file references (raw datasets stay outside the database).</p>
            </div>
          </header>
          <div className="form-grid" style={{ marginTop: 12 }}>
            <div className="field">
              <label htmlFor="file-kind">File format</label>
              <select id="file-kind" value={fileKind} onChange={(e) => setFileKind(e.target.value)}>
                {FILE_KINDS.map((k) => <option key={k.value} value={k.value}>{k.label}</option>)}
              </select>
            </div>
            <div className="field">
              <label htmlFor="file-sample">Sample (optional)</label>
              <select id="file-sample" value={fileSampleId} onChange={(e) => setFileSampleId(e.target.value)}>
                <option value="">Unassigned</option>
                {samples.map((s) => <option key={s.id} value={s.id}>{s.label}</option>)}
              </select>
            </div>
            <div className="field">
              <label htmlFor="file-ref">Reference check (optional)</label>
              <select id="file-ref" value={fileRefId} onChange={(e) => setFileRefId(e.target.value)}>
                <option value="">None</option>
                {references.map((r) => <option key={r.id} value={r.id}>{r.assembly} ({r.name})</option>)}
              </select>
            </div>
            {kindMeta.supportsIndex && (
              <label className="filter">
                <input type="checkbox" checked={fileWithIndex} onChange={(e) => setFileWithIndex(e.target.checked)} />
                {kindMeta.indexLabel}
              </label>
            )}
            <div>
              <button type="button" className="primary" disabled={Boolean(busy)} onClick={() => void addFile()}>Choose file</button>
            </div>
          </div>

          <div className="field" style={{ marginTop: 14, maxWidth: 320 }}>
            <label htmlFor="file-search">Search registered files</label>
            <input id="file-search" value={search} onChange={(e) => setSearch(e.target.value)} placeholder="Filter by filename or format" />
          </div>

          {filteredFiles.length === 0 ? (
            <p className="inset">No registered files match your filter.</p>
          ) : (
            <div className="table-region" style={{ marginTop: 10 }}>
              <table>
                <thead>
                  <tr>
                    <th scope="col">Name</th>
                    <th scope="col">Format</th>
                    <th scope="col">Assembly</th>
                    <th scope="col">Size</th>
                    <th scope="col">Action</th>
                  </tr>
                </thead>
                <tbody>
                  {filteredFiles.map((f) => (
                    <tr key={f.id}>
                      <th scope="row">{f.name}</th>
                      <td><span className="badge info">{f.kind}</span></td>
                      <td>{f.assembly_declared ?? '—'}</td>
                      <td className="num">{f.bytes.toLocaleString()} B</td>
                      <td><button type="button" onClick={() => setSelectedFile(f)}>Inspect</button></td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>

        <aside className="paper-subtle" aria-label="Selected file details">
          <h3>File details</h3>
          {!selectedFile ? (
            <p className="muted" style={{ marginTop: 8 }}>Select a registered file to view its SHA-256 checksum, index status, and parsed metadata.</p>
          ) : (
            <dl className="provenance" style={{ marginTop: 10 }}>
              <dt>Name</dt><dd>{selectedFile.name}</dd>
              <dt>Format</dt><dd>{selectedFile.kind}</dd>
              <dt>Size</dt><dd className="num">{selectedFile.bytes.toLocaleString()} bytes</dd>
              <dt>Index</dt><dd>{selectedFile.index_path ? 'Paired' : 'None'}</dd>
              <dt>Assembly</dt><dd>{selectedFile.assembly_declared ?? 'Not declared'}</dd>
              <dt>SHA-256</dt><dd className="hash">{selectedFile.sha256}</dd>
              <dt>Metadata</dt><dd className="mono">{selectedFile.metadata_json}</dd>
            </dl>
          )}
        </aside>
      </section>
    </div>
  );
}
