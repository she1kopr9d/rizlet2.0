import { useCallback, useState } from 'react'
import { Link, useParams } from 'react-router-dom'
import { ArrowLeft } from 'lucide-react'
import { Alert, Button, EmptyState, Loader, Pagination } from '../../components/ui'
import type { PageLoader } from '../../api/contracts'
import { usePagination } from '../../hooks/usePagination'
import { useResource } from '../../hooks/useResource'
import { adminGet } from './educationApi'
import { get_auth_client } from '../../services/_token_service'
import s from './Admin.module.css'

type Period = 7 | 30 | 90
type Daily = { date: string; answers: number; correct: number; average_answer_seconds: number | null; correct_answer_seconds?: number | null; incorrect_answer_seconds?: number | null; active_users?: number; sessions?: number }
type Overview = {
  period_days: number; users_total: number; users_active: number; users_new: number
  answers_total: number; sessions_total: number; accuracy_percent: number
  average_answer_seconds: number; correct_answer_seconds: number; incorrect_answer_seconds: number; decks_total: number; cards_total: number; daily: Daily[]
}
type UserSummary = {
  id: number; username: string; display_name: string; created_at: string; answers: number
  correct: number; sessions: number; average_answer_seconds: number | null; correct_answer_seconds: number | null; incorrect_answer_seconds: number | null; last_activity_at: string | null
}
type UserDetail = { user: UserSummary; period_days: number; daily: Daily[]; difficult_cards: { card_id: number; label: string; attempts: number; errors: number; average_answer_seconds: number | null }[] }

const dateFormat = new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'short' })
const dateTimeFormat = new Intl.DateTimeFormat('ru-RU', { dateStyle: 'medium', timeStyle: 'short' })
const number = new Intl.NumberFormat('ru-RU', { maximumFractionDigits: 1 })
const periodLabel = (days: number) => `за ${days} дней`
const accuracy = (correct: number, answers: number) => answers ? correct / answers * 100 : 0
const sec = (value: number | null | undefined) => value == null ? '—' : `${number.format(value)} с`
const percent = (value: number) => `${number.format(value)}%`

function PeriodPicker({ value, onChange }: { value: Period; onChange: (value: Period) => void }) {
  return <label className={s.analyticsPeriod}>Период
    <select value={value} onChange={event => onChange(Number(event.target.value) as Period)}>
      <option value={7}>7 дней</option><option value={30}>30 дней</option><option value={90}>90 дней</option>
    </select>
  </label>
}

function ActivityChart({ daily, metric }: { daily: Daily[]; metric: 'answers' | 'time' }) {
  if (!daily.length) return <EmptyState compact title="За этот период данных пока нет" />
  const values = daily.map(day => metric === 'answers' ? day.answers : day.average_answer_seconds ?? 0)
  const max = Math.max(...values, 1)
  return <div className={s.analyticsChart} role="img" aria-label={metric === 'answers' ? 'Ответы по дням' : 'Среднее время ответа по дням'}>
    {daily.map((day, index) => {
      const value = values[index]
      const height = Math.max(3, value / max * 100)
      return <div className={s.analyticsBarColumn} key={day.date} title={`${dateFormat.format(new Date(day.date + 'T12:00:00'))}: ${metric === 'answers' ? `${day.answers} ответов` : sec(day.average_answer_seconds)}`}>
        <span className={s.analyticsBarValue}>{value ? number.format(value) : ''}</span>
        <div className={s.analyticsBarTrack}><span className={s.analyticsBar} style={{ height: `${height}%` }} /></div>
        {(index === 0 || index === daily.length - 1 || index % Math.ceil(daily.length / 6) === 0) && <span className={s.analyticsBarDate}>{dateFormat.format(new Date(day.date + 'T12:00:00'))}</span>}
      </div>
    })}
  </div>
}

function AccuracyChart({ daily }: { daily: Daily[] }) {
  if (!daily.length) return <EmptyState compact title="За этот период данных пока нет" />
  const width = 720, left = 36, right = 704, top = 14, bottom = 142
  const points = daily.map((day, index) => {
    const x = daily.length === 1 ? (left + right) / 2 : left + index / (daily.length - 1) * (right - left)
    const value = accuracy(day.correct, day.answers)
    return { x, y: bottom - value / 100 * (bottom - top), day, value }
  })
  const line = points.map(point => `${point.x},${point.y}`).join(' ')
  const area = `${left},${bottom} ${line} ${right},${bottom}`
  const latest = points.at(-1)?.value ?? 0
  const first = points[0]?.value ?? 0
  return <div className={s.analyticsLineWrap}>
    <div className={s.analyticsLineSummary}><strong>{percent(latest)}</strong><span>последний день</span><small>{latest - first > 0 ? '+' : ''}{number.format(latest - first)} п.п. за период</small></div>
    <svg className={s.analyticsLineChart} viewBox={`0 0 ${width} 166`} preserveAspectRatio="none" role="img" aria-label="Динамика точности ответов по дням">
      {[0, 50, 100].map(value => {
        const y = bottom - value / 100 * (bottom - top)
        return <g key={value}><line className={s.accuracyGrid} x1={left} x2={right} y1={y} y2={y}/><text className={s.accuracyAxisLabel} x="0" y={y + 4}>{value}%</text></g>
      })}
      <polygon className={s.accuracyArea} points={area}/>
      <polyline className={s.accuracyLine} points={line}/>
      {points.map(point => <circle key={point.day.date} className={s.accuracyPoint} cx={point.x} cy={point.y} r="3.5"><title>{dateFormat.format(new Date(point.day.date + 'T12:00:00'))}: {percent(point.value)} · {point.day.correct}/{point.day.answers} ответов</title></circle>)}
    </svg>
    <div className={s.analyticsLineDates}><span>{dateFormat.format(new Date(daily[0].date + 'T12:00:00'))}</span><span>{dateFormat.format(new Date(daily[daily.length - 1].date + 'T12:00:00'))}</span></div>
  </div>
}

