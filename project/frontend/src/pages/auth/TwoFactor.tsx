import { useState, type FormEvent } from 'react'
import { Link } from 'react-router-dom'
import { ArrowLeft, ShieldCheck } from 'lucide-react'
import { verify_2fa_request } from '../../services/auth_service'
import { OtpInput } from '../../components/ui/Field'
import { Button } from '../../components/ui/Button'
import { Alert } from '../../components/ui/Feedback'
import s from './TwoFactor.module.css'

export default function TwoFactorPage() {
    const [code, setCode] = useState('')
    const [loading, setLoading] = useState(false)
    const [error, setError] = useState<string | null>(null)

    async function handleSubmit(e: FormEvent<HTMLFormElement>) {
        e.preventDefault()
        setError(null)

        if (code.length !== 6) {
            setError('Введите 6-значный код')
            return
        }

        setLoading(true)
        try {
            await verify_2fa_request(code)
        } catch (err) {
            setError(err instanceof Error ? err.message : 'Неверный код')
        } finally {
            setLoading(false)
        }
    }

    function handleBack() {}

    return (
        <main className={s.page}>
            <div className={s.card}>
                <div className={s.icon}>
                    <ShieldCheck size={22} />
                </div>

                <header className={s.head}>
                    <p className={s.eyebrow}>двухфакторная аутентификация</p>
                    <h1 className={s.title}>Введите код</h1>
                    <p className={s.subtitle}>
                        6-значный код из приложения-аутентификатора или письма
                    </p>
                </header>

                <form onSubmit={handleSubmit} noValidate>
                    {error && (
                        <div className={s.alertSlot}>
                            <Alert tone="danger" title="Не удалось подтвердить">
                                {error}
                            </Alert>
                        </div>
                    )}

                    <div className={s.otpWrap}>
                        <OtpInput
                            value={code}
                            onChange={setCode}
                            length={6}
                            invalid={!!error}
                            autoFocus
                            label="Код подтверждения"
                        />
                    </div>

                    <Button type="submit" variant="primary" block loading={loading}>
                        Подтвердить
                    </Button>

                    <button
                        type="button"
                        className={s.back}
                        onClick={handleBack}
                        disabled={loading}
                    >
                        <ArrowLeft size={14} />
                        <span>Назад к входу</span>
                    </button>
                </form>

                <footer className={s.foot}>
                    <span className={s.footText}>Нет доступа к коду?</span>
                    <Link to="/support" className={s.link}>
                        Связаться с поддержкой
                    </Link>
                </footer>
            </div>
        </main>
    )
}
