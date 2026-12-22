import { PagedList } from '../../components/ui/PagedList'
import { PageControls } from '../../components/ui/PageControls'
import { useCallback, useState } from 'react'
import { Link, useParams } from 'react-router-dom'
import { Alert, Button, EmptyState, ListGroup, ListRow, Loader } from '../../components/ui'
import { useResource } from '../../hooks/useResource'
import {
    getLearner,
    saveStats,
    saveSettings,
    getModule,
    getAnswers,
    type Answer,
    type ModuleDetails,
} from '../../services/admin/learning-admin-service'
import { EditForm, TextField } from './EducationForms'
import { field } from './form-data'
import { useSessionProfile } from '../../hooks/useSessionProfile'
import s from './Admin.module.css'

export default function LearningPage() {
    const { id } = useParams()
    const profile = useSessionProfile()
    if (!id)
        return (
            <EmptyState
                title="Выберите пользователя"
                description="На странице пользователя откройте его учебные данные."
                action={<Link to="/admin/users">Перейти к пользователям</Link>}
            />
        )
    return (
        <LearnerPage
            key={id}
            id={id}
            editable={Boolean(profile?.permissions.includes('users.write'))}
        />
    )
}

const counters = [
    ['exam_streak', 'Текущая серия экзаменов'],
    ['max_exam_streak', 'Лучшая серия экзаменов'],
    ['day_streak', 'Текущая серия дней'],
    ['max_day_streak', 'Лучшая серия дней'],
    ['skips_left', 'Осталось пропусков'],
] as const

