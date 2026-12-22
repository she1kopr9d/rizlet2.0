import type { ReactNode } from 'react'
import { cn } from '../../lib/format'
import s from './ui.module.css'

export function Checkbox({
    checked,
    onChange,
    label,
    description,
    disabled,
    className,
    indeterminate,
}: {
    checked: boolean
    onChange: (v: boolean) => void
    label?: ReactNode
    description?: ReactNode
    disabled?: boolean
    className?: string
    indeterminate?: boolean
}) {
    return (
        <label className={cn(s.check, disabled && s.checkDisabled, className)}>
            <span
                className={cn(
                    s.checkBox,
                    checked && s.checkBoxOn,
                    indeterminate && s.checkBoxIndeterminate,
                )}
            >
                <input
                    type="checkbox"
                    className={s.checkInput}
                    checked={checked}
                    disabled={disabled}
                    onChange={(e) => onChange(e.target.checked)}
                />
                {indeterminate && !checked ? (
                    <span className={s.checkMinus} aria-hidden="true" />
                ) : (
                    <svg
                        className={s.checkMark}
                        width="11"
                        height="9"
                        viewBox="0 0 11 9"
                        fill="none"
                        aria-hidden="true"
                    >
                        <path
                            d="M1 4.6L3.9 7.5L10 1.4"
                            stroke="currentColor"
                            strokeWidth="1.8"
                            strokeLinecap="round"
                            strokeLinejoin="round"
                        />
                    </svg>
                )}
            </span>
            {(label || description) && (
                <span className={s.checkBody}>
                    {label && <span className={s.checkLabel}>{label}</span>}
                    {description && <span className={s.checkDescription}>{description}</span>}
                </span>
            )}
        </label>
    )
}

export function Radio({
    checked,
    onChange,
    label,
    description,
    name,
    disabled,
}: {
    checked: boolean
    onChange: () => void
    label: ReactNode
    description?: ReactNode
    name: string
    disabled?: boolean
}) {
    return (
        <label className={cn(s.check, disabled && s.checkDisabled)}>
            <span className={cn(s.radio, checked && s.radioOn)}>
                <input
                    type="radio"
                    className={s.checkInput}
                    checked={checked}
                    name={name}
                    disabled={disabled}
                    onChange={onChange}
                />
                <span className={s.radioDot} aria-hidden="true" />
            </span>
            <span className={s.checkBody}>
                <span className={s.checkLabel}>{label}</span>
                {description && <span className={s.checkDescription}>{description}</span>}
            </span>
        </label>
    )
}

export function Switch({
    checked,
    onChange,
    label,
    description,
    disabled,
}: {
    checked: boolean
    onChange: (v: boolean) => void
    label?: ReactNode
    description?: ReactNode
    disabled?: boolean
}) {
    const control = (
        <span className={cn(s.switchTrack, checked && s.switchOn)}>
            <span className={s.switchThumb} />
        </span>
    )
    if (!label && !description) {
        return (
            <button
                type="button"
                role="switch"
                aria-checked={checked}
                aria-label="Переключатель"
                disabled={disabled}
                className={cn(s.switch, disabled && s.checkDisabled)}
                onClick={() => onChange(!checked)}
            >
                {control}
            </button>
        )
    }
    return (
        <label className={cn(s.switchRow, disabled && s.checkDisabled)}>
            <span className={s.checkBody}>
                <span className={s.checkLabel}>{label}</span>
                {description && <span className={s.checkDescription}>{description}</span>}
            </span>
            <button
                type="button"
                role="switch"
                aria-checked={checked}
                aria-label={typeof label === 'string' ? label : 'Переключатель'}
                disabled={disabled}
                className={s.switch}
                onClick={() => onChange(!checked)}
            >
                {control}
            </button>
        </label>
    )
}

export interface SegmentOption<T extends string> {
    value: T
    label: ReactNode
    count?: number
}

export function Segmented<T extends string>({
    options,
    value,
    onChange,
    size = 'md',
    className,
    ariaLabel,
}: {
    options: SegmentOption<T>[]
    value: T
    onChange: (v: T) => void
    size?: 'sm' | 'md'
    className?: string
    ariaLabel?: string
}) {
    return (
        <div
            className={cn(s.segmented, size === 'sm' && s.segmentedSm, className)}
            role="tablist"
            aria-label={ariaLabel}
        >
            {options.map((opt) => (
                <button
                    key={opt.value}
                    type="button"
                    role="tab"
                    aria-selected={value === opt.value}
                    className={cn(s.segment, value === opt.value && s.segmentActive)}
                    onClick={() => onChange(opt.value)}
                >
                    {opt.label}
                    {typeof opt.count === 'number' && (
                        <span className={s.segmentCount}>{opt.count}</span>
                    )}
                </button>
            ))}
        </div>
    )
}

export function Tabs<T extends string>({
    items,
    value,
    onChange,
    className,
    ariaLabel,
}: {
    items: { value: T; label: ReactNode; count?: number }[]
    value: T
    onChange: (v: T) => void
    className?: string
    ariaLabel?: string
}) {
    return (
        <div className={cn(s.tabs, className)} role="tablist" aria-label={ariaLabel}>
            {items.map((item) => (
                <button
                    key={item.value}
                    type="button"
                    role="tab"
                    aria-selected={value === item.value}
                    className={cn(s.tab, value === item.value && s.tabActive)}
                    onClick={() => onChange(item.value)}
                >
                    {item.label}
                    {typeof item.count === 'number' && (
                        <span className={s.tabCount}>{item.count}</span>
                    )}
                </button>
            ))}
        </div>
    )
}
