import { useState } from 'react'
import { Info, MoreHorizontal, Trash2 } from 'lucide-react'
import {
  ActionRow,
  Avatar,
  Button,
  ConfirmDialog,
  DangerButton,
  Dialog,
  Drawer,
  Field,
  IconButton,
  Input,
  ListGroup,
  ListRow,
  Menu,
  Switch,
  Tooltip,
  useToast,
} from '../../components/ui'
import { Demo } from '../components/Demo'
import { Section } from '../components/Section'
import s from '../showcase.module.css'

export function Overlays() {
  const [dialog, setDialog] = useState(false)
  const [drawer, setDrawer] = useState(false)
  const [confirm, setConfirm] = useState(false)
  const [reminders, setReminders] = useState(true)
  const { toast } = useToast()

  return (
    <Section
      id="overlays"
      num="08"
      title="Листы"
      lead="Диалог — для решения, drawer — для подробностей, меню — для редких действий. Esc и клик по фону закрывают, фокус возвращается."
    >
      <Demo
        title="Dialog"
        description="На десктопе — карточка по центру, на мобильном — bottom sheet. Заголовок, описание, тело и футер с действиями."
        code={`<Dialog
  open={open}
  onClose={() => setOpen(false)}
  title="Новый словарь"
  description="Название можно изменить позже."
  footer={<><Button variant="ghost">Отмена</Button><Button variant="primary">Создать</Button></>}
>
  <Field label="Название"><Input placeholder="Например, «Немецкий: падежи»" /></Field>
</Dialog>`}
        props={[
          { name: 'open / onClose', type: 'boolean / () => void', defaultValue: '—', description: 'Управление видимостью.' },
          { name: 'title / description', type: 'ReactNode', defaultValue: '—', description: 'Заголовок и короткое пояснение.' },
          { name: 'footer', type: 'ReactNode', defaultValue: '—', description: 'Кнопки действий внизу.' },
          { name: 'width', type: "number | 'sm' | 'md' | 'lg'", defaultValue: '520', description: 'Максимальная ширина.' },
        ]}
      >
        <Button variant="primary" onClick={() => setDialog(true)}>Открыть диалог</Button>
        <span className={s.hint}>Фокус переходит внутрь, Esc закрывает.</span>
      </Demo>

      <Demo
        title="Drawer"
        description="Боковая панель для деталей, фильтров или навигации. На мобильном занимает экран."
        code={`<Drawer open={open} onClose={close} title="Настройки" footer={<Button>Сохранить</Button>}>
  ...
</Drawer>`}
      >
        <Button variant="secondary" onClick={() => setDrawer(true)}>Открыть панель</Button>
        <span className={s.hint}>Ширина по умолчанию — 480 px.</span>
      </Demo>

      <Demo
        title="ConfirmDialog"
        description="Короткое подтверждение необратимого действия. Кнопка подтверждения красная, отмена — текстовая."
        code={`<ConfirmDialog
  open={open}
  onClose={close}
  onConfirm={remove}
  title="Удалить словарь?"
  description="Слова и история повторений удалятся безвозвратно."
  confirmLabel="Удалить"
/>`}
      >
        <DangerButton onClick={() => setConfirm(true)}>Удалить словарь</DangerButton>
      </Demo>

      <Demo
        title="Tooltip, ActionRow, Menu"
        description="Tooltip — короткая подсказка по hover/focus. ActionRow выравнивает действия. Menu уже показан в навигации."
        code={`<Tooltip label="Скопировать ссылку">
  <IconButton label="Скопировать"><Copy size={16} /></IconButton>
</Tooltip>

<ActionRow>
  <Button variant="ghost">Отмена</Button>
  <Button variant="primary">Сохранить</Button>
</ActionRow>`}
      >
        <Tooltip label="Скопировать ссылку">
          <IconButton label="Скопировать"><MoreHorizontal size={16} /></IconButton>
        </Tooltip>
        <Menu
          trigger={<IconButton label="Ещё"><MoreHorizontal size={17} /></IconButton>}
          items={[
            { label: 'Переименовать' },
            { label: 'Удалить', icon: <Trash2 size={15} />, danger: true },
          ]}
        />
        <span className={s.hint}><Info size={13} /> Наведите на иконку.</span>
        <div className={s.full}>
          <ActionRow>
            <Button variant="ghost">Отмена</Button>
            <Button variant="primary">Сохранить</Button>
          </ActionRow>
        </div>
      </Demo>

      <Dialog
        open={dialog}
        onClose={() => setDialog(false)}
        title="Новый словарь"
        description="Название и язык можно изменить позже."
        footer={
          <>
            <Button variant="ghost" onClick={() => setDialog(false)}>Отмена</Button>
            <Button variant="primary" onClick={() => { setDialog(false); toast({ title: 'Словарь создан', tone: 'success' }) }}>
              Создать
            </Button>
          </>
        }
      >
        <div className={s.col}>
          <Field label="Название" htmlFor="demo-dict">
            <Input id="demo-dict" placeholder="Например, «Немецкий: падежи»" />
          </Field>
          <Field label="Описание" optional htmlFor="demo-desc">
            <Input id="demo-desc" placeholder="О чём словарь" />
          </Field>
        </div>
      </Dialog>

      <Drawer
        open={drawer}
        onClose={() => setDrawer(false)}
        title="Настройки"
        description="Демонстрация боковой панели"
        footer={
          <>
            <Button variant="ghost" onClick={() => setDrawer(false)}>Закрыть</Button>
            <Button variant="primary" onClick={() => setDrawer(false)}>Сохранить</Button>
          </>
        }
      >
        <ListGroup>
          <ListRow
            leading={<Avatar name="Анна Ветрова" size={36} />}
            title="Анна Ветрова"
            subtitle="@anna"
            chevron
          />
          <ListRow
            title="Напоминания"
            subtitle="Одно письмо в день"
            trailing={<Switch checked={reminders} onChange={setReminders} />}
          />
        </ListGroup>
      </Drawer>

      <ConfirmDialog
        open={confirm}
        onClose={() => setConfirm(false)}
        onConfirm={() => {
          setConfirm(false)
          toast({ title: 'Удалено', description: 'Демо-словарь удалён.', tone: 'danger' })
        }}
        title="Удалить словарь?"
        description="Слова и история повторений удалятся безвозвратно."
        confirmLabel="Удалить"
      />
    </Section>
  )
}
