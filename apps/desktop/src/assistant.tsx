import { useEffect, useRef, useState } from 'react';
import type { FormEvent } from 'react';
import { api, explain } from './api';
import type { Answer, ChatMessage, Model, Run, WorkflowRun } from './api';

type Props = {
  projectId: number;
  runId: number | null;
  qcRuns?: Run[];
  workflowRuns?: WorkflowRun[];
};

export function Assistant({ projectId, runId, qcRuns = [], workflowRuns = [] }: Props) {
  const [models, setModels] = useState<Model[]>([]);
  const [model, setModel] = useState('');
  const [contextKey, setContextKey] = useState<string>(runId ? `qc:${runId}` : 'none');
  const [question, setQuestion] = useState('');
  const [answer, setAnswer] = useState<Answer | null>(null);
  const [saveHistory, setSaveHistory] = useState(false);
  const [history, setHistory] = useState<ChatMessage[]>([]);
  const [error, setError] = useState('');
  const [state, setState] = useState<'idle' | 'discovering' | 'ready' | 'asking'>('idle');
  const askSeqRef = useRef(0);

  useEffect(() => {
    askSeqRef.current += 1;
    setAnswer(null);
    setError('');
    setState((cur) => (cur === 'asking' ? 'ready' : cur));
  }, [projectId]);

  useEffect(() => {
    if (runId && contextKey === 'none') {
      setContextKey(`qc:${runId}`);
    }
  }, [runId]);

  useEffect(() => {
    void api.assistantHistory(projectId).then(setHistory).catch(() => {});
  }, [projectId]);

  async function discover() {
    setState('discovering');
    setError('');
    try {
      const installed = await api.models();
      setModels(installed);
      setModel(installed[0]?.name ?? '');
    } catch (reason) {
      setModels([]);
      setError(explain(reason));
    } finally {
      setState('ready');
    }
  }

  async function ask(event: FormEvent) {
    event.preventDefault();
    const seq = ++askSeqRef.current;
    setError('');
    setAnswer(null);
    setState('asking');
    const selectedQc = contextKey.startsWith('qc:') ? Number(contextKey.slice(3)) : null;
    const selectedWf = contextKey.startsWith('wf:') ? Number(contextKey.slice(3)) : null;
    try {
      const res = await api.ask(projectId, selectedQc, model, question, selectedWf, saveHistory);
      if (seq !== askSeqRef.current) return;
      setAnswer(res);
      if (saveHistory) {
        setHistory(await api.assistantHistory(projectId));
      }
    } catch (reason) {
      if (seq !== askSeqRef.current) return;
      setError(explain(reason));
    } finally {
      if (seq === askSeqRef.current) {
        setState('ready');
      }
    }
  }

  async function clearChat() {
    await api.clearAssistantHistory(projectId);
    setHistory([]);
  }

  const completedQc = qcRuns.filter((r) => r.state === 'completed');
  const completedWf = workflowRuns.filter((w) => w.state === 'completed');

  return (
    <section className="paper assistant" aria-labelledby="assistant-title">
      <header className="panel-head">
        <div>
          <h2 id="assistant-title">Research assistant</h2>
          <p className="muted">Local Ollama interpretation grounded in your selected result and verified genomics notes.</p>
        </div>
        <button type="button" onClick={() => void discover()} disabled={state === 'discovering' || state === 'asking'}>
          {state === 'discovering' ? 'Checking Ollama…' : 'Find local models'}
        </button>
      </header>

      {error && (
        <div className="notice alert" role="alert" style={{ marginTop: 12 }}>
          <span>{error}</span>
        </div>
      )}

      {!error && state === 'ready' && models.length === 0 && (
        <p className="notice" style={{ marginTop: 12 }}>
          Ollama has no supported local models. Install a local GGUF model (e.g. <code>ollama pull gemma3:4b</code>) and run Ollama with <code>OLLAMA_NO_CLOUD=1</code>, then try again.
        </p>
      )}

      {models.length > 0 && (
        <form className="assistant-form" onSubmit={ask}>
          <div className="form-grid">
            <div className="field">
              <label htmlFor="assistant-model">Local model</label>
              <select id="assistant-model" value={model} onChange={(event) => setModel(event.target.value)} disabled={state === 'asking'}>
                {models.map((m) => (
                  <option key={m.name} value={m.name}>
                    {m.name}{m.details.parameter_size ? ` (${m.details.parameter_size})` : ''}
                  </option>
                ))}
              </select>
            </div>
            <div className="field">
              <label htmlFor="assistant-context">Analysis context</label>
              <select id="assistant-context" value={contextKey} onChange={(e) => setContextKey(e.target.value)} disabled={state === 'asking'}>
                <option value="none">Methodology &amp; knowledge base only</option>
                {runId && !completedQc.some((r) => r.id === runId) && (
                  <option value={`qc:${runId}`}>QC Run {runId}</option>
                )}
                {completedQc.map((r) => <option key={`qc-${r.id}`} value={`qc:${r.id}`}>QC Run {r.id}</option>)}
                {completedWf.map((w) => <option key={`wf-${w.id}`} value={`wf:${w.id}`}>{w.workflow_kind} · Run {w.id}</option>)}
              </select>
            </div>
          </div>

          <label htmlFor="question">Question (English or Indonesian)</label>
          <textarea id="question" rows={3} maxLength={600} required value={question}
            onChange={(event) => setQuestion(event.target.value)} disabled={state === 'asking'}
            placeholder="e.g. What does this GC fraction imply? / Apa arti volcano plot?" />

          <label className="filter">
            <input type="checkbox" checked={saveHistory} onChange={(e) => setSaveHistory(e.target.checked)} />
            Save question and citations to local project history
          </label>

          <div className="actions" style={{ marginTop: 4 }}>
            <button className="primary" type="submit" disabled={state === 'asking' || !question.trim()}>Ask assistant</button>
            {state === 'asking' && (
              <button type="button" onClick={() => void api.cancelAssistant().catch((reason) => setError(explain(reason)))}>Cancel request</button>
            )}
          </div>
        </form>
      )}

      {state === 'asking' && <p role="status" style={{ marginTop: 10 }}>Analyzing evidence with {model}…</p>}

      {answer && (
        <div style={{ marginTop: 14, display: 'grid', gap: 10 }}>
          <div className={answer.status === 'insufficient' ? 'notice' : 'paper-subtle'} role="status">
            <p><strong>{answer.status === 'insufficient' ? 'Insufficient evidence' : 'Grounded answer'}</strong> · <small style={{ display: 'inline' }}>{answer.model} ({answer.latency_ms} ms)</small></p>
            <p style={{ marginTop: 6 }}>{answer.answer}</p>
          </div>
          {answer.evidence.length > 0 && (
            <ul className="evidence" aria-label="Selected evidence">
              {answer.evidence.map((entry) => (
                <li key={entry.id}>
                  <strong>{entry.title}</strong>
                  <p>{entry.text}</p>
                  <small>{entry.id}{entry.source ? ' · ' + entry.source : ''}</small>
                </li>
              ))}
            </ul>
          )}
          {answer.limitations.length > 0 && (
            <p className="muted"><small>Limitations: {answer.limitations.join(' ')}</small></p>
          )}
        </div>
      )}

      {history.length > 0 && (
        <details style={{ marginTop: 14 }}>
          <summary>Saved local chat history ({history.length} messages)</summary>
          <div className="actions" style={{ marginTop: 4 }}>
            <button type="button" onClick={() => void clearChat()}>Clear chat history</button>
          </div>
          <ul className="data-list">
            {history.map((m) => (
              <li key={m.id}>
                <div>
                  <strong>{m.role === 'user' ? 'Question' : `Assistant (${m.model})`}</strong>
                  <p>{m.content}</p>
                </div>
              </li>
            ))}
          </ul>
        </details>
      )}
    </section>
  );
}
