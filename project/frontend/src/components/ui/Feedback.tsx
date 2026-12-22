import {
    useCallback,
    useEffect,
    useMemo,
    useRef,
    useState,
    type CSSProperties,
    type ReactNode,
} from 'react'
import { ToastContext, type ToastApi, type ToastTone } from './useToast'
import { createPortal } from 'react-dom'
import { AlertCircle, Check, CheckCircle2, Info, X } from 'lucide-react'
import { cn, initials } from '../../lib/format'
import s from './ui.module.css'

export function Loader({ size = 16, className }: { size?: number; className?: string }) {
    return (
        <svg
            width={size}
            height={size}
            viewBox="0 0 20 20"
            className={cn(s.spinner, className)}
            aria-hidden="true"
            focusable="false"
        >
            <circle
                cx="10"
                cy="10"
                r="7.5"
                fill="none"
                stroke="currentColor"
                strokeOpacity="0.2"
                strokeWidth="2"
            />
            <path
                d="M17.5 10a7.5 7.5 0 0 0-7.5-7.5"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
            />
        </svg>
    )
}

export function Skeleton({
    width = '100%',
    height = 14,
    radius = 6,
    circle,
    className,
    style,
}: {
    width?: number | string
    height?: number | string
    radius?: number
    circle?: boolean
    className?: string
    style?: CSSProperties
}) {
    return (
        <span
            aria-hidden="true"
            className={cn(s.skeleton, className)}
            style={{
                width,
                height,
                borderRadius: circle ? '50%' : radius,
                ...style,
            }}
        />
    )
}

export type BadgeTone = 'neutral' | 'accent' | 'success' | 'warning' | 'danger' | 'outline'

export function Badge({
    children,
    tone = 'neutral',
    dot,
    className,
}: {
    children: ReactNode
    tone?: BadgeTone
    dot?: boolean
    className?: string
}) {
    return (
        <span className={cn(s.badge, s[`badge_${tone}`], className)}>
            {dot && <span className={s.badgeDot} aria-hidden="true" />}
            {children}
        </span>
    )
}

export function Chip({
    children,
    selected,
    onClick,
    onRemove,
    icon,
    className,
}: {
    children: ReactNode
    selected?: boolean
    onClick?: () => void
    onRemove?: () => void
    icon?: ReactNode
    className?: string
}) {
    const content = (
        <>
            {icon && <span className={s.chipIcon}>{icon}</span>}
            <span>{children}</span>
            {onRemove && (
                <span
                    role="button"
                    tabIndex={0}
                    aria-label="Убрать фильтр"
                    className={s.chipRemove}
                    onClick={(e) => {
                        e.stopPropagation()
                        onRemove()
                    }}
                    onKeyDown={(e) => {
                        if (e.key === 'Enter' || e.key === ' ') onRemove()
                    }}
                >
                    <X size={12} />
                </span>
            )}
        </>
    )
    if (onClick) {
        return (
            <button
                type="button"
                onClick={onClick}
                className={cn(s.chip, selected && s.chipSelected, className)}
                aria-pressed={selected}
            >
                {content}
            </button>
        )
    }
    return <span className={cn(s.chip, selected && s.chipSelected, className)}>{content}</span>
}

export function Avatar({
    src,
    name,
    hue = 210,
    size = 32,
    subtitle,
    className,
    style,
}: {
    name: string
    src?: string
    hue?: number
    size?: number
    subtitle?: string
    className?: string
    style?: CSSProperties
}) {
    return (
        <span
            className={cn(s.avatar, className)}
            style={
                {
                    width: size,
                    height: size,
                    fontSize: Math.max(10, Math.round(size * 0.36)),
                    '--avatar-h': hue,
                    ...style,
                } as CSSProperties
            }
            title={subtitle ?? name}
            aria-hidden={false}
        >
            {src ? (
                <img
                    src={src}
                    width={size}
                    height={size}
                    alt={name}
                    style={{ borderRadius: '50%', objectFit: 'cover' }}
                />
            ) : (
                initials(name)
            )}
        </span>
    )
}

export function Kbd({ children }: { children: ReactNode }) {
    return <kbd className={s.kbd}>{children}</kbd>
}

export function ProgressBar({
    value,
    max = 100,
    size = 'md',
    tone = 'ink',
    label,
    className,
}: {
    value: number
    max?: number
    size?: 'xs' | 'sm' | 'md'
    tone?: 'ink' | 'accent' | 'success' | 'warning' | 'danger'
    label?: string
    className?: string
}) {
    const percent = Math.min(100, Math.max(0, (value / max) * 100))
    return (
        <div
            className={cn(s.progress, s[`progress_${size}`], className)}
            role="progressbar"
            aria-valuenow={Math.round(percent)}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-label={label}
        >
            <span
                className={cn(s.progressFill, s[`progressTone_${tone}`])}
                style={{ width: `${percent}%` }}
            />
        </div>
    )
}

