/// <reference types="node" />
import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import type { RollView } from '../poe2/types'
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
    const view = JSON.parse((await engine()).transmute_boots(82)) as RollView
    expect(view.outcomes).toBe(125)
    expect(view.prefixes.chance.exact).toBe('880/2191')
  })

  it('refuses an item level the game does not have', async () => {
    const bridge = await engine()
    let message: string | null = null
    try {
      bridge.transmute_boots(0)
    } catch (reason) {
      message = String(reason)
    }
    expect(message).toContain('from 1 to 100')
  })
})
