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
import { usePagination } from '../../hooks/usePagination'
import type { PageLoader } from '../../api/contracts'
import { avatarUrl } from '../../services/profile-service'
import { listUsers, type AdminUser } from '../../services/admin/users-service'
import s from './Admin.module.css'

function Search({ query, apply }: { query: string; apply: (value: string) => void }) {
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
            <Button type="submit">Найти</Button>
        </form>
    )
}

function Results({ query }: { query: string }) {
    const load = useCallback<PageLoader<AdminUser>>(
        (page, signal) => listUsers(query, page, signal),
        [query],
    )
    const { data, meta, loading, error, reload, setPage } = usePagination(load)
    if (loading)
        return (
            <div className={s.loading}>
                <Loader />
                Загружаем пользователей…
            </div>
        )
    if (error)
        return (
            <Alert
                tone="danger"
                title="Не удалось загрузить пользователей"
                action={<Button onClick={reload}>Повторить</Button>}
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
            />
        )
    return (
        <>
            <ListGroup>
                {data.map((user) => (
                    <Link className={s.userLink} key={user.id} to={`/admin/learning/${user.id}`}>
                        <ListRow
                            leading={
                                <Avatar
                                    src={avatarUrl(user.avatar_asset_id)}
                                    name={user.display_name}
                                    size={38}
                                />
                            }
                            title={user.display_name}
                            subtitle={`@${user.username} · ${user.email}`}
                            meta={`ID ${user.id}`}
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

export default function LearningUsersPage() {
    const [params, setParams] = useSearchParams()
    const query = params.get('q')?.trim() ?? ''
    return (
        <section className={s.section}>
            <header className={s.sectionBar}>
                <div>
                    <h2>Учебная статистика</h2>
                    <p>Найдите пользователя и откройте его прогресс</p>
                </div>
                <Search
                    key={query}
                    query={query}
                    apply={(value) => setParams(value ? { q: value } : {})}
                />
            </header>
            <Results key={query} query={query} />
        </section>
    )
}
