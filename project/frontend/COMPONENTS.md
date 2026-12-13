# Компоненты

Все импортируются из `src/components/ui`:

```tsx
import { Button, Field, Input } from './components/ui'
```

## Действия

| Компонент | Назначение | Ключевые пропсы |
| --- | --- | --- |
| `Button` | Основное и вторичное действие | `variant`, `size`, `loading`, `block`, `iconLeft`, `iconRight` |
| `IconButton` | Кнопка с одной иконкой | `label` (обязателен), `variant`, `size`, `active` |
| `buttonClass` | Классы кнопки для `<a>` | те же `variant`, `size` |
| `Kbd` | Подсказка клавиши | `children` |

## Поля

| Компонент | Назначение | Ключевые пропсы |
| --- | --- | --- |
| `Field` | Подпись, подсказка, ошибка, счётчик | `label`, `hint`, `error`, `optional`, `counter` |
| `Input` | Текстовое поле | `icon`, `suffix`, `invalid`, `inputSize` |
| `Textarea` | Многострочное поле | `invalid` |
| `PasswordInput` | Пароль с показать/скрыть | `visible`, `onToggle` |
| `SearchInput` | Поиск с очисткой и `⌘K` | `value`, `onChange`, `placeholder` |
| `Select` | Выпадающий список | `selectSize`, `invalid` |
| `OtpInput` | 6 ячеек, вставка из буфера | `value`, `onChange`, `length`, `invalid` |
| `FieldGroup` | Ритм группы полей | `children` |
| `InlineAction` | Маленькая кнопка в строке | `onClick` |

## Выбор

| Компонент | Назначение | Ключевые пропсы |
| --- | --- | --- |
| `Checkbox` | Множественный выбор | `checked`, `onChange`, `indeterminate`, `label` |
| `Radio` | Один из вариантов | `checked`, `onChange`, `name`, `label` |
| `Switch` | Мгновенная настройка | `checked`, `onChange`, `label`, `description` |
| `Segmented` | Фильтр внутри сущности | `options`, `value`, `onChange`, `size` |
| `Tabs` | Смена содержимого | `items`, `value`, `onChange` |

## Списки и навигация

| Компонент | Назначение | Ключевые пропсы |
| --- | --- | --- |
| `ListGroup` | Белый блок с заголовком и футером | `header`, `footer` |
| `ListRow` | Строка списка | `title`, `subtitle`, `meta`, `leading`, `trailing`, `chevron`, `inset`, `onClick` |
| `Menu` | Вторичные действия | `trigger`, `items`, `align` |
| `Pagination` | Страницы таблицы | `page`, `pages`, `total`, `perPage`, `onChange` |

## Данные

| Компонент | Назначение | Ключевые пропсы |
| --- | --- | --- |
| `Badge` | Статус | `tone`, `dot` |
| `Chip` | Фильтр или тег | `selected`, `onClick`, `onRemove`, `icon` |
| `Avatar` | Инициалы | `name`, `size`, `hue`, `subtitle` |
| `Stat` | Показатель | `label`, `value`, `delta`, `hint` |
| `ProgressBar` | Линейный прогресс | `value`, `max`, `tone`, `size` |
| `ProgressRing` | Кольцевой показатель | `value`, `size`, `stroke`, `tone` |
| `Sparkline` | Тренд | `data`, `width`, `height`, `tone` |
| `BarChart` | Столбцы | `data`, `height`, `onSelect`, `selectedIndex` |
| `Meter` | Распределение | `segments` |
| `Table` | Плотная таблица | `dense`, `sticky` |
| `Th` | Заголовок с сортировкой | `sortable`, `active`, `direction`, `onSort` |
| `Td` | Ячейка | `align`, `muted`, `colSpan` |
| `Tr` | Строка | `onClick`, `selected` |

## Обратная связь

| Компонент | Назначение | Ключевые пропсы |
| --- | --- | --- |
| `Alert` | Пояснение ситуации | `tone`, `title`, `action` |
| `EmptyState` | Пустое состояние | `title`, `description`, `action` |
| `Skeleton` | Загрузка формой | `width`, `height`, `radius`, `circle` |
| `Loader` | Короткое действие | `size` |
| `ToastProvider` / `useToast` | Подтверждение действия | `toast({ title, description, tone })` |

## Листы

| Компонент | Назначение | Ключевые пропсы |
| --- | --- | --- |
| `Dialog` | Решение или форма | `open`, `onClose`, `title`, `footer`, `width` |
| `Drawer` | Детали или фильтры | `open`, `onClose`, `title`, `footer`, `width` |
| `ConfirmDialog` | Необратимое действие | `open`, `onConfirm`, `title`, `description` |
| `Tooltip` | Короткая подсказка | `label` |
| `ActionRow` | Выравнивание действий | `children` |
| `DangerButton` | Опасное действие | `onClick`, `children` |

## Соглашения

- Все компоненты управляемые и не хранят серверное состояние.
- `className` пробрасывается там, где нужен внешний отступ или ширина.
- `ToastProvider` обязателен только для `useToast`.
- `Dialog`, `Drawer` и `ConfirmDialog` рендерятся в portal и сами управляют Esc/фоном.
- Тема — атрибут `data-theme` на `<html>`, без React-контекста.
