import type { ButtonSize, ButtonVariant } from './Button'
import { cn } from '../../lib/format'
import s from './ui.module.css'

export function buttonClass(
    opts: {
        variant?: ButtonVariant
        size?: ButtonSize
        block?: boolean
        pill?: boolean
        className?: string
    } = {},
) {
    const { variant = 'secondary', size = 'md', block, pill, className } = opts
    return cn(
        s.btn,
        s[`btn_${variant}`],
        size !== 'md' && s[`btn_${size}`],
        block && s.btnBlock,
        pill && s.btnPill,
        className,
    )
}
