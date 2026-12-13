import { useEffect, useState } from 'react'
import {
  ArrowRight,
  Check,
  Copy,
  Layers,
  Menu as MenuIcon,
  Moon,
  Package,
  Sun,
} from 'lucide-react'
import { Badge, Button, Drawer, Kbd, useToast } from '../components/ui'
import { cn } from '../lib/format'
import { CodeBlock } from './components/CodeBlock'
import { navGroups } from './data/nav'
import { Actions } from './sections/Actions'
import { Data } from './sections/Data'
import { Feedback } from './sections/Feedback'
import { Forms } from './sections/Forms'
import { Foundations } from './sections/Foundations'
import { Navigation } from './sections/Navigation'
import { Overlays } from './sections/Overlays'
import { Patterns } from './sections/Patterns'
import { Selection } from './sections/Selection'
import s from './showcase.module.css'

type Theme = 'light' | 'dark'

const importCode = `import {
  Button,
  Field,
  Input,
  ListGroup,
  ListRow,
  Badge,
} from './components/ui'`

const folderTree = `src/
  components/
    ui/              ← весь кит
      Button.tsx
      Field.tsx
      Controls.tsx
      List.tsx
      Overlay.tsx
      Table.tsx
      Feedback.tsx
      Charts.tsx
      index.ts       ← импорт из одной точки
      ui.module.css
  styles/
    tokens.css       ← цвета, шрифты, радиусы
    base.css         ← reset и типографика
  showcase/          ← этот стенд, в приложение не импортировать
  lib/format.ts      ← cn, initials и форматтеры`

function useTheme() {
  const [theme, setTheme] = useState<Theme>(() => {
    try {
      const stored = localStorage.getItem('rizlet.ui.theme')
      if (stored === 'light' || stored === 'dark') return stored
    } catch {
      /* storage может быть недоступен */
    }
    return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
  })

  useEffect(() => {
    document.documentElement.dataset.theme = theme
    try {
      localStorage.setItem('rizlet.ui.theme', theme)
    } catch {
      /* no-op */
    }
  }, [theme])

  return { theme, setTheme }
}

function useActiveSection() {
  const [active, setActive] = useState('start')

  useEffect(() => {
    const sections = Array.from(document.querySelectorAll<HTMLElement>('[data-section]'))
    if (!sections.length) return

    const update = () => {
      let current = 'start'
      for (const section of sections) {
        if (section.getBoundingClientRect().top <= 120) {
          current = section.dataset.section ?? 'start'
        }
      }
      setActive(current)
    }

    update()
    window.addEventListener('scroll', update, { passive: true })
    window.addEventListener('resize', update)
    return () => {
      window.removeEventListener('scroll', update)
      window.removeEventListener('resize', update)
    }
  }, [])

  return active
}

function Brand() {
  return (
    <div className={s.brand}>
      <span className={s.brandMark}>r</span>
      <span className={s.brandName}>rizlet ui</span>
      <span className={s.brandVersion}>v1.0</span>
    </div>
  )
}

function NavList({ active, onNavigate }: { active: string; onNavigate?: () => void }) {
  return (
    <nav aria-label="Разделы UI-кита">
      {navGroups.map((group) => (
        <div className={s.navGroup} key={group.title}>
          <p className={s.navLabel}>{group.title}</p>
          {group.items.map((item) => (
            <a
              key={item.id}
              href={`#${item.id}`}
              className={cn(s.navLink, active === item.id && s.navLinkActive)}
              onClick={onNavigate}
            >
              <span>{item.label}</span>
              <span className={s.navHint}>{item.hint}</span>
            </a>
          ))}
        </div>
      ))}
    </nav>
  )
}

