export interface TaskIdentity {
  lessonId: number
  position: number
}

/** Adds durable timing to a task without changing the task payload. */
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
      const saved = Number(window.localStorage.getItem(this.storageKey))
      if (Number.isFinite(saved) && saved > 0) {
        this.fallbackStart = saved
        return saved
      }
      const started = Date.now()
      window.localStorage.setItem(this.storageKey, String(started))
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
    try { window.localStorage.removeItem(this.storageKey) } catch { /* storage can be disabled */ }
    this.fallbackStart = null
  }
}