function LearnerPage({ id, editable }: { id: string; editable: boolean }) {
    const [pages, setPages] = useState({ modules_page: 1, sessions_page: 1, progress_page: 1 })
    const load = useCallback((signal: AbortSignal) => getLearner(id, signal, pages), [id, pages])
    const result = useResource(load, { keepPreviousFor: id })
    const data = result.data
    const [detail, setDetail] = useState<{ kind: 'modules' | 'sessions'; id: number }>()
    return (
        <section className={s.section}>
            <Link to={'/admin/users/' + id}>К карточке пользователя</Link>
            <header className={s.sectionBar}>
                <div>
                    <h2>Учебные данные</h2>
                    <p>Пользователь №{id}</p>
                </div>
            </header>
            {result.loading && <Loader />}
            {result.error && <Alert tone="danger">{result.error}</Alert>}
            {data && (
                <>
                    <div className={s.grid}>
                        {editable ? (
                            <>
                                <EditForm
                                    title="Статистика"
                                    reload={result.reload}
                                    save={(form) =>
                                        saveStats(id, {
                                            ...Object.fromEntries(
                                                counters.map(([key]) => [
                                                    key,
                                                    Number(field(form, key)),
                                                ]),
                                            ),
                                            last_activity_date:
                                                field(form, 'last_activity_date') || null,
                                        })
                                    }
                                >
                                    {counters.map(([key, label]) => (
                                        <TextField
                                            key={key}
                                            name={key}
                                            label={label}
                                            type="number"
                                            min={0}
                                            max={key === 'skips_left' ? 3 : 4294967295}
                                            value={data.stats[key]}
                                        />
                                    ))}
                                    <TextField
                                        name="last_activity_date"
                                        label="Последняя активность"
                                        type="date"
                                        optional
                                        value={data.stats.last_activity_date ?? ''}
                                    />
                                </EditForm>
                                <EditForm
                                    title="Настройки обучения"
                                    reload={result.reload}
                                    save={(form) =>
                                        saveSettings(id, {
                                            avg_time_sec: field(form, 'avg_time_sec'),
                                            time_factor: field(form, 'time_factor'),
                                            iterations: Number(field(form, 'iterations')),
                                            pass_threshold: field(form, 'pass_threshold'),
                                        })
                                    }
                                >
                                    <TextField
                                        name="avg_time_sec"
                                        label="Среднее время (с)"
                                        value={data.settings.avg_time_sec}
                                        type="number"
                                        min={0.001}
                                        step="0.001"
                                    />
                                    <TextField
                                        name="time_factor"
                                        label="Коэффициент времени"
                                        value={data.settings.time_factor}
                                        type="number"
                                        min={0.001}
                                        step="0.001"
                                    />
                                    <TextField
                                        name="iterations"
                                        label="Число встреч"
                                        value={data.settings.iterations}
                                        type="number"
                                        min={3}
                                        max={12}
                                    />
                                    <TextField
                                        name="pass_threshold"
                                        label="Порог экзамена (0–1)"
                                        value={data.settings.pass_threshold}
                                        type="number"
                                        min={0}
                                        max={1}
                                        step="0.0001"
                                    />
                                </EditForm>
                            </>
                        ) : (
                            <>
                                <section className={s.card}>
                                    <h3>Статистика</h3>
                                    <dl>
                                        {counters.map(([key, label]) => (
                                            <div key={key}>
                                                <dt>{label}</dt>
                                                <dd>{data.stats[key]}</dd>
                                            </div>
                                        ))}
                                        <dt>Последняя активность</dt>
                                        <dd>{data.stats.last_activity_date ?? '—'}</dd>
                                    </dl>
                                </section>
                                <section className={s.card}>
                                    <h3>Настройки обучения</h3>
                                    <dl>
                                        <dt>Среднее время</dt>
                                        <dd>{data.settings.avg_time_sec} с</dd>
                                        <dt>Коэффициент времени</dt>
                                        <dd>{data.settings.time_factor}</dd>
                                        <dt>Число встреч</dt>
                                        <dd>{data.settings.iterations}</dd>
                                        <dt>Порог экзамена</dt>
                                        <dd>{data.settings.pass_threshold}</dd>
                                    </dl>
                                </section>
                            </>
                        )}
                    </div>
                    <div className={s.grid}>
                        <section className={s.card}>
                            <h3>Модули</h3>
                            {data.modules.length ? (
                                <ListGroup>
                                    {data.modules.map((m) => (
                                        <ListRow
                                            key={m.module_id}
                                            title={m.title}
                                            subtitle={`№${m.position} · ${m.iterations} встреч`}
                                            trailing={
                                                <Button
                                                    size="sm"
                                                    onClick={() =>
                                                        setDetail({
                                                            kind: 'modules',
                                                            id: m.module_id,
                                                        })
                                                    }
                                                >
                                                    Состав
                                                </Button>
                                            }
                                        />
                                    ))}
                                </ListGroup>
                            ) : (
                                <p>Модулей пока нет.</p>
                            )}
                            <PageControls
                                meta={data.modules_meta}
                                onChange={(value) => setPages({ ...pages, modules_page: value })}
                            />
                        </section>
                        <section className={s.card}>
                            <h3>Попытки</h3>
                            {data.sessions.length ? (
                                <ListGroup>
                                    {data.sessions.map((session) => (
                                        <ListRow
                                            key={session.session_id}
                                            title={
                                                session.exam_module_id
                                                    ? 'Экзамен модуля №' + session.exam_module_id
                                                    : session.lesson_id
                                                      ? 'Урок №' + session.lesson_id
                                                      : 'Повторение'
                                            }
                                            subtitle={new Date(session.started_at).toLocaleString(
                                                'ru',
                                            )}
                                            meta={
                                                session.passed === true
                                                    ? 'Сдан'
                                                    : session.passed === false
                                                      ? 'Не сдан'
                                                      : session.finished_at
                                                        ? 'Завершён'
                                                        : 'В процессе'
                                            }
                                            trailing={
                                                <Button
                                                    size="sm"
                                                    onClick={() =>
                                                        setDetail({
                                                            kind: 'sessions',
                                                            id: session.session_id,
                                                        })
                                                    }
                                                >
                                                    Ответы
                                                </Button>
                                            }
                                        />
                                    ))}
                                </ListGroup>
                            ) : (
                                <p>Попыток пока нет.</p>
                            )}
                            <PageControls
                                meta={data.sessions_meta}
                                onChange={(value) => setPages({ ...pages, sessions_page: value })}
                            />
                        </section>
                    </div>
                    {detail && (
                        <LearningDetail
                            key={detail.kind + detail.id}
                            detail={detail}
                            close={() => setDetail(undefined)}
                        />
                    )}
                    <section className={s.card}>
                        <h3>Прогресс по блокам</h3>
                        {data.progress.length ? (
                            <ListGroup>
                                {data.progress.map((block) => (
                                    <ListRow
                                        key={block.block_id}
                                        title={`Блок №${block.block_id} · ${block.state}`}
                                        subtitle={`Вес ${block.current_weight} · повторение ${block.due_date ?? 'не назначено'}`}
                                    />
                                ))}
                            </ListGroup>
                        ) : (
                            <p>Записей пока нет.</p>
                        )}
                        <PageControls
                            meta={data.progress_meta}
                            onChange={(value) => setPages({ ...pages, progress_page: value })}
                        />
                    </section>
                </>
            )}
        </section>
    )
}

