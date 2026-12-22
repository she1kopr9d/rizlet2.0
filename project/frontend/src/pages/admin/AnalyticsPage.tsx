import { PagedList } from '../../components/ui/PagedList'
import { PageControls } from '../../components/ui/PageControls'
import { useCallback, useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router-dom'
import { ArrowLeft } from 'lucide-react'
import {
    Alert,
    Button,
    EmptyState,
    Field,
    Loader,
    Pagination,
    Select,
    Tabs,
} from '../../components/ui'
import type { PageLoader } from '../../api/contracts'
import { usePagination } from '../../hooks/usePagination'
import { useResource } from '../../hooks/useResource'
import {
    listUsers,
    loadOverview,
    loadResearch,
    loadUser,
    type Period,
    type Daily,
    type UserSummary,
    type Research,
} from '../../services/admin/analytics-service'
import s from './Admin.module.css'

const dateFormat = new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'short' })
const dateTimeFormat = new Intl.DateTimeFormat('ru-RU', { dateStyle: 'medium', timeStyle: 'short' })
const number = new Intl.NumberFormat('ru-RU', { maximumFractionDigits: 1 })
const periodLabel = (days: number) => `за ${days} дней`
const accuracy = (correct: number, answers: number) => (answers ? (correct / answers) * 100 : 0)
const sec = (value: number | null | undefined) =>
    value == null ? '—' : `${number.format(value)} с`
const percent = (value: number) => `${number.format(value)}%`

function PeriodPicker({ value, onChange }: { value: Period; onChange: (value: Period) => void }) {
    return (
        <Field label="Период" htmlFor="analytics-period" className={s.analyticsPeriod}>
            <Select
                id="analytics-period"
                value={value}
                onChange={(event) => onChange(Number(event.target.value) as Period)}
            >
                <option value={7}>7 дней</option>
                <option value={30}>30 дней</option>
                <option value={90}>90 дней</option>
            </Select>
        </Field>
    )
}

function ActivityChart({ daily, metric }: { daily: Daily[]; metric: 'answers' | 'time' }) {
    if (!daily.length) return <EmptyState compact title="За этот период данных пока нет" />
    const values = daily.map((day) =>
        metric === 'answers' ? day.answers : (day.average_answer_seconds ?? 0),
    )
    const max = Math.max(...values, 1)
    return (
        <div
            className={s.analyticsChart}
            role="img"
            aria-label={metric === 'answers' ? 'Ответы по дням' : 'Среднее время ответа по дням'}
        >
            {daily.map((day, index) => {
                const value = values[index]
                const height = Math.max(3, (value / max) * 100)
                return (
                    <div
                        className={s.analyticsBarColumn}
                        key={day.date}
                        title={`${dateFormat.format(new Date(day.date + 'T12:00:00'))}: ${metric === 'answers' ? `${day.answers} ответов` : sec(day.average_answer_seconds)}`}
                    >
                        <span className={s.analyticsBarValue}>
                            {value ? number.format(value) : ''}
                        </span>
                        <div className={s.analyticsBarTrack}>
                            <span className={s.analyticsBar} style={{ height: `${height}%` }} />
                        </div>
                        {(index === 0 ||
                            index === daily.length - 1 ||
                            index % Math.ceil(daily.length / 6) === 0) && (
                            <span className={s.analyticsBarDate}>
                                {dateFormat.format(new Date(day.date + 'T12:00:00'))}
                            </span>
                        )}
                    </div>
                )
            })}
        </div>
    )
}

