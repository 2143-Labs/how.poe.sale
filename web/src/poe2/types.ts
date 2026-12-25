// The JSON `Poe2Bridge` answers with, mirroring the views in `crates/poe2/src/lib.rs`.

import type { Mass } from '../app/types'

/** Everything one orb can do to one item. */
export interface RollView {
  itemLevel: number
  outcomes: number
  prefixes: SideView
  suffixes: SideView
  source: SourceView
}

export interface SideView {
  chance: Mass
  /** Likeliest first. */
  mods: ModView[]
}

/** One kind of modifier, whatever its tier. */
export interface ModView {
  label: string
  chance: Mass
  /** Best first. */
  tiers: TierView[]
}

export interface TierView {
  text: string
  name: string
  level: number
  chance: Mass
}

export interface SourceView {
  patch: string
  weightsUrl: string
  weightsFetched: string
}

/** Which version of an orb is used. */
export type Strength = 'normal' | 'greater' | 'perfect'

/** Every line, any line, at least `min` lines, or values times weights adding up to `min`. */
export type Kind = 'and' | 'or' | 'count' | 'sum'

/** A craft and the item it should make: every block has to pass. */
export interface GoalRequest {
  itemLevel: number
  transmutation: Strength
  augmentation: Strength
  blocks: Block[]
}

export interface Block {
  kind: Kind
  /** Only `count` and `sum` read it. */
  min: number
  lines: Line[]
}

export interface Line {
  /** The stat's text, with `#` for the number. */
  stat: string
  /** The lowest value that passes; null takes any. `sum` ignores it. */
  min: number | null
  /** What one point of the stat is worth. Only `sum` reads it. */
  weight: number
}

export interface GoalView {
  /** After the Orb of Transmutation alone, the item already passes. */
  hitAfterOne: number
  /** After the Orb of Transmutation, the Orb of Augmentation can still make it pass. */
  aliveAfterOne: number
  /** After both orbs, the item passes. */
  hit: number
  /** `hit` by the two kinds of modifier on the item, likeliest first. */
  rows: RowView[]
}

export interface RowView {
  prefix: string
  suffix: string
  chance: number
}

/** A stat a block can name, and the lowest and highest value one modifier gives it. */
export interface StatView {
  stat: string
  min: number
  max: number
}
