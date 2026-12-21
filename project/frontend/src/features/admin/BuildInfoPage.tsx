import { Alert, Button, Loader } from '../../components/ui'
import { useResource } from '../../hooks/useResource'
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

  return (
    <section className={s.section}>
      <header className={s.sectionBar}>
        <h2>О сборке</h2>
        <Button variant="secondary" disabled={loading} onClick={reload}>Обновить</Button>
      </header>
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
