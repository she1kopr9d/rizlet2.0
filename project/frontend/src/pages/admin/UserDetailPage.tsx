import { avatarUrl } from '../../services/profile-service'
import { Avatar } from '../../components/ui'
import { useCallback, useState } from 'react'
import { Link, useLocation, useNavigate, useParams } from 'react-router-dom'
import { Alert, Button, Dialog, Field, Input, Loader, buttonClass } from '../../components/ui'
import { useMutation, useResource } from '../../hooks/useResource'
import UserRolesPage from './rbac/UserRolesPage'
import { useSessionProfile } from '../../hooks/useSessionProfile'
import {
    getUser,
    updateUserEmail,
    deleteUser,
    type AdminUser,
} from '../../services/admin/users-service'
import s from './Admin.module.css'

function UserEditor({ user, back }: { user: AdminUser; back: string }) {
    const profile = useSessionProfile()
    const navigate = useNavigate()
    const [email, setEmail] = useState(user.email)
    const [confirm, setConfirm] = useState(false)
    const [saved, setSaved] = useState(false)
    const [currentEmail, setCurrentEmail] = useState(user.email)
    const edit = useMutation(() => setSaved(true))
    const remove = useMutation(() => navigate(back, { replace: true }))
    const canWrite = profile?.permissions.includes('users.write')
    const self = profile?.id === user.id
    return (
        <section className={s.section}>
            <header className={s.sectionBar}>
                <div>
                    <Avatar
                        src={avatarUrl(user.avatar_asset_id)}
                        name={user.display_name}
                        size={48}
                    />
                    <h2>{user.username}</h2>
                    <p>Пользователь №{user.id}</p>
                </div>
            </header>
            <div className={s.card}>
                <h3>Электронная почта</h3>
                <form
                    className={s.editor}
                    onSubmit={(event) => {
                        event.preventDefault()
                        if (
                            !canWrite ||
                            edit.busy ||
                            email.trim() === currentEmail ||
                            !email.trim()
                        )
                            return
                        setSaved(false)
                        void edit.run(async () => {
                            const updated = await updateUserEmail(user.id, email.trim())
                            setEmail(updated.email)
                            setCurrentEmail(updated.email)
                        })
                    }}
                >
                    <Field
                        label="Email для входа и кодов подтверждения"
                        htmlFor="account-email"
                        error={edit.mutationError}
                    >
                        <div className={s.formRow}>
                            <Input
                                className={s.flexInput}
                                id="account-email"
                                type="email"
                                required
                                maxLength={254}
                                value={email}
                                readOnly={!canWrite}
                                invalid={Boolean(edit.mutationError)}
                                onChange={(event) => {
                                    setEmail(event.target.value)
                                    setSaved(false)
                                }}
                            />
                            {canWrite && (
                                <Button
                                    type="submit"
                                    loading={edit.busy}
                                    disabled={email.trim() === currentEmail || !email.trim()}
                                >
                                    Сохранить
                                </Button>
                            )}
                        </div>
                    </Field>
                    {saved && <Alert tone="success" title="Email обновлён" />}
                </form>
            </div>
            {profile?.permissions.includes('admin.panel') && (
                <Link
                    className={buttonClass({ variant: 'secondary' })}
                    to={'/admin/learning/' + user.id}
                >
                    Учебные данные
                </Link>
            )}
            {profile?.permissions.includes('roles.manage') && (
                <div className={s.card}>
                    <UserRolesPage embedded />
                </div>
            )}
            {canWrite && !self && (
                <div className={s.dangerCard}>
                    <div>
                        <h3>Удаление аккаунта</h3>
                        <p>Аккаунт, его роли и сессии будут удалены.</p>
                    </div>
                    <Button type="button" variant="danger" onClick={() => setConfirm(true)}>
                        Удалить пользователя
                    </Button>
                </div>
            )}
            <Dialog
                open={confirm}
                onClose={() => {
                    if (!remove.busy) setConfirm(false)
                }}
                title="Удалить пользователя?"
                description={user.username + ' потеряет доступ к аккаунту.'}
                footer={
                    <>
                        <Button
                            variant="secondary"
                            disabled={remove.busy}
                            onClick={() => setConfirm(false)}
                        >
                            Отмена
                        </Button>
                        <Button
                            variant="danger"
                            disabled={remove.busy}
                            onClick={() => void remove.run(() => deleteUser(user.id))}
                        >
                            Удалить
                        </Button>
                    </>
                }
            >
                {remove.mutationError && <Alert tone="danger">{remove.mutationError}</Alert>}
            </Dialog>
        </section>
    )
}

export default function UserDetailPage() {
    const { id } = useParams()
    const { search } = useLocation()
    const number = Number(id)
    const back = '/admin/users' + search
    const load = useCallback(
        async (signal: AbortSignal) => {
            if (!Number.isInteger(number) || number < 1 || number > 4294967295)
                throw new Error('Некорректный ID пользователя.')
            return getUser(number, signal)
        },
        [number],
    )
    const resource = useResource(load)
    return (
        <div className={s.section}>
            <Link className={buttonClass({ variant: 'link', className: s.back })} to={back}>
                ← Пользователи
            </Link>
            {resource.loading && (
                <div className={s.loading} role="status">
                    <Loader />
                    Загружаем профиль…
                </div>
            )}
            {resource.error && (
                <Alert
                    tone="danger"
                    title="Не удалось загрузить профиль"
                    action={
                        <Button variant="secondary" onClick={resource.reload}>
                            Повторить
                        </Button>
                    }
                >
                    {resource.error}
                </Alert>
            )}
            {resource.data && (
                <UserEditor key={resource.data.id} user={resource.data} back={back} />
            )}
        </div>
    )
}
