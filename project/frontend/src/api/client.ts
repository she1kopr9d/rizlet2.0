import type { ApiResponse, ApiFailure, PaginatedResponse } from './contracts'

import axios from 'axios'
import type { AxiosInstance, InternalAxiosRequestConfig } from 'axios'

type RetryableRequest = InternalAxiosRequestConfig & { authRefreshRetried?: boolean }
type UnauthorizedRefresh = () => Promise<string | undefined>

export interface RequestOptions<D = unknown> {
    params?: Record<string, string | number | boolean | undefined | null>

    body?: D

    headers?: Record<string, string>

    signal?: AbortSignal

    timeout?: number
}

export class HttpClient {
    protected readonly instance: AxiosInstance

    constructor(
        baseUrl: string,
        defaultHeaders?: Record<string, string>,
        refreshUnauthorized?: UnauthorizedRefresh,
    ) {
        this.instance = axios.create({
            baseURL: baseUrl,
            headers: {
                'Content-Type': 'application/json',
                Accept: 'application/json',
                ...defaultHeaders,
            },
        })
        this.instance.interceptors.response.use(undefined, async (err: unknown) => {
            if (
                axios.isAxiosError(err) &&
                err.response?.status === 401 &&
                err.config &&
                refreshUnauthorized
            ) {
                const config = err.config as RetryableRequest
                if (!config.authRefreshRetried) {
                    config.authRefreshRetried = true
                    const accessToken = await refreshUnauthorized()
                    if (accessToken) {
                        config.headers.Authorization = `Bearer ${accessToken}`
                        return this.instance.request(config)
                    }
                }
            }
            if (axios.isAxiosError<ApiFailure>(err) && err.response?.data?.error?.message) {
                err.message = err.response.data.error.message
            }
            return Promise.reject(err)
        })
    }

    async getPage<T>(
        path: string,
        params: NonNullable<RequestOptions['params']> = {},
        signal?: AbortSignal,
    ): Promise<PaginatedResponse<T>> {
        const { data } = await this.instance.get<PaginatedResponse<T>>(path, { params, signal })
        if (!Array.isArray(data?.data) || !data.meta) throw new Error('Некорректный ответ списка')
        return data
    }

    get<T = unknown>(path: string, options?: RequestOptions): Promise<T> {
        return this.request<T>('GET', path, options)
    }

    post<T = unknown, D = unknown>(
        path: string,
        body?: D,
        options?: RequestOptions<D>,
    ): Promise<T> {
        return this.request<T, D>('POST', path, { ...options, body })
    }

    put<T = unknown, D = unknown>(path: string, body?: D, options?: RequestOptions<D>): Promise<T> {
        return this.request<T, D>('PUT', path, { ...options, body })
    }

    patch<T = unknown, D = unknown>(
        path: string,
        body?: D,
        options?: RequestOptions<D>,
    ): Promise<T> {
        return this.request<T, D>('PATCH', path, { ...options, body })
    }

    delete<T = unknown>(path: string, options?: RequestOptions): Promise<T> {
        return this.request<T>('DELETE', path, options)
    }

    protected async request<T = unknown, D = unknown>(
        method: string,
        path: string,
        options: RequestOptions<D> = {},
    ): Promise<T> {
        const { body, params, headers, signal, timeout } = options

        const response = await this.instance.request<ApiResponse<T>>({
            method,
            url: path,
            data: body,
            params,
            headers,
            signal,
            timeout,
        })

        if (response.status === 204) return undefined as T
        if (!response.data || typeof response.data !== 'object' || !('data' in response.data)) {
            throw new Error('Некорректный ответ API')
        }
        return response.data.data
    }
}
