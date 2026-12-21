import { useState } from 'react'
import { Alert, Button, Loader } from '../../components/ui'
import { useResource } from '../../hooks/useResource'
import { get_auth_client } from '../../services/_token_service'
import { adminGet } from './educationApi'
import s from './Admin.module.css'

type BuildInfo = {
  started_at: string
  environment: 'local' | 'production'
  commit: string | null
}

const load = (signal: AbortSignal) => adminGet<BuildInfo>('/build-info', signal)

const formatStartTime = new Intl.DateTimeFormat('ru-RU', {
  year: 'numeric',
  month: 'long',
  day: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
  second: '2-digit',
  timeZoneName: 'short',
})

export default function BuildInfoPage() {
  const { data, error, loading, reload } = useResource(load)
  const [updateState, setUpdateState] = useState<{ kind: 'idle' | 'checking' | 'sent' | 'current' | 'error'; message?: string }>({ kind: 'idle' })

  async function checkForUpdate() {
    setUpdateState({ kind: 'checking' })
    try {
      const response = await fetch('https://api.github.com/repos/she1kopr9d/rizlet2.0/commits/master', { cache: 'no-store', headers: { Accept: 'application/vnd.github+json' } })
      if (!response.ok) throw new Error('GitHub не ответил на запрос проверки.')
      const latest = (await response.json() as { sha?: string }).sha
      if (!latest) throw new Error('Не удалось получить номер последнего коммита.')
      if (!data?.commit || data.commit.toLowerCase() === latest.toLowerCase()) {
        setUpdateState({ kind: 'current', message: 'Установлена последняя версия.' })
        return
      }
      const client = await get_auth_client()
      await client.post('/admin/build-info', {})
      setUpdateState({ kind: 'sent', message: `Найдена версия ${latest.slice(0, 7)}. Сервер запустил проверку CI и обновление.` })
    } catch (reason) {
      setUpdateState({ kind: 'error', message: reason instanceof Error ? reason.message : 'Не удалось проверить обновление.' })
    }
  }

  return (
    <section className={s.section}>
      <header className={s.sectionBar}>
        <h2>О сборке</h2>
        <div className={s.buildActions}><Button variant="secondary" disabled={loading} onClick={reload}>Обновить данные</Button><Button disabled={updateState.kind === 'checking'} loading={updateState.kind === 'checking'} onClick={checkForUpdate}>Проверить обновление</Button></div>
      </header>
      {updateState.message && <Alert tone={updateState.kind === 'error' ? 'danger' : 'info'} title={updateState.kind === 'error' ? 'Не удалось обновить приложение' : 'Проверка обновления'}>{updateState.message}</Alert>}
      {loading && <div className={s.loading} role="status"><Loader />Загружаем данные сервера…</div>}
      {error && <Alert tone="danger" title="Не удалось загрузить данные сервера">{error}</Alert>}
      {data && (
        <dl className={`${s.card} ${s.buildInfo}`}>
          <div>
            <dt>Окружение</dt>
            <dd>{data.environment === 'production' ? 'Продакшен' : 'Локально'}</dd>
          </div>
          <div>
            <dt>Запуск сервера</dt>
            <dd><time dateTime={data.started_at}>{formatStartTime.format(new Date(data.started_at))}</time></dd>
          </div>
          <div>
            <dt>Коммит бэкенда</dt>
            <dd>{data.commit ? <code>{data.commit}</code> : 'Коммит не указан'}</dd>
          </div>
        </dl>
      )}
    </section>
  )
}
