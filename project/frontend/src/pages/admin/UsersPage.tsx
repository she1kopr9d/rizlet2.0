import { avatarUrl } from '../../services/profile-service'
import { useCallback, useState } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import { Users } from 'lucide-react'
import {
    Alert,
    Avatar,
    Button,
    EmptyState,
    ListGroup,
    ListRow,
    Loader,
    Pagination,
    SearchInput,
} from '../../components/ui'
import type { PageLoader } from '../../api/contracts'
import { usePagination } from '../../hooks/usePagination'
import { listUsers, type AdminUser } from '../../services/admin/users-service'
import s from './Admin.module.css'

const date = new Intl.DateTimeFormat('ru', { dateStyle: 'medium' })

function Results({ query }: { query: string }) {
    const load = useCallback<PageLoader<AdminUser>>(
        (page, signal) => listUsers(query, page, signal),
        [query],
    )
    const { data, meta, loading, error, reload, setPage } = usePagination(load)
    if (loading)
        return (
            <div className={s.loading} role="status">
                <Loader />
                Загружаем пользователей…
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
    if (!data.length)
        return (
            <EmptyState
                compact
                icon={<Users size={20} />}
                title={query ? 'Пользователи не найдены' : 'Пользователей пока нет'}
                description={query ? 'Попробуйте другое имя, email или ID.' : undefined}
            />
        )

    return (
        <>
            <ListGroup>
                {data.map((user) => (
                    <Link
                        key={user.id}
                        to={{
                            pathname: String(user.id),
                            search: query ? new URLSearchParams({ q: query }).toString() : '',
                        }}
                        className={s.userLink}
                    >
                        <ListRow
                            leading={
                                <Avatar
                                    src={avatarUrl(user.avatar_asset_id)}
                                    name={user.display_name}
                                    size={36}
                                />
                            }
                            title={user.username}
                            subtitle={user.email}
                            meta={
                                <>
                                    ID {user.id} · {date.format(new Date(user.created_at))}
                                </>
                            }
                            chevron
                        />
                    </Link>
                ))}
            </ListGroup>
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

function UserSearch({ query, apply }: { query: string; apply: (value: string) => void }) {
    const [draft, setDraft] = useState(query)
    return (
        <form
            className={s.search}
            onSubmit={(event) => {
                event.preventDefault()
                apply(draft.trim())
            }}
        >
            <SearchInput
                className={s.searchInput}
                ariaLabel="Имя, email или ID"
                placeholder="Имя, email или ID"
                value={draft}
                onChange={(value) => setDraft(value.slice(0, 255))}
                onClear={() => {
                    setDraft('')
                    apply('')
                }}
            />
            <Button type="submit" variant="secondary">
                Найти
            </Button>
        </form>
    )
}

export default function UsersPage() {
    const [params, setParams] = useSearchParams()
    const query = params.get('q')?.trim() ?? ''
    return (
        <section className={s.section}>
            <div className={s.sectionBar}>
                <div>
                    <h2>Пользователи</h2>
                    <p>Профили, адреса и назначенные роли</p>
                </div>
                <UserSearch
                    key={query}
                    query={query}
                    apply={(value) => setParams(value ? { q: value } : {})}
                />
            </div>
            <Results key={query} query={query} />
        </section>
    )
}
