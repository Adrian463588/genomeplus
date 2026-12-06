import { lazy, Suspense, useCallback, useEffect, useState } from 'react';
import type { FormEvent } from 'react';
import { createRoot } from 'react-dom/client';
import { api, desktop, explain } from './api';
import type { Dataset, Format, Project, ProjectFile, Reference, Report, Run, Sample, WorkflowRun } from './api';
import { Overview } from './overview';
import { SamplesAndFiles } from './samples';
import { QualityResult } from './quality-result';
import { GenomeBrowser } from './browser';
import { Variants } from './variants';
import { Expression } from './expression';
import { Workflows } from './workflows';
import { Reports } from './reports';
import { AdvancedGenetics } from './advanced';
import { Assistant } from './assistant';
import { Settings } from './settings';
import './style.css';

const PrecisionBreeding = lazy(async () => {
  const { PrecisionBreeding } = await import('./breeding');
  return { default: PrecisionBreeding };
});

const DatasetHub = lazy(async () => {
  const { DatasetHub } = await import('./dataset-hub');
  return { default: DatasetHub };
});

const SequenceEngine = lazy(async () => {
  const { SequenceEngine } = await import('./seq-engine');
  return { default: SequenceEngine };
});

const CohortExplorer = lazy(async () => {
  const { CohortExplorer } = await import('./cohort-explorer');
  return { default: CohortExplorer };
});

const ComparativeGenomics = lazy(async () => {
  const { ComparativeGenomics } = await import('./comparative');
  return { default: ComparativeGenomics };
});

const EvoNetworks = lazy(async () => {
  const { EvoNetworks } = await import('./evo-networks');
  return { default: EvoNetworks };
});

const ScientificAi = lazy(async () => {
  const { ScientificAi } = await import('./sci-ai');
  return { default: ScientificAi };
});

export type Tab =
  | 'overview'
  | 'samples'
  | 'dataset_hub'
  | 'qc'
  | 'seq_engine'
  | 'browser'
  | 'variants'
  | 'expression'
  | 'advanced'
  | 'breeding'
  | 'cohort'
  | 'comparative'
  | 'evo_networks'
  | 'sci_ai'
  | 'workflows'
  | 'reports'
  | 'assistant'
  | 'settings';

const active = (run: Run) => run.state === 'queued' || run.state === 'running';

type NavGroupId = 'Data' | 'Analyze' | 'Research' | 'Workflows';

const WORKSPACE_TABS: { id: Tab; label: string; group: NavGroupId }[] = [
  { id: 'overview', label: 'Overview', group: 'Data' },
  { id: 'samples', label: 'Samples & files', group: 'Data' },
  { id: 'dataset_hub', label: 'Dataset Hub', group: 'Data' },
  { id: 'qc', label: 'Quality control', group: 'Analyze' },
  { id: 'seq_engine', label: 'Sequence engine', group: 'Analyze' },
  { id: 'browser', label: 'Genome browser', group: 'Analyze' },
  { id: 'variants', label: 'Variants', group: 'Analyze' },
  { id: 'expression', label: 'Gene expression', group: 'Research' },
  { id: 'advanced', label: 'Advanced genetics', group: 'Research' },
  { id: 'breeding', label: 'Precision breeding', group: 'Research' },
  { id: 'cohort', label: 'Cohort explorer', group: 'Research' },
  { id: 'comparative', label: 'Comparative genomics', group: 'Research' },
  { id: 'evo_networks', label: 'Evolution & networks', group: 'Research' },
  { id: 'sci_ai', label: 'Scientific AI', group: 'Research' },
  { id: 'workflows', label: 'Workflows', group: 'Workflows' },
  { id: 'reports', label: 'Reports', group: 'Workflows' },
];

const NAV_GROUPS: NavGroupId[] = ['Data', 'Analyze', 'Research', 'Workflows'];

const ALL_TABS: { id: Tab; label: string; group: string }[] = [
  ...WORKSPACE_TABS,
  { id: 'assistant', label: 'Research assistant', group: 'Assistant' },
  { id: 'settings', label: 'Settings', group: 'Settings' },
];