function LearningDetail({
    detail,
    close,
}: {
    detail: { kind: 'modules' | 'sessions'; id: number }
    close: () => void
}) {
    const [page, setPage] = useState(1)
    const load = useCallback(
        (signal: AbortSignal) =>
            detail.kind === 'modules'
                ? getModule(detail.id, page, signal)
                : getAnswers(detail.id, page, signal),
        [detail.kind, detail.id, page],
    )
    const item = useResource<
        ModuleDetails | import('../../api/contracts').PaginatedResponse<Answer>
    >(load)
    return (
        <section className={s.card} aria-live="polite">
            <div className={s.sectionBar}>
                <h3>
                    {detail.kind === 'modules' ? 'Состав модуля' : 'Ответы попытки'} №{detail.id}
                </h3>
                <Button onClick={close}>Закрыть</Button>
            </div>
            {item.loading && <Loader />}
            {item.error && <Alert tone="danger">{item.error}</Alert>}
            {item.data && 'meta' in item.data ? (
                <>
                    {item.data.data.length ? (
                        <ListGroup>
                            {item.data.data.map((answer) => (
                                <ListRow
                                    key={answer.sequence_no}
                                    title={answer.response_text ?? 'Без текстового ответа'}
                                    subtitle={`Блок №${answer.block_id} · ${answer.elapsed_sec} с · качество ${answer.quality}`}
                                    meta={answer.is_correct ? 'Верно' : 'Неверно'}
                                />
                            ))}
                        </ListGroup>
                    ) : (
                        <p>На этой странице ответов нет.</p>
                    )}
                    <PageControls meta={item.data.meta} onChange={setPage} />
                </>
            ) : (
                item.data && (
                    <>
                        <ModuleOutline data={item.data} />
                        <PageControls meta={item.data.lessons_meta} onChange={setPage} />
                    </>
                )
            )}
        </section>
    )
}

function ModuleOutline({ data }: { data: ModuleDetails }) {
    const tasksByLesson = new Map<number, number>()
    for (const task of data.tasks)
        tasksByLesson.set(task.lesson_id, (tasksByLesson.get(task.lesson_id) ?? 0) + 1)
    return (
        <>
            <p>
                {data.module.title} · Порог экзамена {data.exam?.pass_threshold ?? '—'}
            </p>
            <PagedList items={data.decks}>
                {(rows) => <p>Словари {rows.map((d) => `№${d.deck_id}`).join(', ') || '—'}</p>}
            </PagedList>
            <ListGroup>
                {data.lessons.map((l) => (
                    <ListRow
                        key={l.lesson_id}
                        title={`Урок ${l.position}`}
                        meta={`Заданий ${tasksByLesson.get(l.lesson_id) ?? 0}`}
                    />
                ))}
            </ListGroup>
        </>
    )
}