export function ShowcaseApp() {
  const { theme, setTheme } = useTheme()
  const active = useActiveSection()
  const [navOpen, setNavOpen] = useState(false)
  const { toast } = useToast()

  const copyImport = async () => {
    try {
      await navigator.clipboard.writeText(importCode)
      toast({ title: 'Импорт скопирован', description: 'Вставьте его в свой экран.', tone: 'success' })
    } catch {
      toast({ title: 'Не удалось скопировать', description: 'Выделите код в блоке ниже.', tone: 'danger' })
    }
  }

  return (
    <div className={s.shell}>
      <aside className={s.sidebar}>
        <Brand />
        <NavList active={active} />
        <div className={s.sidebarFoot}>
          <p className={s.sidebarNote}>
            Только UI. Без API, роутера и бизнес-логики. Компоненты можно копировать по одному.
          </p>
          <div className={s.sidebarActions}>
            <button type="button" className={s.sidebarAction} onClick={() => setTheme(theme === 'dark' ? 'light' : 'dark')}>
              {theme === 'dark' ? <Sun size={15} /> : <Moon size={15} />}
              {theme === 'dark' ? 'Светлая тема' : 'Тёмная тема'}
            </button>
            <a className={s.sidebarAction} href="#start">
              <Package size={15} /> Структура проекта
            </a>
          </div>
        </div>
      </aside>

      <div className={s.main}>
        <header className={s.topbar}>
          <button type="button" className={cn(s.mobileMenu)} onClick={() => setNavOpen(true)} aria-label="Открыть разделы">
            <MenuIcon size={18} />
          </button>
          <p className={s.topbarBreadcrumb}>
            UI-кит <span aria-hidden="true">/</span> <strong>{navGroups.flatMap((g) => g.items).find((i) => i.id === active)?.label ?? 'Быстрый старт'}</strong>
          </p>
          <div className={s.topbarActions}>
            <Badge tone="neutral">Apple HIG</Badge>
            <Button
              variant="ghost"
              size="sm"
              iconLeft={theme === 'dark' ? <Sun size={15} /> : <Moon size={15} />}
              onClick={() => setTheme(theme === 'dark' ? 'light' : 'dark')}
            >
              {theme === 'dark' ? 'Светлая' : 'Тёмная'}
            </Button>
          </div>
        </header>

        <main className={s.content}>
          <section className={s.hero} id="start" data-section="start">
            <p className={s.heroKicker}>Компонентная база · Apple HIG</p>
            <h1 className={s.heroTitle}>Интерфейс, который не мешает учиться.</h1>
            <p className={s.heroLead}>
              Готовые компоненты rizlet: кнопки, поля, списки, листы и состояния. Всё на CSS-переменных,
              без API и без привязки к бизнес-логике. Забирайте по одному или целиком.
            </p>
            <div className={s.heroMeta}>
              <Badge tone="accent" dot>React 19</Badge>
              <Badge tone="neutral">TypeScript</Badge>
              <Badge tone="neutral">CSS Modules</Badge>
              <Badge tone="success" dot>Без API</Badge>
              <Badge tone="neutral">30+ компонентов</Badge>
            </div>
            <div className={s.heroActions}>
              <Button variant="primary" iconRight={<ArrowRight size={16} />} onClick={() => document.getElementById('actions')?.scrollIntoView({ behavior: window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' })}>
                Смотреть компоненты
              </Button>
              <Button variant="secondary" iconLeft={<Copy size={15} />} onClick={() => void copyImport()}>
                Скопировать импорт
              </Button>
            </div>
          </section>

          <div className={s.startGrid}>
            <div className={s.startCard}>
              <h2 className={s.startTitle}>Одна точка входа</h2>
              <p className={s.startText}>
                Все компоненты экспортируются из <code>components/ui/index.ts</code>. Стили подключаются один раз.
              </p>
              <CodeBlock code={importCode} label="Импорт" />
            </div>
            <div className={s.startCard}>
              <h2 className={s.startTitle}>Структура</h2>
              <p className={s.startText}>Стенд отдельно от библиотеки: showcase можно удалить, компоненты останутся.</p>
              <pre className={s.folderTree}>{folderTree}</pre>
            </div>
          </div>

          <Foundations />
          <Actions />
          <Forms />
          <Selection />
          <Navigation />
          <Data />
          <Feedback />
          <Overlays />
          <Patterns />

          <footer className={s.sidebarNote} style={{ marginTop: 56, paddingTop: 20, borderTop: '1px solid var(--line)' }}>
            <Layers size={14} style={{ display: 'inline', marginRight: 6, verticalAlign: '-2px' }} />
            rizlet UI · Apple HIG · {new Date().getFullYear()} · <Check size={13} style={{ display: 'inline', color: 'var(--success)' }} /> без API
            <span style={{ marginLeft: 8 }}><Kbd>⌘ K</Kbd> поиск в вашем приложении добавляется отдельно</span>
          </footer>
        </main>
      </div>

      <Drawer open={navOpen} onClose={() => setNavOpen(false)} title="Разделы" width={320}>
        <div className={s.mobileNav}>
          <NavList active={active} onNavigate={() => setNavOpen(false)} />
        </div>
      </Drawer>
    </div>
  )
}
