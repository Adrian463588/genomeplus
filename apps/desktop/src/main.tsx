import { useCallback, useEffect, useState } from 'react';
import type { FormEvent } from 'react';
import { createRoot } from 'react-dom/client';
import { api, desktop, explain } from './api';
import type { Dataset, Format, Project, Report, Run } from './api';
import { QualityResult } from './quality-result';
import { Assistant } from './assistant';
import { Variants } from './variants';
import './style.css';

const active = (run: Run) => run.state === 'queued' || run.state === 'running';

function App() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [selected, setSelected] = useState<number | null>(null);
  const [tab, setTab] = useState<'qc' | 'variants'>('qc');
  const [editing, setEditing] = useState<'new' | 'rename' | null>(null);
  const [name, setName] = useState('');
  const [busy, setBusy] = useState('');
  const [loading, setLoading] = useState(desktop);
  const [error, setError] = useState('');
  const project = projects.find((item) => item.id === selected);

  const refresh = useCallback(() => {
    setLoading(true);
    setError('');
    api.projects().then((items) => {
      setProjects(items);
      setSelected((current) => current ?? items[0]?.id ?? null);
    }).catch((reason) => setError(explain(reason))).finally(() => setLoading(false));
  }, []);
  useEffect(() => { if (desktop) refresh(); }, [refresh]);

  async function save(event: FormEvent) {
    event.preventDefault();
    setError('');
    setBusy('Saving project…');
    try {
      const item = editing === 'rename' && project
        ? await api.rename(project.id, name)
        : await api.create(name);
      setProjects((items) => [item, ...items.filter((entry) => entry.id !== item.id)]);
      setSelected(item.id);
      setEditing(null);
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  return (
    <div className="workspace">
      <a className="skip" href="#main">Skip to workspace</a>
      <aside className="rail" aria-label="Project navigation">
        <header className="brand"><span className="brand-mark" aria-hidden="true">✳</span><div>
          <strong>GenomePlus</strong><small>Local research workspace</small>
        </div></header>
        <div className="rail-heading"><h2>Projects</h2>{desktop && <button className="compact" type="button"
          onClick={() => { setName(''); setEditing('new'); }} aria-label="New project">+</button>}</div>
        {projects.length > 0 && <nav aria-label="Projects">{projects.map((item) => (
          <button type="button" key={item.id} className="project-link" aria-current={selected === item.id ? 'page' : undefined}
            onClick={() => { setSelected(item.id); setEditing(null); setError(''); }}>{item.name}</button>
        ))}</nav>}
        {desktop && !loading && !projects.length && <p className="muted">Your projects will appear here.</p>}
        <p className="research">Research use only</p>
      </aside>
      <main id="main" tabIndex={-1}>
        <header className="page-head">
          <div>{project && <p className="project-name">{project.name}</p>}
            <h1>{tab === 'qc' ? 'Quality control' : 'Variants'}</h1><p className="muted">
              {tab === 'qc' ? 'Inspect sequencing reads and keep a record of each analysis.' : 'Inspect a local indexed VCF by genomic region.'}
            </p></div>
          {project && <button type="button" onClick={() => { setName(project.name); setEditing('rename'); }}>Rename project</button>}
        </header>
        {error && <div className="notice alert" role="alert">{error}
          {!project && !editing && <button type="button" onClick={refresh}>Retry</button>}</div>}
        {!desktop && <section className="paper empty"><h2>Open GenomePlus for Windows</h2>
          <p>Project storage and file selection are available in the desktop application.</p></section>}
        {desktop && loading && <p role="status">Opening workspace…</p>}
        {desktop && !loading && editing && <form className="paper editor" onSubmit={save}>
          <h2>{editing === 'new' ? 'Create project' : 'Rename project'}</h2>
          <label htmlFor="project-name">Project name</label>
          <input id="project-name" autoFocus maxLength={100} required value={name}
            aria-describedby={error ? 'project-error' : undefined} aria-invalid={Boolean(error)}
            onChange={(event) => setName(event.target.value)} />
          {error && <p id="project-error" className="muted">{error}</p>}
          <div className="actions"><button type="submit" className="primary" disabled={Boolean(busy)}>{busy || 'Save project'}</button>
            <button type="button" disabled={Boolean(busy)} onClick={() => { setEditing(null); setError(''); }}>Cancel</button></div>
        </form>}
        {desktop && !loading && !project && !editing && !error && <section className="paper empty">
          <h2>Create your first project</h2>
          <p>Keep FASTQ files, quality results, and exports together in a local project.</p>
          <button type="button" className="primary" onClick={() => { setName(''); setEditing('new'); }}>Create project</button>
        </section>}
        {project && <nav className="view-nav" aria-label="Project views">
          <button type="button" aria-current={tab === 'qc' ? 'page' : undefined} onClick={() => setTab('qc')}>Quality control</button>
          <button type="button" aria-current={tab === 'variants' ? 'page' : undefined} onClick={() => setTab('variants')}>Variants</button>
        </nav>}
        {project && (tab === 'qc' ? <Assay key={project.id} projectId={project.id} /> :
          <Variants key={project.id} projectId={project.id} />)}
      </main>
    </div>
  );
}

function Assay({ projectId }: { projectId: number }) {
  const [datasets, setDatasets] = useState<Dataset[]>([]);
  const [runs, setRuns] = useState<Run[]>([]);
  const [view, setView] = useState<number | null>(null);
  const [report, setReport] = useState<Report | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState('');
  const [loading, setLoading] = useState(true);
  const [reportLoading, setReportLoading] = useState(false);
  const [format, setFormat] = useState<Format>('json');
  const [note, setNote] = useState('');
  const hasActive = runs.some(active);

  const load = useCallback(async () => {
    setLoading(true);
    setError('');
    try {
      const [files, jobs] = await Promise.all([api.datasets(projectId), api.runs(projectId)]);
      setDatasets(files);
      setRuns(jobs);
      setView((current) => current ?? jobs.find((run) => run.state === 'completed')?.id ?? null);
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setLoading(false);
    }
  }, [projectId]);
  useEffect(() => { void load(); }, [load]);

  useEffect(() => {
    if (!hasActive) return;
    let current = true;
    let polling = false;
    const timer = window.setInterval(async () => {
      if (polling) return;
      polling = true;
      try {
        const jobs = await api.runs(projectId);
        if (current) setRuns(jobs);
      } catch (reason) {
        if (current) setError(explain(reason));
      } finally { polling = false; }
    }, 400);
    return () => { current = false; window.clearInterval(timer); };
  }, [projectId, hasActive]);

  const completed = runs.find((run) => run.id === view && run.state === 'completed')?.id;
  useEffect(() => {
    if (!completed) return;
    let current = true;
    setReport(null);
    setReportLoading(true);
    api.report(projectId, completed).then((value) => { if (current) setReport(value); })
      .catch((reason) => { if (current) setError(explain(reason)); })
      .finally(() => { if (current) setReportLoading(false); });
    return () => { current = false; };
  }, [projectId, completed]);

  async function action(label: string, run: () => Promise<void>) {
    setBusy(label);
    setError('');
    setNote('');
    try {
      await run();
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  return (
    <>
      {error && <div className="notice alert" role="alert">{error} <button type="button" onClick={() => void load()}>Refresh</button></div>}
      {(busy || hasActive) && <p className="notice" role="status">{busy || 'Processing FASTQ records…'}</p>}
      {note && <p className="notice" role="status">{note}</p>}
      <section className="paper" aria-labelledby="dataset-heading" aria-busy={loading}>
        <header className="panel-head"><div><h2 id="dataset-heading">FASTQ datasets</h2>
          <p className="muted">Four-line FASTQ · plain or gzip · Phred+33</p></div>
          <button className="primary" type="button" disabled={Boolean(busy) || loading} onClick={() => void action('Checking the selected file…', async () => {
            const file = await api.import(projectId);
            if (file) { setDatasets((items) => [file, ...items]); setNote('Dataset imported. Ready for quality control.'); }
          })}>Import FASTQ</button>
        </header>
        {loading ? <p role="status">Loading datasets…</p> : datasets.length === 0 ?
          <p className="inset">Choose a sequence file to start your first analysis.</p> :
          <ul className="data-list">{datasets.map((file) => <li key={file.id}>
            <div><strong>{file.name}</strong><small>{file.bytes.toLocaleString()} bytes</small></div>
            <button type="button" disabled={Boolean(busy) || hasActive} onClick={() => void action('Starting quality control…', async () => {
              const job = await api.start(projectId, file.id);
              setRuns((items) => [job, ...items]);
              setView(job.id);
            })}>Run QC</button>
          </li>)}</ul>}
      </section>
      {runs.length > 0 && <section className="paper" aria-labelledby="runs-heading">
        <header className="panel-head"><h2 id="runs-heading">Analysis history</h2></header>
        <ul className="data-list">{runs.map((run) => <li key={run.id}>
          <div><strong>{datasets.find((file) => file.id === run.artifact_id)?.name ?? 'FASTQ sample'}</strong>
            <small>Run {run.id} · {run.state}{run.error ? ' · ' + run.error : ''}</small></div>
          {active(run) && <button type="button" disabled={Boolean(busy)} onClick={() => void action('Cancelling run…', async () => {
            await api.cancel(projectId, run.id);
          })}>Cancel run</button>}
          {run.state === 'completed' && <button type="button" aria-pressed={view === run.id} onClick={() => setView(run.id)}>View result</button>}
        </li>)}</ul>
      </section>}
      {completed && reportLoading && <p role="status">Loading report…</p>}
      {completed && report?.run_id === completed && <><QualityResult report={report}>
        <label htmlFor="format">Export format</label><select id="format" value={format} onChange={(event) => setFormat(event.target.value as Format)}>
          <option value="json">JSON</option><option value="csv">CSV</option><option value="html">HTML</option>
        </select>
        <button type="button" disabled={Boolean(busy)} onClick={() => void action('Preparing report…', async () => {
          if (await api.export(projectId, completed, format)) setNote('Report saved.');
        })}>Export report</button>
      </QualityResult><Assistant key={completed} projectId={projectId} runId={completed} /></>}
    </>
  );
}

createRoot(document.getElementById('root')!).render(<App />);
