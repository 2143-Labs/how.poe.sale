import { useMemo, useState } from 'react'
import { tries } from '../app/format'
import type { Poe2Bridge } from '../wasm/pkg/solver.js'
import { type BlockDraft, draftsOf, type LineDraft, parse } from './drafts'
import { BOOTS, deleteFilter, freshId, readFilters, type SavedFilter, saveFilter } from './filters'
import { percentOf } from './format'
import type { Block, GoalRequest, GoalView, Kind, StatView, Strength } from './types'

const KINDS: Record<Kind, string> = {
  and: 'AND: every line',
  or: 'OR: any line',
  count: 'COUNT: at least this many lines',
  sum: 'SUM: value × weight adds up to at least',
}

/** A hybrid modifier's two lines, on one. */
function oneLine(text: string): string {
  return text.replaceAll('\n', ' and ')
}

function nextLine(stats: StatView[], lines: LineDraft[]): LineDraft {
  const named = new Set(lines.map((line) => line.stat))
  const stat = stats.find((s) => !named.has(s.stat)) ?? stats[0]
  return { stat: stat.stat, min: '', weight: '1' }
}

function BlockEditor({
  at,
  block,
  stats,
  onChange,
  onRemove,
}: {
  at: number
  block: BlockDraft
  stats: StatView[]
  onChange: (block: BlockDraft) => void
  onRemove: () => void
}) {
  const name = `block ${at + 1}`
  const setLine = (l: number, line: LineDraft) => onChange({ ...block, lines: block.lines.with(l, line) })
  return (
    <fieldset className="rule-block">
      <legend>{at === 0 ? 'Block 1' : `and block ${at + 1}`}</legend>
      <div className="rule-head">
        <select
          aria-label={`${name} type`}
          value={block.kind}
          onChange={(event) => onChange({ ...block, kind: event.target.value as Kind })}
        >
          {Object.entries(KINDS).map(([kind, label]) => (
            <option key={kind} value={kind}>
              {label}
            </option>
          ))}
        </select>
        {(block.kind === 'count' || block.kind === 'sum') && (
          <input
            type="number"
            step={block.kind === 'count' ? 1 : 'any'}
            aria-label={`${name} minimum`}
            value={block.min}
            onChange={(event) => onChange({ ...block, min: event.target.value })}
          />
        )}
        <button type="button" aria-label={`remove ${name}`} onClick={onRemove}>
          ×
        </button>
      </div>
      {block.lines.map((line, l) => (
        <div key={l} className="rule-line">
          <select
            aria-label={`${name} line ${l + 1} stat`}
            value={line.stat}
            onChange={(event) => setLine(l, { ...line, stat: event.target.value })}
          >
            {stats.map((s) => (
              <option key={s.stat} value={s.stat}>
                {s.stat} ({s.min} to {s.max})
              </option>
            ))}
          </select>
          {block.kind === 'sum' ? (
            <label>
              ×{' '}
              <input
                type="number"
                step="any"
                aria-label={`${name} line ${l + 1} weight`}
                value={line.weight}
                onChange={(event) => setLine(l, { ...line, weight: event.target.value })}
              />
            </label>
          ) : (
            <label>
              at least{' '}
              <input
                type="number"
                step="any"
                placeholder="any"
                aria-label={`${name} line ${l + 1} minimum`}
                value={line.min}
                onChange={(event) => setLine(l, { ...line, min: event.target.value })}
              />
            </label>
          )}
          <button
            type="button"
            aria-label={`remove ${name} line ${l + 1}`}
            disabled={block.lines.length === 1}
            onClick={() => onChange({ ...block, lines: block.lines.toSpliced(l, 1) })}
          >
            ×
          </button>
        </div>
      ))}
      <button type="button" onClick={() => onChange({ ...block, lines: [...block.lines, nextLine(stats, block.lines)] })}>
        Add a line
      </button>
    </fieldset>
  )
}

