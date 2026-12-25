/// <reference types="node" />
import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import type { GoalRequest, GoalView, RollView } from '../poe2/types'
import init, { Poe2Bridge } from '../wasm/pkg/solver.js'

let loaded: Promise<unknown> | null = null

/** The engine over the wasm `npm run stage` put in `src/wasm/pkg`. */
async function engine(): Promise<Poe2Bridge> {
  loaded ??= init({ module_or_path: readFileSync(new URL('../wasm/pkg/solver_bg.wasm', import.meta.url)) })
  await loaded
  return new Poe2Bridge()
}

describe('the Path of Exile 2 engine in the browser', () => {
  it('lists what one Orb of Transmutation can add', async () => {
    const view = JSON.parse((await engine()).transmute_boots(82, 'normal')) as RollView
    expect(view.outcomes).toBe(125)
    expect(view.prefixes.chance.exact).toBe('880/2191')
  })

  it('says how often two orbs pass every block', async () => {
    const line = (stat: string, min: number | null) => ({ stat, min, weight: 1 })
    const request: GoalRequest = {
      itemLevel: 82,
      transmutation: 'normal',
      augmentation: 'normal',
      blocks: [
        {
          kind: 'count',
          min: 1,
          lines: [line('+# to maximum Life', null), line('#% increased Movement Speed', null)],
        },
        {
          kind: 'count',
          min: 1,
          lines: ['Fire', 'Cold', 'Lightning', 'Chaos'].map((kind) => line(`+#% to ${kind} Resistance`, 35)),
        },
      ],
    }
    const view = JSON.parse((await engine()).boots_goal(JSON.stringify(request))) as GoalView
    expect(view.hit).toBeCloseTo(15 / 437, 12)
    expect(view.rows).toHaveLength(6)
  })

  it('refuses a Perfect orb on an item below its minimum level', async () => {
    const bridge = await engine()
    let message: string | null = null
    try {
      bridge.transmute_boots(69, 'perfect')
    } catch (reason) {
      message = String(reason)
    }
    expect(message).toContain('at least 70')
  })

  it('refuses an item level the game does not have', async () => {
    const bridge = await engine()
    let message: string | null = null
    try {
      bridge.transmute_boots(0, 'normal')
    } catch (reason) {
      message = String(reason)
    }
    expect(message).toContain('from 1 to 100')
  })
})
