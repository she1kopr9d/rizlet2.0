import { Bell, BookOpen, Check, ChevronRight, Moon, Search, Settings2, Sun } from 'lucide-react'
import { Badge } from '../../components/ui'
import { Section } from '../components/Section'
import s from '../showcase.module.css'

const colors = [
  { name: 'Фон', token: '--bg', value: '#F5F5F7' },
  { name: 'Поверхность', token: '--surface', value: '#FFFFFF' },
  { name: 'Текст', token: '--ink', value: '#1D1D1F' },
  { name: 'Вторичный', token: '--ink-2', value: '#6E6E73' },
  { name: 'Разделитель', token: '--line', value: '#D2D2D7' },
  { name: 'Акцент', token: '--accent', value: '#0071E3' },
  { name: 'Успех', token: '--success', value: '#34C759' },
  { name: 'Ошибка', token: '--danger', value: '#FF3B30' },
  { name: 'Заливка', token: '--fill', value: '#E8E8ED' },
  { name: 'Ссылка', token: '--link', value: '#0071E3' },
  { name: 'Внимание', token: '--warning', value: '#FF9500' },
]

export function Foundations() {
  return (
    <Section
      id="foundations"
      num="01"
      title="Основы"
      lead="Системная типографика, один акцент и спокойные поверхности. Всё построено на CSS-переменных из tokens.css."
    >
      <div className={s.colorsGrid}>
        {colors.map((c) => (
          <div key={c.name} className={s.swatch}>
            <div className={s.swatchColor} style={{ background: `var(${c.token})` }} />
            <div className={s.swatchBody}>
              <p className={s.swatchName}>{c.name}</p>
              <p className={s.swatchValue}>{c.token}</p>
            </div>
          </div>
        ))}
      </div>

      <div className={s.typeSpecimen}>
        <div className={s.typeRow}>
          <span className={s.typeMeta}>SF Pro · 34 / 700</span>
          <span className={`${s.typeSample} ${s.typeDisplay}`}>Заголовок экрана</span>
        </div>
        <div className={s.typeRow}>
          <span className={s.typeMeta}>SF Pro · 20 / 700</span>
          <span className={`${s.typeSample} ${s.typeTitle}`}>Заголовок блока</span>
        </div>
        <div className={s.typeRow}>
          <span className={s.typeMeta}>SF Pro · 17 / 400</span>
          <span className={`${s.typeSample} ${s.typeBody}`}>
            Модуль считается завершённым только после экзамена с результатом 80% и выше.
          </span>
        </div>
        <div className={s.typeRow}>
          <span className={s.typeMeta}>SF Pro · 13 / 400</span>
          <span className={`${s.typeSample} ${s.typeSmall}`}>
            Вторичный текст: даты, подписи, пояснения к полям.
          </span>
        </div>
        <div className={s.typeRow}>
          <span className={s.typeMeta}>SF Mono · 12 / 400</span>
          <span className={`${s.typeSample} ${s.typeCode}`}>EN → RU · EF 2.50 · 17.12.2026</span>
        </div>
      </div>

      <div className={s.shapeGrid}>
        <div className={s.shapeCard}>
          <div className={s.shapeSample} style={{ borderRadius: 8 }}>8</div>
          <p className={s.shapeName}>Малый радиус</p>
          <p className={s.shapeHint}>Иконки, бейджи, мелкие кнопки</p>
        </div>
        <div className={s.shapeCard}>
          <div className={s.shapeSample} style={{ borderRadius: 12 }}>12</div>
          <p className={s.shapeName}>Карточка</p>
          <p className={s.shapeHint}>Поля, списки, диалоги</p>
        </div>
        <div className={s.shapeCard}>
          <div className={s.shapeSample} style={{ borderRadius: 20 }}>20</div>
          <p className={s.shapeName}>Лист</p>
          <p className={s.shapeHint}>Мобильные sheet и крупные поверхности</p>
        </div>
        <div className={s.shapeCard}>
          <div className={s.shapeSample} style={{ borderRadius: 980, width: 84, margin: '0 auto' }}>980</div>
          <p className={s.shapeName}>Капсула</p>
          <p className={s.shapeHint}>Основные и вторичные кнопки</p>
        </div>
      </div>

      <div className={s.iconRow}>
        <div className={s.iconItem}><Search size={20} /><span>search</span></div>
        <div className={s.iconItem}><BookOpen size={20} /><span>book</span></div>
        <div className={s.iconItem}><Bell size={20} /><span>bell</span></div>
        <div className={s.iconItem}><Settings2 size={20} /><span>settings</span></div>
        <div className={s.iconItem}><Moon size={20} /><span>moon</span></div>
        <div className={s.iconItem}><ChevronRight size={20} /><span>chevron</span></div>
        <div className={s.iconItem}><Check size={20} /><span>check</span></div>
        <div className={s.iconItem}><Sun size={20} /><span>sun</span></div>
        <div className={s.row}>
          <Badge tone="accent" dot>Accent</Badge>
          <Badge tone="neutral" dot>Neutral</Badge>
        </div>
      </div>
    </Section>
  )
}
