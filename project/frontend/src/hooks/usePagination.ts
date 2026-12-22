import { useCallback, useState } from 'react'
import type { PageLoader } from '../api/contracts'
import { useResource } from './useResource'

export function usePagination<T>(load: PageLoader<T>, perPage = 20) {
    const [page, setPage] = useState(1)
    const request = useCallback(
        async (signal: AbortSignal) => {
            const result = await load({ page, per_page: perPage }, signal)

            const last = Math.max(1, result.meta.total_pages)
            if (!signal.aborted && page > last) setPage(last)
            return result
        },
        [load, page, perPage],
    )
    const resource = useResource(request)
    const meta = resource.data?.meta
    const totalPages = meta?.total_pages ?? 0
    return {
        ...resource,
        data: resource.data?.data ?? [],
        meta,
        page,
        totalPages,
        setPage: (value: number) => setPage(Math.max(1, Math.min(value, totalPages))),
        nextPage: () => {
            if (meta?.has_next) setPage(page + 1)
        },
        prevPage: () => {
            if (meta?.has_prev) setPage(page - 1)
        },
    }
}
