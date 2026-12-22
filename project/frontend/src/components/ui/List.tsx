import type { ReactNode } from 'react'
import { ChevronRight } from 'lucide-react'
import { cn } from '../../lib/format'
import s from './ui.module.css'

export function ListGroup({
    header,
    footer,
    children,
    className,
}: {
    header?: ReactNode
    footer?: ReactNode
    children: ReactNode
    className?: string
}) {
    return (
        <section className={cn(s.listGroupWrap, className)}>
            {header && <p className={s.listGroupHeader}>{header}</p>}
            <div className={s.listGroup}>{children}</div>
            {footer && <p className={s.listGroupFooter}>{footer}</p>}
        </section>
    )
}

export function ListRow({
    title,
    subtitle,
    meta,
    leading,
    trailing,
    onClick,
    chevron,
    destructive,
    disabled,
    inset,
    className,
    selected,
}: {
    title: ReactNode
    subtitle?: ReactNode
    meta?: ReactNode
    leading?: ReactNode
    trailing?: ReactNode
    onClick?: () => void
    chevron?: boolean
    destructive?: boolean
    disabled?: boolean
    inset?: boolean
    className?: string
    selected?: boolean
}) {
    const content = (
        <>
            {leading && <span className={s.listRowLeading}>{leading}</span>}
            <span className={s.listRowBody}>
                <span className={cn(s.listRowTitle, destructive && s.listRowDestructive)}>
                    {title}
                </span>
                {subtitle && <span className={s.listRowSubtitle}>{subtitle}</span>}
                {meta && <span className={s.listRowMeta}>{meta}</span>}
            </span>
            {trailing && <span className={s.listRowTrailing}>{trailing}</span>}
            {chevron && <ChevronRight size={15} className={s.listRowChevron} aria-hidden="true" />}
        </>
    )

    return (
        <div
            className={cn(
                s.listRow,
                inset && s.listRowInset,
                selected && s.listRowSelected,
                disabled && s.listRowDisabled,
                className,
            )}
            role={onClick ? 'button' : undefined}
            tabIndex={onClick && !disabled ? 0 : undefined}
            onClick={disabled ? undefined : onClick}
            onKeyDown={
                onClick && !disabled
                    ? (e) => {
                          if (e.key === 'Enter' || e.key === ' ') {
                              e.preventDefault()
                              onClick()
                          }
                      }
                    : undefined
            }
            aria-disabled={disabled || undefined}
        >
            {content}
        </div>
    )
}