function AccuracyChart({ daily }: { daily: Daily[] }) {
    if (!daily.length) return <EmptyState compact title="За этот период данных пока нет" />
    const width = 720,
        left = 36,
        right = 704,
        top = 14,
        bottom = 142
    const points = daily.map((day, index) => {
        const x =
            daily.length === 1
                ? (left + right) / 2
                : left + (index / (daily.length - 1)) * (right - left)
        const value = accuracy(day.correct, day.answers)
        return { x, y: bottom - (value / 100) * (bottom - top), day, value }
    })
    const line = points.map((point) => `${point.x},${point.y}`).join(' ')
    const area = `${left},${bottom} ${line} ${right},${bottom}`
    const latest = points.at(-1)?.value ?? 0
    const first = points[0]?.value ?? 0
    return (
        <div className={s.analyticsLineWrap}>
            <div className={s.analyticsLineSummary}>
                <strong>{percent(latest)}</strong>
                <span>последний день</span>
                <small>
                    {latest - first > 0 ? '+' : ''}
                    {number.format(latest - first)} п.п. за период
                </small>
            </div>
            <svg
                className={s.analyticsLineChart}
                viewBox={`0 0 ${width} 166`}
                preserveAspectRatio="none"
                role="img"
                aria-label="Динамика точности ответов по дням"
            >
                {[0, 50, 100].map((value) => {
                    const y = bottom - (value / 100) * (bottom - top)
                    return (
                        <g key={value}>
                            <line className={s.accuracyGrid} x1={left} x2={right} y1={y} y2={y} />
                            <text className={s.accuracyAxisLabel} x="0" y={y + 4}>
                                {value}%
                            </text>
                        </g>
                    )
                })}
                <polygon className={s.accuracyArea} points={area} />
                <polyline className={s.accuracyLine} points={line} />
                {points.map((point) => (
                    <circle
                        key={point.day.date}
                        className={s.accuracyPoint}
                        cx={point.x}
                        cy={point.y}
                        r="3.5"
                    >
                        <title>
                            {dateFormat.format(new Date(point.day.date + 'T12:00:00'))}:{' '}
                            {percent(point.value)} · {point.day.correct}/{point.day.answers} ответов
                        </title>
                    </circle>
                ))}
            </svg>
            <div className={s.analyticsLineDates}>
                <span>{dateFormat.format(new Date(daily[0].date + 'T12:00:00'))}</span>
                <span>
                    {dateFormat.format(new Date(daily[daily.length - 1].date + 'T12:00:00'))}
                </span>
            </div>
        </div>
    )
}

type ResearchMetric =
    | 'lessons'
    | 'sessions'
    | 'passed_exams'
    | 'answers'
    | 'accuracy'
    | 'average_answer_seconds'
    | 'average_weight_used'
    | 'average_quality'
    | 'elapsed_seconds'
    | 'weight'
    | 'quality'
    | 'correctness'
type ResearchVariable = 'date' | ResearchMetric
const researchLabels: Record<ResearchVariable, string> = {
    date: 'Дата',
    lessons: 'Завершённые уроки',
    sessions: 'Занятия',
    passed_exams: 'Успешные экзамены',
    answers: 'Ответы',
    accuracy: 'Точность ответов',
    average_answer_seconds: 'Среднее время ответа',
    average_weight_used: 'Средний вес ответа',
    average_quality: 'Среднее качество ответа',
    elapsed_seconds: 'Время конкретного ответа',
    weight: 'Вес конкретного ответа',
    quality: 'Качество конкретного ответа',
    correctness: 'Ответ верный (0/1)',
}
const dailyMetrics: ResearchMetric[] = [
    'lessons',
    'sessions',
    'passed_exams',
    'answers',
    'accuracy',
    'average_answer_seconds',
    'average_weight_used',
    'average_quality',
]
const userMetrics = dailyMetrics.filter((metric) => metric !== 'passed_exams')
const answerMetrics: ResearchMetric[] = ['elapsed_seconds', 'weight', 'quality', 'correctness']

