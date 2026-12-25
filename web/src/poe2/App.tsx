import { useMemo, useState } from 'react'
import type { Poe2Bridge } from '../wasm/pkg/solver.js'
import { BlocksPanel, NEW_FILTER } from './BlocksPanel'
import { percent } from './format'
import type { RollView, SideView, Strength } from './types'

function roll(bridge: Poe2Bridge, level: string, strength: Strength): { view: RollView } | { error: string } {
  // The engine takes a u32, so "82.5" would be cut to 82 instead of refused.
  if (!/^\d{1,3}$/.test(level)) return { error: 'Item level must be a whole number from 1 to 100.' }
  try {
    return { view: JSON.parse(bridge.transmute_boots(Number(level), strength)) as RollView }
  } catch (reason) {
    return { error: reason instanceof Error ? reason.message : String(reason) }
  }
}

function Side({ title, side }: { title: string; side: SideView }) {
  return (
    <section className="panel">
      <div className="panel-header">
        <h2>{title}</h2>
        <span className="hint">{percent(side.chance)} together</span>
      </div>
      {side.mods.map((mod) => (
        <details key={mod.label} className="roll">
          <summary>
            <span className="roll-text">{mod.label}</span>
            <span className="num">{percent(mod.chance)}</span>
          </summary>
          <table>
            <thead>
              <tr>
                <th>modifier</th>
                <th>name</th>
                <th className="num">needs item level</th>
                <th className="num">chance</th>
              </tr>
            </thead>
            <tbody>
              {mod.tiers.map((tier) => (
                <tr key={`${tier.name} ${tier.level}`}>
                  <td className="roll-text">{tier.text}</td>
                  <td>{tier.name}</td>
                  <td className="num">{tier.level}</td>
                  <td className="num">{percent(tier.chance)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </details>
      ))}
    </section>
  )
}

function OrbField({
  orb,
  strength,
  onChange,
}: {
  orb: string
  strength: Strength
  onChange: (strength: Strength) => void
}) {
  return (
    <label className="inline-field">
      {orb}
      <select value={strength} onChange={(event) => onChange(event.target.value as Strength)}>
        <option value="normal">Normal</option>
        <option value="greater">Greater (tiers from level 44)</option>
        <option value="perfect">Perfect (tiers from level 70)</option>
      </select>
    </label>
  )
}

export function App({ bridge, storage }: { bridge: Poe2Bridge; storage: Storage | null }) {
  const [level, setLevel] = useState('82')
  // Kept here, not in the panel: the panel goes away while the item level is being retyped.
  const [open, setOpen] = useState(NEW_FILTER)
  const [transmutation, setTransmutation] = useState<Strength>('normal')
  const [augmentation, setAugmentation] = useState<Strength>('normal')
  const result = useMemo(() => roll(bridge, level, transmutation), [bridge, level, transmutation])
  return (
    <div className="app">
      <header className="app-header">
        <h1>
          <a href="/">how.poe.sale</a>
        </h1>
        <span className="scope-title">Path of Exile 2</span>
      </header>
      <main>
        <section className="panel">
          <div className="panel-header">
            <h2>Energy shield boots</h2>
            <span className="hint">white, then one Orb of Transmutation and one Orb of Augmentation</span>
          </div>
          <div className="rule-fields">
            <label className="inline-field">
              Item level
              <input type="number" min={1} max={100} value={level} onChange={(event) => setLevel(event.target.value)} />
            </label>
            <OrbField orb="Orb of Transmutation" strength={transmutation} onChange={setTransmutation} />
            <OrbField orb="Orb of Augmentation" strength={augmentation} onChange={setAugmentation} />
          </div>
          {'error' in result ? (
            <p className="error-inline">{result.error}</p>
          ) : (
            <>
              <p>
                {result.view.outcomes} possible results from the Orb of Transmutation. Open a modifier to see its
                tiers.
              </p>
              <p className="assumptions">
                These chances are estimates. What can roll comes from the {result.view.source.patch} game files. How
                often it rolls comes from <a href={result.view.source.weightsUrl}>poe2db</a> (read{' '}
                {result.view.source.weightsFetched}, CC BY-NC-SA 3.0), where players worked the weights out before
                1.0. Every number inside a tier is assumed equally likely. A modifier with no tier high enough for a
                Greater or Perfect orb still rolls, at its best tier. The page also assumes prefixes and suffixes share
                one pool, which nobody has confirmed; the chance after both orbs only depends on that when the two orbs
                differ in strength.
              </p>
            </>
          )}
        </section>
        {'view' in result && (
          <>
            <BlocksPanel
              bridge={bridge}
              storage={storage}
              itemLevel={result.view.itemLevel}
              transmutation={transmutation}
              augmentation={augmentation}
              open={open}
              setOpen={setOpen}
            />
            <div className="roll-sides">
              <Side title="Prefixes" side={result.view.prefixes} />
              <Side title="Suffixes" side={result.view.suffixes} />
            </div>
          </>
        )}
      </main>
    </div>
  )
}
