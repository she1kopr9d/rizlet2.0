// src/pages/DashboardPage.tsx
import { useEffect, useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { LogOut, Shield, User as UserIcon, Mail } from 'lucide-react'
import { me_request } from '../../services/auth_service'
import { Button } from '../../components/ui/Button'
import { Badge, Skeleton } from '../../components/ui/Feedback'
import s from './DashboardPage.module.css'
import { logout_request } from '../../services/auth_service'
import type { MeResponse } from "../../api/auth/me";

type State =
    | { kind: 'loading' }
    | { kind: 'success'; user: MeResponse }
    | { kind: 'error'; message: string }

export default function DashboardPage() {
    const navigate = useNavigate()
    const [state, setState] = useState<State>({ kind: 'loading' })

    useEffect(() => {
        let alive = true
        me_request()
        .then((user) => {
            if (!alive) return
            setState({ kind: 'success', user })
        })
        .catch((err) => {
            if (!alive) return
            const message = err instanceof Error ? err.message : 'Не удалось загрузить профиль'
            setState({ kind: 'error', message })
        })
        return () => {
        alive = false
        }
    }, [])

    async function handleLogout() {
        await logout_request();
    }

    return (
        <main className={s.page}>
        <div className={s.container}>
            <header className={s.topbar}>
            <p className={s.eyebrow}>профиль</p>
            <Button
                type="button"
                variant="ghost"
                size="sm"
                onClick={handleLogout}
                iconLeft={<LogOut size={14} />}
            >
                Выйти
            </Button>
            </header>

            {state.kind === 'loading' && (
            <div className={s.card}>
                <Skeleton width={180} height={26} />
                <div style={{ height: 12 }} />
                <Skeleton width={240} height={16} />
                <div style={{ height: 32 }} />
                <Skeleton width="100%" height={40} />
                <div style={{ height: 12 }} />
                <Skeleton width="100%" height={40} />
            </div>
            )}

            {state.kind === 'error' && (
            <div className={s.card}>
                <h2 className={s.title}>Не удалось загрузить профиль</h2>
                <p className={s.subtitle}>{state.message}</p>
                <div style={{ marginTop: 'var(--s-4)' }}>
                <Button
                    type="button"
                    variant="secondary"
                    onClick={() => navigate('/login', { replace: true })}
                >
                    Войти заново
                </Button>
                </div>
            </div>
            )}

            {state.kind === 'success' && (
            <>
                <section className={s.card}>
                <header className={s.userHead}>
                    <div className={s.avatar}>
                    {state.user.username.slice(0, 2).toUpperCase()}
                    </div>
                    <div className={s.userInfo}>
                    <h1 className={s.username}>{state.user.username}</h1>
                    <p className={s.email}>
                        <Mail size={14} />
                        {state.user.email}
                    </p>
                    </div>
                </header>

                <div className={s.metaRow}>
                    <span className={s.metaKey}>ID</span>
                    <span className={s.metaValue}>#{state.user.id}</span>
                </div>
                </section>

                <section className={s.section}>
                <h2 className={s.sectionTitle}>
                    <Shield size={14} />
                    Роли
                </h2>
                {state.user.roles.length > 0 ? (
                    <div className={s.chips}>
                    {state.user.roles.map((role) => (
                        <Badge key={role} tone="accent">
                        {role}
                        </Badge>
                    ))}
                    </div>
                ) : (
                    <p className={s.empty}>Ролей нет</p>
                )}
                </section>

                <section className={s.section}>
                <h2 className={s.sectionTitle}>
                    <UserIcon size={14} />
                    Права доступа
                </h2>
                {state.user.permissions.length > 0 ? (
                    <ul className={s.permList}>
                    {state.user.permissions.map((perm) => (
                        <li key={perm} className={s.perm}>
                        <span className={s.permDot} aria-hidden="true" />
                        <span>{perm}</span>
                        </li>
                    ))}
                    </ul>
                ) : (
                    <p className={s.empty}>Прав нет</p>
                )}
                </section>
            </>
            )}
        </div>
        </main>
    )
}