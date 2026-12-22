import { ArrowLeft, Home } from 'lucide-react'
import { buttonClass } from '../components/ui'
import s from './NotFoundPage.module.css'

export default function NotFoundPage() {
    return (
        <main className={s.page}>
            <div className={s.card}>
                <p className={s.code}>404</p>
                <h1 className={s.title}>Страница не найдена</h1>
                <p className={s.subtitle}>
                    Возможно, её удалили, переименовали или вы ошиблись в адресе.
                </p>

                <div className={s.actions}>
                    <a href="/" className={buttonClass({ variant: 'primary', block: true })}>
                        <Home size={16} />
                        На главную
                    </a>
                    <button
                        type="button"
                        className={buttonClass({ variant: 'ghost', block: true })}
                        onClick={() => history.back()}
                    >
                        <ArrowLeft size={16} />
                        Назад
                    </button>
                </div>
            </div>
        </main>
    )
}
