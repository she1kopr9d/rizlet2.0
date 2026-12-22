import { createContext, useContext } from 'react'

export type ToastTone = 'info' | 'success' | 'danger' | 'warning'
export interface ToastApi {
    toast: (input: { title: string; description?: string; tone?: ToastTone }) => void
}
export const ToastContext = createContext<ToastApi | null>(null)

export function useToast(): ToastApi {
    const ctx = useContext(ToastContext)
    if (!ctx) throw new Error('useToast должен вызываться внутри ToastProvider')
    return ctx
}
