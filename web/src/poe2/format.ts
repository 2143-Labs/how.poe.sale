import type { Mass } from '../app/types'

/** Two decimals, or two significant figures when that would round most of a small chance away. */
export function percent(mass: Mass): string {
  const value = Number(mass.percent)
  return `${value > 0 && value < 0.1 ? value.toPrecision(2) : value.toFixed(2)}%`
}
