import { useState } from 'react'
import { Link, useParams } from 'react-router-dom'
import {
    Alert,
    Button,
    EmptyState,
    Field,
    Input,
    ListGroup,
    ListRow,
    Loader,
    buttonClass,
} from '../../../components/ui'
import { useAllPermissions } from '../../../hooks/rbac/usePermissions'
import { useRole } from '../../../hooks/rbac/useRoles'
import s from './Rbac.module.css'

export default function RoleDetailPage() {
    const { id } = useParams()
    const roleId = Number(id)
    const roles = useRole(roleId)
    const permissions = useAllPermissions()

    const role = roles.data

    const [draft, setDraft] = useState<{ id: number; name: string } | null>(null)
    const { busy, mutationError } = roles

    if (!Number.isFinite(roleId)) return <Alert tone="danger">Неверный id</Alert>
    if (roles.loading || permissions.loading)
        return (
            <div className={s.loading} role="status">
                <Loader />
                Загрузка…
            </div>
        )
    if (roles.error || permissions.error)
        return <Alert tone="danger">{roles.error || permissions.error}</Alert>
    if (!role) return <Alert tone="danger">Роль не найдена</Alert>

    const name = draft?.id === roleId ? draft.name : role.verbose_name

    const handleRename = async (e: React.FormEvent) => {
        e.preventDefault()
        if (!name.trim() || name.trim() === role.verbose_name) return
        if (await roles.rename({ verbose_name: name.trim() })) setDraft(null)
    }

    const available = (permissions.data ?? []).filter((p) => !role.permissions.includes(p.code))

    return (
        <section className={s.page}>
            <header className={s.header}>
                <Link
                    className={buttonClass({ variant: 'link', className: s.back })}
                    to="/admin/roles"
                >
                    ← Роли
                </Link>
                <h2>Роль «{role.verbose_name}»</h2>
                <p className={s.subtitle}>ID {role.id}</p>
            </header>

            {mutationError && <Alert tone="danger">{mutationError}</Alert>}
            <form className={s.inlineForm} onSubmit={handleRename}>
                <Field label="Название роли" htmlFor="role-name" className={s.flexField}>
                    <Input
                        id="role-name"
                        value={name}
                        onChange={(e) => setDraft({ id: roleId, name: e.target.value })}
                        maxLength={80}
                    />
                </Field>
                <Button
                    type="submit"
                    disabled={busy || !name.trim() || name.trim() === role.verbose_name}
                >
                    Переименовать
                </Button>
            </form>

            <h2 className={s.sectionTitle}>Права роли</h2>
            {role.permissions.length === 0 ? (
                <EmptyState compact title="Права не назначены" />
            ) : (
                <ListGroup>
                    {role.permissions.map((code) => (
                        <ListRow
                            key={code}
                            title={code}
                            subtitle={
                                permissions.data?.find((permission) => permission.code === code)
                                    ?.verbose_name
                            }
                            trailing={
                                <Button
                                    variant="ghost"
                                    size="sm"
                                    disabled={busy}
                                    aria-label={`Убрать право ${code}`}
                                    onClick={() => roles.removePermission(code)}
                                >
                                    Убрать
                                </Button>
                            }
                        />
                    ))}
                </ListGroup>
            )}

            <h2 className={s.sectionTitle}>Добавить права</h2>
            {available.length === 0 ? (
                <EmptyState compact title="Все права уже назначены" />
            ) : (
                <ListGroup>
                    {available.map((permission) => (
                        <ListRow
                            key={permission.code}
                            title={permission.verbose_name}
                            subtitle={permission.code}
                            trailing={
                                <Button
                                    variant="secondary"
                                    size="sm"
                                    disabled={busy}
                                    aria-label={`Добавить право ${permission.code}`}
                                    onClick={() =>
                                        roles.addPermissions({ codes: [permission.code] })
                                    }
                                >
                                    Добавить
                                </Button>
                            }
                        />
                    ))}
                </ListGroup>
            )}
        </section>
    )
}
