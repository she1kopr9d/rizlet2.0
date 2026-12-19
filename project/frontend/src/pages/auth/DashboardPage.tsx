import { useEffect, useState } from 'react'
import { Button, Skeleton, Alert } from '../../components/ui'
import { useNavigate } from 'react-router-dom'
import { me_request } from '../../services/auth_service'
import type { MeResponse } from '../../api/auth/me'
import s from './DashboardPage.module.css'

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
        if (alive) setState({ kind: 'success', user })
      })
      .catch((reason: unknown) => {
        if (!alive) return
        const message = reason instanceof Error ? reason.message : 'Не удалось загрузить профиль'
        setState({ kind: 'error', message })
      })
    return () => { alive = false }
  }, [])

  return (
    <main className={s.page}>
      {state.kind === 'loading' && <Skeleton width={220} height={38} />}
      {state.kind === 'error' && (
        <Alert tone="danger" title="Не удалось загрузить профиль" action={<Button variant="secondary" onClick={() => navigate('/login', { replace: true })}>Войти заново</Button>}>
          {state.message}
        </Alert>
      )}
      {state.kind === 'success' && <h1 className={s.nickname}>{state.user.username}</h1>}
    </main>
  )
}
