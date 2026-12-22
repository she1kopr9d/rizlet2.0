import { PageControls } from '../../components/ui/PageControls'
import { usePagination } from '../../hooks/usePagination'
import { useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { ArrowLeft, MonitorSmartphone, RefreshCw, ShieldCheck } from 'lucide-react'
import {
    Alert,
    Badge,
    Button,
    ConfirmDialog,
    EmptyState,
    ListGroup,
    ListRow,
} from '../../components/ui'
import { Loader } from '../../components/ui/Feedback'
import { formatDateTime } from '../../lib/format'
import { logout_request } from '../../services/auth_service'
import { list_sessions, revoke_session, type UserSession } from '../../services/auth_service'
import s from './SessionsPage.module.css'

export default function SessionsPage() {
    const navigate = useNavigate()
    const sessions = usePagination(list_sessions)
    const [selected, setSelected] = useState<UserSession | null>(null)
    const [busy, setBusy] = useState(false)
    const [error, setError] = useState<string>()

    const confirmRevoke = async () => {
        if (!selected) return
        setBusy(true)
        setError(undefined)
        try {
            await revoke_session(selected.id)
            if (selected.current) {
                await logout_request()
                navigate('/login', { replace: true })
                return
            }
            setSelected(null)
            sessions.reload()
        } catch (reason) {
            setError(reason instanceof Error ? reason.message : 'Не удалось отозвать сессию')
        } finally {
            setBusy(false)
        }
    }

    return (
        <main className={s.page}>
            <header className={s.header}>
                <div>
                    <p className={s.eyebrow}>Настройки аккаунта</p>
                    <h1 className={s.title}>Сессии</h1>
                    <p className={s.description}>
                        Здесь показаны активные входы в аккаунт. Завершите сессии, которыми больше
                        не пользуетесь.
                    </p>
                </div>
                <Button
                    variant="secondary"
                    iconLeft={<ArrowLeft size={16} />}
                    onClick={() => navigate('/profile')}
                >
                    Профиль
                </Button>
            </header>

            {error && (
                <Alert tone="danger" title="Не удалось завершить сессию">
                    {error}
                </Alert>
            )}
            {sessions.error && (
                <Alert
                    tone="danger"
                    title="Не удалось загрузить сессии"
                    action={
                        <Button variant="secondary" onClick={sessions.reload}>
                            Повторить
                        </Button>
                    }
                >
                    {sessions.error}
                </Alert>
            )}

            <section className={s.panel} aria-labelledby="sessions-heading">
                <div className={s.panelHeader}>
                    <div>
                        <h2 id="sessions-heading" className={s.panelTitle}>
                            Активные сессии
                        </h2>
                        <p className={s.panelHint}>Если сессия вам незнакома, завершите его.</p>
                    </div>
                    <Button
                        variant="ghost"
                        onClick={sessions.reload}
                        disabled={sessions.loading}
                        iconLeft={<RefreshCw size={14} />}
                    >
                        Обновить
                    </Button>
                </div>

                {sessions.loading ? (
                    <div className={s.loading} role="status">
                        <Loader />
                        Загружаем список сессий…
                    </div>
                ) : sessions.data?.length ? (
                    <ListGroup className={s.list}>
                        {sessions.data.map((session) => (
                            <ListRow
                                key={session.id}
                                leading={
                                    <span className={s.sessionIcon}>
                                        <MonitorSmartphone size={17} />
                                    </span>
                                }
                                title={
                                    <span className={s.rowTitle}>
                                        {session.current ? 'Текущая сессия' : 'Другая сессия'}
                                        {session.current && <Badge tone="success">Сейчас</Badge>}
                                    </span>
                                }
                                subtitle={`Начат ${formatDateTime(session.created_at)}`}
                                trailing={
                                    <Button
                                        size="sm"
                                        variant="danger"
                                        onClick={() => setSelected(session)}
                                    >
                                        Завершить
                                    </Button>
                                }
                            />
                        ))}
                    </ListGroup>
                ) : (
                    <EmptyState
                        icon={<ShieldCheck size={22} />}
                        title="Активных сеансов нет"
                        description="Когда вы войдёте в аккаунт, здесь появится текущий сеанс."
                        compact
                    />
                )}
            </section>

            <PageControls meta={sessions.meta} onChange={sessions.setPage} />
            <ConfirmDialog
                open={selected !== null}
                onClose={() => !busy && setSelected(null)}
                onConfirm={confirmRevoke}
                title={selected?.current ? 'Завершить текущую сессию?' : 'Завершить эту сессию?'}
                description={
                    selected?.current
                        ? 'Вы выйдете из аккаунта на этом устройстве.'
                        : 'В этом месте потребуется войти в аккаунт снова.'
                }
                confirmLabel={selected?.current ? 'Завершить и выйти' : 'Завершить сеанс'}
                loading={busy}
            />
        </main>
    )
}
