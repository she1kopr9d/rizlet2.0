import { PagedList } from '../../components/ui/PagedList'
import { PageControls } from '../../components/ui/PageControls'
import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { Link, useParams } from 'react-router-dom'
import {
    ArrowLeft,
    ArrowRight,
    BookOpen,
    Check,
    Clock3,
    GraduationCap,
    LockKeyhole,
    Play,
    Volume2,
    X,
} from 'lucide-react'
import { Alert, Button, EmptyState, Input, Loader } from '../../components/ui'
import { languageName } from '../../lib/deck-languages'
import { useResource } from '../../hooks/useResource'
import { useSessionProfile } from '../../hooks/useSessionProfile'
import * as learning from '../../services/learning/learning-service'
import s from './LearningPage.module.css'

function speak(text: string, languageCode: string) {
    if (!('speechSynthesis' in window)) return
    window.speechSynthesis.cancel()
    const language = languageCode.toLowerCase()
    const utterance = new SpeechSynthesisUtterance(text)
    utterance.lang = language
    const voices = window.speechSynthesis.getVoices()
    utterance.voice =
        voices.find((voice) => voice.lang.toLowerCase() === language) ??
        voices.find((voice) => voice.lang.toLowerCase().startsWith(`${language}-`)) ??
        null
    window.speechSynthesis.speak(utterance)
}

export function ModuleCurriculumPage() {
    const { id = '0' } = useParams()
    const moduleId = Number(id)
    const [page, setPage] = useState(1)
    const load = useCallback(
        (signal: AbortSignal) => learning.module(moduleId, page, signal),
        [moduleId, page],
    )
    const data = useResource(load)
    if (data.loading)
        return (
            <main className={s.page}>
                <Loader />
            </main>
        )
    if (data.error)
        return (
            <main className={s.page}>
                <Alert tone="danger" title="Не удалось открыть учебный план">
                    {data.error}
                </Alert>
                <Button onClick={data.reload}>Повторить загрузку</Button>
            </main>
        )
    const module = data.data!
    const nextLesson = module.next_lesson
    const completedLessons = module.completed_lessons
    return (
        <main className={s.page}>
            <Link className={s.back} to="/progress">
                ← К обучению
            </Link>
            <header className={s.header}>
                <div>
                    <span className={s.eyebrow}>УЧЕБНЫЙ МАРШРУТ</span>
                    <h1>{module.title}</h1>
                    <p>
                        {completedLessons} из {module.lessons_meta.total} уроков завершено
                    </p>
                </div>
                <span className={s.headerIcon}>
                    <GraduationCap size={24} />
                </span>
            </header>
            {nextLesson ? (
                <section className={s.panel}>
                    <div>
                        <span className={s.eyebrow}>СЛЕДУЮЩИЙ УРОК</span>
                        <h2 className={s.nextLessonTitle}>Урок {nextLesson.position}</h2>
                        <p className={s.nextLessonMeta}>
                            {nextLesson.task_count} заданий ·{' '}
                            {module.lessons_meta.total - nextLesson.position + 1} уроков осталось
                        </p>
                    </div>
                    <Link
                        className={s.startLesson}
                        to={`/learning/lessons/${nextLesson.lesson_id}/preview`}
                    >
                        Посмотреть слова <ArrowRight size={17} />
                    </Link>
                </section>
            ) : module.lessons_meta.total ? (
                <section className={s.panel}>
                    <Alert tone="success" title="Учебный план пройден">
                        Все уроки завершены. Можно проверить готовность смыслов и перейти к
                        экзамену.
                    </Alert>
                    <Link className={s.startLesson} to={`/learning/modules/${moduleId}/exam`}>
                        Открыть экзамен <ArrowRight size={17} />
                    </Link>
                </section>
            ) : (
                <EmptyState
                    icon={<BookOpen size={22} />}
                    title="В плане пока нет уроков"
                    description="Проверьте состав словаря и создайте учебный модуль заново."
                />
            )}
            {!!module.lessons_meta.total && (
                <section className={s.roadSection}>
                    <div className={s.roadHeading}>
                        <div>
                            <h2>Путь к экзамену</h2>
                            <p>Уроки открываются по очереди после завершения предыдущего.</p>
                        </div>
                        <span>
                            {completedLessons}/{module.lessons_meta.total}
                        </span>
                    </div>
                    <>
                        <ol className={s.lessonRoad}>
                            {module.lessons.map((lesson) => {
                                const accessible = lesson.completed || lesson.is_available
                                const card = (
                                    <>
                                        <span className={s.roadLessonLabel}>
                                            УРОК {lesson.position}
                                        </span>
                                        <strong>
                                            {lesson.completed
                                                ? 'Пройдено'
                                                : lesson.is_available
                                                  ? 'Готов к старту'
                                                  : 'Пока закрыт'}
                                        </strong>
                                        <small>{lesson.task_count} заданий</small>
                                    </>
                                )
                                return (
                                    <li
                                        key={lesson.lesson_id}
                                        className={`${s.lessonRoadRow} ${lesson.position % 2 ? s.lessonRoadLeft : s.lessonRoadRight}`}
                                    >
                                        <span
                                            className={`${s.lessonRoadNode} ${lesson.completed ? s.lessonRoadNodeDone : lesson.is_available ? s.lessonRoadNodeOpen : s.lessonRoadNodeLocked}`}
                                            aria-label={
                                                lesson.completed
                                                    ? `Урок ${lesson.position} завершён`
                                                    : lesson.is_available
                                                      ? `Урок ${lesson.position} открыт`
                                                      : `Урок ${lesson.position} закрыт`
                                            }
                                        >
                                            {lesson.completed ? (
                                                <Check size={19} />
                                            ) : lesson.is_available ? (
                                                <Play size={17} fill="currentColor" />
                                            ) : (
                                                <LockKeyhole size={17} />
                                            )}
                                        </span>
                                        {accessible ? (
                                            <Link
                                                className={s.lessonRoadCard}
                                                to={`/learning/lessons/${lesson.lesson_id}/preview`}
                                            >
                                                {card}
                                            </Link>
                                        ) : (
                                            <div
                                                className={`${s.lessonRoadCard} ${s.lessonRoadCardLocked}`}
                                                aria-disabled="true"
                                            >
                                                {card}
                                            </div>
                                        )}
                                    </li>
                                )
                            })}
                        </ol>
                    </>
                    <PageControls meta={module.lessons_meta} onChange={setPage} />
                </section>
            )}
            <Link className={s.historyLink} to={`/learning/modules/${moduleId}/history`}>
                История ответов <ArrowRight size={16} />
            </Link>
        </main>
    )
}

