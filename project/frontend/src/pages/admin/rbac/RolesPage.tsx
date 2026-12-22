import { useState } from 'react'
import { Link } from 'react-router-dom'
import {
    Alert,
    Button,
    Dialog,
    EmptyState,
    Field,
    Input,
    Loader,
    Pagination,
    Table,
    Td,
    Th,
    Tr,
    buttonClass,
} from '../../../components/ui'
import { useRoles } from '../../../hooks/rbac/useRoles'
import s from './Rbac.module.css'

export default function RolesPage() {
    const { data, loading, error, meta, setPage, create, remove, busy, mutationError } = useRoles()
    const [name, setName] = useState('')
    const [pendingDelete, setPendingDelete] = useState<{ id: number; label: string }>()

    const handleCreate = async (e: React.FormEvent) => {
        e.preventDefault()
        if (!name.trim()) return
        if (await create({ verbose_name: name.trim() })) setName('')
    }

    if (loading)
        return (
            <div className={s.loading} role="status">
                <Loader />
                Загрузка…
            </div>
        )
    if (error) return <Alert tone="danger">{error}</Alert>

    return (
        <section className={s.page}>
            <header className={s.header}>
                <h2>Роли</h2>
                <p className={s.subtitle}>Создание, переименование и удаление ролей</p>
            </header>

            <form className={s.inlineForm} onSubmit={handleCreate}>
                <Field label="Название новой роли" htmlFor="new-role-name" className={s.flexField}>
                    <Input
                        id="new-role-name"
                        value={name}
                        onChange={(e) => setName(e.target.value)}
                        maxLength={80}
                    />
                </Field>
                <Button type="submit" disabled={busy || !name.trim()}>
                    Создать
                </Button>
            </form>

            {!pendingDelete && mutationError && <Alert tone="danger">{mutationError}</Alert>}
            {data.length === 0 && <EmptyState compact title="Ролей пока нет" />}
            {data.length > 0 && (
                <Table>
                    <thead>
                        <Tr>
                            <Th scope="col">ID</Th>
                            <Th scope="col">Название</Th>
                            <Th scope="col">Права</Th>
                            <Th align="right" scope="col">
                                Действия
                            </Th>
                        </Tr>
                    </thead>
                    <tbody>
                        {data.map((role) => (
                            <Tr key={role.id}>
                                <Td className={s.mono}>{role.id}</Td>
                                <Td>
                                    <Link to={`/admin/roles/${role.id}`} className={s.link}>
                                        {role.verbose_name}
                                    </Link>
                                </Td>
                                <Td className={s.mono}>{role.permissions.length}</Td>
                                <Td align="right">
                                    <div className={s.actions}>
                                        <Link
                                            className={buttonClass({
                                                variant: 'secondary',
                                                size: 'sm',
                                            })}
                                            to={`/admin/roles/${role.id}`}
                                        >
                                            Открыть
                                        </Link>
                                        <Button
                                            variant="ghost"
                                            size="sm"
                                            disabled={busy}
                                            onClick={() =>
                                                setPendingDelete({
                                                    id: role.id,
                                                    label: role.verbose_name,
                                                })
                                            }
                                        >
                                            Удалить
                                        </Button>
                                    </div>
                                </Td>
                            </Tr>
                        ))}
                    </tbody>
                </Table>
            )}
            {meta && meta.total > 0 && (
                <Pagination
                    page={meta.page}
                    pages={meta.total_pages}
                    total={meta.total}
                    perPage={meta.per_page}
                    onChange={setPage}
                />
            )}
            <Dialog
                open={Boolean(pendingDelete)}
                onClose={() => {
                    if (!busy) setPendingDelete(undefined)
                }}
                title="Удалить роль?"
                description={
                    pendingDelete &&
                    'Роль «' + pendingDelete.label + '» будет снята со всех пользователей.'
                }
                footer={
                    <>
                        <Button
                            variant="secondary"
                            disabled={busy}
                            onClick={() => setPendingDelete(undefined)}
                        >
                            Отмена
                        </Button>
                        <Button
                            variant="danger"
                            disabled={busy}
                            onClick={async () => {
                                if (pendingDelete && (await remove(pendingDelete.id)))
                                    setPendingDelete(undefined)
                            }}
                        >
                            Удалить
                        </Button>
                    </>
                }
            >
                {mutationError && <Alert tone="danger">{mutationError}</Alert>}
            </Dialog>
        </section>
    )
}
