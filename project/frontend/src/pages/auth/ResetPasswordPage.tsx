import { useState, type FormEvent } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router-dom'
import { Lock } from 'lucide-react'
import { Alert } from '../../components/ui/Feedback'
import { Button } from '../../components/ui/Button'
import { Field, PasswordInput } from '../../components/ui/Field'
import { confirm_password_reset } from '../../services/auth_service'
import s from './ForgotPasswordPage.module.css'

export default function ResetPasswordPage() {
    const [params] = useSearchParams()
    const navigate = useNavigate()
    const token = params.get('token') ?? ''
    const [password, setPassword] = useState('')
    const [confirm, setConfirm] = useState('')
    const [showPassword, setShowPassword] = useState(false)
    const [loading, setLoading] = useState(false)
    const [error, setError] = useState('')
    const [touched, setTouched] = useState(false)
    const [confirmTouched, setConfirmTouched] = useState(false)
    const passwordError =
        touched && password.length < 8 ? 'Пароль должен содержать не менее 8 символов' : undefined
    const confirmError = confirmTouched && confirm !== password ? 'Пароли не совпадают' : undefined

    async function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault()
        setTouched(true)
        setConfirmTouched(true)
        setError('')
        if (!token) {
            setError('В ссылке нет токена. Запросите письмо для сброса пароля ещё раз.')
            return
        }
        if (password.length < 8 || password.length > 256 || password !== confirm) return
        setLoading(true)
        try {
            await confirm_password_reset(token, password)
            navigate('/login?passwordReset=success', { replace: true })
        } catch (reason) {
            setError(
                reason instanceof Error
                    ? reason.message
                    : 'Не удалось изменить пароль. Запросите новую ссылку.',
            )
        } finally {
            setLoading(false)
        }
    }

    return (
        <main className={s.page}>
            <section className={s.card}>
                <Link to="/login" className={s.back}>
                    ← <span>Назад ко входу</span>
                </Link>
                <header className={s.head}>
                    <p className={s.eyebrow}>новый пароль</p>
                    <h1 className={s.title}>Задайте пароль</h1>
                    <p className={s.subtitle}>
                        Ссылка действует 30 минут. Новый пароль должен отличаться от текущего.
                    </p>
                </header>
                <form onSubmit={submit} noValidate>
                    {error && (
                        <div className={s.alertSlot}>
                            <Alert tone="danger" title="Не удалось изменить пароль">
                                {error}
                            </Alert>
                        </div>
                    )}
                    <Field
                        label="Новый пароль"
                        htmlFor="reset-password"
                        error={passwordError}
                        hint="От 8 до 256 символов"
                    >
                        <PasswordInput
                            id="reset-password"
                            name="password"
                            autoComplete="new-password"
                            icon={<Lock size={16} />}
                            visible={showPassword}
                            onToggle={() => setShowPassword((value) => !value)}
                            value={password}
                            onChange={(event) => setPassword(event.target.value)}
                            onBlur={() => setTouched(true)}
                            invalid={!!passwordError}
                        />
                    </Field>
                    <Field label="Повторите пароль" htmlFor="reset-confirm" error={confirmError}>
                        <PasswordInput
                            id="reset-confirm"
                            name="confirm"
                            autoComplete="new-password"
                            icon={<Lock size={16} />}
                            visible={showPassword}
                            onToggle={() => setShowPassword((value) => !value)}
                            value={confirm}
                            onChange={(event) => setConfirm(event.target.value)}
                            onBlur={() => setConfirmTouched(true)}
                            invalid={!!confirmError}
                        />
                    </Field>
                    <div className={s.actions}>
                        <Button type="submit" variant="primary" block loading={loading}>
                            Сохранить новый пароль
                        </Button>
                    </div>
                </form>
            </section>
        </main>
    )
}