export function LessonPage() {
    const { lessonId = '0' } = useParams()
    const id = Number(lessonId)
    const load = useCallback((signal: AbortSignal) => learning.lesson(id, signal), [id])
    const data = useResource(load)
    if (data.loading)
        return (
            <main className={s.page}>
                <Loader />
            </main>
        )
    if (!data.data)
        return (
            <main className={s.page}>
                <Alert tone="danger">{data.error}</Alert>
                <Button onClick={data.reload}>Повторить загрузку</Button>
            </main>
        )
    return <LessonRun key={id} lesson={data.data} />
}

function LessonRun({ lesson }: { lesson: learning.LearnerLesson }) {
    const pending = lesson.tasks.filter(
        (task) => !lesson.answered_positions.includes(task.position),
    )
    const [offset, setOffset] = useState(0)
    const [error, setError] = useState('')
    const [summary, setSummary] = useState<learning.LessonResult>()
    const task = pending[offset]
    const advance = useCallback(() => setOffset((value) => value + 1), [])
    const finish = useCallback(() => {
        let active = true
        if (lesson.tasks.length) {
            learning
                .completeLesson(lesson.lesson_id)
                .then((result) => {
                    if (active) setSummary(result)
                })
                .catch((reason) => {
                    if (active)
                        setError(
                            reason instanceof Error ? reason.message : 'Не удалось завершить урок',
                        )
                })
        }
        return () => {
            active = false
        }
    }, [lesson])
    useEffect(() => {
        if (!task && !error) return finish()
    }, [task, error, finish])

    if (!lesson.tasks.length)
        return (
            <EmptyState
                icon={<Check size={22} />}
                title="Урок пуст"
                description="В этом уроке нет заданий."
            />
        )
    if (summary)
        return (
            <main className={s.page}>
                <section className={`${s.panel} ${s.lessonSummary}`}>
                    <span className={s.headerIcon}>
                        <Check size={24} />
                    </span>
                    <h1>Урок {lesson.position} завершён</h1>
                    <p>{lesson.module_title}</p>
                    <dl className={s.scoreGrid}>
                        <div>
                            <dt>Верных ответов</dt>
                            <dd className={s.scoreCorrect}>{summary.correct}</dd>
                        </div>
                        <div>
                            <dt>Неверных ответов</dt>
                            <dd className={s.scoreIncorrect}>{summary.incorrect}</dd>
                        </div>
                    </dl>
                    <Link
                        className={s.startLesson}
                        to={`/learning/modules/${lesson.module_id}`}
                        replace
                    >
                        К учебному плану <ArrowRight size={17} />
                    </Link>
                </section>
            </main>
        )
    if (!task)
        return (
            <main className={s.page}>
                {error ? (
                    <>
                        <Alert tone="danger">{error}</Alert>
                        <Button onClick={() => setError('')}>Повторить завершение урока</Button>
                    </>
                ) : (
                    <Loader />
                )}
            </main>
        )
    return (
        <main className={s.page}>
            <header className={s.header}>
                <div>
                    <span className={s.eyebrow}>
                        УРОК {lesson.position} ИЗ {lesson.lesson_count}
                    </span>
                    <h1>{lesson.module_title}</h1>
                    <p>
                        Задание {lesson.tasks.indexOf(task) + 1} из {lesson.tasks.length}
                    </p>
                </div>
                <span className={s.headerIcon}>
                    <BookOpen size={24} />
                </span>
            </header>
            <LessonQuestion key={task.position} lesson={lesson} task={task} advance={advance} />
        </main>
    )
}

