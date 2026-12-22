import { useEffect, useRef } from 'react'
import { useNavigate, useSearchParams } from 'react-router-dom'
import { Loader2 } from 'lucide-react'

import { confirm_email_request } from '../../services/auth_service'
import s from './VerifyEmailPage.module.css'

export default function VerifyEmailPage() {
    const [params] = useSearchParams()
    const navigate = useNavigate()
    const token = params.get('token')

    const started = useRef(false)

    useEffect(() => {
        if (started.current) return
        started.current = true

        if (!token) {
            navigate('/404', { replace: true })
            return
        }
        confirm_email_request(token)
            .then(() => {
                navigate('/login', { replace: true, state: { verified: true } })
            })
            .catch(() => {
                navigate('/404', { replace: true })
            })
    }, [token, navigate])

    return (
        <main className={s.page}>
            <div className={s.card}>
                <div className={s.icon}>
                    <Loader2 size={22} className={s.spin} />
                </div>

                <header className={s.head}>
                    <p className={s.eyebrow}>подтверждение email</p>
                    <h1 className={s.title}>Проверяем ссылку…</h1>
                    <p className={s.subtitle}>
                        Обычно это занимает пару секунд. Не закрывайте вкладку.
                    </p>
                </header>
            </div>
        </main>
    )
}
