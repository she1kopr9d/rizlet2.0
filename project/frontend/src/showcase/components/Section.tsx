import type { ReactNode } from 'react'
import s from '../showcase.module.css'

export function Section({
  id,
  num,
  title,
  lead,
  children,
}: {
  id: string
  num: string
  title: string
  lead: string
  children: ReactNode
}) {
  return (
    <section id={id} className={s.section} data-section={id}>
      <header className={s.sectionHead}>
        <span className={s.sectionNum}>{num}</span>
        <div>
          <h2 className={s.sectionTitle}>{title}</h2>
          <p className={s.sectionLead}>{lead}</p>
        </div>
      </header>
      <div className={s.sectionBody}>{children}</div>
    </section>
  )
}