function NavIcon({ tab }: { tab: Tab }) {
  const props = { className: 'nav-icon', viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', strokeWidth: 1.8, strokeLinecap: 'round' as const, strokeLinejoin: 'round' as const, 'aria-hidden': true as const };
  switch (tab) {
    case 'overview':
      return <svg {...props}><rect x="3" y="3" width="7" height="7" rx="1.5" /><rect x="14" y="3" width="7" height="7" rx="1.5" /><rect x="3" y="14" width="7" height="7" rx="1.5" /><rect x="14" y="14" width="7" height="7" rx="1.5" /></svg>;
    case 'samples':
      return <svg {...props}><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" /><path d="M14 2v6h6" /></svg>;
    case 'dataset_hub':
      return <svg {...props}><ellipse cx="12" cy="5" rx="8" ry="3" /><path d="M4 5v14c0 1.7 3.6 3 8 3s8-1.3 8-3V5" /><path d="M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3" /></svg>;
    case 'qc':
      return <svg {...props}><path d="M3 3v18h18" /><path d="M7 15l4-5 4 3 5-7" /></svg>;
    case 'seq_engine':
      return <svg {...props}><rect x="3" y="5" width="18" height="4" rx="1" /><rect x="3" y="15" width="12" height="4" rx="1" /><line x1="7" y1="9" x2="7" y2="15" /></svg>;
    case 'browser':
      return <svg {...props}><line x1="3" y1="6" x2="21" y2="6" /><rect x="5" y="10" width="9" height="4" rx="1" /><rect x="10" y="16" width="9" height="4" rx="1" /></svg>;
    case 'variants':
      return <svg {...props}><circle cx="7" cy="8" r="2.5" /><line x1="7" y1="10.5" x2="7" y2="20" /><circle cx="15" cy="12" r="2.5" /><line x1="15" y1="14.5" x2="15" y2="20" /><line x1="3" y1="20" x2="21" y2="20" /></svg>;
    case 'expression':
      return <svg {...props}><rect x="4" y="4" width="4" height="4" rx="1" /><rect x="10" y="4" width="4" height="4" rx="1" /><rect x="16" y="4" width="4" height="4" rx="1" /><rect x="4" y="10" width="4" height="4" rx="1" /><rect x="10" y="10" width="4" height="4" rx="1" /><rect x="16" y="10" width="4" height="4" rx="1" /></svg>;
    case 'advanced':
      return <svg {...props}><circle cx="6" cy="12" r="2.5" /><circle cx="18" cy="6" r="2.5" /><circle cx="18" cy="18" r="2.5" /><line x1="8.3" y1="11" x2="15.7" y2="7" /><line x1="8.3" y1="13" x2="15.7" y2="17" /></svg>;
    case 'breeding':
      return <svg {...props}><path d="M12 20V8" /><path d="M12 14c-4 0-6-3-6-6 3 0 6 2 6 6z" /><path d="M12 11c4 0 6-3 6-6-3 0-6 2-6 6z" /></svg>;
    case 'cohort':
      return <svg {...props}><circle cx="8" cy="8" r="2.5" /><circle cx="16" cy="8" r="2.5" /><circle cx="12" cy="17" r="2.5" /><line x1="9.5" y1="10" x2="11.5" y2="14.5" /><line x1="14.5" y1="10" x2="12.5" y2="14.5" /></svg>;
    case 'comparative':
      return <svg {...props}><path d="M5 6h5v12H5z" /><path d="M14 6h5v12h-5z" /><line x1="10" y1="9" x2="14" y2="9" /><line x1="10" y1="15" x2="14" y2="15" /></svg>;
    case 'evo_networks':
      return <svg {...props}><circle cx="6" cy="12" r="2" /><circle cx="18" cy="6" r="2" /><circle cx="18" cy="18" r="2" /><path d="M8 12h4l4-6M12 12l4 6" /></svg>;
    case 'sci_ai':
      return <svg {...props}><path d="M12 3v4M5.6 5.6l2.8 2.8M3 12h4M18.4 5.6l-2.8 2.8M21 12h-4" /><circle cx="12" cy="14" r="4" /></svg>;
    case 'workflows':
      return <svg {...props}><polygon points="6 4 20 12 6 20 6 4" /></svg>;
    case 'reports':
      return <svg {...props}><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" /><line x1="8" y1="13" x2="16" y2="13" /><line x1="8" y1="17" x2="13" y2="17" /></svg>;
    case 'assistant':
      return <svg {...props}><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" /></svg>;
    case 'settings':
      return <svg {...props}><circle cx="12" cy="12" r="3" /><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1-1.5 1.7 1.7 0 0 0-1.9.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.9 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1 1.7 1.7 0 0 0-.3-1.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.9.3h.1a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.9v.1a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z" /></svg>;
  }
}

function App() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [selected, setSelected] = useState<number | null>(null);
  const [tab, setTab] = useState<Tab>('overview');
  const [railCollapsed, setRailCollapsed] = useState(false);
  const [switcherOpen, setSwitcherOpen] = useState(false);
  const [switcherQuery, setSwitcherQuery] = useState('');
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [paletteQuery, setPaletteQuery] = useState('');
  const [trackPickerOpen, setTrackPickerOpen] = useState(false);

  const [editing, setEditing] = useState<'new' | 'rename' | null>(null);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [name, setName] = useState('');
  const [busy, setBusy] = useState('');
  const [loading, setLoading] = useState(desktop);
  const [error, setError] = useState('');
  const [theme, setTheme] = useState<'system' | 'light' | 'dark'>(() => {
    const saved = window.localStorage.getItem('genomeplus.theme');
    return saved === 'light' || saved === 'dark' ? saved : 'system';
  });

  useEffect(() => {
    if (theme === 'system') {
      document.documentElement.removeAttribute('data-theme');
    } else {
      document.documentElement.setAttribute('data-theme', theme);
    }
    window.localStorage.setItem('genomeplus.theme', theme);
  }, [theme]);

  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setPaletteOpen((open) => !open);
        setPaletteQuery('');
      } else if (e.key === 'Escape') {
        setPaletteOpen(false);
        setSwitcherOpen(false);
      }
    }
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  const project = projects.find((item) => item.id === selected);

  const refresh = useCallback(() => {
    setLoading(true);
    setError('');
    api.projects().then((items) => {
      setProjects(items);
      setSelected((current) => (current && items.some((p) => p.id === current) ? current : items[0]?.id ?? null));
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
      setSwitcherOpen(false);
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  async function removeProject() {
    if (!project) return;
    setError('');
    setBusy('Deleting project…');
    try {
      await api.deleteProject(project.id);
      const remaining = projects.filter((p) => p.id !== project.id);
      setProjects(remaining);
      setSelected(remaining[0]?.id ?? null);
      setConfirmDelete(false);
      setSwitcherOpen(false);
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  async function loadDemo() {
    setError('');
    setBusy('Loading offline demo project…');
    setSwitcherOpen(false);
    try {
      const demo = await api.provisionDemo();
      setProjects((items) => [demo, ...items.filter((entry) => entry.id !== demo.id)]);
      setSelected(demo.id);
      setTab('overview');
    } catch (reason) {
      setError(explain(reason));
    } finally {
      setBusy('');
    }
  }

  const meta = ALL_TABS.find((t) => t.id === tab) ?? ALL_TABS[0];
  const filteredProjects = projects.filter((p) =>
    p.name.toLowerCase().includes(switcherQuery.trim().toLowerCase()),
  );
  const filteredCommands = ALL_TABS.filter((item) =>
    item.label.toLowerCase().includes(paletteQuery.trim().toLowerCase()),
  );

  function selectTab(next: Tab) {
    setTab(next);
    setTrackPickerOpen(false);
    setSwitcherOpen(false);
  }

  return (
    <div className={railCollapsed ? 'workspace rail-collapsed' : 'workspace'}>
      <a className="skip" href="#main">Skip to workspace</a>

      <aside className="rail" aria-label="Workspace navigation">
        <div className="brand-row">
          <span className="brand-title">GenomePlus</span>
        </div>

        <div className="project-switcher-wrap">
          <button
            type="button"
            className="project-switcher-btn"
            aria-expanded={switcherOpen}
            aria-haspopup="dialog"
            disabled={!desktop}
            onClick={() => { setSwitcherOpen((open) => !open); setConfirmDelete(false); }}
          >
            <span>
              <span className="project-switcher-label">Current project</span>
              <span className="project-switcher-name">
                {project ? project.name : desktop ? 'No project open' : 'Windows desktop'}
              </span>
            </span>
            <span aria-hidden="true">▾</span>
          </button>

          {desktop && switcherOpen && (
            <div className="project-popover" role="dialog" aria-label="Switch or manage projects">
              <input
                type="search"
                aria-label="Filter projects"
                placeholder="Search projects…"
                value={switcherQuery}
                onChange={(e) => setSwitcherQuery(e.target.value)}
              />
              {filteredProjects.length > 0 && (
                <div className="project-popover-list">
                  {filteredProjects.map((item) => (
                    <button
                      type="button"
                      key={item.id}
                      className="project-popover-item"
                      aria-current={selected === item.id ? 'page' : undefined}
                      onClick={() => {
                        setSelected(item.id);
                        setEditing(null);
                        setConfirmDelete(false);
                        setSwitcherOpen(false);
                        setError('');
                      }}
                    >
                      <span>{item.name}</span>
                    </button>
                  ))}
                </div>
              )}
              <div className="actions" style={{ marginTop: 2 }}>
                <button
                  type="button"
                  className="primary"
                  onClick={() => { setName(''); setEditing('new'); setSwitcherOpen(false); setConfirmDelete(false); }}
                >
                  New project
                </button>
                <button type="button" onClick={() => void loadDemo()} disabled={Boolean(busy)}>
                  Offline demo
                </button>
              </div>
              {project && (
                <div className="actions" style={{ marginTop: 0 }}>
                  <button
                    type="button"
                    onClick={() => { setName(project.name); setEditing('rename'); setSwitcherOpen(false); setConfirmDelete(false); }}
                  >
                    Rename
                  </button>
                  {confirmDelete ? (
                    <>
                      <button type="button" className="danger" onClick={() => void removeProject()} disabled={Boolean(busy)}>
                        Confirm delete
                      </button>
                      <button type="button" onClick={() => setConfirmDelete(false)}>Keep</button>
                    </>
                  ) : (
                    <button type="button" onClick={() => setConfirmDelete(true)}>Delete</button>
                  )}
                </div>
              )}
            </div>
          )}
        </div>

        <nav className="nav-groups" aria-label="Analysis screens">
          {NAV_GROUPS.map((group) => (
            <details key={group} open className="nav-group">
              <summary className="nav-group-summary">{group}</summary>
              <div className="nav-list">
                {WORKSPACE_TABS.filter((item) => item.group === group).map((item) => (
                  <button
                    key={item.id}
                    type="button"
                    className="nav-item"
                    aria-current={tab === item.id ? 'page' : undefined}
                    onClick={() => selectTab(item.id)}
                  >
                    <NavIcon tab={item.id} />
                    <span>{item.label}</span>
                  </button>
                ))}
              </div>
            </details>
          ))}
        </nav>

        <div className="rail-utilities">
          <button
            type="button"
            className="nav-item"
            aria-current={tab === 'assistant' ? 'page' : undefined}
            onClick={() => selectTab('assistant')}
          >
            <NavIcon tab="assistant" />
            <span>Research assistant</span>
          </button>
          <button
            type="button"
            className="nav-item"
            aria-current={tab === 'settings' ? 'page' : undefined}
            onClick={() => selectTab('settings')}
          >
            <NavIcon tab="settings" />
            <span>Settings</span>
          </button>
          <div className="local-status">
            <span className="status-dot" aria-hidden="true" />
            <span>Local workspace</span>
          </div>
        </div>
      </aside>

      <main id="main" tabIndex={-1}>
        <header className="page-head">
          <div className="page-head-left">
            <div className="breadcrumb">
              <span>{meta.group}</span>
              <span aria-hidden="true">/</span>
              <span>{meta.label}</span>
            </div>
            <h1>{meta.label}</h1>
          </div>

          <div className="page-head-actions">
            {desktop && project && (
              <>
                <button
                  type="button"
                  className="ghost"
                  onClick={() => setRailCollapsed((c) => !c)}
                  aria-label={railCollapsed ? 'Show sidebar' : 'Hide sidebar'}
                  title={railCollapsed ? 'Show sidebar' : 'Hide sidebar'}
                >
                  {railCollapsed ? 'Sidebar' : 'Collapse'}
                </button>
                <button
                  type="button"
                  className="ghost"
                  onClick={() => { setPaletteOpen(true); setPaletteQuery(''); }}
                  aria-label="Quick command palette (Ctrl+K)"
                >
                  <span>Jump</span>
                  <span className="kbd-hint">Ctrl+K</span>
                </button>
                {tab === 'browser' && (
                  <button
                    type="button"
                    className="primary"
                    onClick={() => setTrackPickerOpen((open) => !open)}
                  >
                    Add track
                  </button>
                )}
              </>
            )}
          </div>
        </header>

        {error && (
          <div className="notice alert" role="alert">
            <span>{error}</span>
            {!project && !editing && <button type="button" onClick={refresh}>Retry</button>}
          </div>
        )}

        {!desktop && (
          <section className="paper empty">
            <h2>Open GenomePlus for Windows</h2>
            <p>Project storage, local indexed genomics tracks, and file selection run in the Windows desktop application.</p>
          </section>
        )}

        {desktop && loading && <p role="status">Opening workspace…</p>}

        {desktop && !loading && editing && (
          <form className="paper editor" onSubmit={save}>
            <h2>{editing === 'new' ? 'Create project' : 'Rename project'}</h2>
            <label htmlFor="project-name">Project name</label>
            <input
              id="project-name"
              autoFocus
              maxLength={100}
              required
              value={name}
              aria-describedby={error ? 'project-error' : undefined}
              aria-invalid={Boolean(error)}
              onChange={(event) => setName(event.target.value)}
            />
            {error && <p id="project-error" className="muted">{error}</p>}
            <div className="actions">
              <button type="submit" className="primary" disabled={Boolean(busy)}>{busy || 'Save project'}</button>
              <button type="button" disabled={Boolean(busy)} onClick={() => { setEditing(null); setError(''); }}>Cancel</button>
            </div>
          </form>
        )}

        {desktop && !loading && !project && !editing && !error && (
          <section className="paper empty">
            <h2>Welcome to GenomePlus</h2>
            <p>Create a local research project or load the offline demo with public Galaxy, GIAB HG002, ClinVar, Pasilla, and sprint fixtures.</p>
            <div className="actions" style={{ marginTop: 4 }}>
              <button type="button" className="primary" onClick={() => { setName(''); setEditing('new'); }}>New project</button>
              <button type="button" onClick={() => void loadDemo()} disabled={Boolean(busy)}>Offline demo</button>
            </div>
          </section>
        )}

        {project && (
          <ProjectWorkspace
            key={project.id}
            project={project}
            tab={tab}
            onTabChange={selectTab}
            theme={theme}
            onThemeChange={setTheme}
            onProvisionDemo={() => void loadDemo()}
            demoBusy={Boolean(busy)}
            trackPickerOpen={trackPickerOpen}
            onToggleTrackPicker={() => setTrackPickerOpen((open) => !open)}
          />
        )}

        <footer className="main-footer">
          <span className="research">Research use only</span>
          {desktop && project && tab !== 'assistant' && (
            <button
              type="button"
              className="assistant-pill"
              onClick={() => selectTab('assistant')}
            >
              Ask assistant
            </button>
          )}
        </footer>
      </main>

      {paletteOpen && (
        <div
          className="cmd-backdrop"
          role="presentation"
          onClick={() => setPaletteOpen(false)}
        >
          <div
            className="cmd-palette"
            role="dialog"
            aria-modal="true"
            aria-label="Quick navigation"
            onClick={(e) => e.stopPropagation()}
          >
            <input
              type="search"
              autoFocus
              aria-label="Jump to screen or project"
              placeholder="Jump to menu or switch project…"
              value={paletteQuery}
              onChange={(e) => setPaletteQuery(e.target.value)}
            />
            <div className="cmd-list">
              {filteredCommands.map((cmd) => (
                <button
                  key={cmd.id}
                  type="button"
                  className="project-popover-item"
                  aria-current={tab === cmd.id ? 'page' : undefined}
                  onClick={() => { selectTab(cmd.id); setPaletteOpen(false); }}
                >
                  <span>{cmd.label}</span>
                  <small>Screen</small>
                </button>
              ))}
              {projects.map((p) => (
                <button
                  key={`proj-${p.id}`}
                  type="button"
                  className="project-popover-item"
                  onClick={() => { setSelected(p.id); setPaletteOpen(false); }}
                >
                  <span>Switch: {p.name}</span>
                  <small>Project</small>
                </button>
              ))}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

function ProjectWorkspace({
  project,
  tab,
  onTabChange,
  theme,
  onThemeChange,
  onProvisionDemo,
  demoBusy,
  trackPickerOpen,
  onToggleTrackPicker,
}: {
  project: Project;
  tab: Tab;
  onTabChange: (tab: Tab) => void;
  theme: 'system' | 'light' | 'dark';
  onThemeChange: (next: 'system' | 'light' | 'dark') => void;
  onProvisionDemo: () => void;
  demoBusy: boolean;
  trackPickerOpen: boolean;
  onToggleTrackPicker: () => void;
}) {
  const projectId = project.id;
  const [samples, setSamples] = useState<Sample[]>([]);
  const [references, setReferences] = useState<Reference[]>([]);
  const [files, setFiles] = useState<ProjectFile[]>([]);
  const [datasets, setDatasets] = useState<Dataset[]>([]);
  const [runs, setRuns] = useState<Run[]>([]);
  const [workflowRuns, setWorkflowRuns] = useState<WorkflowRun[]>([]);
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
      const [s, refs, pf, fastqs, jobs, wfs] = await Promise.all([
        api.samples(projectId),
        api.references(projectId),
        api.projectFiles(projectId),
        api.datasets(projectId),
        api.runs(projectId),
        api.workflowRuns(projectId),
      ]);
      setSamples(s);
      setReferences(refs);
      setFiles(pf);
      setDatasets(fastqs);
      setRuns(jobs);
      setWorkflowRuns(wfs);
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

  const completed = runs.find((run) => run.id === view && run.state === 'completed')?.id ?? null;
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
      {error && <div className="notice alert" role="alert"><span>{error}</span> <button type="button" onClick={() => void load()}>Refresh</button></div>}

      {tab === 'overview' && (
        <Overview
          project={project}
          samples={samples}
          references={references}
          files={files}
          fastqCount={datasets.length}
          runs={runs}
          workflowRuns={workflowRuns}
          onNavigate={onTabChange}
          onProvisionDemo={onProvisionDemo}
          demoBusy={demoBusy}
        />
      )}

      {tab === 'samples' && (
        <SamplesAndFiles projectId={projectId} samples={samples} references={references} files={files} onChanged={load} />
      )}

      {tab === 'dataset_hub' && (
        <Suspense fallback={<p role="status">Opening Dataset Hub…</p>}>
          <DatasetHub projectId={projectId} projectName={project.name} onChanged={load} />
        </Suspense>
      )}
      {tab === 'seq_engine' && (
        <Suspense fallback={<p role="status">Opening Sequence Engine…</p>}>
          <SequenceEngine
            projectId={projectId}
            projectName={project.name}
            references={references}
            files={files}
            datasets={datasets}
            onChanged={load}
          />
        </Suspense>
      )}
      {tab === 'qc' && (
        <>
          {(busy || hasActive) && <p className="notice" role="status">{busy || 'Processing FASTQ records…'}</p>}
          {note && <p className="notice" role="status">{note}</p>}
          <section className="paper" aria-labelledby="dataset-heading" aria-busy={loading}>
            <header className="panel-head">
              <div>
                <h2 id="dataset-heading">FASTQ datasets</h2>
                <p className="muted">Four-line FASTQ · plain or gzip · Phred+33</p>
              </div>
              <button className="primary" type="button" disabled={Boolean(busy) || loading} onClick={() => void action('Checking the selected file…', async () => {
                const file = await api.import(projectId);
                if (file) { setDatasets((items) => [file, ...items]); setNote('Dataset imported. Ready for quality control.'); }
              })}>Import FASTQ</button>
            </header>
            {loading ? <p role="status">Loading datasets…</p> : datasets.length === 0 ? (
              <p className="inset">Choose a sequence file to start your first analysis.</p>
            ) : (
              <ul className="data-list">
                {datasets.map((file) => (
                  <li key={file.id}>
                    <div><strong>{file.name}</strong><small className="num">{file.bytes.toLocaleString()} bytes</small></div>
                    <button type="button" disabled={Boolean(busy) || hasActive} onClick={() => void action('Starting quality control…', async () => {
                      const job = await api.start(projectId, file.id);
                      setRuns((items) => [job, ...items]);
                      setView(job.id);
                    })}>Run QC</button>
                  </li>
                ))}
              </ul>
            )}
          </section>

          {runs.length > 0 && (
            <section className="paper" aria-labelledby="runs-heading">
              <header className="panel-head"><h2 id="runs-heading">Analysis history</h2></header>
              <ul className="data-list">
                {runs.map((run) => (
                  <li key={run.id}>
                    <div>
                      <strong>{datasets.find((file) => file.id === run.artifact_id)?.name ?? 'FASTQ sample'}</strong>
                      <small>Run {run.id} · {run.state}{run.error ? ' · ' + run.error : ''}</small>
                    </div>
                    {active(run) && (
                      <button type="button" disabled={Boolean(busy)} onClick={() => void action('Cancelling run…', async () => {
                        await api.cancel(projectId, run.id);
                      })}>Cancel run</button>
                    )}
                    {run.state === 'completed' && (
                      <button type="button" aria-pressed={view === run.id} onClick={() => setView(run.id)}>View result</button>
                    )}
                  </li>
                ))}
              </ul>
            </section>
          )}

          {completed && reportLoading && <p role="status">Loading report…</p>}
          {completed && report?.run_id === completed && (
            <QualityResult report={report}>
              <label htmlFor="format">Export format</label>
              <select id="format" value={format} onChange={(event) => setFormat(event.target.value as Format)}>
                <option value="json">JSON</option>
                <option value="csv">CSV</option>
                <option value="html">HTML</option>
              </select>
              <button type="button" disabled={Boolean(busy)} onClick={() => void action('Preparing report…', async () => {
                if (await api.export(projectId, completed, format)) setNote('Report saved.');
              })}>Export report</button>
            </QualityResult>
          )}
        </>
      )}

      {tab === 'browser' && (
        <GenomeBrowser
          projectId={projectId}
          references={references}
          files={files}
          trackPickerOpen={trackPickerOpen}
          onToggleTrackPicker={onToggleTrackPicker}
        />
      )}
      {tab === 'variants' && <Variants projectId={projectId} files={files} references={references} />}
      {tab === 'expression' && <Expression projectId={projectId} files={files} onWorkflowDone={load} />}
      {tab === 'advanced' && <AdvancedGenetics projectId={projectId} files={files} onWorkflowDone={load} />}
      {tab === 'breeding' && (
        <Suspense fallback={<p role="status">Opening precision breeding…</p>}>
          <PrecisionBreeding projectId={projectId} projectName={project.name} />
        </Suspense>
      )}
      {tab === 'cohort' && (
        <Suspense fallback={<p role="status">Opening Cohort Explorer…</p>}>
          <CohortExplorer projectId={projectId} projectName={project.name} files={files} />
        </Suspense>
      )}
      {tab === 'comparative' && (
        <Suspense fallback={<p role="status">Opening Comparative Genomics…</p>}>
          <ComparativeGenomics projectId={projectId} projectName={project.name} files={files} />
        </Suspense>
      )}
      {tab === 'evo_networks' && (
        <Suspense fallback={<p role="status">Opening Evolution &amp; Networks…</p>}>
          <EvoNetworks projectId={projectId} projectName={project.name} files={files} />
        </Suspense>
      )}
      {tab === 'sci_ai' && (
        <Suspense fallback={<p role="status">Opening Scientific AI…</p>}>
          <ScientificAi projectId={projectId} projectName={project.name} files={files} />
        </Suspense>
      )}
      {tab === 'workflows' && <Workflows projectId={projectId} datasets={datasets} files={files} workflowRuns={workflowRuns} onChanged={load} />}
      {tab === 'reports' && <Reports projectId={projectId} projectName={project.name} runs={runs} workflowRuns={workflowRuns} datasets={datasets} />}
      {tab === 'assistant' && <Assistant projectId={projectId} runId={completed} qcRuns={runs} workflowRuns={workflowRuns} />}
      {tab === 'settings' && <Settings theme={theme} onThemeChange={onThemeChange} />}
    </>
  );
}

createRoot(document.getElementById('root')!).render(<App />);
