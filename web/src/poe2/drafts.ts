// The blocks while they are being edited.

import type { Block, Kind } from './types'

/** A block as typed. Numbers stay text, so a half-typed "0." is not rewritten under the cursor. */
export interface BlockDraft {
  kind: Kind
  min: string
  lines: LineDraft[]
}

export interface LineDraft {
  stat: string
  min: string
  weight: string
}

/** The blocks as the engine reads them, or what is still missing. */
export function parse(drafts: BlockDraft[]): Block[] | string {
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

/** Saved blocks, ready to edit. */
export function draftsOf(blocks: Block[]): BlockDraft[] {
  return blocks.map((block) => ({
    kind: block.kind,
    min: String(block.min),
    lines: block.lines.map((line) => ({
      stat: line.stat,
      min: line.min === null ? '' : String(line.min),
      weight: String(line.weight),
    })),
  }))
}
