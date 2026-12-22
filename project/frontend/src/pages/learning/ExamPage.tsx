import { PagedList } from '../../components/ui/PagedList'
import { useCallback, useMemo, useRef, useState } from 'react'
import { Link, useParams } from 'react-router-dom'
import { ArrowRight, Check, GraduationCap, X } from 'lucide-react'
import { Alert, Button, Input, Loader } from '../../components/ui'
import { useResource } from '../../hooks/useResource'
import * as learning from '../../services/learning/learning-service'
import s from './LearningPage.module.css'

export default function ExamPage() {
    const { id = '0' } = useParams()
    const moduleId = Number(id)
    const load = useCallback(
        (signal: AbortSignal) => learning.examState(moduleId, signal),
        [moduleId],
    )
    const data = useResource(load)
    const [attempt, setAttempt] = useState<learning.ExamAttempt>()
    const [result, setResult] = useState<learning.ExamFinished>()
    const [showLatest, setShowLatest] = useState(true)
    const [busy, setBusy] = useState(false)
    const [error, setError] = useState('')
    const startLocked = useRef(false)

    if (data.loading)
        return (
            <main className={s.page}>
                <Loader />
            </main>
        )
    if (!data.data)
        return (
            <main className={s.page}>
                <Alert tone="danger" title="Не удалось открыть экзамен">
                    {data.error}
                </Alert>
                <Button onClick={data.reload}>Повторить загрузку</Button>
            </main>
        )
    const exam = data.data
    const active = attempt ?? exam.attempt ?? undefined
    const latest = result ?? exam.latest_result ?? undefined

    async function begin() {
        if (startLocked.current) return
        startLocked.current = true
        setBusy(true)
        setError('')
        try {
            setAttempt(await learning.startExam(moduleId))
        } catch (reason) {
            setError(reason instanceof Error ? reason.message : 'Не удалось начать экзамен')
        } finally {
            startLocked.current = false
            setBusy(false)
        }
    }

    if (latest && showLatest)
        return (
            <main className={s.page}>
                <Link className={s.back} to={`/learning/modules/${moduleId}`}>
                    ← К учебному плану
                </Link>
                <section className={`${s.panel} ${s.lessonSummary}`}>
                    <span className={s.headerIcon}>
                        {latest.passed ? <Check size={24} /> : <X size={24} />}
                    </span>
                    <h1>{latest.passed ? 'Экзамен сдан' : 'Экзамен пока не сдан'}</h1>
                    <p>{exam.module_title}</p>
                    <dl className={s.scoreGrid}>
                        <div>
                            <dt>Результат</dt>
                            <dd>{Math.round(latest.score * 100)}%</dd>
                        </div>
                        <div>
                            <dt>Порог сдачи</dt>
                            <dd>{Math.round(latest.pass_threshold * 100)}%</dd>
                        </div>
                        <div>
                            <dt>Верных ответов</dt>
                            <dd>
                                {latest.correct} из {latest.total}
                            </dd>
                        </div>
                    </dl>
                    <p>
                        {latest.passed
                            ? `Смыслы вернутся на повторение через 21 день${latest.due_date ? ` — ${latest.due_date}` : ''}.`
                            : 'Уроки снова доступны. Пройдите их и попробуйте экзамен ещё раз.'}
                    </p>
                    <Link className={s.startLesson} to={`/learning/modules/${moduleId}`} replace>
                        К учебному плану <ArrowRight size={17} />
                    </Link>
                    {!latest.passed && exam.can_start && (
                        <Button onClick={() => setShowLatest(false)}>Пересдать экзамен</Button>
                    )}
                    <ExamAnswers result={latest} />
                </section>
            </main>
        )

    if (active)
        return (
            <ExamRun
                moduleId={moduleId}
                title={exam.module_title}
                attempt={active}
                onFinished={setResult}
            />
        )
    return (
        <main className={s.page}>
            <Link className={s.back} to={`/learning/modules/${moduleId}`}>
                ← К учебному плану
            </Link>
            <header className={s.header}>
                <div>
                    <span className={s.eyebrow}>ИТОГОВАЯ ПРОВЕРКА</span>
                    <h1>{exam.module_title}</h1>
                    <p>
                        {exam.completed_lesson_count} из {exam.lesson_count} уроков завершено ·
                        порог {Math.round(exam.pass_threshold * 100)}%
                    </p>
                </div>
                <span className={s.headerIcon}>
                    <GraduationCap size={24} />
                </span>
            </header>
            {error && <Alert tone="danger">{error}</Alert>}
            <section className={s.panel}>
                <p>
                    На каждый смысл будет один вопрос. Итоговый балл считается по качеству всех
                    ответов без округления.
                </p>
                {exam.can_start ? (
                    <Button variant="primary" loading={busy} onClick={() => void begin()}>
                        Начать экзамен
                    </Button>
                ) : (
                    <Alert tone="info">
                        Сначала завершите все уроки и доведите смыслы до состояния готовности.
                    </Alert>
                )}
            </section>
        </main>
    )
}

