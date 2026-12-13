import s from '../showcase.module.css'

export interface PropRow {
  name: string
  type: string
  defaultValue?: string
  description: string
}

export function PropTable({ rows }: { rows: PropRow[] }) {
  return (
    <div className={s.propsWrap}>
      <table className={s.propsTable}>
        <thead>
          <tr>
            <th>Проп</th>
            <th>Тип</th>
            <th>По умолчанию</th>
            <th>Описание</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr key={row.name}>
              <td data-label="Проп">
                <code className={s.propName}>{row.name}</code>
              </td>
              <td data-label="Тип">
                <code className={s.propType}>{row.type}</code>
              </td>
              <td data-label="По умолчанию">
                <code className={s.propDefault}>{row.defaultValue ?? '—'}</code>
              </td>
              <td data-label="Описание">{row.description}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}
