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
import { PageControls } from '../../../components/ui/PageControls'
import s from './Rbac.module.css'

export default function UserRolesPage({ embedded = false }: { embedded?: boolean }) {
    const { id } = useParams()
    const userId = Number(id)
    const {
        assigned,
        available: options,
        loading,
        error,
        assign,
        unassign,
        busy,
        mutationError,
    } = useUserRoles(userId)

    const [selected, setSelected] = useState<number | ''>('')

    if (!Number.isFinite(userId)) return <Alert tone="danger">Неверный id</Alert>
    if (loading)
        return (
            <div className={s.loading} role="status">
                <Loader />
                Загрузка…
            </div>
        )
    if (error) return <Alert tone="danger">{error}</Alert>

    const available = options.data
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
                    <h1>Роли пользователя #{userId}</h1>
                    <p className={s.subtitle}>Назначение и снятие ролей</p>
                </header>
            )}

            {mutationError && <Alert tone="danger">{mutationError}</Alert>}
            {assigned.data.length === 0 ? (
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
                        {assigned.data.map((role) => (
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

            <PageControls meta={assigned.meta} onChange={assigned.setPage} />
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
            <PageControls
                meta={options.meta}
                onChange={(page) => {
                    setSelected('')
                    options.setPage(page)
                }}
            />
        </section>
    )
}
