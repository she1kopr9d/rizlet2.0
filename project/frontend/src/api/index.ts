const BASE_URL = import.meta.env.VITE_API_BASE_URL ?? 'http://localhost:8000'
const API_PREFIX = import.meta.env.VITE_API_PREFIX ?? '/api/v1'

// --- низкий уровень ---

async function request<T>(endpoint: string, options: RequestInit = {}): Promise<T> {
  const url = `${BASE_URL}${API_PREFIX}${endpoint}`
  const response = await fetch(url, {
    headers: { 'Content-Type': 'application/json', ...options.headers },
    ...options,
  })
  if (!response.ok) {
    const body = await response.text()
    throw new Error(`Ошибка ${response.status} (${response.statusText}): ${body}`)
  }
  if (response.status === 204) return undefined as T
  return response.json() as Promise<T>
}

// --- типы ---

export interface HealthResponse {
  status: string
  message: string
  timestamp: number
}

export interface EchoResponse {
  received: unknown
  method: string
}

// --- публичные функции ---

export function checkHealth(): Promise<HealthResponse> {
  return request<HealthResponse>('/health')
}

export function ping(): Promise<HealthResponse> {
  return request<HealthResponse>('/ping')
}

/** Сам собирает payload — App.tsx о нём не знает */
export function sendEcho(): Promise<EchoResponse> {
  const payload = {
    message: 'Привет от фронтенда!',
    timestamp: new Date().toISOString(),
    random: Math.round(Math.random() * 1000),
  }
  return request<EchoResponse>('/echo', {
    method: 'POST',
    body: JSON.stringify(payload),
  })
}

// --- обёртка с таймингом и логом результата ---

export type ApiCallResult<T> =
  | { ok: true; data: T; duration: number }
  | { ok: false; error: string; duration: number }

/**
 * Выполняет запрос, замеряет время, глотает исключения.
 * Возвращает дискриминированный union — UI не пишет try/catch.
 */
export async function track<T>(fn: () => Promise<T>): Promise<ApiCallResult<T>> {
  const started = performance.now()
  try {
    const data = await fn()
    return { ok: true, data, duration: Math.round(performance.now() - started) }
  } catch (err) {
    return {
      ok: false,
      error: (err as Error).message,
      duration: Math.round(performance.now() - started),
    }
  }
}

// Удобный экспорт адреса для шапки стенда
export const API_BASE = BASE_URL