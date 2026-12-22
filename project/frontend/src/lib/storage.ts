const TOKEN_KEY = 'auth.token'
const REMEMBER_KEY = 'auth.remember'

const safe = {
    get: (s: Storage, k: string) => {
        try {
            return s.getItem(k)
        } catch {
            return null
        }
    },
    set: (s: Storage, k: string, v: string) => {
        try {
            s.setItem(k, v)
        } catch {
            return
        }
    },
    del: (s: Storage, k: string) => {
        try {
            s.removeItem(k)
        } catch {
            return
        }
    },
}

export const tokenStorage = {
    get(): string | null {
        return safe.get(localStorage, TOKEN_KEY) ?? safe.get(sessionStorage, TOKEN_KEY)
    },
    set(token: string, remember: boolean): void {
        tokenStorage.clear()
        safe.set(remember ? localStorage : sessionStorage, TOKEN_KEY, token)
        if (remember) safe.set(localStorage, REMEMBER_KEY, '1')
    },
    clear(): void {
        safe.del(localStorage, TOKEN_KEY)
        safe.del(sessionStorage, TOKEN_KEY)
        safe.del(localStorage, REMEMBER_KEY)
    },
    isRemembered(): boolean {
        return safe.get(localStorage, REMEMBER_KEY) === '1'
    },
}