function UserTable({ days }: { days: Period }) {
  const load = useCallback<PageLoader<UserSummary>>((params, signal) =>
    adminGetPage<UserSummary>('/analytics/users', { page: params.page ?? 1, per_page: params.per_page ?? 20, days }, signal), [days])
  const { data, meta, loading, error, reload, setPage } = usePagination(load)
  if (loading) return <div className={s.loading}><Loader />Загружаем аналитику пользователей…</div>
  if (error) return <Alert tone="danger" title="Не удалось загрузить пользователей" action={<Button variant="secondary" onClick={reload}>Повторить</Button>}>{error}</Alert>
  if (!data.length) return <EmptyState compact title="Пользователей пока нет" />
  return <>
    <div className={s.analyticsTableWrap}><table className={s.analyticsTable}>
      <thead><tr><th>Пользователь</th><th>Ответы</th><th>Точность</th><th>Среднее время</th><th>Занятия</th><th>Последняя активность</th></tr></thead>
      <tbody>{data.map(user => <tr key={user.id}>
        <td><Link to={`/admin/analytics/users/${user.id}?days=${days}`}><strong>{user.display_name}</strong><small>@{user.username}</small></Link></td>
        <td>{user.answers}</td><td>{percent(accuracy(user.correct, user.answers))}</td>
        <td>{sec(user.average_answer_seconds)}</td><td>{user.sessions}</td>
        <td>{user.last_activity_at ? dateTimeFormat.format(new Date(user.last_activity_at)) : 'Нет ответов'}</td>
      </tr>)}</tbody>
    </table></div>
    {meta && meta.total_pages > 1 && <Pagination page={meta.page} pages={meta.total_pages} total={meta.total} perPage={meta.per_page} onChange={setPage} />}
  </>
}

export default function AnalyticsPage() {
  const [days, setDays] = useState<Period>(30)
  const load = useCallback((signal: AbortSignal) => adminGet<Overview>(`/analytics/overview?days=${days}`, signal), [days])
  const { data, loading, error, reload } = useResource(load)
  return <section className={s.section}>
    <header className={s.sectionBar}><div><h2>Аналитика приложения</h2><p>Учебная активность и изменения результатов</p></div><PeriodPicker value={days} onChange={setDays} /></header>
    {loading && <div className={s.loading}><Loader />Загружаем статистику…</div>}
    {error && <Alert tone="danger" title="Не удалось загрузить аналитику" action={<Button variant="secondary" onClick={reload}>Повторить</Button>}>{error}</Alert>}
    {data && <>
      <div className={s.analyticsCards}>
        <article className={s.analyticsCard}><span>Всего пользователей</span><strong>{data.users_total}</strong><small>{data.users_new} зарегистрировались {periodLabel(days)}</small></article>
        <article className={s.analyticsCard}><span>Активные пользователи</span><strong>{data.users_active}</strong><small>{periodLabel(days)}</small></article>
        <article className={s.analyticsCard}><span>Учебные ответы</span><strong>{data.answers_total}</strong><small>{data.sessions_total} занятий {periodLabel(days)}</small></article>
        <article className={s.analyticsCard}><span>Точность ответов</span><strong>{percent(data.accuracy_percent)}</strong><small>В среднем {sec(data.average_answer_seconds)} · верно {sec(data.correct_answer_seconds)} · ошибка {sec(data.incorrect_answer_seconds)}</small></article>
        <article className={s.analyticsCard}><span>Материалы</span><strong>{data.decks_total}</strong><small>{data.cards_total} карточек</small></article>
      </div>
      <div className={s.analyticsCharts}>
        <section className={s.analyticsPanel}><h3>Количество ответов по дням</h3><ActivityChart daily={data.daily} metric="answers" /></section>
        <section className={s.analyticsPanel}><h3>Среднее время ответа по дням</h3><ActivityChart daily={data.daily} metric="time" /></section>
      </div>
      <section className={s.analyticsPanel}><h3>Как менялась точность</h3><AccuracyChart daily={data.daily}/></section>
    </>}
    <section className={s.analyticsPanel}><div className={s.sectionBar}><div><h3>Показатели пользователей</h3><p>Откройте пользователя, чтобы посмотреть динамику по дням и сложные карточки</p></div></div><UserTable key={days} days={days} /></section>
  </section>
}

