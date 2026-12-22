import { useState, type ReactNode } from 'react'
import { Pagination } from './Table'

// Для локальных данных формы и вложенных наборов, уже полученных целиком.
export function PagedList<T>({
    items,
    children,
    perPage = 10,
}: {
    items: readonly T[]
    children: (rows: T[]) => ReactNode
    perPage?: number
}) {
    const [selected, setSelected] = useState(1)
    const pages = Math.ceil(items.length / perPage)
    const page = Math.max(1, Math.min(selected, pages))
    return (
        <>
            {children(items.slice((page - 1) * perPage, page * perPage))}
            {pages > 1 && (
                <Pagination
                    page={page}
                    pages={pages}
                    total={items.length}
                    perPage={perPage}
                    onChange={setSelected}
                />
            )}
        </>
    )
}
