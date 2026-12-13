# rizlet UI

Компонентная база в стиле Apple HIG и отдельный стенд для неё.
Не приложение: без API, роутера, авторизации и бизнес-логики. Только
интерфейсные примитивы, токены и примеры.

![Стенд компонентов](./screenshots/showcase-desktop.png)

## Запуск

```bash
npm install
npm run dev        # http://localhost:5180
npm run typecheck
npm run build
npm run preview    # http://localhost:5181
```

## Что внутри

```
src/
  components/ui/       UI-кит
    Button.tsx
    Field.tsx
    Controls.tsx
    List.tsx
    Overlay.tsx
    Table.tsx
    Feedback.tsx
    Charts.tsx
    ui.module.css
    index.ts           единая точка импорта

  styles/
    tokens.css         цвета, шрифты, радиусы, тени, движение
    base.css           reset, типографика, focus-visible

  lib/
    format.ts          cn, initials и форматтеры

  showcase/            стенд: не импортируется в приложение
    ShowcaseApp.tsx
    showcase.module.css
    components/        Demo, CodeBlock, PropTable, Section
    sections/          разделы стенда
    data/              демо-данные
```

`showcase` можно удалить целиком — на `components/ui` это не повлияет.

## Как забрать в свой проект

1. Скопируйте `src/components/ui`, `src/styles` и `src/lib/format.ts`,
   сохранив относительные пути (`components/ui` → `../../lib/format`).
2. Установите иконки и шрифт:

```bash
npm install lucide-react @fontsource-variable/inter
```

3. Подключите стили один раз в `main.tsx`:

```ts
import '@fontsource-variable/inter'
import './styles/tokens.css'
import './styles/base.css'
```

4. Если используете тосты, оберните приложение:

```tsx
import { ToastProvider } from './components/ui'

<ToastProvider>
  <App />
</ToastProvider>
```

5. Импортируйте компоненты из одной точки:

```tsx
import { Button, Field, Input, ListGroup, ListRow, Badge } from './components/ui'
```

## Темы

Светлая тема — значения по умолчанию в `:root`. Тёмная включается атрибутом:

```ts
document.documentElement.dataset.theme = 'dark' // или 'light'
```

В стенде переключатель сохраняет выбор в `localStorage` под ключом
`rizlet.ui.theme`. Тема не требует провайдера.

## Правила

- Один основной акцент — синий `#0071E3`. Успех и ошибка — только для состояний.
- Скругления: `12px` карточки и поля, `8px` мелкие элементы, `980px` капсулы.
- Тени почти незаметные. Глубина — за счёт линий и поверхностей.
- Иконки линейные, `lucide-react`, толщина 1,5 px, без цветных кружков.
- Все интерактивные элементы имеют hover, active, focus-visible и disabled.
- Компоненты управляемые: `checked`/`onChange`, `value`/`onChange`, `open`/`onClose`.
- Никаких сетевых запросов внутри UI-кита.

## Стенд

`/` открывает документацию (полный список — [COMPONENTS.md](./COMPONENTS.md)):

- быстрый старт и структура;
- основы: цвет, типографика, радиусы, иконки;
- действия, поля, выбор, навигация;
- данные, обратная связь, листы;
- паттерны сборки экранов;
- у каждого блока — описание, живой пример, таблица пропсов и код.

Стенд использует те же компоненты, что и библиотека. Это заодно проверка
состояний: открытые диалоги, загрузка, disabled, ошибки, пустые состояния.

## Зависимости

`react`, `react-dom`, `lucide-react`, `@fontsource-variable/inter`.
Стили — CSS Modules и CSS-переменные. Tailwind и UI-фреймворки не нужны.
