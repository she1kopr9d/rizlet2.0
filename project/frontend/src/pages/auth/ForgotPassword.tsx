import { useState, type FormEvent } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { ArrowLeft, Mail, MailCheck } from 'lucide-react'

import { Field, Input } from '../../components/ui/Field'
import { Button } from '../../components/ui/Button'
import { Alert } from '../../components/ui/Feedback'
import s from './ForgotPasswordPage.module.css'
import { request_password_reset } from '../../services/auth_service'

const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/

export default function ForgotPasswordPage() {
    const navigate = useNavigate()

    const [email, setEmail] = useState('')
    const [touched, setTouched] = useState(false)

    const [loading, setLoading] = useState(false)
    const [error, setError] = useState<string | null>(null)
    const [sent, setSent] = useState(false)

    const emailError = !touched
        ? undefined
        : !email
          ? 'Введите email'
          : !EMAIL_RE.test(email)
            ? 'Некорректный email'
            : undefined

    async function handleSubmit(e: FormEvent<HTMLFormElement>) {
        e.preventDefault()
        setTouched(true)
        setError(null)

        if (!email || !EMAIL_RE.test(email)) return

        setLoading(true)
        try {
            await request_password_reset(email.trim())
            setSent(true)
        } catch (err) {
            setError(err instanceof Error ? err.message : 'Не удалось отправить письмо')
        } finally {
            setLoading(false)
        }
    }

    if (sent) {
        return (
            <main className={s.page}>
                <div className={s.card}>
                    <div className={s.sentIcon}>
                        <MailCheck size={22} />
                    </div>

                    <header className={s.head}>
                        <p className={s.eyebrow}>письмо отправлено</p>
                        <h1 className={s.title}>Проверьте почту</h1>
                        <p className={s.subtitle}>
                            Если аккаунт с таким адресом существует, на него отправлена инструкция
                            по сбросу пароля: <span className={s.email}>{email}</span>. Ссылка
                            действует 30 минут.
                        </p>
                    </header>

                    <div className={s.sentActions}>
                        <Button
                            type="button"
                            variant="primary"
                            block
                            onClick={() => navigate('/login', { replace: true })}
                        >
                            Вернуться к входу
                        </Button>
                        <Button
                            type="button"
                            variant="ghost"
                            block
                            onClick={() => {
                                setSent(false)
                                setTouched(false)
                            }}
                        >
                            Отправить ещё раз
                        </Button>
                    </div>

                    <footer className={s.foot}>
                        <span className={s.footText}>Не пришло письмо?</span>
                        <Link to="/support" className={s.link}>
                            Связаться с поддержкой
                        </Link>
                    </footer>
                </div>
            </main>
        )
    }

    return (
        <main className={s.page}>
            <div className={s.card}>
                <Link to="/login" className={s.back}>
                    <ArrowLeft size={14} />
                    <span>Назад к входу</span>
                </Link>

                <header className={s.head}>
                    <p className={s.eyebrow}>восстановление</p>
                    <h1 className={s.title}>Забыли пароль?</h1>
                    <p className={s.subtitle}>
                        Укажите email, на который зарегистрирован аккаунт — мы отправим ссылку для
                        сброса пароля.
                    </p>
                </header>

                <form onSubmit={handleSubmit} noValidate>
                    {error && (
                        <div className={s.alertSlot}>
                            <Alert tone="danger" title="Не удалось отправить письмо">
                                {error}
                            </Alert>
                        </div>
                    )}

                    <Field label="Email" htmlFor="forgot-email" error={emailError}>
                        <Input
                            id="forgot-email"
                            name="email"
                            type="email"
                            inputMode="email"
                            autoComplete="email"
                            autoFocus
                            placeholder="you@example.com"
                            icon={<Mail size={16} />}
                            value={email}
                            onChange={(e) => setEmail(e.target.value)}
                            onBlur={() => setTouched(true)}
                            invalid={!!emailError}
                        />
                    </Field>

                    <div className={s.actions}>
                        <Button type="submit" variant="primary" block loading={loading}>
                            Отправить ссылку
                        </Button>
                    </div>
                </form>

                <footer className={s.foot}>
                    <span className={s.footText}>Вспомнили пароль?</span>
                    <Link to="/login" className={s.link}>
                        Войти
                    </Link>
                </footer>
            </div>
        </main>
    )
}
