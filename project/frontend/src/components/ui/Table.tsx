import type { ReactNode, ThHTMLAttributes } from 'react'
import { ChevronLeft, ChevronRight } from 'lucide-react'
import { cn } from '../../lib/format'
import { IconButton } from './Button'
import s from './ui.module.css'

export function Table({
    children,
    dense,
    className,
    sticky,
}: {
    children: ReactNode
    dense?: boolean
    className?: string
    sticky?: boolean
}) {
    return (
        <div className={cn(s.tableWrap, className)}>
            <table className={cn(s.table, dense && s.tableDense, sticky && s.tableSticky)}>
                {children}
            </table>
        </div>
    )
}

export interface ThProps extends ThHTMLAttributes<HTMLTableCellElement> {
    children?: ReactNode
    sortable?: boolean
    active?: boolean
    direction?: 'asc' | 'desc'
    onSort?: () => void
    align?: 'left' | 'right' | 'center'
    width?: number | string
}

export function Th({
    children,
    sortable,
    active,
    direction,
    onSort,
    align = 'left',
    width,
    className,
    ...rest
}: ThProps) {
    const content = (
        <>
            {children}
            {sortable && (
                <span className={cn(s.sortMark, active && s.sortMarkActive)} aria-hidden="true">
                    {active ? (direction === 'asc' ? '↑' : '↓') : '↕'}
                </span>
            )}
        </>
    )
    return (
        <th
            className={cn(
                s.th,
                align === 'right' && s.alignRight,
                align === 'center' && s.alignCenter,
                className,
            )}
            style={{ width }}
            aria-sort={
                active
                    ? direction === 'asc'
                        ? 'ascending'
                        : 'descending'
                    : sortable
                      ? 'none'
                      : undefined
            }
            {...rest}
        >
            {sortable ? (
                <button type="button" className={s.sortBtn} onClick={onSort}>
                    {content}
                </button>
            ) : (
                content
            )}
        </th>
    )
}

export function Td({
    children,
    align,
    className,
    colSpan,
    muted,
}: {
    children?: ReactNode
    align?: 'left' | 'right' | 'center'
    className?: string
    colSpan?: number
    muted?: boolean
}) {
    return (
        <td
            className={cn(
                s.td,
                align === 'right' && s.alignRight,
                align === 'center' && s.alignCenter,
                muted && s.tdMuted,
                className,
            )}
            colSpan={colSpan}
        >
            {children}
        </td>
    )
}

export function Tr({
    children,
    onClick,
    selected,
    className,
}: {
    children: ReactNode
    onClick?: () => void
    selected?: boolean
    className?: string
}) {
    return (
        <tr
            className={cn(s.tr, onClick && s.trClickable, selected && s.trSelected, className)}
            onClick={onClick}
            tabIndex={onClick ? 0 : undefined}
            onKeyDown={
                onClick
                    ? (e) => {
                          if (e.key === 'Enter') onClick()
                      }
                    : undefined
            }
        >
            {children}
        </tr>
    )
}

export function Pagination({
    page,
    pages,
    total,
    perPage = 10,
    onChange,
}: {
    page: number
    pages: number
    total?: number
    perPage?: number
    onChange: (p: number) => void
}) {
    const from = total ? (page - 1) * perPage + 1 : 0
    const to = total ? Math.min(total, page * perPage) : 0
    return (
        <div className={s.pagination}>
            <p className={s.paginationInfo}>
                {total ? (
                    <>
                        {from}–{to} из {total}
                    </>
                ) : (
                    `Страница ${page} из ${pages}`
                )}
            </p>
            <div className={s.paginationControls}>
                <IconButton
                    label="Предыдущая страница"
                    size="sm"
                    variant="outline"
                    disabled={page <= 1}
                    onClick={() => onChange(page - 1)}
                >
                    <ChevronLeft size={15} />
                </IconButton>
                <span className={s.paginationPage}>{page}</span>
                <IconButton
                    label="Следующая страница"
                    size="sm"
                    variant="outline"
                    disabled={page >= pages}
                    onClick={() => onChange(page + 1)}
                >
                    <ChevronRight size={15} />
                </IconButton>
            </div>
        </div>
    )
}
