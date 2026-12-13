import { useState } from 'react'
import { checkHealth, ping, sendEcho, track, API_BASE } from './api'
import type { HealthResponse, EchoResponse } from './api'
import './App.css'

type LogEntry = {
  id: number
  time: string
  type: 'info' | 'success' | 'error'
  message: string
  duration?: number
}

function App() {
  const [logs, setLogs] = useState<LogEntry[]>([])
  const [loading, setLoading] = useState<string | null>(null)
  const [health, setHealth] = useState<HealthResponse | null>(null)
  const [echo, setEcho] = useState<EchoResponse | null>(null)

  function addLog(type: LogEntry['type'], message: string, duration?: number) {
    setLogs((prev) => [
      { id: Date.now() + Math.random(), time: new Date().toLocaleTimeString(), type, message, duration },
      ...prev,
    ])
  }

  async function handle<T>(
    key: string,
    label: string,
    fn: () => Promise<T>,
    onSuccess?: (data: T) => void
  ) {
    setLoading(key)
    addLog('info', `${label} — запрос отправлен…`)
    const res = await track(fn)
    if (res.ok) {
      onSuccess?.(res.data)
      addLog('success', `${label} — ${JSON.stringify(res.data)}`, res.duration)
    } else {
      addLog('error', `${label} — ${res.error}`, res.duration)
    }
    setLoading(null)
  }

  const busy = loading !== null

  return (
    <main className="app">
      <header className="header">
        <h1>🔌 Тестовый стенд Frontend ↔ Backend</h1>
        <p className="base-url">
          API: <code>{API_BASE}</code>
        </p>
      </header>

      <section className="actions">
        <button
          type="button"
          className="btn btn-primary"
          disabled={busy}
          onClick={() => handle('health', 'GET /health', checkHealth, setHealth)}
        >
          {loading === 'health' ? 'Проверка…' : '🩺 GET /health'}
        </button>

        <button
          type="button"
          className="btn btn-secondary"
          disabled={busy}
          onClick={() => handle('ping', 'GET /ping', ping)}
        >
          {loading === 'ping' ? 'Пингую…' : '📡 GET /ping'}
        </button>

        <button
          type="button"
          className="btn btn-accent"
          disabled={busy}
          onClick={() => handle('echo', 'POST /echo', sendEcho, setEcho)}
        >
          {loading === 'echo' ? 'Отправка…' : '📨 POST /echo'}
        </button>
      </section>

      <div className="results">
        <section className="card">
          <h2>🩺 Health</h2>
          {health ? <pre>{JSON.stringify(health, null, 2)}</pre> : <p className="empty">Ещё не запрашивали</p>}
        </section>

        <section className="card">
          <h2>📨 Echo</h2>
          {echo ? <pre>{JSON.stringify(echo, null, 2)}</pre> : <p className="empty">Ещё не отправляли</p>}
        </section>
      </div>

      <section className="card logs">
        <div className="logs-header">
          <h2>📝 Журнал</h2>
          <button type="button" className="btn btn-small" disabled={logs.length === 0} onClick={() => setLogs([])}>
            Очистить
          </button>
        </div>
        {logs.length === 0 ? (
          <p className="empty">Нажми кнопку выше, чтобы отправить запрос.</p>
        ) : (
          <ul>
            {logs.map((e) => (
              <li key={e.id} className={`log log-${e.type}`}>
                <span className="log-time">{e.time}</span>
                {e.duration !== undefined && <span className="log-duration">{e.duration} ms</span>}
                <span className="log-message">{e.message}</span>
              </li>
            ))}
          </ul>
        )}
      </section>
    </main>
  )
}

export default App