function Result({ view }: { view: GoalView }) {
  return (
    <>
      <h3>How often you get it</h3>
      <p>
        After the Orb of Transmutation, <strong>{percentOf(view.aliveAfterOne)}</strong> can still become a hit
        {view.hitAfterOne > 0 && <> ({percentOf(view.hitAfterOne)} already are)</>}.
      </p>
      <details className="roll">
        <summary>
          <span>
            After the Orb of Augmentation too, it is a hit
            <br />
            <span className="hint">
              {view.hit > 0 ? tries(view.hit) : 'cannot happen with these orbs and this item level'}
            </span>
          </span>
          <span className="num">{percentOf(view.hit)}</span>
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
            {view.rows.map((row) => (
              <tr key={`${row.prefix}|${row.suffix}`}>
                <td>{oneLine(row.prefix)}</td>
                <td>{oneLine(row.suffix)}</td>
                <td className="num">{percentOf(row.chance)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </details>
    </>
  )
}

/** The filter on screen: a saved one, or a new one while `id` is null. */
export interface OpenFilter {
  id: string | null
  name: string
  drafts: BlockDraft[]
}

export const NEW_FILTER: OpenFilter = { id: null, name: '', drafts: [] }

function messageOf(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason)
}

/** Picks, saves and deletes the filters kept in this browser. */
function FilterBar({
  storage,
  open,
  setOpen,
  blocks,
}: {
  storage: Storage | null
  open: OpenFilter
  setOpen: (open: OpenFilter) => void
  /** The blocks on screen, or what is still missing from them. */
  blocks: Block[] | string
}) {
  const [{ saved, error }, setState] = useState((): { saved: SavedFilter[]; error: string | null } => {
    try {
      return { saved: readFilters(storage), error: null }
    } catch (reason) {
      return { saved: [], error: messageOf(reason) }
    }
  })
  const current = saved.find((filter) => filter.id === open.id)
  const name = open.name.trim()
  const changed = current
    ? name !== current.name || JSON.stringify(blocks) !== JSON.stringify(current.blocks)
    : open.drafts.length > 0
  const ready = name !== '' && typeof blocks !== 'string' && blocks.length > 0

  const save = (id: string) => {
    if (typeof blocks === 'string') return
    try {
      setState({ saved: saveFilter(storage, { id, name, base: BOOTS, blocks }), error: null })
      setOpen({ ...open, id, name })
    } catch (reason) {
      setState({ saved, error: messageOf(reason) })
    }
  }
  const pick = (id: string) => {
    if (changed && !window.confirm('Your changes to this filter are not saved. Leave them behind?')) return
    const next = saved.find((filter) => filter.id === id)
    setState({ saved, error: null })
    setOpen(next ? { id, name: next.name, drafts: draftsOf(next.blocks) } : NEW_FILTER)
  }
  const forget = (id: string) => {
    try {
      setState({ saved: deleteFilter(storage, id), error: null })
      // The blocks stay on screen, so saving them again undoes the delete.
      setOpen({ ...open, id: null })
    } catch (reason) {
      setState({ saved, error: messageOf(reason) })
    }
  }

  return (
    <>
      <div className="rule-head">
        <select aria-label="saved filters" value={current?.id ?? ''} onChange={(event) => pick(event.target.value)}>
          <option value="">New filter</option>
          {saved.map((filter) => (
            <option key={filter.id} value={filter.id}>
              {filter.name}
            </option>
          ))}
        </select>
        <input
          type="text"
          aria-label="filter name"
          placeholder="Name this filter"
          value={open.name}
          onChange={(event) => setOpen({ ...open, name: event.target.value })}
        />
        <button type="button" disabled={!ready || !changed} onClick={() => save(current?.id ?? freshId())}>
          Save
        </button>
        {current && (
          <>
            <button type="button" disabled={!ready || !changed} onClick={() => save(freshId())}>
              Save as new
            </button>
            <button type="button" onClick={() => forget(current.id)}>
              Delete
            </button>
          </>
        )}
        {changed && <span className="hint">not saved</span>}
      </div>
      {error && <p className="error-inline">{error}</p>}
    </>
  )
}

/** The rules the finished boots have to pass, and how often the two orbs get there. */
export function BlocksPanel({
  bridge,
  storage,
  itemLevel,
  transmutation,
  augmentation,
  open,
  setOpen,
}: {
  bridge: Poe2Bridge
  storage: Storage | null
  itemLevel: number
  transmutation: Strength
  augmentation: Strength
  open: OpenFilter
  setOpen: (open: OpenFilter) => void
}) {
  const { drafts } = open
  const setDrafts = (next: BlockDraft[]) => setOpen({ ...open, drafts: next })
  const blocks = useMemo(() => parse(drafts), [drafts])
  const stats = useMemo(() => JSON.parse(bridge.boots_stats()) as StatView[], [bridge])
  const result = useMemo((): GoalView | string => {
    if (typeof blocks === 'string') return blocks
    const request: GoalRequest = { itemLevel, transmutation, augmentation, blocks }
    try {
      return JSON.parse(bridge.boots_goal(JSON.stringify(request))) as GoalView
    } catch (reason) {
      return messageOf(reason)
    }
  }, [bridge, itemLevel, transmutation, augmentation, blocks])
  return (
    <section className="panel">
      <div className="panel-header">
        <h2>What you want</h2>
        <span className="hint">every block has to pass</span>
      </div>
      <FilterBar storage={storage} open={open} setOpen={setOpen} blocks={blocks} />
      {drafts.length === 0 && <p className="hint">No blocks yet, so anything counts.</p>}
      {drafts.map((block, at) => (
        <BlockEditor
          key={at}
          at={at}
          block={block}
          stats={stats}
          onChange={(next) => setDrafts(drafts.with(at, next))}
          onRemove={() => setDrafts(drafts.toSpliced(at, 1))}
        />
      ))}
      <button
        type="button"
        onClick={() => setDrafts([...drafts, { kind: 'count', min: '1', lines: [nextLine(stats, [])] }])}
      >
        Add a block
      </button>
      {drafts.length > 0 &&
        (typeof result === 'string' ? <p className="error-inline">{result}</p> : <Result view={result} />)}
    </section>
  )
}
