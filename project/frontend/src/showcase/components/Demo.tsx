import { ChevronDown } from 'lucide-react'
import type { ReactNode } from 'react'
import { cn } from '../../lib/format'
import { CodeBlock } from './CodeBlock'
import { PropTable, type PropRow } from './PropTable'
import s from '../showcase.module.css'

export function Demo({
  title,
  description,
  children,
  code,
  props,
  stack,
  wide,
  note,
  className,
}: {
  title: string
  description?: string
  children: ReactNode
  code?: string
  props?: PropRow[]
  stack?: boolean
  wide?: boolean
  note?: ReactNode
  className?: string
}) {
  return (
    <article className={s.demo}>
      <header className={s.demoHead}>
        <div>
          <h3 className={s.demoTitle}>{title}</h3>
          {description && <p className={s.demoDesc}>{description}</p>}
        </div>
        {note && <div className={s.demoNote}>{note}</div>}
      </header>

      <div className={cn(s.preview, stack && s.previewStack, wide && s.previewWide, className)}>{children}</div>

      {props && props.length > 0 && <PropTable rows={props} />}

      {code && (
        <details className={s.codeDetails}>
          <summary className={s.codeSummary}>
            Показать код
            <ChevronDown size={14} className={s.codeChevron} />
          </summary>
          <CodeBlock code={code} />
        </details>
      )}
    </article>
  )
}
