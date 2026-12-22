export interface CacheAdapter {
    getItem(key: string): string | null
    setItem(key: string, value: string): void
    removeItem(key: string): void
    keys(): string[]
}

export interface CacheOptions {
    prefix?: string
}

interface CacheEnvelope<T> {
    value: T
    expiresAt?: number
}

export class Cache {
    private readonly adapter: CacheAdapter
    private readonly options: CacheOptions

    constructor(adapter: CacheAdapter, options: CacheOptions = {}) {
        this.adapter = adapter
        this.options = options
    }

    private resolveKey(key: string): string {
        const { prefix } = this.options
        return prefix ? `${prefix}:${key}` : key
    }

    private read<T>(key: string): CacheEnvelope<T> | null {
        const raw = this.adapter.getItem(this.resolveKey(key))
        if (raw === null) return null
        try {
            const parsed = JSON.parse(raw)
            if (parsed && typeof parsed === 'object' && 'value' in parsed) {
                return parsed as CacheEnvelope<T>
            }
        } catch {
            // Invalid cache entries are treated as missing.
        }
        return null
    }

    get<T>(key: string): T | null {
        const envelope = this.read<T>(key)
        if (!envelope) return null
        if (envelope.expiresAt !== undefined && Date.now() > envelope.expiresAt) {
            this.remove(key)
            return null
        }
        return envelope.value
    }

    set<T>(key: string, value: T, ttlMs?: number): void {
        const envelope: CacheEnvelope<T> = { value }
        if (ttlMs !== undefined) envelope.expiresAt = Date.now() + ttlMs
        this.adapter.setItem(this.resolveKey(key), JSON.stringify(envelope))
    }

    has(key: string): boolean {
        return this.get(key) !== null
    }

    remove(key: string): void {
        this.adapter.removeItem(this.resolveKey(key))
    }

    clear(): void {
        const prefix = this.options.prefix ? `${this.options.prefix}:` : ''
        for (const k of this.adapter.keys()) {
            if (k.startsWith(prefix)) this.adapter.removeItem(k)
        }
    }

    keys(): string[] {
        const prefix = this.options.prefix ? `${this.options.prefix}:` : ''
        return this.adapter
            .keys()
            .filter((k) => k.startsWith(prefix))
            .map((k) => k.slice(prefix.length))
    }
}
