import { useState } from 'react'
import { Alert, Button, ConfirmDialog, Loader } from '../../components/ui'
import { useResource } from '../../hooks/useResource'
import { adminGet, adminWrite } from './educationApi'
import s from './Admin.module.css'

type TestUserStatus = { active: boolean; deck_count: number; module_count: number; due_review_count: number }
type TestUserCredentials = {
  username: string
  email: string
  password: string
  deck_titles: string[]
  cards_per_deck: number
}
type TestUserCode = { code: string }

const load = (signal: AbortSignal) => adminGet<TestUserStatus>('/test-user', signal)

export default function TestToolsPage() {
  const status = useResource(load)
  const [credentials, setCredentials] = useState<TestUserCredentials>()
  const [code, setCode] = useState('')
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(false)
  const [confirmReset, setConfirmReset] = useState(false)

  async function resetTestUser() {
    setLoading(true)
    setError('')
    setCredentials(undefined)
    setCode('')
    try {
      setCredentials(await adminWrite<TestUserCredentials>('post', '/test-user/reset'))
      status.reload()
      setConfirmReset(false)
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : 'Не удалось подготовить тестового пользователя')
    } finally {
      setLoading(false)
    }
  }

  async function issueCode() {
    setLoading(true)
    setError('')
    setCode('')
    try {
      const result = await adminWrite<TestUserCode>('post', '/test-user/2fa-code')
      setCode(result.code)
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : 'Не удалось создать код')
    } finally {
      setLoading(false)
    }
  }

  return (
    <section className={s.section}>
      <header className={s.sectionBar}>
        <div><h2>Тестовый пользователь</h2><p>Подготовка сценария для ручной проверки и демонстрации.</p></div>
        <Button variant="secondary" disabled={status.loading || loading} onClick={status.reload}>Обновить</Button>
      </header>
      {status.loading && <div className={s.loading} role="status"><Loader />Проверяем состояние…</div>}
      {status.error && <Alert tone="danger" title="Не удалось проверить тестового пользователя">{status.error}</Alert>}
      {error && <Alert tone="danger">{error}</Alert>}
      {status.data && (
        <article className={s.card}>
          <h3>Состояние</h3>
          <p>{status.data.active
            ? `Аккаунт готов: ${status.data.deck_count} английских словарей, ${status.data.module_count} учебных модуля, ${status.data.due_review_count} смыслов в повторении.`
            : 'Аккаунт ещё не создан.'}</p>
          <p>Сброс подготовит четыре английских словаря и сценарии: новый словарь, модуль с уроками, модуль готовый к экзамену и модуль со сданным экзаменом и сегодняшним повторением. Сбросятся только данные test-user; приватные словари, на которые ссылаются другие аккаунты, не удаляются.</p>
          <div className={s.formRow}>
            <Button variant="primary" disabled={loading} onClick={() => setConfirmReset(true)}>
              {status.data.active ? 'Сбросить и подготовить заново' : 'Создать тестового пользователя'}
            </Button>
            <Button variant="secondary" disabled={!status.data.active || loading} onClick={issueCode}>
              Создать код входа
            </Button>
          </div>
        </article>
      )}
      {credentials && (
        <article className={s.card} aria-live="polite">
          <h3>Данные для входа — сохраните сейчас</h3>
          <dl className={s.buildInfo}>
            <div><dt>Логин</dt><dd><code>{credentials.username}</code></dd></div>
            <div><dt>Пароль</dt><dd><code>{credentials.password}</code></dd></div>
            <div><dt>Адрес (фиктивный)</dt><dd><code>{credentials.email}</code></dd></div>
            <div><dt>Демо-словари</dt><dd>{credentials.deck_titles.join(' · ')}</dd></div>
            <div><dt>Карточек в каждом</dt><dd>{credentials.cards_per_deck}</dd></div>
          </dl>
          <Alert tone="warning">Пароль показан один раз и после перехода со страницы восстановить его нельзя. Сброс создаст новый.</Alert>
        </article>
      )}
      {code && (
        <article className={s.card} aria-live="polite">
          <h3>Одноразовый код</h3>
          <p><code className={s.testCode}>{code}</code></p>
          <p>Код действует 10 минут и используется один раз. Войдите как test-user и введите его на шаге двухфакторной проверки.</p>
        </article>
      )}
      <ConfirmDialog
        open={confirmReset}
        onClose={() => setConfirmReset(false)}
        onConfirm={() => void resetTestUser()}
        title="Сбросить тестового пользователя?"
        description="История, модули и прогресс test-user будут очищены. Создадутся четыре английских словаря с состояниями для показа уроков, экзамена и повторения. Данные остальных пользователей не изменятся."
        confirmLabel="Сбросить"
        loading={loading}
      />
    </section>
  )
}
