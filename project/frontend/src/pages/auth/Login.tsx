import { useState, type FormEvent } from 'react'
import { Link, useNavigate, useLocation } from 'react-router-dom'
import { Lock, User } from 'lucide-react'

import { Field, Input, PasswordInput, FieldGroup } from '../../components/ui/Field'
import { Button } from '../../components/ui/Button'
import { Checkbox } from '../../components/ui/Controls'
import { Alert } from '../../components/ui/Feedback'
import { login_request } from '../../services/auth_service'
import s from './AuthForm.module.css'

export default function LoginPage() {
    const navigate = useNavigate()
    const location = useLocation()
    const passwordReset = new URLSearchParams(location.search).get('passwordReset') === 'success'

    const fromState = (location.state as { from?: { pathname: string } | string } | null)?.from
    const from = typeof fromState === 'string' ? fromState : (fromState?.pathname ?? '/dashboard')

    const [identifier, setIdentifier] = useState('')
    const [password, setPassword] = useState('')
    const [remember, setRemember] = useState(true)
    const [showPassword, setShowPassword] = useState(false)

    const [loading, setLoading] = useState(false)
    const [error, setError] = useState<string | null>(null)
    const [touched, setTouched] = useState({ identifier: false, password: false })

    const identifierError = !touched.identifier
        ? undefined
        : !identifier.trim()
          ? 'Введите email или имя пользователя'
          : undefined

    const passwordError = !touched.password
        ? undefined
        : !password
          ? 'Введите пароль'
          : password.length < 8
            ? 'Пароль должен быть не короче 8 символов'
            : undefined

    async function handleSubmit(e: FormEvent<HTMLFormElement>) {
        e.preventDefault()
        setTouched({ identifier: true, password: true })
        setError(null)

        if (!identifier.trim() || password.length < 8) return

        setLoading(true)
        try {
            await login_request(identifier.trim(), password)
            navigate('/2fa', { replace: true, state: { from } })
        } catch (err) {
            setError(err instanceof Error ? err.message : 'Неверный логин или пароль')
        } finally {
            setLoading(false)
        }
    }

    return (
        <main className={s.page}>
            <div className={s.card}>
                <header className={s.head}>
                    <p className={s.eyebrow}>вход в систему</p>
                    <h1 className={s.title}>С возвращением</h1>
                    <p className={s.subtitle}>Введите email или имя пользователя и пароль</p>
                </header>

                <form onSubmit={handleSubmit} noValidate>
                    {passwordReset && (
                        <div className={s.alertSlot}>
                            <Alert tone="success" title="Пароль изменён">
                                Войдите с новым паролем.
                            </Alert>
                        </div>
                    )}
                    {error && (
                        <div className={s.alertSlot}>
                            <Alert tone="danger" title="Не удалось войти">
                                {error}
                            </Alert>
                        </div>
                    )}

                    <FieldGroup>
                        <Field
                            label="Email или имя пользователя"
                            htmlFor="login-identifier"
                            error={identifierError}
                        >
                            <Input
                                id="login-identifier"
                                name="identifier"
                                type="text"
                                autoComplete="username"
                                placeholder="you@example.com или username"
                                icon={<User size={16} />}
                                value={identifier}
                                onChange={(e) => setIdentifier(e.target.value)}
                                onBlur={() => setTouched((t) => ({ ...t, identifier: true }))}
                                invalid={!!identifierError}
                            />
                        </Field>

                        <Field label="Пароль" htmlFor="login-password" error={passwordError}>
                            <PasswordInput
                                id="login-password"
                                name="password"
                                autoComplete="current-password"
                                placeholder="••••••••"
                                icon={<Lock size={16} />}
                                visible={showPassword}
                                onToggle={() => setShowPassword((v) => !v)}
                                value={password}
                                onChange={(e) => setPassword(e.target.value)}
                                onBlur={() => setTouched((t) => ({ ...t, password: true }))}
                                invalid={!!passwordError}
                            />
                        </Field>
                    </FieldGroup>

                    <div className={s.row}>
                        <Checkbox
                            checked={remember}
                            onChange={setRemember}
                            label="Запомнить меня"
                        />
                        <Link to="/forgot-password" className={s.forgot}>
                            Забыли пароль?
                        </Link>
                    </div>

                    <Button type="submit" variant="primary" block loading={loading}>
                        Войти
                    </Button>
                </form>

                <footer className={s.foot}>
                    <span className={s.footText}>Нет аккаунта?</span>
                    <Link to="/register" className={s.link}>
                        Создать
                    </Link>
                </footer>
            </div>
        </main>
    )
}
