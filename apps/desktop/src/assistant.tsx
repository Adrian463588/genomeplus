import { useState } from 'react';
import type { FormEvent } from 'react';
import { api, explain } from './api';
import type { Answer, Model } from './api';

export function Assistant({ projectId, runId }: { projectId: number; runId: number }) {
  const [models, setModels] = useState<Model[]>([]);
  const [model, setModel] = useState('');
  const [question, setQuestion] = useState('');
  const [answer, setAnswer] = useState<Answer | null>(null);
  const [error, setError] = useState('');
  const [state, setState] = useState<'idle' | 'discovering' | 'ready' | 'asking'>('idle');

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
    setError('');
    setAnswer(null);
    setState('asking');
    try { setAnswer(await api.ask(projectId, runId, model, question)); }
    catch (reason) { setError(explain(reason)); }
    finally { setState('ready'); }
  }

  return (
    <section className="paper assistant" aria-labelledby="assistant-title">
      <header className="panel-head"><div>
        <h2 id="assistant-title">Research assistant</h2>
        <p className="muted">Uses summary measurements from run {runId} and the bundled methodology notes.</p>
      </div><button type="button" onClick={() => void discover()} disabled={state === 'discovering' || state === 'asking'}>
        {state === 'discovering' ? 'Checking Ollama…' : 'Find local models'}
      </button></header>
      {error && <p className="notice alert" role="alert">{error}</p>}
      {!error && state === 'ready' && models.length === 0 && <p className="notice">Ollama has no supported local models. Install a local GGUF model in Ollama, then try again.</p>}
      {models.length > 0 && <form className="assistant-form" onSubmit={ask}>
        <label htmlFor="assistant-model">Model</label>
        <select id="assistant-model" value={model} onChange={(event) => setModel(event.target.value)} disabled={state === 'asking'}>
          {models.map(({ name }) => <option key={name}>{name}</option>)}
        </select>
        <label htmlFor="question">Question about this result</label>
        <textarea id="question" rows={3} maxLength={600} required value={question}
          onChange={(event) => setQuestion(event.target.value)} disabled={state === 'asking'} />
        <div className="actions">
          <button className="primary" type="submit" disabled={state === 'asking' || !question.trim()}>Find evidence</button>
          {state === 'asking' && <button type="button" onClick={() => void api.cancelAssistant().catch((reason) => setError(explain(reason)))}>Cancel request</button>}
        </div>
      </form>}
      {state === 'asking' && <p role="status">Searching for evidence with {model}…</p>}
      {answer && (answer.status === 'insufficient' ?
        <p className="notice" role="status">The selected result and notes do not contain enough evidence for that question.</p> :
        <ul className="evidence" aria-label="Selected evidence">{answer.evidence.map((entry) => <li key={entry.id}>
          <strong>{entry.title}</strong><p>{entry.text}</p><small>{entry.id}{entry.source ? ' · ' + entry.source : ''}</small>
        </li>)}</ul>)}
    </section>
  );
}
