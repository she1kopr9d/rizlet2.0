import { cn } from '../../lib/format'
import s from './ui.module.css'

export function Sparkline({
    data,
    width = 132,
    height = 40,
    tone = 'accent',
    className,
}: {
    data: number[]
    width?: number
    height?: number
    tone?: 'accent' | 'success' | 'ink'
    className?: string
}) {
    if (!data.length) return null
    const max = Math.max(...data)
    const min = Math.min(...data)
    const span = max - min || 1
    const step = width / (data.length - 1 || 1)
    const pts = data.map((v, i) => [i * step, height - 3 - ((v - min) / span) * (height - 8)])
    const line = pts
        .map((p, i) => `${i === 0 ? 'M' : 'L'}${p[0].toFixed(1)},${p[1].toFixed(1)}`)
        .join(' ')
    const area = `${line} L${width},${height} L0,${height} Z`
    const color =
        tone === 'success' ? 'var(--success)' : tone === 'ink' ? 'var(--ink)' : 'var(--accent)'
    return (
        <svg
            width={width}
            height={height}
            viewBox={`0 0 ${width} ${height}`}
            className={cn(s.sparkline, className)}
            aria-hidden="true"
        >
            <path d={area} fill={color} fillOpacity="0.06" />
            <path
                d={line}
                fill="none"
                stroke={color}
                strokeWidth="1.5"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
            <circle cx={pts[pts.length - 1][0]} cy={pts[pts.length - 1][1]} r="2.2" fill={color} />
        </svg>
    )
}

export function BarChart({
    data,
    height = 104,
    onSelect,
    selectedIndex,
    className,
}: {
    data: { label: string; count: number; highlight?: boolean }[]
    height?: number
    onSelect?: (index: number) => void
    selectedIndex?: number
    className?: string
}) {
    const max = Math.max(...data.map((d) => d.count), 1)
    return (
        <div className={cn(s.barChart, className)} style={{ height }}>
            {data.map((d, i) => {
                const h = Math.max(3, (d.count / max) * (height - 26))
                return (
                    <button
                        key={`${d.label}-${i}`}
                        type="button"
                        className={cn(
                            s.barCol,
                            d.highlight && s.barColToday,
                            selectedIndex === i && s.barColSelected,
                        )}
                        onClick={() => onSelect?.(i)}
                        aria-label={`${d.label}: ${d.count}`}
                        title={`${d.label} — ${d.count}`}
                    >
                        <span className={s.barValue}>{d.count > 0 ? d.count : ''}</span>
                        <span className={s.bar} style={{ height: h }} />
                        <span className={s.barLabel}>{d.label}</span>
                    </button>
                )
            })}
        </div>
    )
}

export function Meter({
    segments,
    className,
}: {
    segments: { value: number; tone: 'success' | 'warning' | 'danger' | 'muted'; label?: string }[]
    className?: string
}) {
    const total = segments.reduce((a, s) => a + s.value, 0) || 1
    return (
        <div className={cn(s.meter, className)} role="img" aria-label="Распределение">
            {segments.map((seg, i) => (
                <span
                    key={i}
                    className={cn(s.meterSegment, s[`meter_${seg.tone}`])}
                    style={{ width: `${(seg.value / total) * 100}%` }}
                    title={seg.label}
                />
            ))}
        </div>
    )
}