function LessonQuestion({
    lesson,
    task,
    advance,
}: {
    lesson: learning.LearnerLesson
    task: learning.LearnerTask
    advance: () => void
}) {
    const profile = useSessionProfile()
    const isAdmin = Boolean(profile?.permissions.includes('admin.panel'))
    const timedTask = useMemo(
        () => new learning.TimedTask({ lessonId: lesson.lesson_id, position: task.position }),
        [lesson.lesson_id, task.position],
    )
    const locked = useRef(false)
    const [response, setResponse] = useState('')
    const [result, setResult] = useState<learning.LearnerTaskAnswer>()
    const [error, setError] = useState('')
    const [submitting, setSubmitting] = useState(false)
    const disabled = submitting || Boolean(result)
    const choiceMode = task.exercise_type.startsWith('choice_')
    const listening =
        task.exercise_type === 'listen_source' || task.exercise_type === 'listen_target'
    const answerIsTerm =
        task.exercise_type === 'listen_source' || task.exercise_type.endsWith('_target_to_source')
    const answerCode = answerIsTerm ? lesson.source_code : lesson.target_code
    const promptCode = answerIsTerm ? lesson.target_code : lesson.source_code
    const play = useCallback(() => {
        if (task.audio_text) speak(task.audio_text, answerCode)
    }, [task.audio_text, answerCode])

    useEffect(() => {
        timedTask.startedAt()
    }, [timedTask])

    useEffect(() => {
        if (!listening) return
        play()
        return () => window.speechSynthesis?.cancel()
    }, [listening, play])
    useEffect(() => {
        if (!result) return
        const timer = window.setTimeout(advance, 2000)
        return () => window.clearTimeout(timer)
    }, [result, advance])

    const submit = useCallback(
        async (value: string, choiceId?: number) => {
            if (locked.current || (!choiceId && !value.trim())) return
            locked.current = true
            setResponse(value)
            setSubmitting(true)
            setError('')
            try {
                const elapsed = timedTask.elapsedSeconds()
                const answer = await learning.answer(
                    lesson.lesson_id,
                    task.position,
                    value,
                    elapsed,
                    isAdmin,
                    choiceId,
                )
                timedTask.complete()
                setResult(answer)
            } catch (reason) {
                locked.current = false
                setError(reason instanceof Error ? reason.message : 'Не удалось проверить ответ')
            } finally {
                setSubmitting(false)
            }
        },
        [isAdmin, lesson.lesson_id, task.position, timedTask],
    )

    useEffect(() => {
        if (!choiceMode || disabled) return
        const onKey = (event: KeyboardEvent) => {
            if (
                event.repeat ||
                event.ctrlKey ||
                event.metaKey ||
                event.altKey ||
                !/^[1-4]$/.test(event.key)
            )
                return
            const choice = task.choices[Number(event.key) - 1]
            if (choice) {
                event.preventDefault()
                void submit(choice.text, choice.id)
            }
        }
        window.addEventListener('keydown', onKey)
        return () => window.removeEventListener('keydown', onKey)
    }, [choiceMode, disabled, submit, task])

    const side = answerIsTerm ? 'ТЕРМИН' : 'ПЕРЕВОД'
    const modeLabel = listening
        ? `АУДИРОВАНИЕ · ${languageName(answerCode)}`
        : `${choiceMode ? 'ВЫБЕРИ' : 'НАПИШИ'} ${side} · ${languageName(promptCode)} → ${languageName(answerCode)}`

    return (
        <section className={s.panel}>
            <div className={s.lessonTask}>
                <span className={s.eyebrow}>{modeLabel}</span>
                <div className={s.prompt}>
                    {listening ? (
                        <Button variant="secondary" iconLeft={<Volume2 size={16} />} onClick={play}>
                            Прослушать
                        </Button>
                    ) : (
                        <h2 lang={promptCode}>{task.prompt}</h2>
                    )}
                </div>
                <p className={s.exerciseHint}>
                    {choiceMode
                        ? 'Выбери вариант мышью или клавишей с его номером'
                        : listening
                          ? 'Напиши услышанное'
                          : `Введи ${answerIsTerm ? 'термин' : 'перевод'} и нажми Enter`}
                </p>
                <div className={s.responseArea}>
                    {choiceMode ? (
                        <div className={s.choiceList}>
                            {task.choices.map((choice, i) => {
                                const selected = choice.text === response
                                const status = selected
                                    ? result
                                        ? result.is_correct
                                            ? s.choiceCorrect
                                            : s.choiceWrong
                                        : submitting
                                          ? s.choiceSelected
                                          : ''
                                    : result &&
                                        !result.is_correct &&
                                        choice.text === result.correct_answer
                                      ? s.choiceRevealed
                                      : ''
                                return (
                                    <button
                                        type="button"
                                        className={[s.choice, status].join(' ')}
                                        key={choice.id}
                                        disabled={disabled}
                                        onClick={() => void submit(choice.text, choice.id)}
                                    >
                                        <span className={s.choiceHotkey}>{i + 1}</span>
                                        <span lang={answerCode}>{choice.text}</span>
                                    </button>
                                )
                            })}
                            <span className={s.srOnly} role="status">
                                {result &&
                                    (result.is_correct
                                        ? 'Верно'
                                        : 'Неверно. Правильный ответ — ' + result.correct_answer)}
                            </span>
                        </div>
                    ) : (
                        <form
                            className={s.writeForm}
                            onSubmit={(event) => {
                                event.preventDefault()
                                void submit(response)
                            }}
                        >
                            <Input
                                autoFocus
                                autoComplete="off"
                                spellCheck={false}
                                lang={answerCode}
                                aria-label="Ваш ответ"
                                className={[
                                    s.answerInput,
                                    result
                                        ? result.is_correct
                                            ? s.answerCorrect
                                            : s.answerWrong
                                        : '',
                                ].join(' ')}
                                value={response}
                                readOnly={disabled}
                                onChange={(event) => setResponse(event.target.value)}
                                onKeyDown={(event) => {
                                    if (
                                        event.key === 'Enter' &&
                                        (event.repeat || event.nativeEvent.isComposing)
                                    )
                                        event.preventDefault()
                                }}
                                placeholder="Напишите ответ"
                            />
                            <div className={s.answerFeedback} role="status">
                                {!result ? (
                                    <Button
                                        type="submit"
                                        variant="primary"
                                        disabled={!response.trim() || submitting}
                                    >
                                        Ответить
                                    </Button>
                                ) : result.is_correct ? (
                                    <span className={s.good}>
                                        <Check size={18} />
                                        Верно
                                    </span>
                                ) : (
                                    <span className={s.bad}>
                                        <X size={18} />
                                        Неверно. Правильно — {result.correct_answer}
                                    </span>
                                )}
                            </div>
                        </form>
                    )}
                </div>
                {isAdmin && (
                    <div className={s.adminMetricsSlot}>
                        <div
                            className={s.adminMetrics}
                            style={{ visibility: result?.quality == null ? 'hidden' : 'visible' }}
                        >
                            <span>
                                Время <strong>{result?.elapsed_sec?.toFixed(2) ?? '0.00'} с</strong>
                            </span>
                            <span>
                                Q <strong>{result?.quality?.toFixed(2) ?? '0.00'} / 5</strong>
                            </span>
                            <span>
                                θ (вес модели){' '}
                                <strong>{result?.weight_used?.toFixed(2) ?? '1.00'}</strong>
                            </span>
                        </div>
                    </div>
                )}
                {result && (
                    <p className={s.exerciseHint} role="status">
                        Состояние смысла:{' '}
                        {result.progress_state === 'READY'
                            ? 'готов к экзамену'
                            : result.progress_state === 'LEARNING'
                              ? 'изучается'
                              : result.progress_state.toLowerCase()}
                    </p>
                )}
                {error && <Alert tone="danger">{error}</Alert>}
            </div>
        </section>
    )
}

