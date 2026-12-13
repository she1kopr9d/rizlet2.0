import { useState } from 'react'
import { Check, Copy } from 'lucide-react'
import s from '../showcase.module.css'

export function CodeBlock({ code, label = 'Код' }: { code: string; label?: string }) {
  const [copied, setCopied] = useState(false)

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(code.trim())
      setCopied(true)
      window.setTimeout(() => setCopied(false), 1600)
    } catch {
      setCopied(false)
    }
  }

  return (
    <div className={s.codeBlock}>
      <div className={s.codeHead}>
        <span className={s.codeLabel}>{label}</span>
        <button type="button" className={s.copyBtn} onClick={() => void copy()}>
          {copied ? <Check size={13} /> : <Copy size={13} />}
          {copied ? 'Скопировано' : 'Копировать'}
        </button>
      </div>
      <pre className={s.codePre}>
        <code>{code.trim()}</code>
      </pre>
    </div>
  )
}