function ResearchExplorer({ research }: { research: Research }) {
    const [sample, setSample] = useState<'days' | 'users' | 'answers'>('days')
    const [xVariable, setXVariable] = useState<ResearchVariable>('date')
    const [yVariable, setYVariable] = useState<ResearchMetric>('lessons')
    const metrics =
        sample === 'days' ? dailyMetrics : sample === 'users' ? userMetrics : answerMetrics
    const effectiveX =
        xVariable === 'date' && sample !== 'days'
            ? sample === 'users'
                ? 'lessons'
                : 'elapsed_seconds'
            : xVariable
    const rows =
        sample === 'days'
            ? research.daily.map((row) => ({
                  label: dateFormat.format(new Date(row.date + 'T12:00:00')),
                  xDate: row.date,
                  values: {
                      lessons: row.lessons,
                      sessions: row.sessions,
                      passed_exams: row.passed_exams,
                      answers: row.answers,
                      accuracy: row.answers ? (row.correct / row.answers) * 100 : null,
                      average_answer_seconds: row.average_answer_seconds,
                      average_weight_used: row.average_weight_used,
                      average_quality: row.average_quality,
                  },
              }))
            : sample === 'users'
              ? research.users.map((row) => ({
                    label: `@${row.username}`,
                    values: {
                        lessons: row.lessons,
                        sessions: row.sessions,
                        answers: row.answers,
                        accuracy: row.answers ? (row.correct / row.answers) * 100 : null,
                        average_answer_seconds: row.average_answer_seconds,
                        average_weight_used: row.average_weight_used,
                        average_quality: row.average_quality,
                    },
                }))
              : research.answer_points.map((row) => ({
                    label: dateTimeFormat.format(new Date(row.answered_at)),
                    xDate: row.answered_at,
                    values: {
                        elapsed_seconds: row.elapsed_seconds,
                        weight: row.weight,
                        quality: row.quality,
                        correctness: row.is_correct ? 1 : 0,
                    },
                }))
    const points = rows.flatMap((row, index) => {
        const x = effectiveX === 'date' ? index : row.values[effectiveX as keyof typeof row.values]
        const y = row.values[yVariable as keyof typeof row.values]
        if (x == null || y == null || !Number.isFinite(x) || !Number.isFinite(y)) return []
        return [{ x, y, label: row.label }]
    })
    const numericX = effectiveX !== 'date'
    const xMin = numericX ? Math.min(...points.map((point) => point.x), 0) : 0
    const xMax = numericX
        ? Math.max(...points.map((point) => point.x), xMin + 1)
        : Math.max(points.length - 1, 1)
    const yMin = Math.min(...points.map((point) => point.y), 0)
    const yMax = Math.max(...points.map((point) => point.y), yMin + 1)
    const left = 55,
        right = 735,
        top = 22,
        bottom = 310
    const plotted = points.map((point) => ({
        ...point,
        cx:
            left +
            (numericX
                ? (point.x - xMin) / (xMax - xMin)
                : point.x / Math.max(points.length - 1, 1)) *
                (right - left),
        cy: bottom - ((point.y - yMin) / (yMax - yMin)) * (bottom - top),
    }))
    const correlation =
        numericX && points.length > 1
            ? (() => {
                  const meanX = points.reduce((sum, point) => sum + point.x, 0) / points.length
                  const meanY = points.reduce((sum, point) => sum + point.y, 0) / points.length
                  const covariance = points.reduce(
                      (sum, point) => sum + (point.x - meanX) * (point.y - meanY),
                      0,
                  )
                  const varianceX = points.reduce((sum, point) => sum + (point.x - meanX) ** 2, 0)
                  const varianceY = points.reduce((sum, point) => sum + (point.y - meanY) ** 2, 0)
                  return varianceX && varianceY
                      ? covariance / Math.sqrt(varianceX * varianceY)
                      : null
              })()
            : null
    const line = !numericX ? plotted.map((point) => `${point.cx},${point.cy}`).join(' ') : ''
    return (
        <section className={s.analyticsPanel}>
            <div>
                <h3>Исследовательский график</h3>
                <p className={s.researchDescription}>
                    Выбирайте выборку и показатели, чтобы искать связи между учебной активностью и
                    результатами.
                </p>
            </div>
            <div className={s.researchControls}>
                <Field label="Набор данных" htmlFor="research-sample">
                    <Select
                        id="research-sample"
                        value={sample}
                        onChange={(event) => {
                            const next = event.target.value as 'days' | 'users' | 'answers'
                            setSample(next)
                            setXVariable(
                                next === 'days'
                                    ? 'date'
                                    : next === 'users'
                                      ? 'lessons'
                                      : 'elapsed_seconds',
                            )
                            setYVariable(next === 'answers' ? 'quality' : 'lessons')
                        }}
                    >
                        <option value="days">По дням</option>
                        <option value="users">По пользователям</option>
                        <option value="answers">По ответам</option>
                    </Select>
                </Field>
                <Field label="Ось X" htmlFor="research-x">
                    <Select
                        id="research-x"
                        value={effectiveX}
                        onChange={(event) => setXVariable(event.target.value as ResearchVariable)}
                    >
                        {sample === 'days' && <option value="date">{researchLabels.date}</option>}
                        {metrics.map((metric) => (
                            <option key={metric} value={metric}>
                                {researchLabels[metric]}
                            </option>
                        ))}
                    </Select>
                </Field>
                <Field label="Ось Y" htmlFor="research-y">
                    <Select
                        id="research-y"
                        value={yVariable}
                        onChange={(event) => setYVariable(event.target.value as ResearchMetric)}
                    >
                        {metrics.map((metric) => (
                            <option key={metric} value={metric}>
                                {researchLabels[metric]}
                            </option>
                        ))}
                    </Select>
                </Field>
            </div>
            {plotted.length ? (
                <>
                    <div className={s.researchChartWrap}>
                        <svg
                            className={s.researchExplorerChart}
                            viewBox="0 0 780 355"
                            role="img"
                            aria-label={`${researchLabels[effectiveX]} по горизонтали и ${researchLabels[yVariable]} по вертикали`}
                        >
                            {[0, 0.25, 0.5, 0.75, 1].map((fraction, index) => {
                                const y = bottom - fraction * (bottom - top)
                                const value = yMin + fraction * (yMax - yMin)
                                return (
                                    <g key={index}>
                                        <line
                                            className={s.accuracyGrid}
                                            x1={left}
                                            x2={right}
                                            y1={y}
                                            y2={y}
                                        />
                                        <text
                                            className={s.accuracyAxisLabel}
                                            x={left - 9}
                                            y={y + 4}
                                            textAnchor="end"
                                        >
                                            {number.format(value)}
                                        </text>
                                    </g>
                                )
                            })}
                            {!numericX && plotted.length > 1 && (
                                <polyline className={s.accuracyLine} points={line} />
                            )}
                            {plotted.map((point, index) => (
                                <circle
                                    key={`${point.label}-${index}`}
                                    className={s.researchPoint}
                                    cx={point.cx}
                                    cy={point.cy}
                                    r="5"
                                >
                                    <title>
                                        {point.label} · {researchLabels[yVariable]}:{' '}
                                        {number.format(point.y)}
                                        {numericX
                                            ? ` · ${researchLabels[effectiveX]}: ${number.format(point.x)}`
                                            : ''}
                                    </title>
                                </circle>
                            ))}
                            <line
                                className={s.researchAxisLine}
                                x1={left}
                                x2={right}
                                y1={bottom}
                                y2={bottom}
                            />
                            <text className={s.researchAxisCaption} x={left} y="342">
                                {numericX ? number.format(xMin) : plotted[0]?.label}
                            </text>
                            <text
                                className={s.researchAxisCaption}
                                x={right}
                                y="342"
                                textAnchor="end"
                            >
                                {numericX ? number.format(xMax) : plotted.at(-1)?.label}
                            </text>
                            <text
                                className={s.researchAxisCaption}
                                x={(left + right) / 2}
                                y="354"
                                textAnchor="middle"
                            >
                                {researchLabels[effectiveX]}
                            </text>
                            <text
                                className={s.researchAxisCaption}
                                transform={`translate(14 ${(top + bottom) / 2}) rotate(-90)`}
                                textAnchor="middle"
                            >
                                {researchLabels[yVariable]}
                            </text>
                        </svg>
                    </div>
                    <div className={s.researchChartMeta}>
                        <span>
                            {plotted.length} точек ·{' '}
                            {sample === 'days'
                                ? 'каждая точка — день'
                                : sample === 'users'
                                  ? 'каждая точка — пользователь'
                                  : 'каждая точка — отдельный ответ'}
                        </span>
                        {correlation != null && (
                            <span>Корреляция Пирсона r = {number.format(correlation)}</span>
                        )}
                    </div>
                </>
            ) : (
                <EmptyState compact title="Для выбранных показателей нет данных" />
            )}
        </section>
    )
}

