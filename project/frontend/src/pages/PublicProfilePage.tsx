import { useEffect, useState } from 'react'
import { Alert, Skeleton } from '../components/ui'
import { get_public_profile, type PublicProfile } from '../api/profiles'
import s from './PublicProfilePage.module.css'

type State =
  | { kind: 'loading' }
  | { kind: 'success'; profile: PublicProfile }
  | { kind: 'not_found' }
  | { kind: 'error'; message: string }

export default function PublicProfilePage({ username }: { username: string }) {
  const [state, setState] = useState<State>({ kind: 'loading' })

  useEffect(() => {
    let alive = true
    get_public_profile(username).then(
      (profile) => { if (alive) setState({ kind: 'success', profile }) },
      (reason: unknown) => {
        if (!alive) return
        if (reason instanceof Error && /404|не найден/i.test(reason.message)) {
          setState({ kind: 'not_found' })
          return
        }
        setState({ kind: 'error', message: reason instanceof Error ? reason.message : 'Не удалось загрузить профиль' })
      },
    )
    return () => { alive = false }
  }, [username])

  return (
    <main className={s.page}>
      {state.kind === 'loading' && <Skeleton width={220} height={38} />}
      {state.kind === 'success' && <h1 className={s.nickname}>{state.profile.username}</h1>}
      {state.kind === 'not_found' && <Alert tone="warning" title="Профиль не найден">Проверьте никнейм в адресе.</Alert>}
      {state.kind === 'error' && <Alert tone="danger" title="Не удалось открыть профиль">{state.message}</Alert>}
    </main>
  )
}
