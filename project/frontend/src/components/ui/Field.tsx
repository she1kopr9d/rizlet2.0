import {
    forwardRef,
    useId,
    useRef,
    type InputHTMLAttributes,
    type ReactNode,
    type SelectHTMLAttributes,
    type TextareaHTMLAttributes,
} from 'react'
import { Eye, EyeOff, Search, X } from 'lucide-react'
import { cn } from '../../lib/format'
import { IconButton } from './Button'
import s from './ui.module.css'

export function Field({
    label,
    hint,
    error,
    optional,
    htmlFor,
    children,
    counter,
    className,
}: {
    label?: ReactNode
    hint?: ReactNode
    error?: ReactNode
    optional?: boolean
    htmlFor?: string
    children: ReactNode
    counter?: ReactNode
    className?: string
}) {
    return (
        <div className={cn(s.field, className)}>
            {(label || optional) && (
                <div className={s.fieldHead}>
                    {label && (
                        <label className={s.label} htmlFor={htmlFor}>
                            {label}
                        </label>
                    )}
                    {optional && <span className={s.optional}>необязательно</span>}
                </div>
            )}
            {children}
            {(error || hint || counter) && (
                <div className={s.fieldFoot}>
                    <p
                        className={cn(s.hint, error ? s.fieldError : undefined)}
                        role={error ? 'alert' : undefined}
                    >
                        {error ?? hint}
                    </p>
                    {counter && <span className={s.counter}>{counter}</span>}
                </div>
            )}
        </div>
    )
}

export interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
    icon?: ReactNode
    suffix?: ReactNode
    invalid?: boolean
    inputSize?: 'sm' | 'md' | 'lg'
}

export const Input = forwardRef<HTMLInputElement, InputProps>(function Input(
    { icon, suffix, invalid, inputSize = 'md', className, ...rest },
    ref,
) {
    return (
        <div
            className={cn(
                s.inputWrap,
                inputSize === 'sm' && s.inputWrapSm,
                inputSize === 'lg' && s.inputWrapLg,
                icon ? s.inputWrapIcon : undefined,
                suffix ? s.inputWrapSuffix : undefined,
                invalid ? s.inputWrapInvalid : undefined,
                className,
            )}
        >
            {icon && <span className={s.inputIcon}>{icon}</span>}
            <input ref={ref} className={s.input} aria-invalid={invalid || undefined} {...rest} />
            {suffix && <span className={s.inputSuffix}>{suffix}</span>}
        </div>
    )
})

export interface TextareaProps extends TextareaHTMLAttributes<HTMLTextAreaElement> {
    invalid?: boolean
}

export const Textarea = forwardRef<HTMLTextAreaElement, TextareaProps>(function Textarea(
    { invalid, className, ...rest },
    ref,
) {
    return (
        <textarea
            ref={ref}
            className={cn(s.textarea, invalid && s.textareaInvalid, className)}
            aria-invalid={invalid || undefined}
            {...rest}
        />
    )
})

export const PasswordInput = forwardRef<
    HTMLInputElement,
    Omit<InputProps, 'type' | 'suffix'> & { visible: boolean; onToggle: () => void }
>(function PasswordInput({ visible, onToggle, ...rest }, ref) {
    return (
        <div className={s.passwordWrap}>
            <Input
                ref={ref}
                type={visible ? 'text' : 'password'}
                suffix={
                    <button
                        type="button"
                        className={s.revealBtn}
                        onClick={onToggle}
                        aria-label={visible ? 'Скрыть пароль' : 'Показать пароль'}
                    >
                        {visible ? <EyeOff size={16} /> : <Eye size={16} />}
                    </button>
                }
                {...rest}
            />
        </div>
    )
})

export function SearchInput({
    value,
    onChange,
    placeholder = 'Поиск',
    onClear,
    className,
    inputSize = 'md',
    autoFocus,
    ariaLabel,
}: {
    value: string
    onChange: (v: string) => void
    placeholder?: string
    onClear?: () => void
    className?: string
    inputSize?: 'sm' | 'md' | 'lg'
    autoFocus?: boolean
    ariaLabel?: string
}) {
    return (
        <div
            className={cn(
                s.inputWrap,
                s.searchWrap,
                inputSize === 'sm' && s.inputWrapSm,
                inputSize === 'lg' && s.inputWrapLg,
                className,
            )}
        >
            <span className={s.inputIcon}>
                <Search size={16} />
            </span>
            <input
                className={s.input}
                value={value}
                onChange={(e) => onChange(e.target.value)}
                placeholder={placeholder}
                aria-label={ariaLabel ?? placeholder}
                autoFocus={autoFocus}
                autoComplete="off"
                spellCheck={false}
            />
            {value && (
                <button
                    type="button"
                    className={s.clearBtn}
                    aria-label="Очистить"
                    onClick={() => {
                        onChange('')
                        onClear?.()
                    }}
                >
                    <X size={14} />
                </button>
            )}
            {!value && <kbd className={s.searchKbd}>⌘K</kbd>}
        </div>
    )
}

