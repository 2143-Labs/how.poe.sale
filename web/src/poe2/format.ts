import type { Mass } from '../app/types'

/** Two decimals, or two significant figures when that would round most of a small chance away. */
function show(value: number): string {
  return `${value > 0 && value < 0.1 ? value.toPrecision(2) : value.toFixed(2)}%`
}

export function percent(mass: Mass): string {
  return show(Number(mass.percent))
}

/** The same for a chance from 0 to 1. */
export function percentOf(p: number): string {
  return show(100 * p)
}
