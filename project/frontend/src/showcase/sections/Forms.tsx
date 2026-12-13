import { useState } from 'react'
import { AtSign, Globe, KeyRound, Mail, X } from 'lucide-react'
import {
  Button,
  Field,
  FieldGroup,
  InlineAction,
  Input,
  OtpInput,
  PasswordInput,
  SearchInput,
  Select,
  Textarea,
} from '../../components/ui'
import { Demo } from '../components/Demo'
import { Section } from '../components/Section'
import s from '../showcase.module.css'

export function Forms() {
  const [name, setName] = useState('Анна Ветрова')
  const [email, setEmail] = useState('anna@')
  const [note, setNote] = useState('Собираю слова, которые жалко забыть.')
  const [password, setPassword] = useState('demo1234')
  const [visible, setVisible] = useState(false)
  const [search, setSearch] = useState('')
  const [language, setLanguage] = useState('de')
  const [otp, setOtp] = useState('')
  const [tags, setTags] = useState(['путешествия', 'B1', 'лексика'])

  return (
    <Section
      id="forms"
      num="03"
      title="Поля и формы"
      lead="Поля 44 px, видимая граница и синее кольцо фокуса. Ошибка объясняется словами и не полагается только на красный цвет."
    >
      <Demo
        title="Input и Field"
        description="Field собирает подпись, подсказку, ошибку и счётчик. Input умеет иконку и суффикс."
        code={`<Field label="Имя" hint="От 3 до 40 символов" htmlFor="name">
  <Input id="name" value={name} onChange={...} />
</Field>

<Field label="Почта" error="Проверьте адрес">
  <Input invalid value={email} onChange={...} />
</Field>`}
        props={[
          { name: 'label', type: 'ReactNode', defaultValue: '—', description: 'Подпись над контролом.' },
          { name: 'hint / error', type: 'ReactNode', defaultValue: '—', description: 'Подсказка или ошибка под полем. error включает role="alert".' },
          { name: 'counter', type: 'ReactNode', defaultValue: '—', description: 'Счётчик справа под полем.' },
          { name: 'invalid', type: 'boolean', defaultValue: 'false', description: 'У Input — красная рамка и aria-invalid.' },
          { name: 'icon / suffix', type: 'ReactNode', defaultValue: '—', description: 'Иконка слева и произвольный суффикс справа.' },
        ]}
      >
        <div className={s.grid2}>
          <Field label="Имя" hint="От 3 до 40 символов" htmlFor="ui-name">
            <Input id="ui-name" value={name} onChange={(e) => setName(e.target.value)} icon={<AtSign size={15} />} />
          </Field>
          <Field label="Почта" error="Проверьте адрес — он нужен для входа" htmlFor="ui-email">
            <Input id="ui-email" value={email} onChange={(e) => setEmail(e.target.value)} type="email" icon={<Mail size={15} />} invalid />
          </Field>
          <Field label="О себе" optional htmlFor="ui-note" counter={`${note.length} / 180`}>
            <Textarea id="ui-note" value={note} onChange={(e) => setNote(e.target.value)} rows={3} maxLength={180} />
          </Field>
          <Field label="Язык" hint="Можно изменить позже" htmlFor="ui-language">
            <Select id="ui-language" value={language} onChange={(e) => setLanguage(e.target.value)}>
              <option value="de">Немецкий</option>
              <option value="en">Английский</option>
              <option value="ja">Японский</option>
            </Select>
          </Field>
        </div>
      </Demo>

      <Demo
        title="Пароль и поиск"
        description="PasswordInput показывает/скрывает пароль. SearchInput очищается и поддерживает ⌘K."
        code={`<PasswordInput
  visible={visible}
  onToggle={() => setVisible((v) => !v)}
  value={password}
  onChange={(e) => setPassword(e.target.value)}
/>

<SearchInput value={search} onChange={setSearch} placeholder="Поиск по словарям" />`}
      >
        <div className={s.grid2}>
          <Field label="Пароль" hint="Минимум 8 символов" htmlFor="ui-pass">
            <PasswordInput
              id="ui-pass"
              visible={visible}
              onToggle={() => setVisible((v) => !v)}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
          </Field>
          <Field label="Поиск">
            <SearchInput value={search} onChange={setSearch} placeholder="Название, автор или тема" />
          </Field>
        </div>
      </Demo>

      <Demo
        title="FieldGroup и InlineAction"
        description="FieldGroup задаёт ритм группе полей. InlineAction — маленькая icon-only кнопка для строки или чипа."
        code={`<FieldGroup>
  <Field label="Язык">...</Field>
  <Field label="Уровень">...</Field>
</FieldGroup>

<InlineAction onClick={() => remove(tag)}><X size={13} /></InlineAction>`}
      >
        <div className={s.colGrow}>
          <FieldGroup>
            <Field label="Язык" htmlFor="ui-lang-2">
              <Select id="ui-lang-2" defaultValue="de">
                <option value="de">Немецкий</option>
                <option value="en">Английский</option>
              </Select>
            </Field>
            <Field label="Уровень" htmlFor="ui-level">
              <Select id="ui-level" defaultValue="B1">
                <option value="A1">A1</option>
                <option value="A2">A2</option>
                <option value="B1">B1</option>
                <option value="B2">B2</option>
              </Select>
            </Field>
          </FieldGroup>
          <div className={s.row} style={{ marginTop: 12 }}>
            {tags.map((tag) => (
              <span key={tag} className={s.row} style={{ gap: 4, padding: '3px 4px 3px 10px', borderRadius: 980, background: 'var(--fill)', fontSize: 12 }}>
                #{tag}
                <InlineAction onClick={() => setTags((prev) => prev.filter((x) => x !== tag))}>
                  <X size={12} />
                </InlineAction>
              </span>
            ))}
          </div>
        </div>
      </Demo>

      <Demo
        title="OtpInput"
        description="Шесть отдельных ячеек: вставка из буфера, стрелки, Backspace. autoFocus ставится на первую."
        code={`<OtpInput value={code} onChange={setCode} autoFocus label="Код из письма" />`}
        props={[
          { name: 'value', type: 'string', defaultValue: "''", description: 'Только цифры, длина не больше length.' },
          { name: 'length', type: 'number', defaultValue: '6', description: 'Количество ячеек.' },
          { name: 'onChange', type: '(value: string) => void', defaultValue: '—', description: 'Вызывается на каждом вводе и вставке.' },
          { name: 'invalid', type: 'boolean', defaultValue: 'false', description: 'Красная рамка и aria-invalid.' },
        ]}
      >
        <div className={s.colGrow}>
          <OtpInput value={otp} onChange={setOtp} label="Демо-код" />
          <p className={s.hint}>
            {otp.length === 6 ? 'Код введён — можно проверять.' : 'Введите 6 цифр или вставьте код из письма.'}
          </p>
          <div className={s.row}>
            <Button variant="secondary" size="sm" iconLeft={<KeyRound size={14} />} onClick={() => setOtp('246810')}>
              Подставить демо-код
            </Button>
            <Button variant="ghost" size="sm" iconLeft={<Globe size={14} />}>Отправить снова</Button>
          </div>
        </div>
      </Demo>
    </Section>
  )
}
