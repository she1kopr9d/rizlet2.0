import { useState } from 'react'
import { Alert, Button, Loader } from '../../components/ui'
import { useResource } from '../../hooks/useResource'
import { loadBuildInfo, requestBuildUpdate } from '../../services/admin/build-info-service'
import s from './Admin.module.css'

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
    const { data, error, loading, reload } = useResource(loadBuildInfo)
    const [updateState, setUpdateState] = useState<{
        kind: 'idle' | 'checking' | 'sent' | 'current' | 'error'
        message?: string
    }>({ kind: 'idle' })

    async function checkForUpdate() {
        setUpdateState({ kind: 'checking' })
        try {
            const latest = await requestBuildUpdate(data?.commit)
            if (!latest) {
                setUpdateState({ kind: 'current', message: 'Установлена последняя версия.' })
                return
            }
            setUpdateState({
                kind: 'sent',
                message: `Найдена версия ${latest.slice(0, 7)}. Сервер запустил проверку CI и обновление.`,
            })
        } catch (reason) {
            setUpdateState({
                kind: 'error',
                message:
                    reason instanceof Error ? reason.message : 'Не удалось проверить обновление.',
            })
        }
    }

    return (
        <section className={s.section}>
            <header className={s.sectionBar}>
                <h2>О сборке</h2>
                <div className={s.buildActions}>
                    <Button variant="secondary" disabled={loading} onClick={reload}>
                        Обновить данные
                    </Button>
                    <Button
                        disabled={updateState.kind === 'checking'}
                        loading={updateState.kind === 'checking'}
                        onClick={checkForUpdate}
                    >
                        Проверить обновление
                    </Button>
                </div>
            </header>
            {updateState.message && (
                <Alert
                    tone={updateState.kind === 'error' ? 'danger' : 'info'}
                    title={
                        updateState.kind === 'error'
                            ? 'Не удалось обновить приложение'
                            : 'Проверка обновления'
                    }
                >
                    {updateState.message}
                </Alert>
            )}
            {loading && (
                <div className={s.loading} role="status">
                    <Loader />
                    Загружаем данные сервера…
                </div>
            )}
            {error && (
                <Alert tone="danger" title="Не удалось загрузить данные сервера">
                    {error}
                </Alert>
            )}
            {data && (
                <dl className={`${s.card} ${s.buildInfo}`}>
                    <div>
                        <dt>Окружение</dt>
                        <dd>{data.environment === 'production' ? 'Продакшен' : 'Локально'}</dd>
                    </div>
                    <div>
                        <dt>Запуск сервера</dt>
                        <dd>
                            <time dateTime={data.started_at}>
                                {formatStartTime.format(new Date(data.started_at))}
                            </time>
                        </dd>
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