export function LessonPreviewPage() {
    const { lessonId = '0' } = useParams()
    const id = Number(lessonId)
    const [page, setPage] = useState(1)
    const load = useCallback(
        (signal: AbortSignal) => learning.lessonPreview(id, page, signal),
        [id, page],
    )
    const data = useResource(load)
    if (data.loading)
        return (
            <main className={s.page}>
                <Loader />
            </main>
        )
    if (data.error)
        return (
            <main className={s.page}>
                <Alert tone="danger" title="Не удалось открыть список слов">
                    {data.error}
                </Alert>
                <Button onClick={data.reload}>Повторить загрузку</Button>
            </main>
        )
    const lesson = data.data!
    return (
        <main className={s.page}>
            <Link className={s.back} to={`/learning/modules/${lesson.module_id}`}>
                <ArrowLeft size={15} /> К учебному плану
            </Link>
            <header className={s.header}>
                <div>
                    <span className={s.eyebrow}>
                        ПЕРЕД УРОКОМ · УРОК {lesson.position} ИЗ {lesson.lesson_count}
                    </span>
                    <h1>{lesson.module_title}</h1>
                    <p>Просмотрите слова и переводы перед заданиями.</p>
                </div>
                <span className={s.headerIcon}>
                    <BookOpen size={24} />
                </span>
            </header>
            <section className={s.panel}>
                <div className={s.wordTable}>
                    <div className={s.wordTableHead}>
                        <span>Перевод · {languageName(lesson.target_code)}</span>
                        <span>Термин · {languageName(lesson.source_code)}</span>
                    </div>
                    <>
                        {lesson.words.map((word, index) => (
                            <div className={s.wordRow} key={`${index}-${word.term}`}>
                                <span lang={lesson.target_code}>{word.translation}</span>
                                <span lang={lesson.source_code}>{word.term}</span>
                            </div>
                        ))}
                    </>
                    <PageControls meta={lesson.words_meta} onChange={setPage} />
                </div>
                <Link className={s.startLesson} to={`/learning/lessons/${lesson.lesson_id}`}>
                    Начать урок <ArrowRight size={17} />
                </Link>
            </section>
        </main>
    )
}

