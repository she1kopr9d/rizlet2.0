import { localStorageAdapter } from '../../utils/storage/adapters'

export interface TaskIdentity {
    lessonId: number
    position: number
}

export class TimedTask<T extends TaskIdentity> {
    readonly task: T
    private fallbackStart: number | null = null

    constructor(task: T) {
        this.task = task
    }

    private get storageKey() {
        return `rizlet:lesson:${this.task.lessonId}:task:${this.task.position}:started-at`
    }

    startedAt(): number {
        if (this.fallbackStart !== null) return this.fallbackStart
        try {
            const saved = Number(localStorageAdapter.getItem(this.storageKey))
            if (Number.isFinite(saved) && saved > 0) {
                this.fallbackStart = saved
                return saved
            }
            const started = Date.now()
            localStorageAdapter.setItem(this.storageKey, String(started))
            this.fallbackStart = started
            return started
        } catch {
            this.fallbackStart = Date.now()
            return this.fallbackStart
        }
    }

    elapsedSeconds(): number {
        return Math.max(0, (Date.now() - this.startedAt()) / 1000)
    }

    complete(): void {
        try {
            localStorageAdapter.removeItem(this.storageKey)
        } catch {
            // Reset the in-memory timer even if browser storage is unavailable.
        }
        this.fallbackStart = null
    }
}
