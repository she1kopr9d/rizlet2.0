import { PageControls } from '../components/ui/PageControls'
import { usePagination } from '../hooks/usePagination'
import type { PageLoader } from '../api/contracts'
import { useResource } from '../hooks/useResource'
import { deckDirection } from '../lib/deck-languages'
import { useCallback, useEffect, useEffectEvent, useLayoutEffect, useRef, useState } from 'react'
import { BookOpen, CalendarDays, Camera, Flame, Layers } from 'lucide-react'
import { Link } from 'react-router-dom'
import { Alert, Avatar, Button, Loader, Skeleton } from '../components/ui'
import {
    avatarUrl,
    changeAvatar,
    loadProfile,
    listProfileDecks,
    loadProfileActivity,
    type ActivityDay,
    type PublicDeck,
    type PublicProfile,
} from '../services/profile-service'
import s from './ProfilePage.module.css'

type State =
    | { kind: 'loading' }
    | { kind: 'success'; profile: PublicProfile }
    | { kind: 'not_found' }
    | { kind: 'error'; message: string }

export default function ProfilePage({ username }: { username?: string }) {
    const ownProfile = username === undefined
    const picker = useRef<HTMLInputElement>(null)
    const [state, setState] = useState<State>({ kind: 'loading' })
    const [busy, setBusy] = useState(false)
    const [avatarError, setAvatarError] = useState('')
    const activity = useResource(useCallback(() => loadProfileActivity(username), [username]))
    const refreshActivity = useEffectEvent(() => activity.reload())
    useEffect(() => {
        let timer: number
        function schedule() {
            const next = new Date()
            next.setUTCHours(24, 0, 1, 0)
            timer = window.setTimeout(() => {
                refreshActivity()
                schedule()
            }, next.getTime() - Date.now())
        }
        schedule()
        return () => window.clearTimeout(timer)
    }, [])
    const stats =
        ownProfile && activity.data && 'day_streak' in activity.data ? activity.data : undefined

    useEffect(() => {
        let alive = true
        async function load() {
            try {
                const profile = await loadProfile(username)
                if (alive) setState({ kind: 'success', profile })
            } catch (reason) {
                if (!alive) return
                if (reason instanceof Error && /404|не найден/i.test(reason.message))
                    setState({ kind: 'not_found' })
                else
                    setState({
                        kind: 'error',
                        message:
                            reason instanceof Error
                                ? reason.message
                                : 'Не удалось загрузить профиль',
                    })
            }
        }
        void load()
        return () => {
            alive = false
        }
    }, [username])

    async function updateAvatar(file: File | null) {
        if (busy || state.kind !== 'success') return
        setAvatarError('')
        if (
            file &&
            (!['image/png', 'image/jpeg'].includes(file.type) || file.size > 2 * 1024 * 1024)
        ) {
            setAvatarError('Выберите PNG или JPEG размером до 2 МБ.')
            return
        }
        setBusy(true)
        try {
            const avatar_asset_id = await changeAvatar(file)
            setState({ ...state, profile: { ...state.profile, avatar_asset_id } })
        } catch (reason) {
            setAvatarError(reason instanceof Error ? reason.message : 'Не удалось изменить фото')
        } finally {
            setBusy(false)
        }
    }

    if (state.kind === 'loading')
        return (
            <main className={s.page}>
                <Skeleton width="100%" height={230} radius={24} />
                <div className={s.loadingRow}>
                    <Skeleton width={90} height={90} circle />
                    <Skeleton width={240} height={32} />
                </div>
                <Loader />
            </main>
        )
    if (state.kind === 'not_found')
        return (
            <main className={s.page}>
                <Alert tone="warning" title="Профиль не найден">
                    Проверьте никнейм в адресе.
                </Alert>
            </main>
        )
    if (state.kind === 'error')
        return (
            <main className={s.page}>
                <Alert tone="danger" title="Не удалось открыть профиль">
                    {state.message}
                </Alert>
            </main>
        )

    const profile = state.profile
    const streak = stats?.day_streak ?? profile.day_streak
    const joined = new Intl.DateTimeFormat('ru', {
        day: 'numeric',
        month: 'long',
        year: 'numeric',
    }).format(new Date(profile.created_at))
    return (
        <main className={s.page}>
            <header className={s.hero}>
                <div className={s.cover}>
                    <div className={s.coverGlow} />
                    <span className={s.coverMark}>r</span>
                </div>
                <div className={s.identity}>
                    <div className={s.avatarWrap}>
                        <Avatar
                            name={profile.display_name}
                            src={avatarUrl(profile.avatar_asset_id)}
                            size={104}
                        />
                        {ownProfile && (
                            <button
                                className={s.avatarEdit}
                                type="button"
                                aria-label="Изменить фото профиля"
                                onClick={() => picker.current?.click()}
                                disabled={busy}
                            >
                                <Camera size={16} />
                            </button>
                        )}
                    </div>
                    <div className={s.nameBlock}>
                        <h1>{profile.display_name}</h1>
                        <p>@{profile.username}</p>
                    </div>
                    <div
                        className={`${s.streakBadge} ${streak > 0 ? s.streakActive : ''}`}
                        title={streak > 0 ? 'Серия активна' : 'Серия не активна'}
                    >
                        <Flame size={19} aria-hidden="true" />
                        <strong>{streak}</strong>
                        <span>{dayUnit(streak)}</span>
                        {stats && <small>рекорд {stats.max_day_streak}</small>}
                    </div>
                    {ownProfile && (
                        <Button
                            className={s.editButton}
                            variant="secondary"
                            size="sm"
                            loading={busy}
                            onClick={() => picker.current?.click()}
                        >
                            {profile.avatar_asset_id ? 'Изменить фото' : 'Добавить фото'}
                        </Button>
                    )}
                </div>
                <div className={s.profileMeta}>
                    <div>
                        <CalendarDays size={15} aria-hidden="true" />
                        <span>На Rizlet с {joined}</span>
                    </div>
                    <div>
                        <BookOpen size={15} aria-hidden="true" />
                        <span>
                            Публичных словарей · <strong>{profile.public_deck_count}</strong>
                        </span>
                    </div>
                    <div>
                        <Layers size={15} aria-hidden="true" />
                        <span>
                            Карточек · <strong>{profile.public_card_count}</strong>
                        </span>
                    </div>
                    {busy && (
                        <span className={s.saving} role="status">
                            <Loader size={13} />
                            Сохраняем фото
                        </span>
                    )}
                </div>
            </header>

            {ownProfile && (
                <input
                    ref={picker}
                    className={s.fileInput}
                    type="file"
                    accept="image/png,image/jpeg"
                    onChange={(event) => {
                        const file = event.target.files?.[0]
                        event.target.value = ''
                        if (file) void updateAvatar(file)
                    }}
                />
            )}
            {avatarError && (
                <Alert tone="danger" title="Фото не изменено">
                    {avatarError}
                </Alert>
            )}

            {activity.error ? (
                <Alert tone="danger" action={<Button onClick={activity.reload}>Повторить</Button>}>
                    Не удалось загрузить учебную активность
                </Alert>
            ) : activity.data ? (
                <ActivityHeatmap
                    days={activity.data.days}
                    remaining={stats?.skips_left}
                    allowance={stats?.monthly_skips}
                />
            ) : (
                <Skeleton height={175} width="100%" />
            )}
            <section className={s.dictionarySection}>
                <h2>{ownProfile ? 'Мои словари' : 'Словари пользователя'}</h2>

                <ProfileDecks
                    key={profile.username}
                    username={profile.username}
                    ownProfile={ownProfile}
                />
            </section>
        </main>
    )
}

