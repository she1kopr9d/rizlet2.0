import { useState } from 'react'
import { Inbox, Plus } from 'lucide-react'
import {
  Alert,
  Button,
  EmptyState,
  Loader,
  Skeleton,
  useToast,
} from '../../components/ui'
import { Demo } from '../components/Demo'
import { Section } from '../components/Section'
import s from '../showcase.module.css'

export function Feedback() {
  const { toast } = useToast()
  const [empty, setEmpty] = useState(true)

  return (
    <Section
      id="feedback"
      num="07"
      title="Обратная связь"
      lead="Плашка объясняет ситуацию, тост подтверждает действие, скелетон сохраняет форму контента. Всё спокойно и без конфетти."
    >
      <Demo
        title="Alert"
        description="Четыре тона. info — нейтральная информация, success — результат, warning — риск, danger — ошибка с role=alert."
        code={`<Alert tone="info" title="Модуль собран" action={<Button size="sm">Открыть</Button>}>
  Внутри 3 урока и экзамен.
</Alert>`}
        stack
      >
        <Alert tone="info" title="Модуль собран" action={<Button variant="secondary" size="sm">Открыть</Button>}>
          Внутри 3 урока и один экзамен с порогом 80%.
        </Alert>
        <Alert tone="success" title="Экзамен сдан">
          Модуль завершён, слова перешли в повторение.
        </Alert>
        <Alert tone="warning" title="Осталась одна попытка">
          После третьего пропуска серия обнулится.
        </Alert>
        <Alert tone="danger" title="Модуль сброшен">
          Результат ниже 80%. Уроки придётся пройти заново.
        </Alert>
      </Demo>

      <Demo
        title="EmptyState"
        description="Коротко объясняет, почему пусто, и даёт следующий шаг. Не используйте пустой экран без действия."
        code={`<EmptyState
  icon={<Inbox size={20} />}
  title="Пока нет словарей"
  description="Создайте первый или добавьте чужой из каталога."
  action={<Button variant="primary">Создать словарь</Button>}
/>`}
      >
        <div className={s.full}>
          {empty ? (
            <EmptyState
              icon={<Inbox size={20} />}
              title="Пока нет словарей"
              description="Создайте первый или добавьте чужой из каталога."
              action={<Button variant="primary" size="sm" iconLeft={<Plus size={14} />} onClick={() => setEmpty(false)}>Создать словарь</Button>}
            />
          ) : (
            <EmptyState
              title="Словарь создан"
              description="Теперь добавьте слова и смыслы."
              action={<Button variant="secondary" size="sm" onClick={() => setEmpty(true)}>Вернуть пустое состояние</Button>}
            />
          )}
        </div>
      </Demo>

      <Demo
        title="Skeleton и Loader"
        description="Скелетон повторяет форму контента и пульсирует. Loader — только для коротких действий, а не для целой страницы."
        code={`<Skeleton height={18} width="60%" />
<Skeleton height={14} />
<Loader size={18} />`}
        stack
      >
        <div className={s.colGrow}>
          <Skeleton width="42%" height={18} />
          <Skeleton height={13} />
          <Skeleton height={13} width="82%" />
          <Skeleton height={13} width="64%" />
        </div>
        <div className={s.col}>
          <Skeleton width={44} height={44} circle />
          <Loader size={18} />
        </div>
      </Demo>

      <Demo
        title="Toast"
        description="Тост подтверждает результат действия и исчезает сам. Не используйте для ошибок, которые требуют решения."
        code={`const { toast } = useToast()

toast({
  title: 'Словарь создан',
  description: 'Добавьте слова и смыслы.',
  tone: 'success',
})`}
      >
        <Button variant="secondary" onClick={() => toast({ title: 'Словарь создан', description: 'Добавьте слова и смыслы.', tone: 'success' })}>
          Успех
        </Button>
        <Button variant="secondary" onClick={() => toast({ title: 'Код отправлен', description: 'Проверьте почту.', tone: 'info' })}>
          Информация
        </Button>
        <Button variant="secondary" onClick={() => toast({ title: 'Осталась одна попытка', tone: 'warning' })}>
          Внимание
        </Button>
        <Button variant="secondary" onClick={() => toast({ title: 'Не удалось сохранить', description: 'Проверьте соединение.', tone: 'danger' })}>
          Ошибка
        </Button>
      </Demo>
    </Section>
  )
}
