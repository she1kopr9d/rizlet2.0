import { useState, type FormEvent } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { Lock, Mail, User } from 'lucide-react'

import { Field, Input, PasswordInput, FieldGroup } from '../../components/ui/Field'
import { Button } from '../../components/ui/Button'
import { Checkbox } from '../../components/ui/Controls'
import { Alert } from '../../components/ui/Feedback'
import s from './AuthForm.module.css'
import { register_request } from '../../services/auth_service'

const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/

export default function RegisterPage() {
  const navigate = useNavigate()

  const [name, setName] = useState('')
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [confirm, setConfirm] = useState('')
  const [agree, setAgree] = useState(false)
  const [showPassword, setShowPassword] = useState(false)

  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [touched, setTouched] = useState({
    name: false,
    email: false,
    password: false,
    confirm: false,
    agree: false,
  })

  const nameError = !touched.name
    ? undefined
    : !name.trim()
      ? 'Введите имя пользователя'
      : name.trim().length < 2
        ? 'Слишком короткое имя пользователя'
        : undefined

  const emailError = !touched.email
    ? undefined
    : !email
      ? 'Введите email'
      : !EMAIL_RE.test(email)
        ? 'Некорректный email'
        : undefined

  const passwordError = !touched.password
    ? undefined
    : !password
      ? 'Введите пароль'
      : password.length < 8
        ? 'Пароль должен быть не короче 8 символов'
        : undefined

  const confirmError = !touched.confirm
    ? undefined
    : !confirm
      ? 'Повторите пароль'
      : confirm !== password
        ? 'Пароли не совпадают'
        : undefined

  const agreeError = touched.agree && !agree ? 'Нужно принять условия' : undefined

  async function handleSubmit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault()
    setTouched({ name: true, email: true, password: true, confirm: true, agree: true })
    setError(null)

    if (!name.trim() || !email || !password || !confirm || !agree) return
    if (!EMAIL_RE.test(email) || password.length < 8 || password !== confirm) return

    setLoading(true)
    try {
      await register_request(name.trim(), email, password)
      navigate(`/check-email?email=${encodeURIComponent(email)}`, { replace: true })
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Не удалось создать аккаунт')
    } finally {
      setLoading(false)
    }
  }

  return (
    <main className={s.page}>
      <div className={`${s.card} ${s.registerCard}`}>
        <header className={s.head}>
          <p className={s.eyebrow}>регистрация</p>
          <h1 className={s.title}>Создать аккаунт</h1>
          <p className={s.subtitle}>Заполните данные, чтобы начать пользоваться Rizlet</p>
        </header>

        <form onSubmit={handleSubmit} noValidate>
          {error && (
            <div className={s.alertSlot}>
              <Alert tone="danger" title="Не удалось создать аккаунт">
                {error}
              </Alert>
            </div>
          )}

          <FieldGroup>
            <Field label="Имя пользователя" htmlFor="reg-name" error={nameError}>
              <Input
                id="reg-name"
                name="name"
                type="text"
                autoComplete="username"
                placeholder="username"
                icon={<User size={16} />}
                value={name}
                onChange={(e) => setName(e.target.value)}
                onBlur={() => setTouched((t) => ({ ...t, name: true }))}
                invalid={!!nameError}
              />
            </Field>

            <Field label="Email" htmlFor="reg-email" error={emailError}>
              <Input
                id="reg-email"
                maxLength={254}
                name="email"
                type="email"
                inputMode="email"
                autoComplete="email"
                placeholder="you@example.com"
                icon={<Mail size={16} />}
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                onBlur={() => setTouched((t) => ({ ...t, email: true }))}
                invalid={!!emailError}
              />
            </Field>

            <Field
              label="Пароль"
              htmlFor="reg-password"
              error={passwordError}
              hint="Минимум 8 символов"
            >
              <PasswordInput
                id="reg-password"
                name="password"
                autoComplete="new-password"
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

            <Field label="Повторите пароль" htmlFor="reg-confirm" error={confirmError}>
              <PasswordInput
                id="reg-confirm"
                name="confirm"
                autoComplete="new-password"
                placeholder="••••••••"
                icon={<Lock size={16} />}
                visible={showPassword}
                onToggle={() => setShowPassword((v) => !v)}
                value={confirm}
                onChange={(e) => setConfirm(e.target.value)}
                onBlur={() => setTouched((t) => ({ ...t, confirm: true }))}
                invalid={!!confirmError}
              />
            </Field>
          </FieldGroup>

          <div className={s.terms}>
            <Checkbox
              checked={agree}
              onChange={(v) => {
                setAgree(v)
                setTouched((t) => ({ ...t, agree: true }))
              }}
              label={
                <>
                  Я принимаю{' '}
                  <Link to="/terms" className={s.inlineLink}>
                    условия использования
                  </Link>{' '}
                  и{' '}
                  <Link to="/privacy" className={s.inlineLink}>
                    политику конфиденциальности
                  </Link>
                </>
              }
            />
            {agreeError && (
              <p className={s.termsError} role="alert">
                {agreeError}
              </p>
            )}
          </div>

          <Button type="submit" variant="primary" block loading={loading}>
            Создать аккаунт
          </Button>
        </form>

        <footer className={s.foot}>
          <span className={s.footText}>Уже есть аккаунт?</span>
          <Link to="/login" className={s.link}>
            Войти
          </Link>
        </footer>
      </div>
    </main>
  )
}