function dayUnit(days: number) {
    const form = new Intl.PluralRules('ru').select(days)
    return form === 'one' ? 'день' : form === 'few' ? 'дня' : 'дней'
}
function ActivityHeatmap({
    days,
    remaining,
    allowance,
}: {
    days: ActivityDay[]
    remaining?: number
    allowance?: number
}) {
    const now = new Date()
    const today = new Date(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate())
    const todayTime = today.getTime()
    const scrollRef = useRef<HTMLDivElement>(null)

    useLayoutEffect(() => {
        const scroller = scrollRef.current
        if (scroller) scroller.scrollLeft = scroller.scrollWidth - scroller.clientWidth
    }, [todayTime])

    const byDate = new Map(
        days.map((day) => [day.date, { sessions: day.sessions, passedExams: day.passed_exams }]),
    )
    const months = Array.from({ length: 12 }, (_, index) => {
        const first = new Date(today.getFullYear(), today.getMonth() - 11 + index, 1)
        const last = new Date(first.getFullYear(), first.getMonth() + 1, 0)
        const cursor = new Date(first)
        const mondayFirstOffset = (first.getDay() + 6) % 7
        cursor.setDate(1 - mondayFirstOffset)
        const weeks: { date: Date; inMonth: boolean; count: number; passedExams: number }[][] = []
        while (cursor <= last) {
            const week = Array.from({ length: 7 }, (_, weekday) => {
                const date = new Date(cursor)
                date.setDate(cursor.getDate() + weekday)
                const inMonth =
                    date.getMonth() === first.getMonth() &&
                    date.getFullYear() === first.getFullYear()
                const key = `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`
                const activity = inMonth ? byDate.get(key) : undefined
                return {
                    date,
                    inMonth,
                    count: activity?.sessions ?? 0,
                    passedExams: activity?.passedExams ?? 0,
                }
            })
            weeks.push(week)
            cursor.setDate(cursor.getDate() + 7)
        }
        let label = new Intl.DateTimeFormat('ru-RU', { month: 'short' })
            .format(first)
            .replace(/\.$/, '')
        label = label[0].toLocaleUpperCase('ru-RU') + label.slice(1)
        return { key: `${first.getFullYear()}-${first.getMonth()}`, label, weeks }
    })
    const total = months.reduce(
        (sum, month) =>
            sum +
            month.weeks
                .flat()
                .reduce((monthTotal, cell) => monthTotal + (cell.inMonth ? cell.count : 0), 0),
        0,
    )
    return (
        <section className={s.activityCard} aria-label="Учебная активность за год">
            <header>
                <div>
                    <h2>Учебная активность</h2>
                    <p>Занятий за 12 месяцев · {total}</p>
                </div>
                <div className={s.activityLegend}>
                    <i data-active="true" />
                    <span>Занятие</span> <i data-exam-passed="true" />
                    <span>Экзамен сдан</span>
                </div>
            </header>
            {remaining !== undefined && allowance !== undefined && (
                <div className={s.skipSummary}>
                    <strong>
                        Пропуски в этом месяце · {remaining} из {allowance}
                    </strong>
                    <span aria-hidden="true">
                        {Array.from({ length: allowance }, (_, i) => (
                            <i key={i} data-left={i < remaining} />
                        ))}
                    </span>
                    <p>
                        Серию продлевает завершённый урок. Пропуск сохраняет её за день без урока.
                        Лимит обновляется первого числа в 00:00 UTC.
                    </p>
                </div>
            )}
            <div className={s.calendarTrack}>
                <div className={s.weekdayLabels} aria-hidden="true">
                    <span className={s.weekdaySpacer} />
                    {['Пн', 'Вт', 'Ср', 'Чт', 'Пт', 'Сб', 'Вс'].map((day) => (
                        <span key={day}>{day}</span>
                    ))}
                </div>
                <div className={s.heatmapScroll} ref={scrollRef}>
                    <div className={s.monthsTrack}>
                        {months.map((month) => (
                            <section
                                className={s.monthBlock}
                                key={month.key}
                                aria-label={month.label}
                            >
                                <h3>{month.label}</h3>
                                <div className={s.monthWeeks}>
                                    {month.weeks.map((week, weekIndex) => (
                                        <div
                                            className={s.heatmapWeek}
                                            key={`${month.key}-${weekIndex}`}
                                        >
                                            {week.map((cell) => {
                                                if (!cell.inMonth)
                                                    return (
                                                        <span
                                                            key={cell.date.toISOString()}
                                                            className={s.inactiveDay}
                                                            aria-hidden="true"
                                                        />
                                                    )
                                                const isToday = cell.date.getTime() === todayTime
                                                return (
                                                    <span
                                                        key={cell.date.toISOString()}
                                                        aria-current={isToday ? 'date' : undefined}
                                                        data-active={cell.count > 0}
                                                        data-exam-passed={cell.passedExams > 0}
                                                        title={`${isToday ? 'Сегодня, ' : ''}${cell.date.toLocaleDateString('ru-RU')}: ${cell.count} занятий${cell.passedExams ? ` · успешно сдано экзаменов: ${cell.passedExams}` : ''}`}
                                                        aria-label={`${cell.count} занятий${cell.passedExams ? `, успешно сдано экзаменов: ${cell.passedExams}` : ''}`}
                                                    />
                                                )
                                            })}
                                        </div>
                                    ))}
                                </div>
                            </section>
                        ))}
                    </div>
                </div>
            </div>
        </section>
    )
}

