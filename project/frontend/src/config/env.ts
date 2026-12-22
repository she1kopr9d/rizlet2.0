export const env = {
    apiUrl: (import.meta.env.VITE_API_URL ?? '/api/v1').replace(/\/$/, ''),
    isDev: import.meta.env.DEV,
    ACCESS_TOKEN: (import.meta.env.VITE_ACCESS_TOKEN ?? 'access_token').replace(/\/$/, ''),
    REFRESH_TOKEN: (import.meta.env.VITE_REFRESH_TOKEN ?? 'refresh_token').replace(/\/$/, ''),
    CHALLENGE_TOKEN: (import.meta.env.VITE_CHALLENGE_TOKEN ?? 'challenge_token').replace(/\/$/, ''),
    ACCESS_TOKEN_EXPIRES_AT: (
        import.meta.env.VITE_ACCESS_TOKEN_EXPIRES_AT ?? 'access_token_expires_at'
    ).replace(/\/$/, ''),
} as const
