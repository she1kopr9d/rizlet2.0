import { Pagination } from './Table'
import type { PaginationMeta } from '../../api/contracts'

export function PageControls({
    meta,
    onChange,
}: {
    meta?: PaginationMeta
    onChange: (page: number) => void
}) {
    if (!meta || (meta.total_pages <= 1 && meta.page === 1)) return null
    return (
        <Pagination
            page={meta.page}
            pages={Math.max(meta.total_pages, 1)}
            total={meta.total}
            perPage={meta.per_page}
            onChange={onChange}
        />
    )
}
