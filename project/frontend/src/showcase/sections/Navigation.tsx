import { useState } from 'react'
import { Copy, Globe, MoreHorizontal, Pencil, Trash2 } from 'lucide-react'
import {
  Avatar,
  Badge,
  Button,
  IconButton,
  Kbd,
  ListGroup,
  ListRow,
  Menu,
  Pagination,
  Segmented,
  Switch,
  Tabs,
} from '../../components/ui'
import { Demo } from '../components/Demo'
import { Section } from '../components/Section'
import s from '../showcase.module.css'

export function Navigation() {
  const [segment, setSegment] = useState<'own' | 'subs'>('own')
  const [tab, setTab] = useState<'all' | 'draft' | 'public'>('all')
  const [page, setPage] = useState(2)
  const [library, setLibrary] = useState(true)
  const [selectedRow, setSelectedRow] = useState('d1')

  return (
    <Section
      id="navigation"
      num="05"
      title="Навигация"
      lead="Сегмент фильтрует, вкладка меняет содержимое, меню скрывает редкие действия. Списки — основной способ показать набор объектов."
    >
      <Demo
        title="Segmented"
        description="Компактный переключатель внутри одной сущности. Не используйте для навигации между страницами."
        code={`<Segmented
  value={tab}
  onChange={setTab}
  options={[
    { value: 'own', label: 'Мои' },
    { value: 'subs', label: 'Подписки' },
  ]}
/>`}
        props={[
          { name: 'options', type: 'SegmentOption<T>[]', defaultValue: '—', description: 'value, label и необязательный count.' },
          { name: 'value', type: 'T', defaultValue: '—', description: 'Текущее значение.' },
          { name: 'onChange', type: '(value: T) => void', defaultValue: '—', description: 'Меняет выбранный сегмент.' },
          { name: 'size', type: "'sm' | 'md'", defaultValue: "'md'", description: 'Компактный или обычный.' },
        ]}
      >
        <Segmented
          value={segment}
          onChange={setSegment}
          ariaLabel="Раздел библиотеки"
          options={[
            { value: 'own', label: 'Мои', count: 3 },
            { value: 'subs', label: 'Подписки', count: 4 },
          ]}
        />
        <span className={s.hint}>Выбрано: {segment === 'own' ? 'свои словари' : 'подписки'}</span>
      </Demo>

      <Demo
        title="Tabs"
        description="Вкладки меняют содержимое области. Активная — синяя, с тонкой линией и счётчиком."
        code={`<Tabs
  items={[
    { value: 'all', label: 'Все', count: 12 },
    { value: 'draft', label: 'Черновики', count: 2 },
  ]}
  value={tab}
  onChange={setTab}
/>`}
      >
        <div className={s.colGrow}>
          <div className={s.scrollX}>
            <Tabs
              items={[
                { value: 'all', label: 'Все', count: 12 },
                { value: 'draft', label: 'Черновики', count: 2 },
                { value: 'public', label: 'Публичные', count: 7 },
              ]}
              value={tab}
              onChange={setTab}
              ariaLabel="Фильтр словарей"
            />
          </div>
          <p className={s.hint}>
            {tab === 'all' ? 'Показаны все словари.' : tab === 'draft' ? 'Только черновики.' : 'Только опубликованные.'}
          </p>
        </div>
      </Demo>

      <Demo
        title="ListGroup и ListRow"
        description="Главный приём интерфейса: белый блок, строки с разделителями, leading, trailing и шевроном. Подходит для каталога, настроек и очередей."
        code={`<ListGroup header="Мои словари">
  <ListRow
    title="Тихий английский"
    subtitle="EN → RU · 26 смыслов"
    leading={<Avatar name="Тихий английский" size={36} />}
    trailing={<Switch checked={on} onChange={setOn} />}
    chevron
    inset
  />
</ListGroup>`}
        props={[
          { name: 'title / subtitle / meta', type: 'ReactNode', defaultValue: '—', description: 'Три уровня текста в строке.' },
          { name: 'leading', type: 'ReactNode', defaultValue: '—', description: 'Аватар, иконка или обложка.' },
          { name: 'trailing', type: 'ReactNode', defaultValue: '—', description: 'Switch, бейдж, кнопка.' },
          { name: 'onClick', type: '() => void', defaultValue: '—', description: 'Делает строку кликабельной, добавляет клавиатуру.' },
          { name: 'inset', type: 'boolean', defaultValue: 'false', description: 'Сдвигает разделитель под leading.' },
        ]}
      >
        <div className={s.listDemo}>
          <ListGroup header="Мои словари" footer="Переключатель делает словарь публичным.">
            <ListRow
              leading={<Avatar name="Тихий английский" size={36} hue={210} />}
              title="Тихий английский"
              subtitle="EN → RU · 26 смыслов"
              trailing={<span onClick={(e) => e.stopPropagation()}><Switch checked={library} onChange={setLibrary} /></span>}
              chevron
              inset
              selected={selectedRow === 'd1'}
              onClick={() => setSelectedRow('d1')}
            />
            <ListRow
              leading={<Avatar name="Японский N5" size={36} hue={30} />}
              title="Японский N5: числительные"
              subtitle="JA → RU · 18 смыслов"
              trailing={<Badge tone="success">Готов</Badge>}
              chevron
              inset
              onClick={() => setSelectedRow('d2')}
            />
            <ListRow
              leading={<Avatar name="Немецкий" size={36} hue={150} />}
              title="Немецкий: Der/Die/Das"
              subtitle="DE → RU · 14 смыслов"
              meta="обновлён 9 дек."
              chevron
              inset
              onClick={() => setSelectedRow('d3')}
            />
          </ListGroup>
        </div>
      </Demo>

      <Demo
        title="Menu"
        description="Для вторичных действий: переименовать, скопировать, удалить. Триггер — обычная IconButton."
        code={`<Menu
  trigger={<IconButton label="Ещё"><MoreHorizontal /></IconButton>}
  items={[
    { label: 'Переименовать', icon: <Pencil />, onClick: rename },
    { label: 'Удалить', icon: <Trash2 />, danger: true },
  ]}
/>`}
      >
        <Menu
          trigger={<IconButton label="Действия"><MoreHorizontal size={17} /></IconButton>}
          items={[
            { label: 'Переименовать', icon: <Pencil size={15} /> },
            { label: 'Создать копию', icon: <Copy size={15} /> },
            { label: 'Опубликовать', icon: <Globe size={15} />, separatorBefore: true },
            { label: 'Удалить', icon: <Trash2 size={15} />, danger: true },
          ]}
        />
        <span className={s.hint}>Нажмите на кнопку, чтобы открыть меню.</span>
      </Demo>

      <Demo
        title="Pagination"
        description="Для плотных таблиц. На мобильном лучше заменить на «Показать ещё» или бесконечную ленту."
        code={`<Pagination page={page} pages={8} total={76} perPage={10} onChange={setPage} />`}
      >
        <div className={s.colGrow}>
          <Pagination page={page} pages={8} total={76} perPage={10} onChange={setPage} />
          <div className={s.row}>
            <Button variant="secondary" size="sm" onClick={() => setPage(1)}>В начало</Button>
            <span className={s.hint}>Страница {page} из 8 · <Kbd>←</Kbd> <Kbd>→</Kbd></span>
          </div>
        </div>
      </Demo>
    </Section>
  )
}