export interface SelectProps extends SelectHTMLAttributes<HTMLSelectElement> {
    invalid?: boolean
    selectSize?: 'sm' | 'md' | 'lg'
}

export const Select = forwardRef<HTMLSelectElement, SelectProps>(function Select(
    { invalid, selectSize = 'md', className, children, ...rest },
    ref,
) {
    return (
        <div
            className={cn(
                s.selectWrap,
                selectSize === 'sm' && s.inputWrapSm,
                selectSize === 'lg' && s.inputWrapLg,
                invalid && s.inputWrapInvalid,
                className,
            )}
        >
            <select ref={ref} className={s.select} aria-invalid={invalid || undefined} {...rest}>
                {children}
            </select>
            <span className={s.selectChevron} aria-hidden="true">
                <svg width="10" height="6" viewBox="0 0 10 6" fill="none">
                    <path
                        d="M1 1l4 4 4-4"
                        stroke="currentColor"
                        strokeWidth="1.5"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                    />
                </svg>
            </span>
        </div>
    )
})

export function OtpInput({
    value,
    onChange,
    length = 6,
    invalid,
    autoFocus,
    label,
}: {
    value: string
    onChange: (v: string) => void
    length?: number
    invalid?: boolean
    autoFocus?: boolean
    label?: string
}) {
    const refs = useRef<Array<HTMLInputElement | null>>([])
    const id = useId()
    const digits = Array.from({ length }, (_, i) => value[i] ?? '')

    const setAt = (index: number, char: string) => {
        const next = digits.slice()
        next[index] = char
        onChange(next.join('').replace(/\s/g, ''))
    }

    return (
        <div
            className={cn(s.otp, invalid && s.otpInvalid)}
            role="group"
            aria-label={label ?? 'Код подтверждения'}
        >
            {digits.map((digit, i) => (
                <input
                    key={i}
                    id={`${id}-${i}`}
                    ref={(el) => {
                        refs.current[i] = el
                    }}
                    className={s.otpCell}
                    value={digit}
                    inputMode="numeric"
                    autoComplete={i === 0 ? 'one-time-code' : 'off'}
                    maxLength={1}
                    autoFocus={autoFocus && i === 0}
                    aria-label={`Цифра ${i + 1}`}
                    onChange={(e) => {
                        const char = e.target.value.replace(/\D/g, '').slice(-1)
                        if (!char) {
                            setAt(i, '')
                            return
                        }
                        setAt(i, char)
                        if (i < length - 1) refs.current[i + 1]?.focus()
                    }}
                    onKeyDown={(e) => {
                        if (e.key === 'Backspace' && !digit && i > 0) {
                            refs.current[i - 1]?.focus()
                            setAt(i - 1, '')
                            e.preventDefault()
                        }
                        if (e.key === 'ArrowLeft' && i > 0) refs.current[i - 1]?.focus()
                        if (e.key === 'ArrowRight' && i < length - 1) refs.current[i + 1]?.focus()
                    }}
                    onPaste={(e) => {
                        e.preventDefault()
                        const pasted = e.clipboardData
                            .getData('text')
                            .replace(/\D/g, '')
                            .slice(0, length)
                        if (!pasted) return
                        onChange(pasted)
                        refs.current[Math.min(pasted.length, length - 1)]?.focus()
                    }}
                />
            ))}
        </div>
    )
}

export function FieldGroup({ children, className }: { children: ReactNode; className?: string }) {
    return <div className={cn(s.fieldGroup, className)}>{children}</div>
}

export function InlineAction({ children, onClick }: { children: ReactNode; onClick: () => void }) {
    return (
        <IconButton label="Убрать" size="sm" onClick={onClick}>
            {children}
        </IconButton>
    )
}
