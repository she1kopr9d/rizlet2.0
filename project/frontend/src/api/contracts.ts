export interface ApiResponse<T> {
    data: T
}

export type PaginationParams = { page?: number; per_page?: number }

export interface PaginationMeta {
    page: number
    per_page: number
    total: number
    total_pages: number
    has_next: boolean
    has_prev: boolean
}

export interface PaginatedResponse<T> extends ApiResponse<T[]> {
    meta: PaginationMeta
}

export interface ApiFailure {
    error: { code: string; message: string; details: Record<string, string> }
}

export type PageLoader<T> = (
    params: PaginationParams,
    signal?: AbortSignal,
) => Promise<PaginatedResponse<T>>
