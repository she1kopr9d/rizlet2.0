import { ArrowRight, Bell, ChevronDown, MoreHorizontal, Plus, Trash2 } from 'lucide-react'
import { Button, IconButton, Kbd, buttonClass } from '../../components/ui'
import { Demo } from '../components/Demo'
import { Section } from '../components/Section'
import s from '../showcase.module.css'

export function Actions() {
  return (
    <Section
      id="actions"
      num="02"
      title="Действия"
      lead="Одна основная кнопка на экран. Капсулы, спокойные состояния, понятная иерархия: primary → secondary → ghost."
    >
      <Demo
        title="Button"
        description="Основное действие — синяя капсула. Вторичное — серая, текстовая — синий текст. Размеры sm / md / lg."
        note={<Kbd>⌘ K</Kbd>}
        code={`<Button variant="primary" iconRight={<ArrowRight size={16} />}>
  Начать урок
</Button>

<Button variant="secondary">Отмена</Button>
<Button variant="ghost">Позже</Button>
<Button variant="danger" iconLeft={<Trash2 size={15} />}>
  Удалить
</Button>`}
        props={[
          { name: 'variant', type: "'primary' | 'secondary' | 'ghost' | 'accent' | 'danger' | 'link'", defaultValue: "'secondary'", description: 'Визуальный вес и роль действия.' },
          { name: 'size', type: "'sm' | 'md' | 'lg'", defaultValue: "'md'", description: 'Высота 30 / 36 / 44 px.' },
          { name: 'loading', type: 'boolean', defaultValue: 'false', description: 'Показывает спиннер и блокирует клик.' },
          { name: 'block', type: 'boolean', defaultValue: 'false', description: 'Растягивает кнопку на всю ширину контейнера.' },
          { name: 'iconLeft / iconRight', type: 'ReactNode', defaultValue: '—', description: 'Линейная иконка слева или справа.' },
        ]}
      >
        <Button variant="primary" iconRight={<ArrowRight size={16} />}>Начать урок</Button>
        <Button variant="secondary">Создать копию</Button>
        <Button variant="ghost">Позже</Button>
        <Button variant="danger" iconLeft={<Trash2 size={15} />}>Удалить</Button>
        <Button variant="link">Текстом</Button>
        <a
          href="#actions"
          className={buttonClass({ variant: 'secondary' })}
          onClick={(e) => e.preventDefault()}
        >
          Ссылка-кнопка
        </a>
      </Demo>

      <Demo
        title="Размеры и состояния"
        description="Small — для строк и фильтров. Large — для главного действия формы. Disabled и loading не меняют ширину."
        code={`<Button size="sm" variant="primary">Small 30</Button>
<Button size="md" variant="primary">Medium 36</Button>
<Button size="lg" variant="primary" iconRight={<ArrowRight size={16} />}>
  Large 44
</Button>
<Button variant="primary" loading>Сохраняем</Button>
<Button variant="primary" disabled>Недоступно</Button>`}
      >
        <Button size="sm" variant="primary">Small 30</Button>
        <Button size="md" variant="primary">Medium 36</Button>
        <Button size="lg" variant="primary" iconRight={<ArrowRight size={16} />}>Large 44</Button>
        <Button variant="primary" loading>Сохраняем</Button>
        <Button variant="primary" disabled>Недоступно</Button>
      </Demo>

      <Demo
        title="IconButton"
        description="Квадратная кнопка для одного действия. Обязательный label становится aria-label и title."
        code={`<IconButton label="Добавить" variant="outline">
  <Plus size={16} />
</IconButton>

<IconButton label="Ещё" size="sm">
  <MoreHorizontal size={16} />
</IconButton>`}
      >
        <IconButton label="Добавить" variant="outline"><Plus size={16} /></IconButton>
        <IconButton label="Ещё"><MoreHorizontal size={16} /></IconButton>
        <IconButton label="Свернуть" variant="solid" size="sm"><ChevronDown size={15} /></IconButton>
        <IconButton label="Удалить" variant="outline" size="lg"><Trash2 size={17} /></IconButton>
        <IconButton label="Активная" active><Bell size={16} /></IconButton>
      </Demo>

      <Demo
        title="Клавиши"
        description="Kbd используется в подсказках и на экране урока. Не заменяет текст — только дополняет."
        code={`<Kbd>Enter</Kbd> продолжить
<Kbd>Space</Kbd> перевернуть
<Kbd>0</Kbd>–<Kbd>5</Kbd> оценка`}
      >
        <span className={s.row}>
          <Kbd>Enter</Kbd>
          <span className={s.muted}>продолжить</span>
          <Kbd>Space</Kbd>
          <span className={s.muted}>перевернуть</span>
          <Kbd>0</Kbd><span className={s.muted}>—</span><Kbd>5</Kbd>
          <span className={s.muted}>оценка</span>
        </span>
      </Demo>
    </Section>
  )
}