function adminGetPage<T>(path: string, params: Record<string, number>, signal?: AbortSignal) {
  return get_auth_client().then(client => client.getPage<T>('/admin' + path, params, signal))
}

export function AnalyticsUserPage() {
  const { id = '' } = useParams()
  const [days, setDays] = useState<Period>(() => {
    const query = Number(new URLSearchParams(location.search).get('days'))
    return query === 7 || query === 90 ? query : 30
  })
  const load = useCallback((signal: AbortSignal) => adminGet<UserDetail>(`/analytics/users/${id}?days=${days}`, signal), [id, days])
  const { data, loading, error, reload } = useResource(load)
  return <section className={s.section}>
    <Link className={s.analyticsBack} to="/admin/analytics"><ArrowLeft size={16} /> К аналитике приложения</Link>
    <header className={s.sectionBar}><div><h2>{data?.user.display_name ?? 'Аналитика пользователя'}</h2><p>{data ? `@${data.user.username} · ${periodLabel(days)}` : 'Динамика обучения, точности и времени ответа'}</p></div><PeriodPicker value={days} onChange={setDays} /></header>
    {loading && <div className={s.loading}><Loader />Загружаем статистику пользователя…</div>}
    {error && <Alert tone="danger" title="Не удалось загрузить аналитику пользователя" action={<Button variant="secondary" onClick={reload}>Повторить</Button>}>{error}</Alert>}
    {data && <>
      <div className={s.analyticsCards}>
        <article className={s.analyticsCard}><span>Ответы</span><strong>{data.user.answers}</strong><small>{data.user.sessions} занятий за период</small></article>
        <article className={s.analyticsCard}><span>Точность</span><strong>{percent(accuracy(data.user.correct, data.user.answers))}</strong><small>{data.user.correct} правильных ответов</small></article>
        <article className={s.analyticsCard}><span>Среднее время ответа</span><strong>{sec(data.user.average_answer_seconds)}</strong><small>Верно {sec(data.user.correct_answer_seconds)} · ошибка {sec(data.user.incorrect_answer_seconds)}</small></article>
        <article className={s.analyticsCard}><span>Последняя активность</span><strong className={s.analyticsLastActive}>{data.user.last_activity_at ? dateTimeFormat.format(new Date(data.user.last_activity_at)) : 'Нет ответов'}</strong><small>Регистрация: {dateTimeFormat.format(new Date(data.user.created_at))}</small></article>
      </div>
      <div className={s.analyticsCharts}>
        <section className={s.analyticsPanel}><h3>Ответы по дням</h3><ActivityChart daily={data.daily} metric="answers" /></section>
        <section className={s.analyticsPanel}><h3>Время ответа по дням</h3><ActivityChart daily={data.daily} metric="time" /></section>
      </div>
      <section className={s.analyticsPanel}><h3>Динамика точности ответов</h3><AccuracyChart daily={data.daily}/></section>
      <section className={s.analyticsPanel}><h3>Изменения по дням</h3>{data.daily.length ? <div className={s.analyticsTableWrap}><table className={s.analyticsTable}><thead><tr><th>Дата</th><th>Ответы</th><th>Точность</th><th>Среднее</th><th>Верно</th><th>Ошибка</th><th>Занятия</th></tr></thead><tbody>{[...data.daily].reverse().map(day=><tr key={day.date}><td>{dateTimeFormat.format(new Date(day.date+'T12:00:00')).split(',')[0]}</td><td>{day.answers}</td><td>{percent(accuracy(day.correct,day.answers))}</td><td>{sec(day.average_answer_seconds)}</td><td>{sec(day.correct_answer_seconds)}</td><td>{sec(day.incorrect_answer_seconds)}</td><td>{day.sessions ?? 0}</td></tr>)}</tbody></table></div> : <EmptyState compact title="За этот период ответов нет" />}</section>
      <section className={s.analyticsPanel}><h3>Карточки с повторными ошибками</h3>{data.difficult_cards.length ? <div className={s.analyticsTableWrap}><table className={s.analyticsTable}><thead><tr><th>Карточка</th><th>Ошибки</th><th>Ответы</th><th>Среднее время</th></tr></thead><tbody>{data.difficult_cards.map(card=><tr key={card.card_id}><td>{card.label}</td><td>{card.errors}</td><td>{card.attempts}</td><td>{sec(card.average_answer_seconds)}</td></tr>)}</tbody></table></div> : <EmptyState compact title="Повторных ошибок не найдено" />}</section>
    </>}
  </section>
}