export function ProgressRing({
    value,
    size = 72,
    stroke = 5,
    tone = 'accent',
    children,
    label,
}: {
    value: number
    size?: number
    stroke?: number
    tone?: 'accent' | 'ink' | 'success' | 'warning' | 'danger'
    children?: ReactNode
    label?: string
}) {
    const r = (size - stroke) / 2
    const c = 2 * Math.PI * r
    const clamped = Math.min(100, Math.max(0, value))
    return (
        <div
            className={s.ring}
            style={{ width: size, height: size }}
            role="img"
            aria-label={label ?? `${clamped}%`}
        >
            <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} aria-hidden="true">
                <circle
                    cx={size / 2}
                    cy={size / 2}
                    r={r}
                    fill="none"
                    stroke="var(--line)"
                    strokeWidth={stroke}
                />
                <circle
                    cx={size / 2}
                    cy={size / 2}
                    r={r}
                    fill="none"
                    stroke={`var(--${tone === 'accent' ? 'accent' : tone})`}
                    strokeWidth={stroke}
                    strokeLinecap="round"
                    strokeDasharray={c}
                    strokeDashoffset={c - (clamped / 100) * c}
                    transform={`rotate(-90 ${size / 2} ${size / 2})`}
                    className={s.ringValue}
                />
            </svg>
            <span className={s.ringLabel}>{children ?? `${Math.round(clamped)}%`}</span>
        </div>
    )
}

export function EmptyState({
    icon,
    title,
    description,
    action,
    compact,
}: {
    icon?: ReactNode
    title: string
    description?: string
    action?: ReactNode
    compact?: boolean
}) {
    return (
        <div className={cn(s.empty, compact && s.emptyCompact)}>
            {icon && <div className={s.emptyIcon}>{icon}</div>}
            <p className={s.emptyTitle}>{title}</p>
            {description && <p className={s.emptyText}>{description}</p>}
            {action && <div className={s.emptyAction}>{action}</div>}
        </div>
    )
}

export type AlertTone = 'info' | 'success' | 'warning' | 'danger'

const alertIcons: Record<AlertTone, ReactNode> = {
    info: <Info size={17} />,
    success: <CheckCircle2 size={17} />,
    warning: <AlertCircle size={17} />,
    danger: <AlertCircle size={17} />,
}

export function Alert({
    tone = 'info',
    title,
    children,
    action,
    className,
}: {
    tone?: AlertTone
    title?: string
    children?: ReactNode
    action?: ReactNode
    className?: string
}) {
    return (
        <div
            className={cn(s.alert, s[`alert_${tone}`], className)}
            role={tone === 'danger' ? 'alert' : 'status'}
        >
            <span className={s.alertIcon}>{alertIcons[tone]}</span>
            <div className={s.alertBody}>
                {title && <p className={s.alertTitle}>{title}</p>}
                {children && <div className={s.alertText}>{children}</div>}
            </div>
            {action && <div className={s.alertAction}>{action}</div>}
        </div>
    )
}

interface ToastItem {
    id: number
    title: string
    description?: string
    tone: ToastTone
}
export function ToastProvider({ children }: { children: ReactNode }) {
    const [items, setItems] = useState<ToastItem[]>([])
    const timers = useRef<Map<number, ReturnType<typeof setTimeout>>>(new Map())

    const dismiss = useCallback((id: number) => {
        setItems((prev) => prev.filter((t) => t.id !== id))
        const timer = timers.current.get(id)
        if (timer) clearTimeout(timer)
        timers.current.delete(id)
    }, [])

    const toast = useCallback<ToastApi['toast']>(
        ({ title, description, tone = 'info' }) => {
            const id = Date.now() + Math.random()
            setItems((prev) => [...prev.slice(-2), { id, title, description, tone }])
            timers.current.set(
                id,
                setTimeout(() => dismiss(id), 4200),
            )
        },
        [dismiss],
    )

    useEffect(() => {
        const map = timers.current
        return () => {
            map.forEach((t) => clearTimeout(t))
            map.clear()
        }
    }, [])

    const api = useMemo(() => ({ toast }), [toast])

    return (
        <ToastContext.Provider value={api}>
            {children}
            {createPortal(
                <div className={s.toastStack} aria-live="polite" aria-atomic="false">
                    {items.map((t) => (
                        <div key={t.id} className={cn(s.toast, s[`toast_${t.tone}`])}>
                            <span className={s.toastIcon}>
                                {t.tone === 'success' ? (
                                    <Check size={16} />
                                ) : t.tone === 'warning' ? (
                                    <AlertCircle size={16} />
                                ) : t.tone === 'danger' ? (
                                    <AlertCircle size={16} />
                                ) : (
                                    <Info size={16} />
                                )}
                            </span>
                            <div className={s.toastBody}>
                                <p className={s.toastTitle}>{t.title}</p>
                                {t.description && <p className={s.toastText}>{t.description}</p>}
                            </div>
                            <button
                                type="button"
                                className={s.toastClose}
                                onClick={() => dismiss(t.id)}
                                aria-label="Закрыть уведомление"
                            >
                                <X size={14} />
                            </button>
                        </div>
                    ))}
                </div>,
                document.body,
            )}
        </ToastContext.Provider>
    )
}

export function Stat({
    label,
    value,
    delta,
    hint,
    className,
}: {
    label: string
    value: ReactNode
    delta?: number
    hint?: string
    className?: string
}) {
    return (
        <div className={cn(s.stat, className)}>
            <p className={s.statLabel}>{label}</p>
            <p className={s.statValue}>{value}</p>
            <p className={s.statHint}>
                {typeof delta === 'number' && (
                    <span className={cn(s.statDelta, delta >= 0 ? s.statUp : s.statDown)}>
                        {delta >= 0 ? '↑' : '↓'} {Math.abs(delta).toFixed(1)}%
                    </span>
                )}
                {hint}
            </p>
        </div>
    )
}