function UserTable({ days }: { days: Period }) {
    const load = useCallback<PageLoader<UserSummary>>(
        (params, signal) => listUsers(days, params, signal),
        [days],
    )
    const { data, meta, loading, error, reload, setPage } = usePagination(load)
    if (loading)
        return (
            <div className={s.loading}>
                <Loader />
                Загружаем аналитику пользователей…
            </div>
        )
    if (error)
        return (
            <Alert
                tone="danger"
                title="Не удалось загрузить пользователей"
                action={
                    <Button variant="secondary" onClick={reload}>
                        Повторить
                    </Button>
                }
            >
                {error}
            </Alert>
        )
    if (!data.length) return <EmptyState compact title="Пользователей пока нет" />
    return (
        <>
            <div className={s.analyticsTableWrap}>
                <table className={s.analyticsTable}>
                    <thead>
                        <tr>
                            <th>Пользователь</th>
                            <th>Ответы</th>
                            <th>Точность</th>
                            <th>Среднее время</th>
                            <th>Занятия</th>
                            <th>Последняя активность</th>
                        </tr>
                    </thead>
                    <tbody>
                        {data.map((user) => (
                            <tr key={user.id}>
                                <td>
                                    <Link to={`/admin/analytics/users/${user.id}?days=${days}`}>
                                        <strong>{user.display_name}</strong>
                                        <small>@{user.username}</small>
                                    </Link>
                                </td>
                                <td>{user.answers}</td>
                                <td>{percent(accuracy(user.correct, user.answers))}</td>
                                <td>{sec(user.average_answer_seconds)}</td>
                                <td>{user.sessions}</td>
                                <td>
                                    {user.last_activity_at
                                        ? dateTimeFormat.format(new Date(user.last_activity_at))
                                        : 'Нет ответов'}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
            {meta && meta.total_pages > 1 && (
                <Pagination
                    page={meta.page}
                    pages={meta.total_pages}
                    total={meta.total}
                    perPage={meta.per_page}
                    onChange={setPage}
                />
            )}
        </>
    )
}

export default function AnalyticsPage() {
    const [days, setDays] = useState<Period>(30)
    const [searchParams, setSearchParams] = useSearchParams()
    const view = searchParams.get('view') === 'research' ? 'research' : 'system'
    const load = useCallback((signal: AbortSignal) => loadOverview(days, signal), [days])
    const { data, loading, error, reload } = useResource(load)
    const researchLoad = useCallback((signal: AbortSignal) => loadResearch(days, signal), [days])
    const researchState = useResource(researchLoad)
    return (
        <section className={s.section}>
            <header className={s.sectionBar}>
                <div>
                    <h2>Аналитика</h2>
                    <p>Состояние приложения и исследование учебных показателей</p>
                </div>
                <PeriodPicker value={days} onChange={setDays} />
            </header>
            <Tabs
                ariaLabel="Аналитика"
                value={view}
                onChange={(value) =>
                    setSearchParams((previous) => {
                        const next = new URLSearchParams(previous)
                        next.set('view', value)
                        return next
                    })
                }
                items={[
                    { value: 'system', label: 'Аналитика системы' },
                    { value: 'research', label: 'Исследовательская аналитика' },
                ]}
            />
            {view === 'research' ? (
                <>
                    {researchState.loading && (
                        <div className={s.loading}>
                            <Loader />
                            Анализируем учебные данные…
                        </div>
                    )}
                    {researchState.error && (
                        <Alert
                            tone="danger"
                            title="Не удалось загрузить исследовательскую аналитику"
                            action={
                                <Button variant="secondary" onClick={researchState.reload}>
                                    Повторить
                                </Button>
                            }
                        >
                            {researchState.error}
                        </Alert>
                    )}
                    {researchState.data && <ResearchExplorer research={researchState.data} />}
                </>
            ) : (
                <>
                    {loading && (
                        <div className={s.loading}>
                            <Loader />
                            Загружаем статистику…
                        </div>
                    )}
                    {error && (
                        <Alert
                            tone="danger"
                            title="Не удалось загрузить аналитику"
                            action={
                                <Button variant="secondary" onClick={reload}>
                                    Повторить
                                </Button>
                            }
                        >
                            {error}
                        </Alert>
                    )}
                    {data && (
                        <>
                            <div className={s.analyticsCards}>
                                <article className={s.analyticsCard}>
                                    <span>Всего пользователей</span>
                                    <strong>{data.users_total}</strong>
                                    <small>
                                        {data.users_new} зарегистрировались {periodLabel(days)}
                                    </small>
                                </article>
                                <article className={s.analyticsCard}>
                                    <span>Активные пользователи</span>
                                    <strong>{data.users_active}</strong>
                                    <small>{periodLabel(days)}</small>
                                </article>
                                <article className={s.analyticsCard}>
                                    <span>Учебные ответы</span>
                                    <strong>{data.answers_total}</strong>
                                    <small>
                                        {data.sessions_total} занятий {periodLabel(days)}
                                    </small>
                                </article>
                                <article className={s.analyticsCard}>
                                    <span>Точность ответов</span>
                                    <strong>{percent(data.accuracy_percent)}</strong>
                                    <small>
                                        В среднем {sec(data.average_answer_seconds)} · верно{' '}
                                        {sec(data.correct_answer_seconds)} · ошибка{' '}
                                        {sec(data.incorrect_answer_seconds)}
                                    </small>
                                </article>
                                <article className={s.analyticsCard}>
                                    <span>Материалы</span>
                                    <strong>{data.decks_total}</strong>
                                    <small>{data.cards_total} карточек</small>
                                </article>
                            </div>
                            <div className={s.analyticsCharts}>
                                <section className={s.analyticsPanel}>
                                    <h3>Количество ответов по дням</h3>
                                    <ActivityChart daily={data.daily} metric="answers" />
                                </section>
                                <section className={s.analyticsPanel}>
                                    <h3>Среднее время ответа по дням</h3>
                                    <ActivityChart daily={data.daily} metric="time" />
                                </section>
                            </div>
                            <section className={s.analyticsPanel}>
                                <h3>Как менялась точность</h3>
                                <AccuracyChart daily={data.daily} />
                            </section>
                        </>
                    )}
                    <section className={s.analyticsPanel}>
                        <div className={s.sectionBar}>
                            <div>
                                <h3>Показатели пользователей</h3>
                                <p>
                                    Откройте пользователя, чтобы посмотреть динамику по дням и
                                    сложные карточки
                                </p>
                            </div>
                        </div>
                        <UserTable key={days} days={days} />
                    </section>
                </>
            )}
        </section>
    )
}

export function AnalyticsUserPage() {
    const { id = '' } = useParams()
    const [days, setDays] = useState<Period>(() => {
        const query = Number(new URLSearchParams(location.search).get('days'))
        return query === 7 || query === 90 ? query : 30
    })
    const [page, setPage] = useState(1)
    const load = useCallback(
        (signal: AbortSignal) => loadUser(id, days, page, signal),
        [id, days, page],
    )
    const { data, loading, error, reload } = useResource(load)
    return (
        <section className={s.section}>
            <Link className={s.analyticsBack} to="/admin/analytics">
                <ArrowLeft size={16} /> К аналитике приложения
            </Link>
            <header className={s.sectionBar}>
                <div>
                    <h2>{data?.user.display_name ?? 'Аналитика пользователя'}</h2>
                    <p>
                        {data
                            ? `@${data.user.username} · ${periodLabel(days)}`
                            : 'Динамика обучения, точности и времени ответа'}
                    </p>
                </div>
                <PeriodPicker
                    value={days}
                    onChange={(days) => {
                        setDays(days)
                        setPage(1)
                    }}
                />
            </header>
            {loading && (
                <div className={s.loading}>
                    <Loader />
                    Загружаем статистику пользователя…
                </div>
            )}
            {error && (
                <Alert
                    tone="danger"
                    title="Не удалось загрузить аналитику пользователя"
                    action={
                        <Button variant="secondary" onClick={reload}>
                            Повторить
                        </Button>
                    }
                >
                    {error}
                </Alert>
            )}
            {data && (
                <>
                    <div className={s.analyticsCards}>
                        <article className={s.analyticsCard}>
                            <span>Ответы</span>
                            <strong>{data.user.answers}</strong>
                            <small>{data.user.sessions} занятий за период</small>
                        </article>
                        <article className={s.analyticsCard}>
                            <span>Точность</span>
                            <strong>
                                {percent(accuracy(data.user.correct, data.user.answers))}
                            </strong>
                            <small>{data.user.correct} правильных ответов</small>
                        </article>
                        <article className={s.analyticsCard}>
                            <span>Среднее время ответа</span>
                            <strong>{sec(data.user.average_answer_seconds)}</strong>
                            <small>
                                Верно {sec(data.user.correct_answer_seconds)} · ошибка{' '}
                                {sec(data.user.incorrect_answer_seconds)}
                            </small>
                        </article>
                        <article className={s.analyticsCard}>
                            <span>Последняя активность</span>
                            <strong className={s.analyticsLastActive}>
                                {data.user.last_activity_at
                                    ? dateTimeFormat.format(new Date(data.user.last_activity_at))
                                    : 'Нет ответов'}
                            </strong>
                            <small>
                                Регистрация: {dateTimeFormat.format(new Date(data.user.created_at))}
                            </small>
                        </article>
                    </div>
                    <div className={s.analyticsCharts}>
                        <section className={s.analyticsPanel}>
                            <h3>Ответы по дням</h3>
                            <ActivityChart daily={data.daily} metric="answers" />
                        </section>
                        <section className={s.analyticsPanel}>
                            <h3>Время ответа по дням</h3>
                            <ActivityChart daily={data.daily} metric="time" />
                        </section>
                    </div>
                    <section className={s.analyticsPanel}>
                        <h3>Динамика точности ответов</h3>
                        <AccuracyChart daily={data.daily} />
                    </section>
                    <section className={s.analyticsPanel}>
                        <h3>Изменения по дням</h3>
                        {data.daily.length ? (
                            <PagedList items={[...data.daily].reverse()}>
                                {(rows) => (
                                    <>
                                        <div className={s.analyticsTableWrap}>
                                            <table className={s.analyticsTable}>
                                                <thead>
                                                    <tr>
                                                        <th>Дата</th>
                                                        <th>Ответы</th>
                                                        <th>Точность</th>
                                                        <th>Среднее</th>
                                                        <th>Верно</th>
                                                        <th>Ошибка</th>
                                                        <th>Занятия</th>
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {rows.map((day) => (
                                                        <tr key={day.date}>
                                                            <td>
                                                                {
                                                                    dateTimeFormat
                                                                        .format(
                                                                            new Date(
                                                                                day.date +
                                                                                    'T12:00:00',
                                                                            ),
                                                                        )
                                                                        .split(',')[0]
                                                                }
                                                            </td>
                                                            <td>{day.answers}</td>
                                                            <td>
                                                                {percent(
                                                                    accuracy(
                                                                        day.correct,
                                                                        day.answers,
                                                                    ),
                                                                )}
                                                            </td>
                                                            <td>
                                                                {sec(day.average_answer_seconds)}
                                                            </td>
                                                            <td>
                                                                {sec(day.correct_answer_seconds)}
                                                            </td>
                                                            <td>
                                                                {sec(day.incorrect_answer_seconds)}
                                                            </td>
                                                            <td>{day.sessions ?? 0}</td>
                                                        </tr>
                                                    ))}
                                                </tbody>
                                            </table>
                                        </div>
                                    </>
                                )}
                            </PagedList>
                        ) : (
                            <EmptyState compact title="За этот период ответов нет" />
                        )}
                    </section>
                    <section className={s.analyticsPanel}>
                        <h3>Карточки с повторными ошибками</h3>
                        {data.difficult_cards.length ? (
                            <div className={s.analyticsTableWrap}>
                                <table className={s.analyticsTable}>
                                    <thead>
                                        <tr>
                                            <th>Карточка</th>
                                            <th>Ошибки</th>
                                            <th>Ответы</th>
                                            <th>Среднее время</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {data.difficult_cards.map((card) => (
                                            <tr key={card.card_id}>
                                                <td>{card.label}</td>
                                                <td>{card.errors}</td>
                                                <td>{card.attempts}</td>
                                                <td>{sec(card.average_answer_seconds)}</td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                            </div>
                        ) : (
                            <EmptyState compact title="Повторных ошибок не найдено" />
                        )}
                        <PageControls meta={data.difficult_cards_meta} onChange={setPage} />
                    </section>
                </>
            )}
        </section>
    )
}
