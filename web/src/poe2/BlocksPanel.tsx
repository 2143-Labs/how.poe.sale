import { useMemo } from 'react'
import { tries } from '../app/format'
import type { Poe2Bridge } from '../wasm/pkg/solver.js'
import { percentOf } from './format'
import type { Block, GoalRequest, GoalView, Kind, StatView, Strength } from './types'

/** A block as typed. Numbers stay text, so a half-typed "0." is not rewritten under the cursor. */
export interface BlockDraft {
  kind: Kind
  min: string
  lines: LineDraft[]
}

interface LineDraft {
  stat: string
  min: string
  weight: string
}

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

/** The blocks as the engine reads them, or what is still missing. */
function parse(drafts: BlockDraft[]): Block[] | string {
  const blocks: Block[] = []
  for (const [at, draft] of drafts.entries()) {
    const needsMin = draft.kind === 'count' || draft.kind === 'sum'
    const missing = (needsMin && draft.min === '') || (draft.kind === 'sum' && draft.lines.some((l) => l.weight === ''))
    if (missing) return `Block ${at + 1} needs a number.`
    blocks.push({
      kind: draft.kind,
      min: Number(draft.min),
      lines: draft.lines.map((line) => ({
        stat: line.stat,
        min: line.min === '' ? null : Number(line.min),
        weight: Number(line.weight),
      })),
    })
  }
  return blocks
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

/** The rules the finished boots have to pass, and how often the two orbs get there. */
export function BlocksPanel({
  bridge,
  itemLevel,
  transmutation,
  augmentation,
  drafts,
  setDrafts,
}: {
  bridge: Poe2Bridge
  itemLevel: number
  transmutation: Strength
  augmentation: Strength
  drafts: BlockDraft[]
  setDrafts: (drafts: BlockDraft[]) => void
}) {
  const stats = useMemo(() => JSON.parse(bridge.boots_stats()) as StatView[], [bridge])
  const result = useMemo((): GoalView | string => {
    const blocks = parse(drafts)
    if (typeof blocks === 'string') return blocks
    const request: GoalRequest = { itemLevel, transmutation, augmentation, blocks }
    try {
      return JSON.parse(bridge.boots_goal(JSON.stringify(request))) as GoalView
    } catch (reason) {
      return reason instanceof Error ? reason.message : String(reason)
    }
  }, [bridge, itemLevel, transmutation, augmentation, drafts])
  return (
    <section className="panel">
      <div className="panel-header">
        <h2>What you want</h2>
        <span className="hint">every block has to pass</span>
      </div>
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