export function LearningHistoryPage() {
    const { id = '0' } = useParams()
    const moduleId = Number(id)
    const [pages, setPages] = useState({ sessions_page: 1, exam_attempts_page: 1 })
    const load = useCallback(
        (signal: AbortSignal) => learning.history(moduleId, pages, signal),
        [moduleId, pages],
    )
    const data = useResource(load)
    const profile = useSessionProfile()
    const isAdmin = Boolean(profile?.permissions.includes('admin.panel'))
    if (data.loading)
        return (
            <main className={s.page}>
                <Loader />
            </main>
        )
    if (data.error)
        return (
            <main className={s.page}>
                <Alert tone="danger" title="Не удалось открыть историю">
                    {data.error}
                </Alert>
                <Button onClick={data.reload}>Повторить загрузку</Button>
            </main>
        )
    const history = data.data!
    return (
        <main className={s.page}>
            <Link className={s.back} to={`/learning/modules/${moduleId}`}>
                <ArrowLeft size={15} /> К учебному плану
            </Link>
            <header className={s.header}>
                <div>
                    <span className={s.eyebrow}>ИСТОРИЯ ПРОХОЖДЕНИЙ</span>
                    <h1>Ответы по модулю</h1>
                    <p>Сохранённые ответы и правильные варианты.</p>
                </div>
                <span className={s.headerIcon}>
                    <Clock3 size={24} />
                </span>
            </header>
            {!history.sessions.length && !history.exam_attempts.length ? (
                <EmptyState
                    icon={<Clock3 size={22} />}
                    title="История пока пуста"
                    description="Она появится после первого ответа в уроке или экзамене."
                />
            ) : (
                <div className={s.historySessions}>
                    {history.exam_attempts.map((attempt) => (
                        <section className={s.panel} key={`exam-${attempt.result.session_id}`}>
                            <div className={s.historySessionHead}>
                                <h2>Экзамен · {attempt.result.passed ? 'сдан' : 'не сдан'}</h2>
                                <span>{new Date(attempt.finished_at).toLocaleString('ru-RU')}</span>
                            </div>
                            <p>
                                Результат {Math.round(attempt.result.score * 100)}% · порог{' '}
                                {Math.round(attempt.result.pass_threshold * 100)}% · верных{' '}
                                {attempt.result.correct} из {attempt.result.total}
                            </p>
                            <PagedList items={attempt.result.answers}>
                                {(rows) => (
                                    <>
                                        {rows.map((answer) => (
                                            <article
                                                className={s.historyAnswer}
                                                key={answer.sequence_no}
                                            >
                                                <div>
                                                    <span className={s.eyebrow}>
                                                        ВОПРОС {answer.sequence_no}
                                                    </span>
                                                    <h3>{answer.term}</h3>
                                                    <p>
                                                        Твой ответ:{' '}
                                                        <strong>
                                                            {answer.response_text || 'нет ответа'}
                                                        </strong>
                                                    </p>
                                                    <p>
                                                        Правильно:{' '}
                                                        <strong>{answer.correct_answer}</strong>
                                                    </p>
                                                </div>
                                                <span
                                                    className={
                                                        answer.is_correct
                                                            ? s.historyCorrect
                                                            : s.historyWrong
                                                    }
                                                >
                                                    {answer.is_correct ? 'Верно' : 'Неверно'}
                                                </span>
                                                {isAdmin && (
                                                    <div className={s.historyDiagnostics}>
                                                        <span>
                                                            Время{' '}
                                                            <strong>
                                                                {answer.elapsed_sec.toFixed(2)} с
                                                            </strong>
                                                        </span>
                                                        <span>
                                                            Q{' '}
                                                            <strong>
                                                                {answer.quality.toFixed(2)}
                                                            </strong>
                                                        </span>
                                                    </div>
                                                )}
                                            </article>
                                        ))}
                                    </>
                                )}
                            </PagedList>
                        </section>
                    ))}
                    <PageControls
                        meta={history.exam_attempts_meta}
                        onChange={(value) => setPages({ ...pages, exam_attempts_page: value })}
                    />
                    {history.sessions.map((session) => (
                        <section className={s.panel} key={session.session_id}>
                            <div className={s.historySessionHead}>
                                <h2>Урок {session.lesson_position}</h2>
                                <span>{new Date(session.started_at).toLocaleString('ru-RU')}</span>
                            </div>
                            <PagedList items={session.answers}>
                                {(rows) => (
                                    <>
                                        {rows.map((answer) => (
                                            <article
                                                className={s.historyAnswer}
                                                key={answer.sequence_no}
                                            >
                                                <div>
                                                    <span className={s.eyebrow}>
                                                        ЗАДАНИЕ {answer.sequence_no}
                                                    </span>
                                                    <h3>{answer.term}</h3>
                                                    <p>
                                                        Твой ответ:{' '}
                                                        <strong>
                                                            {answer.response_text?.trim() ||
                                                                'нет ответа'}
                                                        </strong>
                                                    </p>
                                                    <p>
                                                        Правильно:{' '}
                                                        <strong>{answer.correct_answer}</strong>
                                                    </p>
                                                </div>
                                                <span
                                                    className={
                                                        answer.is_correct
                                                            ? s.historyCorrect
                                                            : s.historyWrong
                                                    }
                                                >
                                                    {answer.is_correct ? 'Верно' : 'Неверно'}
                                                </span>
                                                {isAdmin && (
                                                    <div className={s.historyDiagnostics}>
                                                        <span>
                                                            Время{' '}
                                                            <strong>
                                                                {answer.elapsed_sec.toFixed(2)} с
                                                            </strong>
                                                        </span>
                                                        <span>
                                                            Q{' '}
                                                            <strong>
                                                                {answer.quality.toFixed(2)}
                                                            </strong>
                                                        </span>
                                                        <span>
                                                            θ (вес модели){' '}
                                                            <strong>
                                                                {answer.weight_used.toFixed(2)}
                                                            </strong>
                                                        </span>
                                                    </div>
                                                )}
                                            </article>
                                        ))}
                                    </>
                                )}
                            </PagedList>
                        </section>
                    ))}
                    <PageControls
                        meta={history.sessions_meta}
                        onChange={(value) => setPages({ ...pages, sessions_page: value })}
                    />
                </div>
            )}
        </main>
    )
}
