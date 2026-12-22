import { PageControls } from '../components/ui/PageControls'
import { usePagination } from '../hooks/usePagination'
import type { PageLoader } from '../api/contracts'
import { useCallback } from 'react'
import { deckDirection } from '../lib/deck-languages'
import { useEffect, useRef, useState } from 'react'
import { BookOpen, CalendarDays, Camera, Flame } from 'lucide-react'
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
    const [activity, setActivity] = useState<ActivityDay[]>([])
    const [maxStreak, setMaxStreak] = useState(0)

    useEffect(() => {
        let alive = true
        async function load() {
            try {
                const profile = await loadProfile(username)
                if (alive) setState({ kind: 'success', profile })
                try {
                    const summary = await loadProfileActivity(username)
                    if (alive) {
                        setActivity(summary.days)
                        setMaxStreak(summary.max_day_streak)
                    }
                } catch {
                    if (alive) {
                        setActivity([])
                        setMaxStreak(0)
                    }
                }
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
    const joined = new Intl.DateTimeFormat('ru', { month: 'long', year: 'numeric' }).format(
        new Date(profile.created_at),
    )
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
                        className={`${s.streakBadge} ${profile.day_streak > 0 ? s.streakActive : ''}`}
                        title={profile.day_streak > 0 ? 'Серия активна' : 'Серия не активна'}
                    >
                        <Flame size={19} aria-hidden="true" />
                        <strong>{profile.day_streak}</strong>
                        <span>дней</span>
                        {ownProfile && <small>рекорд {maxStreak}</small>}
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

            <div className={s.layout}>
                <div className={s.mainColumn}>
                    <ActivityHeatmap days={activity} />
                    <section className={s.dictionarySection}>
                        <div className={s.sectionHead}>
                            <h2>{ownProfile ? 'Мои словари' : 'Словари пользователя'}</h2>
                            <span className={s.count}>{profile.public_deck_count}</span>
                        </div>
                        <ProfileDecks
                            key={profile.username}
                            username={profile.username}
                            ownProfile={ownProfile}
                        />
                    </section>
                </div>
                <aside className={s.profileAside}>
                    <div>
                        <CalendarDays size={16} />
                        <span>На Rizlet с {joined}</span>
                    </div>
                    <div>
                        <BookOpen size={16} />
                        <span>{profile.public_card_count} карточек опубликовано</span>
                    </div>
                    {busy && (
                        <span className={s.saving} role="status">
                            <Loader size={13} />
                            Сохраняем фото
                        </span>
                    )}
                </aside>
            </div>
        </main>
    )
}

function ActivityHeatmap({ days }: { days: ActivityDay[] }) {
    const today = new Date()
    today.setHours(0, 0, 0, 0)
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
                    <p>{total} занятий за последние 12 месяцев</p>
                </div>
                <div className={s.activityLegend}>
                    <span>Меньше</span>
                    {[0, 1, 2, 3, 4].map((level) => (
                        <i key={level} data-level={level} />
                    ))}
                    <span>Больше</span>
                    <i data-exam-passed="true" />
                    <span>Экзамен</span>
                </div>
            </header>
            <div className={s.heatmapScroll}>
                <div className={s.calendarTrack}>
                    <div className={s.weekdayLabels} aria-hidden="true">
                        <span className={s.weekdaySpacer} />
                        {['Пн', 'Вт', 'Ср', 'Чт', 'Пт', 'Сб', 'Вс'].map((day) => (
                            <span key={day}>{day}</span>
                        ))}
                    </div>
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
                                                const level =
                                                    cell.count === 0
                                                        ? 0
                                                        : cell.count === 1
                                                          ? 1
                                                          : cell.count <= 3
                                                            ? 2
                                                            : cell.count <= 6
                                                              ? 3
                                                              : 4
                                                return (
                                                    <span
                                                        key={cell.date.toISOString()}
                                                        data-level={level}
                                                        data-exam-passed={cell.passedExams > 0}
                                                        title={`${cell.date.toLocaleDateString('ru-RU')}: ${cell.count} занятий${cell.passedExams ? ` · успешно сдано экзаменов: ${cell.passedExams}` : ''}`}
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
