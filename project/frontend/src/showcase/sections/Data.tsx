import { useState } from 'react'
import { ArrowDownRight, ArrowUpRight, BookOpen, Plus } from 'lucide-react'
import type { BadgeTone } from '../../components/ui'
import {
  Avatar,
  Badge,
  BarChart,
  Chip,
  Meter,
  Pagination,
  ProgressBar,
  ProgressRing,
  Sparkline,
  Stat,
  Table,
  Td,
  Th,
  Tr,
} from '../../components/ui'
import { barData, sparkData, tableRows } from '../data/demoData'
import { Demo } from '../components/Demo'
import { Section } from '../components/Section'
import s from '../showcase.module.css'

const statusTone = (status: string): BadgeTone => status === 'Опубликован' ? 'success' : status === 'Черновик' ? 'neutral' : 'accent'

export function Data() {
  const [sort, setSort] = useState<'title' | 'senses'>('title')
  const [direction, setDirection] = useState<'asc' | 'desc'>('asc')
  const [selected, setSelected] = useState('d1')
  const [page, setPage] = useState(1)
  const [chips, setChips] = useState(['EN', 'B1', 'лексика'])

  const sorted = [...tableRows].sort((a, b) => {
    const cmp = sort === 'title' ? a.title.localeCompare(b.title, 'ru') : a.senses - b.senses
    return direction === 'asc' ? cmp : -cmp
  })

  const sortBy = (next: 'title' | 'senses') => {
    if (next === sort) setDirection((d) => (d === 'asc' ? 'desc' : 'asc'))
    else {
      setSort(next)
      setDirection('asc')
    }
  }

  return (
    <Section
      id="data"
      num="06"
      title="Данные"
      lead="Статусы, числа и таблицы. Цвет только помогает тексту: рядом всегда есть слово или подпись."
    >
      <Demo
        title="Badge и Chip"
        description="Badge — короткий статус с точкой. Chip — фильтр или тег, может быть выбранным и удаляемым."
        code={`<Badge tone="success" dot>Опубликован</Badge>
<Badge tone="neutral">Черновик</Badge>

<Chip selected onClick={() => ...}>Английский</Chip>
<Chip onRemove={() => ...}>B1</Chip>`}
      >
        <div className={s.colGrow}>
          <div className={s.badgeRow}>
            <Badge tone="neutral">Нейтральный</Badge>
            <Badge tone="accent" dot>Акцент</Badge>
            <Badge tone="success" dot>Завершён</Badge>
            <Badge tone="danger" dot>Сброшен</Badge>
            <Badge tone="warning" dot>Внимание</Badge>
            <Badge tone="outline">Контур</Badge>
          </div>
          <div className={s.badgeRow}>
            {chips.map((chip) => (
              <Chip key={chip} selected onRemove={() => setChips((prev) => prev.filter((x) => x !== chip))}>
                {chip}
              </Chip>
            ))}
            <Chip onClick={() => setChips((prev) => (prev.includes('B2') ? prev : [...prev, 'B2']))} icon={<Plus size={13} />}>
              Добавить B2
            </Chip>
          </div>
        </div>
      </Demo>

      <Demo
        title="Avatar"
        description="Инициалы и оттенок. Размер задаётся числом, подпись — в title."
        code={`<Avatar name="Анна Ветрова" size={32} />
<Avatar name="Мира Ковалёва" size={44} hue={30} />
<Avatar name="Илья Северов" size={56} hue={150} />`}
      >
        <Avatar name="Анна Ветрова" size={32} />
        <Avatar name="Мира Ковалёва" size={44} hue={30} />
        <Avatar name="Илья Северов" size={56} hue={150} />
        <Avatar name="Риzлет" size={44} hue={45} />
      </Demo>

      <Demo
        title="Stat"
        description="Показатель: подпись, крупное число, дельта и контекст. Дельта не обязательна."
        code={`<Stat label="Слов в библиотеке" value="1 240" delta={4.2} hint="за 30 дней" />`}
      >
        <div className={s.grid3}>
          <Stat label="Слов в библиотеке" value="1 240" delta={4.2} hint="за 30 дней" className={s.statDemo} />
          <Stat label="Повторений сегодня" value="16" hint="5 в обучении" className={s.statDemo} />
          <Stat label="Экзамены подряд" value="0" delta={-8.1} hint="последний сброшен" className={s.statDemo} />
        </div>
        <div className={s.row}>
          <span className={s.hint}><ArrowUpRight size={13} /> рост</span>
          <span className={s.hint}><ArrowDownRight size={13} /> снижение</span>
        </div>
      </Demo>

      <Demo
        title="ProgressBar и ProgressRing"
        description="Полоса — для линейного прогресса, кольцо — для одного показателя. Тон задаёт смысл, но текст остаётся главным."
        code={`<ProgressBar value={62} tone="accent" />
<ProgressBar value={100} tone="success" />
<ProgressRing value={62} size={72} />`}
        props={[
          { name: 'value / max', type: 'number', defaultValue: '100', description: 'Заполнение; aria-valuenow считается автоматически.' },
          { name: 'tone', type: "'ink' | 'accent' | 'success' | 'warning' | 'danger'", defaultValue: "'ink'", description: 'Цвет полосы или кольца.' },
          { name: 'size', type: "'xs' | 'sm' | 'md'", defaultValue: "'md'", description: 'Толщина полосы.' },
        ]}
      >
        <div className={s.progressRow}>
          <div className={s.col}>
            <p className={s.hint}>Курс · 62%</p>
            <ProgressBar value={62} tone="accent" />
            <p className={s.hint}>Модуль сдан · 100%</p>
            <ProgressBar value={100} tone="success" />
            <p className={s.hint}>Сброшен · 64%</p>
            <ProgressBar value={64} tone="danger" />
          </div>
          <div className={s.ringRow}>
            <ProgressRing value={62} tone="accent" label="62 процента" />
            <ProgressRing value={100} size={56} stroke={4} tone="success" label="100 процентов" />
            <ProgressRing value={28} size={56} stroke={4} tone="ink" label="28 процентов" />
          </div>
        </div>
      </Demo>

      <Demo
        title="Sparkline, BarChart, Meter"
        description="Графики без осей и сеток: только форма и подписи. BarChart поддерживает выбор столбца."
        code={`<Sparkline data={sparkData} />
<BarChart data={barData} selectedIndex={0} onSelect={setIndex} />
<Meter segments={[
  { value: 12, tone: 'success', label: 'Сдано' },
  { value: 3, tone: 'danger', label: 'Сброшено' },
]} />`}
      >
        <div className={s.barWrap}>
          <div className={s.chartDemo}>
            <p className={s.hint}>Сессии за 14 дней</p>
            <Sparkline data={sparkData} width={220} height={54} />
          </div>
          <div className={s.chartDemo}>
            <p className={s.hint}>Повторения · 14 дней</p>
            <BarChart data={barData} height={116} />
          </div>
        </div>
        <div className={s.meterWrap}>
          <p className={s.hint}>Экзамены: 12 сдано, 3 сброшено</p>
          <Meter
            segments={[
              { value: 12, tone: 'success', label: 'Сдано' },
              { value: 3, tone: 'danger', label: 'Сброшено' },
            ]}
          />
        </div>
      </Demo>

      <Demo
        title="Table"
        description="Плотная таблица для каталога и админки. Заголовки сортируются, строки кликабельны, числовые колонки — справа."
        code={`<Table>
  <thead><tr><Th sortable>Словарь</Th></tr></thead>
  <tbody>
    <Tr onClick={open}><Td>Тихий английский</Td></Tr>
  </tbody>
</Table>`}
        props={[
          { name: 'dense', type: 'boolean', defaultValue: 'false', description: 'Уменьшает отступы строк.' },
          { name: 'sticky', type: 'boolean', defaultValue: 'false', description: 'Закрепляет заголовок при прокрутке.' },
          { name: 'Th.sortable', type: 'boolean', defaultValue: 'false', description: 'Добавляет кнопку сортировки и aria-sort.' },
          { name: 'Tr.onClick', type: '() => void', defaultValue: '—', description: 'Кликабельная строка с клавиатурой.' },
        ]}
      >
        <div className={s.full}>
          <Table>
            <thead>
              <tr>
                <Th sortable active={sort === 'title'} direction={direction} onSort={() => sortBy('title')}>Словарь</Th>
                <Th width={92}>Пара</Th>
                <Th width={90} align="right" sortable active={sort === 'senses'} direction={direction} onSort={() => sortBy('senses')}>Смыслов</Th>
                <Th width={130}>Доступ</Th>
                <Th width={100} align="right">Обновлён</Th>
              </tr>
            </thead>
            <tbody>
              {sorted.map((row) => (
                <Tr key={row.id} selected={selected === row.id} onClick={() => setSelected(row.id)}>
                  <Td>
                    <span className={s.row} style={{ gap: 8 }}>
                      <BookOpen size={16} />
                      {row.title}
                    </span>
                  </Td>
                  <Td muted>{row.pair}</Td>
                  <Td align="right">{row.senses}</Td>
                  <Td><Badge tone={statusTone(row.status)} dot>{row.status}</Badge></Td>
                  <Td align="right" muted>{row.updated}</Td>
                </Tr>
              ))}
            </tbody>
          </Table>
          <Pagination page={page} pages={3} total={tableRows.length} perPage={5} onChange={setPage} />
        </div>
      </Demo>
    </Section>
  )
}
