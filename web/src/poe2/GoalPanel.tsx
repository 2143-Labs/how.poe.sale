import { useMemo } from 'react'
import { tries } from '../app/format'
import type { Poe2Bridge } from '../wasm/pkg/solver.js'
import { percent } from './format'
import type { Goal, GoalView, Group, ModView, RollView, SideView, StepView, Want } from './types'

/** Every kind's options, whatever the item level, so lowering it never loses a choice. */
function catalogue(bridge: Poe2Bridge): RollView {
  return JSON.parse(bridge.transmute_boots(100)) as RollView
}

/** A hybrid modifier's two lines, on one. */
function oneLine(text: string): string {
  return text.replaceAll('\n', ' and ')
}

/** The kind's lowest accepted tier, in words. */
function floor(mod: ModView, minLevel: number): string {
  const at = mod.tiers.findIndex((tier) => tier.level === minLevel)
  if (at === 0) return oneLine(mod.tiers[0].text)
  if (at === mod.tiers.length - 1) return `any ${oneLine(mod.label)}`
  return `at least ${oneLine(mod.tiers[at].text)}`
}

function kindOf(side: SideView, want: Want): ModView {
  const mod = side.mods.find((m) => m.label === want.label)
  if (!mod) throw new Error(`${want.label} is not in the catalogue`)
  return mod
}

/** The best tier of the first kind the position does not name yet. */
function nextWant(side: SideView, groups: Group[]): Want {
  const named = new Set(groups.flat().map((want) => want.label))
  const mod = side.mods.find((m) => !named.has(m.label)) ?? side.mods[0]
  return { label: mod.label, minLevel: mod.tiers[0].level }
}

function Position({
  title,
  side,
  itemLevel,
  groups,
  onChange,
}: {
  title: string
  side: SideView
  itemLevel: number
  groups: Group[]
  onChange: (groups: Group[]) => void
}) {
  const setGroup = (at: number, group: Group) =>
    onChange(group.length ? groups.with(at, group) : groups.toSpliced(at, 1))
  return (
    <div>
      <h3>{title}</h3>
      {groups.length === 0 && <p className="hint">Takes anything.</p>}
      {groups.map((group, at) => (
        <fieldset key={at} className="goal-group">
          <legend>{at === 0 ? 'Group 1' : `or group ${at + 1}`}</legend>
          {group.map((want, w) => {
            const mod = kindOf(side, want)
            return (
              <div key={w} className="goal-want">
                <select
                  aria-label={`${title} group ${at + 1} modifier ${w + 1}`}
                  value={want.label}
                  onChange={(event) => {
                    const next = kindOf(side, { ...want, label: event.target.value })
                    setGroup(at, group.with(w, { label: next.label, minLevel: next.tiers[0].level }))
                  }}
                >
                  {side.mods.map((m) => (
                    <option key={m.label} value={m.label}>
                      {oneLine(m.label)}
                    </option>
                  ))}
                </select>
                <select
                  aria-label={`${title} group ${at + 1} modifier ${w + 1} lowest tier`}
                  value={want.minLevel}
                  onChange={(event) =>
                    setGroup(at, group.with(w, { ...want, minLevel: Number(event.target.value) }))
                  }
                >
                  {mod.tiers.map((tier) => (
                    <option key={tier.level} value={tier.level}>
                      {floor(mod, tier.level)}
                      {tier.level > itemLevel && ` (needs item level ${tier.level})`}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  aria-label={`remove ${title} group ${at + 1} modifier ${w + 1}`}
                  onClick={() => setGroup(at, group.toSpliced(w, 1))}
                >
                  ×
                </button>
              </div>
            )
          })}
          <button type="button" onClick={() => setGroup(at, [...group, nextWant(side, groups)])}>
            Add a modifier to this group
          </button>
        </fieldset>
      ))}
      <button type="button" onClick={() => onChange([...groups, [nextWant(side, groups)]])}>
        Add a {title.toLowerCase()} group
      </button>
    </div>
  )
}

function Step({
  title,
  step,
  unfilled,
  name,
}: {
  title: string
  step: StepView
  /** What to write for a position no group fills. */
  unfilled: string
  name: (side: 'prefix' | 'suffix', group: number) => string
}) {
  const p = Number(step.chance.percent) / 100
  const cell = (side: 'prefix' | 'suffix', group: number | null) => (group === null ? unfilled : name(side, group))
  return (
    <details className="roll">
      <summary>
        <span>
          {title}
          <br />
          <span className="hint">{p > 0 ? tries(p) : 'cannot happen at this item level'}</span>
        </span>
        <span className="num">{percent(step.chance)}</span>
      </summary>
      <table>
        <thead>
          <tr>
            <th>prefix</th>
            <th>suffix</th>
            <th className="num">chance</th>
          </tr>
        </thead>
        <tbody>
          {step.rows.map((row) => (
            <tr key={`${row.prefix} ${row.suffix}`}>
              <td className="roll-text">{cell('prefix', row.prefix)}</td>
              <td className="roll-text">{cell('suffix', row.suffix)}</td>
              <td className="num">{percent(row.chance)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </details>
  )
}

/** What the boots should hold, and how often one or two orbs get there. */
export function GoalPanel({
  bridge,
  itemLevel,
  goal,
  setGoal,
}: {
  bridge: Poe2Bridge
  itemLevel: number
  goal: Goal
  setGoal: (goal: Goal) => void
}) {
  const all = useMemo(() => catalogue(bridge), [bridge])
  const view = useMemo(
    () => JSON.parse(bridge.boots_goal(itemLevel, JSON.stringify(goal))) as GoalView,
    [bridge, itemLevel, goal],
  )
  const sides = { prefix: all.prefixes, suffix: all.suffixes }
  const name = (side: 'prefix' | 'suffix', group: number) =>
    goal[side][group].map((want) => floor(kindOf(sides[side], want), want.minLevel)).join('\nor ')
  return (
    <section className="panel">
      <div className="panel-header">
        <h2>What you want</h2>
        <span className="hint">each position takes any one of its groups</span>
      </div>
      <div className="roll-sides">
        <Position
          title="Prefix"
          side={all.prefixes}
          itemLevel={itemLevel}
          groups={goal.prefix}
          onChange={(prefix) => setGoal({ ...goal, prefix })}
        />
        <Position
          title="Suffix"
          side={all.suffixes}
          itemLevel={itemLevel}
          groups={goal.suffix}
          onChange={(suffix) => setGoal({ ...goal, suffix })}
        />
      </div>
      {goal.prefix.length + goal.suffix.length > 0 && (
        <>
          <h3>How often you get it</h3>
          <Step
            title="Orb of Transmutation: its one modifier is in one of your groups"
            step={view.transmutation}
            unfilled="empty"
            name={name}
          />
          <Step
            title="Then an Orb of Augmentation: both positions are as you want"
            step={view.augmentation}
            unfilled="anything"
            name={name}
          />
          <p className="hint">
            Open a total to see its combinations. A modifier that fits two groups counts in the first one.
          </p>
        </>
      )}
    </section>
  )
}
