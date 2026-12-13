import { useState } from 'react'
import { Checkbox, Radio, Switch } from '../../components/ui'
import { Demo } from '../components/Demo'
import { Section } from '../components/Section'
import s from '../showcase.module.css'

export function Selection() {
  const [news, setNews] = useState(true)
  const [terms, setTerms] = useState(false)
  const [partial, setPartial] = useState(false)
  const [plan, setPlan] = useState<'month' | 'year'>('year')
  const [reminders, setReminders] = useState(true)
  const [publicProfile, setPublicProfile] = useState(false)
  const [enabled, setEnabled] = useState(false)

  return (
    <Section
      id="selection"
      num="04"
      title="Выбор"
      lead="Три разных уровня: чекбокс — множественный выбор, radio — один из вариантов, switch — мгновенная настройка."
    >
      <Demo
        title="Checkbox"
        description="Может быть indeterminate — например, когда выбрана часть словарей. Подпись кликабельна."
        code={`<Checkbox
  checked={news}
  onChange={setNews}
  label="Присылать напоминания"
  description="Одно письмо в день, если есть карточки"
/>`}
        props={[
          { name: 'checked', type: 'boolean', defaultValue: '—', description: 'Управляемое состояние.' },
          { name: 'onChange', type: '(value: boolean) => void', defaultValue: '—', description: 'Возвращает новое значение.' },
          { name: 'label / description', type: 'ReactNode', defaultValue: '—', description: 'Основная подпись и пояснение.' },
          { name: 'indeterminate', type: 'boolean', defaultValue: 'false', description: 'Показывает минус вместо галочки.' },
        ]}
      >
        <div className={s.colGrow}>
          <Checkbox
            checked={news}
            onChange={setNews}
            label="Присылать напоминания"
            description="Одно письмо в день, если есть карточки"
          />
          <Checkbox
            checked={terms}
            onChange={setTerms}
            label="Принимаю правила"
            description="Без этого нельзя продолжить"
          />
          <Checkbox
            checked={partial}
            onChange={setPartial}
            indeterminate={!partial}
            label="Выбрать все словари"
            description={partial ? 'Выбраны все' : 'Выбрана часть словарей'}
          />
          <Checkbox checked={false} onChange={() => undefined} label="Недоступный пункт" disabled />
        </div>
      </Demo>

      <Demo
        title="Radio"
        description="Только один вариант. Всегда объединены атрибутом name, чтобы работали стрелки."
        code={`<Radio
  name="plan"
  checked={plan === 'year'}
  onChange={() => setPlan('year')}
  label="На год"
  description="Экономия 20%"
/>`}
      >
        <div className={s.colGrow}>
          <Radio name="plan" checked={plan === 'month'} onChange={() => setPlan('month')} label="На месяц" description="Списывается каждый месяц" />
          <Radio name="plan" checked={plan === 'year'} onChange={() => setPlan('year')} label="На год" description="Экономия 20%" />
          <Radio name="plan" checked={false} onChange={() => undefined} label="Навсегда" description="Недоступно в демо" disabled />
        </div>
      </Demo>

      <Demo
        title="Switch"
        description="Мгновенная настройка без кнопки «Сохранить». В строке списка label и description стоят слева."
        code={`<Switch
  checked={reminders}
  onChange={setReminders}
  label="Напоминать о повторении"
  description="В 19:00, если есть карточки"
/>

<Switch checked={enabled} onChange={setEnabled} />`}
      >
        <div className={s.colGrow}>
          <Switch
            checked={reminders}
            onChange={setReminders}
            label="Напоминать о повторении"
            description="В 19:00, если есть карточки"
          />
          <Switch
            checked={publicProfile}
            onChange={setPublicProfile}
            label="Публичный профиль"
            description="Словари видны в каталоге"
          />
        </div>
        <div className={s.col}>
          <span className={s.hint}>Без подписи — только aria-label</span>
          <Switch checked={enabled} onChange={setEnabled} />
        </div>
      </Demo>
    </Section>
  )
}
