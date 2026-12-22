import { useEffect, useState } from 'react'

type Loader<T> = (signal: AbortSignal) => Promise<T>

function message(reason: unknown) {
    return reason instanceof Error ? reason.message : 'Ошибка запроса'
}

export function useResource<T>(load: Loader<T>, options?: { keepPreviousFor?: string }) {
    const key = options?.keepPreviousFor
    const [revision, setRevision] = useState(0)
    const [result, setResult] = useState<{
        key?: string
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
                if (!signal.aborted) setResult({ key, load, revision, data })
            },
            (err) => {
                if (!signal.aborted)
                    setResult((previous) => ({
                        key,
                        load,
                        revision,
                        error: message(err),
                        data:
                            key !== undefined &&
                            previous?.key === key &&
                            previous.revision === revision
                                ? previous.data
                                : undefined,
                    }))
            },
        )
        return () => controller.abort()
    }, [load, revision, key])
    const current =
        result?.load === load && result.revision === revision && result.key === key
            ? result
            : undefined
    return {
        loading: !current,
        data:
            current?.data ??
            (key !== undefined && result?.key === key && result.revision === revision
                ? result.data
                : undefined),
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
