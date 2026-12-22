import { useEffect, useState } from 'react'

type Loader<T> = (signal: AbortSignal) => Promise<T>

function message(reason: unknown) {
    return reason instanceof Error ? reason.message : 'Ошибка запроса'
}

export function useResource<T>(load: Loader<T>) {
    const [revision, setRevision] = useState(0)
    const [result, setResult] = useState<{
        load: Loader<T>
        revision: number
        data?: T
        error?: string
    }>()
    useEffect(() => {
        const controller = new AbortController()
        const { signal } = controller
        load(signal).then(
            (data) => {
                if (!signal.aborted) setResult({ load, revision, data })
            },
            (err) => {
                if (!signal.aborted) setResult({ load, revision, error: message(err) })
            },
        )
        return () => controller.abort()
    }, [load, revision])
    const current = result?.load === load && result.revision === revision ? result : undefined
    return {
        loading: !current,
        data: current?.data,
        error: current?.error,
        reload: () => setRevision((n) => n + 1),
    }
}

export function useMutation(reload: () => void) {
    const [error, setError] = useState<string>()
    const [busy, setBusy] = useState(false)
    async function run(action: () => Promise<unknown>) {
        setBusy(true)
        setError(undefined)
        try {
            await action()
            reload()
            return true
        } catch (reason) {
            setError(message(reason))
            return false
        } finally {
            setBusy(false)
        }
    }
    return { run, busy, mutationError: error }
}
