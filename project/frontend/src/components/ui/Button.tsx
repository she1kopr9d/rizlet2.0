/* eslint-disable react-refresh/only-export-components -- buttonClass — публичная утилита библиотеки */
import { forwardRef, type ButtonHTMLAttributes, type ReactNode } from 'react'
import { Loader } from './Feedback'
import { cn } from '../../lib/format'
import s from './ui.module.css'

export type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'accent' | 'danger' | 'link'
export type ButtonSize = 'sm' | 'md' | 'lg'

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant
  size?: ButtonSize
  iconLeft?: ReactNode
  iconRight?: ReactNode
  loading?: boolean
  block?: boolean
  pill?: boolean
}

export function buttonClass(opts: {
  variant?: ButtonVariant
  size?: ButtonSize
  block?: boolean
  pill?: boolean
  className?: string
} = {}) {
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

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(function Button(
  {
    variant = 'secondary',
    size = 'md',
    iconLeft,
    iconRight,
    loading,
    block,
    pill,
    className,
    children,
    disabled,
    type = 'button',
    ...rest
  },
  ref,
) {
  return (
    <button
      ref={ref}
      type={type}
      className={buttonClass({ variant, size, block, pill, className })}
      disabled={disabled || loading}
      data-loading={loading || undefined}
      {...rest}
    >
      {loading ? (
        <Loader size={size === 'lg' ? 18 : 15} className={s.btnSpinner} />
      ) : (
        iconLeft && <span className={s.btnIcon}>{iconLeft}</span>
      )}
      {children && <span className={s.btnLabel}>{children}</span>}
      {iconRight && !loading && <span className={s.btnIcon}>{iconRight}</span>}
    </button>
  )
})

export interface IconButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  label: string
  variant?: 'ghost' | 'outline' | 'solid'
  size?: 'sm' | 'md' | 'lg'
  active?: boolean
}

export const IconButton = forwardRef<HTMLButtonElement, IconButtonProps>(function IconButton(
  { label, variant = 'ghost', size = 'md', active, className, children, type = 'button', ...rest },
  ref,
) {
  return (
    <button
      ref={ref}
      type={type}
      aria-label={label}
      title={label}
      className={cn(
        s.iconBtn,
        variant === 'outline' && s.iconBtnOutline,
        variant === 'solid' && s.iconBtnSolid,
        size === 'sm' && s.iconBtnSm,
        size === 'lg' && s.iconBtnLg,
        active && s.iconBtnActive,
        className,
      )}
      {...rest}
    >
      {children}
    </button>
  )
})
