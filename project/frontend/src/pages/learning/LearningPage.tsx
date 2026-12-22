import { useEffect, useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { ArrowRight, BookOpen, Clock3, GraduationCap, Plus, Sparkles } from 'lucide-react'
import { Alert, Button, Field, Loader, ProgressBar, Select } from '../../components/ui'
import * as learning from '../../services/learning/learning-service'
import { useSessionProfile } from '../../hooks/useSessionProfile'
import s from './LearningPage.module.css'

function duration(seconds: number) {
    const minutes = Math.floor(seconds / 60),
        rest = seconds % 60
    return minutes ? `${minutes} мин ${rest ? `${rest} сек` : ''}`.trim() : `${rest} сек`
}

export default function LearningPage() {
    const profile = useSessionProfile()
    const navigate = useNavigate()
    const [decks, setDecks] = useState<learning.Deck[]>([])
    const [modules, setModules] = useState<learning.LearnerModule[]>([])
    const [loading, setLoading] = useState(true)
    const [revision, setRevision] = useState(0)
    const [deckId, setDeckId] = useState('')
    const [preview, setPreview] = useState<learning.ModulePreview>()
    const [showCreate, setShowCreate] = useState(false)
    const [error, setError] = useState('')
    const [busy, setBusy] = useState(false)

    useEffect(() => {
        const controller = new AbortController()
        void Promise.all([
            learning.listDecks(controller.signal),
            learning.modules(controller.signal),
        ])
            .then(([deckResult, moduleResult]) => {
                setDecks(deckResult.data)
                setModules(moduleResult)
            })
            .catch((reason) => {
                if (!controller.signal.aborted)
                    setError(
                        reason instanceof Error ? reason.message : 'Не удалось загрузить обучение',
                    )
            })
            .finally(() => {
                if (!controller.signal.aborted) setLoading(false)
            })
        return () => controller.abort()
    }, [revision])

    useEffect(() => {
        if (!deckId) return
        const controller = new AbortController()
        void learning
            .preview(Number(deckId), controller.signal)
            .then(setPreview)
            .catch((reason) => {
                if (!controller.signal.aborted)
                    setError(
                        reason instanceof Error ? reason.message : 'Не удалось рассчитать план',
                    )
            })
        return () => controller.abort()
    }, [deckId])

    async function begin() {
        if (!preview || busy) return
        setBusy(true)
        setError('')
        try {
            const started = await learning.start(Number(deckId))
            navigate(`/learning/modules/${started.module_id}`)
        } catch (reason) {
            setError(reason instanceof Error ? reason.message : 'Не удалось создать модуль')
        } finally {
            setBusy(false)
        }
    }

    if (loading)
        return (
            <main className={s.page}>
                <Loader />
            </main>
        )
    const availableDecks = decks.filter(
        (deck) => (deck.owner_id === profile?.id || deck.subscribed) && !deck.used_in_learning,
    )
    const moduleProgress = (module: learning.LearnerModule) => {
        const completed = module.lessons.filter((lesson) => lesson.completed).length
        const total = module.lessons.length
        return { completed, total, percent: total ? Math.round((completed / total) * 100) : 0 }
    }

    return (
        <main className={s.page}>
            <header className={s.header}>
                <div>
                    <span className={s.eyebrow}>ВАШИ УЧЕБНЫЕ МАРШРУТЫ</span>
                    <h1>Обучение</h1>
                    <p>Выберите модуль и продолжите с ближайшего открытого урока.</p>
                </div>
                <span className={s.headerIcon}>
                    <GraduationCap size={24} />
                </span>
            </header>
            {error && (
                <Alert
                    tone="danger"
                    title="Не удалось подготовить обучение"
                    action={
                        <Button
                            variant="secondary"
                            onClick={() => {
                                setError('')
                                setLoading(true)
                                setRevision((value) => value + 1)
                            }}
                        >
                            Повторить
                        </Button>
                    }
                >
                    {error}
                </Alert>
            )}

            <section className={s.moduleSection}>
                <div className={s.moduleSectionHead}>
                    <div>
                        <h2>Учебные модули</h2>
                        <p>Каждый модуль — отдельный маршрут по словарю.</p>
                    </div>
                    {availableDecks.length > 0 && (
                        <Button
                            variant="primary"
                            iconLeft={<Plus size={16} />}
                            onClick={() => {
                                setShowCreate((value) => !value)
                                setError('')
                            }}
                        >
                            {showCreate ? 'Закрыть' : 'Создать модуль'}
                        </Button>
                    )}
                </div>

                {modules.length ? (
                    <div className={s.moduleCards}>
                        {modules.map((module) => {
                            const progress = moduleProgress(module)
                            const next = module.lessons.find(
                                (lesson) => !lesson.completed && lesson.is_available,
                            )
                            return (
                                <Link
                                    className={s.moduleCard}
                                    key={module.module_id}
                                    to={`/learning/modules/${module.module_id}`}
                                >
                                    <div className={s.moduleCardTop}>
                                        <span className={s.moduleCardIcon}>
                                            <BookOpen size={19} />
                                        </span>
                                        <span className={s.modulePercent}>{progress.percent}%</span>
                                    </div>
                                    <h3>{module.title}</h3>
                                    <p>
                                        {progress.completed} из {progress.total} уроков завершено
                                    </p>
                                    <ProgressBar
                                        className={s.moduleProgress}
                                        value={progress.completed}
                                        max={progress.total || 1}
                                        size="sm"
                                        tone={progress.percent === 100 ? 'success' : 'accent'}
                                        label={`Прогресс ${module.title}: ${progress.percent}%`}
                                    />
                                    <span className={s.moduleCardAction}>
                                        {next
                                            ? `Продолжить · урок ${next.position}`
                                            : 'Маршрут завершён'}{' '}
                                        <ArrowRight size={16} />
                                    </span>
                                </Link>
                            )
                        })}
                    </div>
                ) : (
                    !availableDecks.length && (
                        <Alert tone="info" title="Пока нет доступных словарей">
                            Добавьте словарь в библиотеку, чтобы создать учебный модуль.
                        </Alert>
                    )
                )}

                {showCreate && availableDecks.length > 0 && (
                    <section className={s.createModule}>
                        <div className={s.createHeading}>
                            <span>
                                <Sparkles size={18} />
                            </span>
                            <div>
                                <h3>Новый учебный модуль</h3>
                                <p>
                                    Выберите словарь, который ещё не используется в другом модуле.
                                </p>
                            </div>
                        </div>
                        <Field label="Словарь" htmlFor="learning-deck">
                            <Select
                                id="learning-deck"
                                value={deckId}
                                onChange={(event) => {
                                    setDeckId(event.target.value)
                                    setPreview(undefined)
                                    setError('')
                                }}
                            >
                                <option value="">Выберите словарь</option>
                                {availableDecks.map((deck) => (
                                    <option key={deck.deck_id} value={deck.deck_id}>
                                        {deck.title} · {deck.card_count} карточек
                                        {deck.subscribed && deck.owner_id !== profile?.id
                                            ? ' · подписка'
                                            : ''}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        {preview && (
                            <div className={s.preview}>
                                <div className={s.previewHeading}>
                                    <span>
                                        <BookOpen size={18} />
                                    </span>
                                    <div>
                                        <h2>{preview.deck_title}</h2>
                                        <p>
                                            Порог экзамена{' '}
                                            {Math.round(preview.pass_threshold * 100)}% · ответ до{' '}
                                            {Math.round(preview.max_answer_seconds)} сек учитывается
                                            в оценке
                                        </p>
                                    </div>
                                </div>
                                <div className={s.metrics}>
                                    <div>
                                        <BookOpen size={17} />
                                        <strong>{preview.meaning_count}</strong>
                                        <span>смыслов</span>
                                    </div>
                                    <div>
                                        <Clock3 size={17} />
                                        <strong>{duration(preview.estimated_seconds)}</strong>
                                        <span>примерное время</span>
                                    </div>
                                    <div>
                                        <GraduationCap size={17} />
                                        <strong>{preview.iterations}</strong>
                                        <span>встреч до экзамена</span>
                                    </div>
                                </div>
                                <div className={s.lessonPlan}>
                                    <strong>Маршрут</strong>
                                    <span>
                                        {preview.lesson_sizes
                                            .map(
                                                (size, index) =>
                                                    `Урок ${index + 1} · ${size} заданий`,
                                            )
                                            .join('  ·  ')}
                                    </span>
                                    <small>В конце: экзамен на {preview.exam_size} вопросов</small>
                                </div>
                                <Button
                                    variant="primary"
                                    loading={busy}
                                    onClick={() => void begin()}
                                >
                                    Создать маршрут
                                </Button>
                            </div>
                        )}
                    </section>
                )}
                {!modules.length && availableDecks.length > 0 && !showCreate && (
                    <p className={s.emptyModuleHint}>
                        Выберите «Создать модуль», чтобы превратить словарь в последовательность
                        уроков.
                    </p>
                )}
            </section>
        </main>
    )
}
