import type { ReactNode } from 'react'
import { Alert, Button, Input } from '../../components/ui'
import { useMutation } from '../../hooks/useResource'
import s from './Admin.module.css'

export function EditForm({
    title,
    children,
    save,
    reload,
    label = 'Сохранить',
    reset = false,
}: {
    title: string
    children: ReactNode
    save: (data: FormData) => Promise<unknown>
    reload: () => void
    label?: string
    reset?: boolean
}) {
    const change = useMutation(reload)
    return (
        <form
            className={s.card}
            onSubmit={(event) => {
                event.preventDefault()
                if (change.busy) return
                const form = event.currentTarget
                const data = new FormData(form)
                void change.run(async () => {
                    await save(data)
                    if (reset) form.reset()
                })
            }}
        >
            <h3>{title}</h3>
            <div className={s.editor}>
                <div className={s.fields}>{children}</div>
                {change.mutationError && <Alert tone="danger">{change.mutationError}</Alert>}
                <Button type="submit" variant="primary" loading={change.busy}>
                    {label}
                </Button>
            </div>
        </form>
    )
}

export function TextField({
    name,
    label,
    value,
    maxLength,
    type = 'text',
    step,
    min,
    max,
    optional = false,
}: {
    name: string
    label: string
    value?: string | number
    maxLength?: number
    type?: string
    step?: string
    min?: number
    max?: number
    optional?: boolean
}) {
    return (
        <label className={s.field}>
            {label}
            <Input
                name={name}
                defaultValue={value}
                required={!optional}
                maxLength={maxLength}
                type={type}
                step={step}
                min={min}
                max={max}
            />
        </label>
    )
}
