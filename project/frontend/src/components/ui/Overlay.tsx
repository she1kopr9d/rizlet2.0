import { useEffect, useRef, useState, type ReactNode } from 'react'
import { createPortal } from 'react-dom'
import { X } from 'lucide-react'
import { cn } from '../../lib/format'
import { Button, type ButtonVariant } from './Button'
import { IconButton } from './Button'
import s from './ui.module.css'

function useDismissable(open: boolean, onClose: () => void) {
    useEffect(() => {
        if (!open) return
        const onKey = (e: KeyboardEvent) => {
            if (e.key === 'Escape') onClose()
        }
        document.addEventListener('keydown', onKey)
        const prev = document.body.style.overflow
        document.body.style.overflow = 'hidden'
        return () => {
            document.removeEventListener('keydown', onKey)
            document.body.style.overflow = prev
        }
    }, [open, onClose])
}

function useAutoFocus<T extends HTMLElement>(open: boolean) {
    const ref = useRef<T | null>(null)
    useEffect(() => {
        if (!open) return
        const previouslyFocused = document.activeElement as HTMLElement | null
        const id = window.setTimeout(() => {
            ref.current?.focus()
        }, 30)
        return () => {
            window.clearTimeout(id)
            previouslyFocused?.focus?.()
        }
    }, [open])
    return ref
}

export function Dialog({
    open,
    onClose,
    title,
    description,
    children,
    footer,
    width = 520,
    hideClose,
    className,
}: {
    open: boolean
    onClose: () => void
    title?: ReactNode
    description?: ReactNode
    children?: ReactNode
    footer?: ReactNode
    width?: number | 'sm' | 'md' | 'lg'
    hideClose?: boolean
    className?: string
}) {
    useDismissable(open, onClose)
    const ref = useAutoFocus<HTMLDivElement>(open)
    if (!open) return null
    const px = typeof width === 'number' ? width : width === 'sm' ? 420 : width === 'lg' ? 760 : 560
    return createPortal(
        <div className={s.overlay} onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
            <div
                ref={ref}
                className={cn(s.dialog, className)}
                style={{ maxWidth: px }}
                role="dialog"
                aria-modal="true"
                aria-label={typeof title === 'string' ? title : 'Диалог'}
                tabIndex={-1}
            >
                {(title || !hideClose) && (
                    <div className={s.dialogHead}>
                        <div className={s.dialogHeading}>
                            {title && <h2 className={s.dialogTitle}>{title}</h2>}
                            {description && <p className={s.dialogDescription}>{description}</p>}
                        </div>
                        {!hideClose && (
                            <IconButton
                                label="Закрыть"
                                size="sm"
                                onClick={onClose}
                                className={s.dialogClose}
                            >
                                <X size={16} />
                            </IconButton>
                        )}
                    </div>
                )}
                {children && <div className={s.dialogBody}>{children}</div>}
                {footer && <div className={s.dialogFooter}>{footer}</div>}
            </div>
        </div>,
        document.body,
    )
}

export function Drawer({
    open,
    onClose,
    title,
    description,
    children,
    footer,
    width = 480,
    className,
}: {
    open: boolean
    onClose: () => void
    title?: ReactNode
    description?: ReactNode
    children?: ReactNode
    footer?: ReactNode
    width?: number
    className?: string
}) {
    useDismissable(open, onClose)
    const ref = useAutoFocus<HTMLDivElement>(open)
    if (!open) return null
    return createPortal(
        <div
            className={cn(s.overlay, s.overlayRight)}
            onMouseDown={(e) => e.target === e.currentTarget && onClose()}
        >
            <aside
                ref={ref}
                className={cn(s.drawer, className)}
                style={{ width }}
                role="dialog"
                aria-modal="true"
                aria-label={typeof title === 'string' ? title : 'Панель'}
                tabIndex={-1}
            >
                <div className={s.drawerHead}>
                    <div>
                        {title && <h2 className={s.dialogTitle}>{title}</h2>}
                        {description && <p className={s.dialogDescription}>{description}</p>}
                    </div>
                    <IconButton label="Закрыть" size="sm" onClick={onClose}>
                        <X size={16} />
                    </IconButton>
                </div>
                <div className={s.drawerBody}>{children}</div>
                {footer && <div className={s.drawerFooter}>{footer}</div>}
            </aside>
        </div>,
        document.body,
    )
}

