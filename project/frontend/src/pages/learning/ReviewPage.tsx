import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { Check, Clock3, RotateCcw } from 'lucide-react'
import { Alert, Button, EmptyState, Input, Loader } from '../../components/ui'
import { useResource } from '../../hooks/useResource'
import * as learning from '../../services/learning/learning-service'
import s from './LearningPage.module.css'

export default function ReviewPage() {
    const load = useCallback((signal: AbortSignal) => learning.reviewQueue(signal), [])
    const data = useResource(load)
    const [queueOverride, setQueueOverride] = useState<learning.ReviewQueueItem[]>()
    const [response, setResponse] = useState('')
    const [result, setResult] = useState<learning.ReviewAnswerOutcome>()
    const [busy, setBusy] = useState(false)
    const [error, setError] = useState('')
    const locked = useRef(false)
    const queue = queueOverride ?? data.data ?? []
    const item = queue[0]
    const blockId = item?.block_id
    const timedTask = useMemo(
        () => new learning.TimedTask({ lessonId: -1, position: blockId ?? 0 }),
        [blockId],
    )
    useEffect(() => {
        if (item) timedTask.startedAt()
    }, [item, timedTask])

    if (data.loading)
        return (
            <main className={s.page}>
                <Loader />
            </main>
        )
    if (data.error)
        return (
            <main className={s.page}>
                <Alert tone="danger" title="Не удалось загрузить повторение">
                    {data.error}
                </Alert>
                <Button onClick={data.reload}>Повторить загрузку</Button>
            </main>
        )
    if (!data.data)
        return (
            <main className={s.page}>
                <Loader />
            </main>
        )
    async function submit() {
        if (!item || locked.current || busy || result || !response.trim()) return
        locked.current = true
        setBusy(true)
        setError('')
        try {
            const outcome = await learning.answerReview(
                item.block_id,
                response,
                timedTask.elapsedSeconds(),
            )
            timedTask.complete()
            setQueueOverride((current) =>
                (current ?? data.data ?? []).filter(
                    (candidate) => candidate.block_id !== item.block_id,
                ),
            )
            setResult(outcome)
        } catch (reason) {
            setError(reason instanceof Error ? reason.message : 'Не удалось сохранить ответ')
        } finally {
            locked.current = false
            setBusy(false)
        }
    }

    function continueQueue() {
        setResult(undefined)
        setResponse('')
        setError('')
    }

    return (
        <main className={s.page}>
            <header className={s.header}>
                <div>
                    <span className={s.eyebrow}>ИНТЕРВАЛЬНОЕ ПОВТОРЕНИЕ</span>
                    <h1>Повторение</h1>
                    <p>{queue.length} смыслов ожидают ответа сегодня</p>
                </div>
                <span className={s.headerIcon}>
                    <RotateCcw size={24} />
                </span>
            </header>
            {result ? (
                <section className={s.panel}>
                    <span className={s.headerIcon}>
                        {result.is_correct ? <Check size={23} /> : <Clock3 size={23} />}
                    </span>
                    <span className={s.eyebrow}>{result.prompt}</span>
                    <h2>{result.is_correct ? 'Верно' : 'Повторим завтра'}</h2>
                    <p>
                        Ваш ответ: <strong>{result.response_text}</strong> · правильный ответ:{' '}
                        <strong>{result.correct_answer}</strong>
                    </p>
                    <div className={s.historyDiagnostics}>
                        <span>
                            Оценка <strong>{result.quality.toFixed(2)} / 5</strong>
                        </span>
                        <span>
                            Интервал{' '}
                            <strong>
                                {result.old_interval_days} → {result.new_interval_days} дн.
                            </strong>
                        </span>
                        <span>
                            Следующее повторение{' '}
                            <strong>
                                {new Date(`${result.due_date}T00:00:00`).toLocaleDateString(
                                    'ru-RU',
                                )}
                            </strong>
                        </span>
                        <span>
                            Состояние{' '}
                            <strong>{result.state === 'MATURE' ? 'Зрелое' : 'Свободное'}</strong>
                        </span>
                    </div>
                    <Button variant="primary" onClick={continueQueue}>
                        {queue.length ? 'Следующий смысл' : 'Завершить повторение'}
                    </Button>
                </section>
            ) : item ? (
                <section className={s.panel}>
                    <span className={s.eyebrow}>
                        СМЫСЛ {queue.length ? `1 ИЗ ${queue.length}` : ''} · ИНТЕРВАЛ{' '}
                        {item.interval_days} ДН.
                    </span>
                    <div className={s.lessonTask}>
                        <h2 lang={item.source_code}>{item.prompt}</h2>
                        <Input
                            aria-label="Ваш перевод"
                            value={response}
                            onChange={(event) => setResponse(event.target.value)}
                            disabled={busy}
                            onKeyDown={(event) => {
                                if (event.key === 'Enter') void submit()
                            }}
                        />
                    </div>
                    {error && (
                        <>
                            <Alert tone="danger">{error}</Alert>
                            <Button
                                variant="secondary"
                                onClick={() => {
                                    setError('')
                                    setResponse('')
                                    setQueueOverride(undefined)
                                    setResult(undefined)
                                    data.reload()
                                }}
                            >
                                Обновить очередь
                            </Button>
                        </>
                    )}
                    <Button
                        variant="primary"
                        loading={busy}
                        disabled={!response.trim()}
                        onClick={() => void submit()}
                    >
                        Ответить
                    </Button>
                </section>
            ) : (
                <EmptyState
                    icon={<Check size={22} />}
                    title="На сегодня всё"
                    description="Повторение завершено. Следующие смыслы появятся в очереди в назначенную дату."
                />
            )}
        </main>
    )
}
