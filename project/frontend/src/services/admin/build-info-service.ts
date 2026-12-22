import { get_auth_client } from '../_token_service'
import { adminGet } from '../../api/admin/education'

type BuildInfo = {
    started_at: string
    environment: 'local' | 'production'
    commit: string | null
}

export const loadBuildInfo = (signal: AbortSignal) => adminGet<BuildInfo>('/build-info', signal)

export async function requestBuildUpdate(currentCommit?: string | null): Promise<string | null> {
    const response = await fetch(
        'https://api.github.com/repos/she1kopr9d/rizlet2.0/commits/master',
        {
            cache: 'no-store',
            headers: { Accept: 'application/vnd.github+json' },
        },
    )
    if (!response.ok) throw new Error('GitHub не ответил на запрос проверки.')

    const { sha } = (await response.json()) as { sha?: string }
    if (!sha) throw new Error('Не удалось получить номер последнего коммита.')
    if (!currentCommit || currentCommit.toLowerCase() === sha.toLowerCase()) return null

    const client = await get_auth_client()
    await client.post('/admin/build-info', {})
    return sha
}
