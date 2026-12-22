import { PagedList } from '../../components/ui/PagedList'
import { PageControls } from '../../components/ui/PageControls'
import { usePagination } from '../../hooks/usePagination'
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
    const moduleList = usePagination(learning.modules)
    const deckList = usePagination(learning.listDecks)
    const modules = moduleList.data
    const loading = moduleList.loading || deckList.loading
    const [deckId, setDeckId] = useState('')
    const [preview, setPreview] = useState<learning.ModulePreview>()
    const [showCreate, setShowCreate] = useState(false)
    const [actionError, setError] = useState('')
    const [busy, setBusy] = useState(false)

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
    const availableDecks = deckList.data
    const error = actionError || moduleList.error || deckList.error
    const moduleProgress = (module: learning.ModuleProgress) => {
        const completed = module.completed_lessons
        const total = module.lesson_count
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
                                moduleList.reload()
                                deckList.reload()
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
                            const next = module.next_position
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
                                        {next ? `Продолжить · урок ${next}` : 'Маршрут завершён'}{' '}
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

                <PageControls meta={moduleList.meta} onChange={moduleList.setPage} />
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
                        <PageControls
                            meta={deckList.meta}
                            onChange={(page) => {
                                setDeckId('')
                                setPreview(undefined)
                                deckList.setPage(page)
                            }}
                        />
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
                                    <PagedList
                                        items={preview.lesson_sizes.map(
                                            (size, index) => `Урок ${index + 1} · ${size} заданий`,
                                        )}
                                    >
                                        {(rows) => <span>{rows.join('  ·  ')}</span>}
                                    </PagedList>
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
