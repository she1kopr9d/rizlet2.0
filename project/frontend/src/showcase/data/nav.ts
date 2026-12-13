export interface NavItem {
  id: string
  label: string
  hint: string
}

export const navGroups: { title: string; items: NavItem[] }[] = [
  {
    title: 'Начало',
    items: [
      { id: 'start', label: 'Быстрый старт', hint: 'импорт и структура' },
      { id: 'foundations', label: 'Основы', hint: 'цвет, шрифт, форма' },
    ],
  },
  {
    title: 'Компоненты',
    items: [
      { id: 'actions', label: 'Действия', hint: 'кнопки' },
      { id: 'forms', label: 'Поля и формы', hint: 'ввод' },
      { id: 'selection', label: 'Выбор', hint: 'чекбоксы, switch' },
      { id: 'navigation', label: 'Навигация', hint: 'сегменты, меню' },
      { id: 'data', label: 'Данные', hint: 'таблицы, графики' },
      { id: 'feedback', label: 'Обратная связь', hint: 'алерты, тосты' },
      { id: 'overlays', label: 'Листы', hint: 'диалоги, drawer' },
    ],
  },
  {
    title: 'Сборка',
    items: [{ id: 'patterns', label: 'Паттерны', hint: 'примеры экранов' }],
  },
]