function ProfileDecks({ username, ownProfile }: { username: string; ownProfile: boolean }) {
    const decks = usePagination(
        useCallback<PageLoader<PublicDeck>>(
            (params, signal) => listProfileDecks(username, params, signal),
            [username],
        ),
        8,
    )
    if (decks.loading) return <p>Загрузка словарей…</p>
    if (decks.error) return <button onClick={decks.reload}>{decks.error} · Повторить</button>
    return (
        <>
            {decks.data.length ? (
                <div className={s.deckGrid}>
                    {decks.data.map((deck) => (
                        <Link
                            className={s.deckCard}
                            key={deck.deck_id}
                            to={`/decks/${deck.deck_id}`}
                        >
                            <span className={s.deckLanguages}>{deckDirection(deck)}</span>
                            <h3>{deck.title}</h3>
                            <span className={s.deckMeta}>
                                <BookOpen size={14} />
                                {deck.card_count} карточек
                            </span>
                            {deck.tags && (
                                <div className={s.tags}>
                                    {deck.tags
                                        .split(', ')
                                        .slice(0, 3)
                                        .map((tag) => (
                                            <span key={tag}>#{tag}</span>
                                        ))}
                                </div>
                            )}
                        </Link>
                    ))}
                </div>
            ) : (
                <div className={s.empty}>
                    <div className={s.emptyIcon}>
                        <BookOpen size={21} />
                    </div>
                    <h3>Публичных словарей пока нет</h3>
                    <p>
                        {ownProfile
                            ? 'Опубликуйте словарь, чтобы он появился в профиле.'
                            : 'Автор пока не поделился словарями.'}
                    </p>
                    {ownProfile && (
                        <Link to="/decks/mine">
                            Открыть мои словари <span>→</span>
                        </Link>
                    )}
                </div>
            )}
            <PageControls meta={decks.meta} onChange={decks.setPage} />
        </>
    )
}
