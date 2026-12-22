import { useState } from 'react'
import { useParams } from 'react-router-dom'
import {
    Alert,
    Button,
    EmptyState,
    Field,
    Loader,
    Select,
    Table,
    Td,
    Th,
    Tr,
} from '../../../components/ui'
import { useUserRoles } from '../../../hooks/rbac/useUserRoles'
import { useAllRoles } from '../../../hooks/rbac/useRoles'
import s from './Rbac.module.css'

export default function UserRolesPage({ embedded = false }: { embedded?: boolean }) {
    const { id } = useParams()
    const userId = Number(id)
    const { data, loading, error, assign, unassign, busy, mutationError } = useUserRoles(userId)
    const roles = useAllRoles()
    const [selected, setSelected] = useState<number | ''>('')

    if (!Number.isFinite(userId)) return <Alert tone="danger">Неверный id</Alert>
    if (loading || roles.loading)
        return (
            <div className={s.loading} role="status">
                <Loader />
                Загрузка…
            </div>
        )
    if (error || roles.error) return <Alert tone="danger">{error || roles.error}</Alert>
    if (!data) return null

    const assignedIds = new Set(data.roles.map((r) => r.id))
    const available = (roles.data ?? []).filter((r) => !assignedIds.has(r.id))

    const handleAssign = async () => {
        if (selected === '') return
        if (await assign({ role_id: selected })) setSelected('')
    }

    return (
        <section className={s.page}>
            {embedded ? (
                <h3>Роли пользователя</h3>
            ) : (
                <header className={s.header}>
                    <h1>Роли пользователя #{data.user_id}</h1>
                    <p className={s.subtitle}>Назначение и снятие ролей</p>
                </header>
            )}

            {mutationError && <Alert tone="danger">{mutationError}</Alert>}
            {data.roles.length === 0 ? (
                <EmptyState compact title="Ролей нет" />
            ) : (
                <Table>
                    <thead>
                        <Tr>
                            <Th scope="col">ID</Th>
                            <Th scope="col">Название</Th>
                            <Th align="right" scope="col">
                                Действия
                            </Th>
                        </Tr>
                    </thead>
                    <tbody>
                        {data.roles.map((role) => (
                            <Tr key={role.id}>
                                <Td className={s.mono}>{role.id}</Td>
                                <Td>{role.verbose_name}</Td>
                                <Td align="right">
                                    <div className={s.actions}>
                                        <Button
                                            variant="ghost"
                                            size="sm"
                                            disabled={busy}
                                            onClick={() => unassign(role.id)}
                                        >
                                            Снять
                                        </Button>
                                    </div>
                                </Td>
                            </Tr>
                        ))}
                    </tbody>
                </Table>
            )}

            <form
                className={s.inlineForm}
                onSubmit={(event) => {
                    event.preventDefault()
                    if (!busy) void handleAssign()
                }}
            >
                <Field
                    label="Назначить роль"
                    htmlFor="assign-role"
                    className={s.flexField}
                    hint={available.length ? undefined : 'Нет доступных ролей'}
                >
                    <Select
                        id="assign-role"
                        value={selected}
                        disabled={!available.length}
                        onChange={(event) =>
                            setSelected(event.target.value === '' ? '' : Number(event.target.value))
                        }
                    >
                        <option value="">Выберите роль</option>
                        {available.map((role) => (
                            <option key={role.id} value={role.id}>
                                {role.verbose_name}
                            </option>
                        ))}
                    </Select>
                </Field>
                <Button type="submit" disabled={busy || selected === ''}>
                    Назначить
                </Button>
            </form>
        </section>
    )
}