export function ConfirmDialog({
    open,
    onClose,
    onConfirm,
    title,
    description,
    confirmLabel = 'Подтвердить',
    cancelLabel = 'Отмена',
    tone = 'danger',
    loading,
}: {
    open: boolean
    onClose: () => void
    onConfirm: () => void
    title: string
    description?: ReactNode
    confirmLabel?: string
    cancelLabel?: string
    tone?: 'danger' | 'primary'
    loading?: boolean
}) {
    return (
        <Dialog
            open={open}
            onClose={onClose}
            title={title}
            width="sm"
            footer={
                <>
                    <Button variant="ghost" onClick={onClose} disabled={loading}>
                        {cancelLabel}
                    </Button>
                    <Button
                        variant={tone === 'danger' ? 'danger' : 'primary'}
                        onClick={onConfirm}
                        loading={loading}
                    >
                        {confirmLabel}
                    </Button>
                </>
            }
        >
            {description && <p className={s.confirmText}>{description}</p>}
        </Dialog>
    )
}

export interface MenuItem {
    label: string
    icon?: ReactNode
    onClick?: () => void
    danger?: boolean
    disabled?: boolean
    separatorBefore?: boolean
    hint?: string
}

export function Menu({
    trigger,
    items,
    align = 'end',
    placement = 'below',
    width = 220,
    className,
}: {
    trigger: ReactNode
    items: MenuItem[]
    align?: 'start' | 'end'
    placement?: 'above' | 'below'
    width?: number
    className?: string
}) {
    const [open, setOpen] = useState(false)
    const wrapRef = useRef<HTMLDivElement | null>(null)

    useEffect(() => {
        if (!open) return
        const onDoc = (e: MouseEvent) => {
            if (!wrapRef.current?.contains(e.target as Node)) setOpen(false)
        }
        const onKey = (e: KeyboardEvent) => e.key === 'Escape' && setOpen(false)
        document.addEventListener('mousedown', onDoc)
        document.addEventListener('keydown', onKey)
        return () => {
            document.removeEventListener('mousedown', onDoc)
            document.removeEventListener('keydown', onKey)
        }
    }, [open])

    return (
        <div className={cn(s.menuWrap, className)} ref={wrapRef}>
            <div className={s.menuTrigger} onClick={() => setOpen((v) => !v)}>
                {trigger}
            </div>
            {open && (
                <div
                    className={cn(
                        s.menu,
                        align === 'start' ? s.menuStart : s.menuEnd,
                        placement === 'above' && s.menuAbove,
                    )}
                    style={{ width }}
                    role="menu"
                >
                    {items.map((item, i) => (
                        <div key={`${item.label}-${i}`}>
                            {item.separatorBefore && <div className={s.menuSeparator} />}
                            <button
                                type="button"
                                role="menuitem"
                                className={cn(s.menuItem, item.danger && s.menuItemDanger)}
                                disabled={item.disabled}
                                onClick={() => {
                                    setOpen(false)
                                    item.onClick?.()
                                }}
                            >
                                {item.icon && <span className={s.menuItemIcon}>{item.icon}</span>}
                                <span className={s.menuItemLabel}>{item.label}</span>
                                {item.hint && <span className={s.menuHint}>{item.hint}</span>}
                            </button>
                        </div>
                    ))}
                </div>
            )}
        </div>
    )
}

export function Tooltip({ label, children }: { label: string; children: ReactNode }) {
    return (
        <span className={s.tooltipWrap}>
            {children}
            <span role="tooltip" className={s.tooltip}>
                {label}
            </span>
        </span>
    )
}

export function ActionRow({ children, className }: { children: ReactNode; className?: string }) {
    return <div className={cn(s.actionRow, className)}>{children}</div>
}

export function DangerButton({
    children,
    onClick,
    variant = 'danger',
}: {
    children: ReactNode
    onClick: () => void
    variant?: ButtonVariant
}) {
    return (
        <Button variant={variant} onClick={onClick}>
            {children}
        </Button>
    )
}
