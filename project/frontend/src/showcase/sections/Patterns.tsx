import { useState } from 'react'
import { ArrowRight, Check, ChevronRight, Lock, RotateCcw } from 'lucide-react'
import {
  Badge,
  Button,
  ListGroup,
  ListRow,
  ProgressBar,
  Switch,
} from '../../components/ui'
import { Demo } from '../components/Demo'
import { Section } from '../components/Section'
import s from '../showcase.module.css'

export function Patterns() {
  const [reminders, setReminders] = useState(true)
  const [publicProfile, setPublicProfile] = useState(false)

  return (
    <Section
      id="patterns"
      num="09"
      title="Паттерны"
      lead="Не готовые экраны, а способы собрать их из кита. Три частых сценария: карточка слова, модуль с экзаменом, настройки."
    >
      <Demo title="Карточка слова" description="Крупное слово, транскрипция, перевод и два действия. Ничего лишнего.">
        <div className={s.patternGrid}>
          <div className={s.patternCard}>
            <div className={s.row} style={{ justifyContent: 'space-between' }}>
              <span className={s.patternLabel}>ПОВТОРЕНИЕ · READY</span>
              <Badge tone="neutral">SM-2</Badge>
            </div>
            <p style={{ fontSize: '2.5rem', fontWeight: 600, letterSpacing: '-0.04em' }}>wander</p>
            <p className={s.hint}>/ˈwɒndə/ · бродить, гулять без цели</p>
            <div className={s.patternActions}>
              <Button variant="primary" iconRight={<ArrowRight size={15} />}>Показать перевод</Button>
              <Button variant="ghost">Пропустить</Button>
            </div>
          </div>
          <div className={s.patternCard}>
            <p className={s.patternLabel}>СОСТОЯНИЕ</p>
            <div className={s.col} style={{ gap: 8 }}>
              <span className={s.row}><Check size={16} /> Слово знакомо</span>
              <span className={s.row}><RotateCcw size={16} /> Интервал 5 дней</span>
              <span className={s.row}><Lock size={16} /> Оценка от 0 до 5</span>
            </div>
            <p className={s.hint} style={{ marginTop: 12 }}>
              Оценка меняет следующий интервал. Пробел переворачивает карточку.
            </p>
          </div>
        </div>
      </Demo>

      <Demo title="Модуль и экзамен" description="Статус, прогресс, уроки и отдельная строка экзамена. Порог 80% — часть интерфейса, не мелкий текст.">
        <div className={s.patternCard} style={{ width: '100%', maxWidth: 620 }}>
          <div className={s.row} style={{ justifyContent: 'space-between', alignItems: 'flex-start' }}>
            <div>
              <p className={s.patternTitle}>Тихий английский · Модуль 1</p>
              <p className={s.patternText}>EN → RU · 26 смыслов</p>
            </div>
            <Badge tone="accent">В процессе</Badge>
          </div>
          <div className={s.row} style={{ marginTop: 14 }}>
            <div className={s.colGrow}><ProgressBar value={50} tone="accent" /></div>
            <span className={s.hint}>2 из 4</span>
          </div>
          <div style={{ marginTop: 14 }}>
            <ListGroup>
              <ListRow title="Первое знакомство" subtitle="10 заданий · 92%" trailing={<Check size={16} />} />
              <ListRow title="Слушаем и повторяем" subtitle="12 заданий" trailing={<ChevronRight size={15} />} />
              <ListRow title="Итоговый экзамен" subtitle="Порог 80% · 12 заданий" trailing={<Button variant="primary" size="sm">Начать</Button>} />
            </ListGroup>
          </div>
        </div>
      </Demo>

      <Demo title="Настройки" description="Группированный список: строки с switch, подписями и шевроном. Один блок — одна смысловая группа.">
        <div className={s.patternCard} style={{ width: '100%', maxWidth: 560 }}>
          <ListGroup header="Аккаунт" footer="Изменения применяются сразу.">
            <ListRow title="Напоминания" subtitle="Одно письмо в день" trailing={<Switch checked={reminders} onChange={setReminders} />} />
            <ListRow title="Публичный профиль" subtitle="Словари видны в каталоге" trailing={<Switch checked={publicProfile} onChange={setPublicProfile} />} />
            <ListRow title="Сменить пароль" subtitle="Последнее изменение — 4 месяца назад" chevron />
          </ListGroup>
        </div>
      </Demo>

      <Demo title="Принципы сборки" description="Короткий чек-лист, по которому стоит проверять новый экран.">
        <div className={s.patternGrid}>
          <div className={s.checkList}>
            <span><Check size={15} /> Одно главное действие на экран</span>
            <span><Check size={15} /> Списки вместо россыпи карточек</span>
            <span><Check size={15} /> Статус словом, а не только цветом</span>
            <span><Check size={15} /> Пустое состояние с подсказкой</span>
          </div>
          <div className={s.checkList}>
            <span><Check size={15} /> Заголовок 34 px, текст 15–17 px</span>
            <span><Check size={15} /> Радиус 12 / 8 / 980</span>
            <span><Check size={15} /> Иконки 1,5 px без цветных кружков</span>
            <span><Check size={15} /> Клавиатура и focus-visible</span>
          </div>
        </div>
      </Demo>
    </Section>
  )
}