function ExamRun({
    moduleId,
    title,
    attempt,
    onFinished,
}: {
    moduleId: number
    title: string
    attempt: learning.ExamAttempt
    onFinished: (result: learning.ExamFinished) => void
}) {
    const [answered, setAnswered] = useState(attempt.answered_positions)
    const pending = attempt.tasks.filter((task) => !answered.includes(task.position))
    const task = pending[0]
    const [answer, setAnswer] = useState('')
    const [feedback, setFeedback] = useState<learning.ExamAnswerOutcome>()
    const [busy, setBusy] = useState(false)
    const [error, setError] = useState('')
    const locked = useRef(false)
    const taskPosition = task?.position ?? 0
    const timer = useMemo(
        () => new learning.TimedTask({ lessonId: -moduleId, position: taskPosition }),
        [moduleId, taskPosition],
    )
    if (!task)
        return (
            <main className={s.page}>
                <Link className={s.back} to={`/learning/modules/${moduleId}`}>
                    ← К учебному плану
                </Link>
                <Alert tone="info">
                    Все вопросы уже отмечены как отвеченные. Обновите состояние экзамена, чтобы
                    открыть итог.
                </Alert>
                <Button onClick={() => window.location.reload()}>Обновить состояние</Button>
            </main>
        )
    async function submit() {
        if (!answer.trim() || locked.current || busy || feedback) return
        locked.current = true
        setBusy(true)
        setError('')
        try {
            const outcome = await learning.answerExam(
                moduleId,
                task.position,
                answer,
                timer?.elapsedSeconds() ?? 0,
            )
            timer?.complete()
            if (outcome.result) onFinished(outcome.result)
            else {
                setFeedback(outcome)
                window.setTimeout(() => {
                    setAnswered((current) => [...current, task.position])
                    setAnswer('')
                    setFeedback(undefined)
                }, 1000)
            }
        } catch (reason) {
            setError(reason instanceof Error ? reason.message : 'Не удалось сохранить ответ')
        } finally {
            locked.current = false
            setBusy(false)
        }
    }
    return (
        <main className={s.page}>
            <Link className={s.back} to={`/learning/modules/${moduleId}`}>
                ← К учебному плану
            </Link>
            <header className={s.header}>
                <div>
                    <span className={s.eyebrow}>
                        ЭКЗАМЕН · ВОПРОС {task.position} ИЗ {attempt.tasks.length}
                    </span>
                    <h1>{title}</h1>
                </div>
                <span className={s.headerIcon}>
                    <GraduationCap size={24} />
                </span>
            </header>
            <section className={s.panel}>
                <div className={s.lessonTask}>
                    <h2>{task.prompt}</h2>
                    <Input
                        aria-label="Ваш ответ"
                        value={answer}
                        onChange={(event) => setAnswer(event.target.value)}
                        disabled={busy || Boolean(feedback)}
                        onKeyDown={(event) => {
                            if (event.key === 'Enter') void submit()
                        }}
                    />
                </div>
                {error && <Alert tone="danger">{error}</Alert>}
                {feedback && (
                    <Alert tone={feedback.is_correct ? 'success' : 'danger'}>
                        {feedback.is_correct ? 'Верно' : `Ответ: ${feedback.correct_answer}`}
                    </Alert>
                )}
                <Button
                    variant="primary"
                    loading={busy}
                    disabled={!answer.trim() || Boolean(feedback)}
                    onClick={() => void submit()}
                >
                    Ответить
                </Button>
            </section>
        </main>
    )
}

function ExamAnswers({ result }: { result: learning.ExamFinished }) {
    return (
        <div className={s.historySessions}>
            <PagedList items={result.answers}>
                {(rows) => (
                    <>
                        {rows.map((answer) => (
                            <article className={s.historyAnswer} key={answer.sequence_no}>
                                <div>
                                    <span className={s.eyebrow}>ВОПРОС {answer.sequence_no}</span>
                                    <h3>{answer.term}</h3>
                                    <p>
                                        Ваш ответ: <strong>{answer.response_text || '—'}</strong>
                                    </p>
                                    <p>
                                        Правильный ответ: <strong>{answer.correct_answer}</strong>
                                    </p>
                                </div>
                                <span
                                    className={
                                        answer.is_correct ? s.historyCorrect : s.historyWrong
                                    }
                                >
                                    {answer.is_correct ? 'Верно' : 'Ошибка'}
                                </span>
                            </article>
                        ))}
                    </>
                )}
            </PagedList>
        </div>
    )
}
