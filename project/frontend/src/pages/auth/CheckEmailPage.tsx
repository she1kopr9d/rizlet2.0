import { useState } from 'react'
import { Link, useSearchParams } from 'react-router-dom'
import { MailCheck, RotateCw } from 'lucide-react'

import { Button } from '../../components/ui/Button'
import { Alert } from '../../components/ui/Feedback'
import { resend_verification_request } from '../../services/auth_service'
import s from './CheckEmailPage.module.css'

export default function CheckEmailPage() {
    const [params] = useSearchParams()
    const email = params.get('email')

    const [loading, setLoading] = useState(false)
    const [error, setError] = useState<string | null>(null)
    const [sent, setSent] = useState(false)

    async function handleResend() {
        if (!email) {
            setError('Не указан email — вернитесь на страницу регистрации')
            return
        }
        setLoading(true)
        setError(null)
        setSent(false)
        try {
            await resend_verification_request(email)
            setSent(true)
        } catch (err) {
            setError(err instanceof Error ? err.message : 'Не удалось отправить письмо')
        } finally {
            setLoading(false)
        }
    }

    return (
        <main className={s.page}>
            <div className={s.card}>
                <div className={s.icon}>
                    <MailCheck size={22} />
                </div>

                <header className={s.head}>
                    <p className={s.eyebrow}>регистрация завершена</p>
                    <h1 className={s.title}>Проверьте почту</h1>
                    <p className={s.subtitle}>
                        Мы отправили письмо со ссылкой для подтверждения
                        {email ? (
                            <>
                                {' '}
                                на <span className={s.email}>{email}</span>
                            </>
                        ) : (
                            ' на вашу почту'
                        )}
                        . Перейдите по ней, чтобы активировать аккаунт.
                    </p>
                </header>

                {error && (
                    <div className={s.alertSlot}>
                        <Alert tone="danger" title="Ошибка">
                            {error}
                        </Alert>
                    </div>
                )}

                {sent && (
                    <div className={s.alertSlot}>
                        <Alert tone="success" title="Письмо отправлено">
                            Если адрес существует — письмо ушло повторно.
                        </Alert>
                    </div>
                )}

                <div className={s.actions}>
                    <Button
                        type="button"
                        variant="secondary"
                        block
                        loading={loading}
                        disabled={!email}
                        iconLeft={<RotateCw size={15} />}
                        onClick={handleResend}
                    >
                        Отправить письмо ещё раз
                    </Button>
                    <Link to="/login" className={s.linkCenter}>
                        Перейти к входу
                    </Link>
                </div>

                <footer className={s.foot}>
                    <span className={s.footText}>Указали неверный email?</span>
                    <Link to="/register" className={s.link}>
                        Зарегистрироваться заново
                    </Link>
                </footer>
            </div>
        </main>
    )
}
