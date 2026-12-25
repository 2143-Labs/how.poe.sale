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

/** The magic item wanted. A position takes any of its groups; one with none takes anything. */
export interface Goal {
  prefix: Group[]
  suffix: Group[]
}

export type Group = Want[]

/** One kind of modifier, at the tier that needs `minLevel` or a better one. */
export interface Want {
  label: string
  minLevel: number
}

export interface GoalView {
  /** After the Orb of Transmutation: its one modifier is in one of the groups. */
  transmutation: StepView
  /** After an Orb of Augmentation too: both positions are as wanted. */
  augmentation: StepView
}

export interface StepView {
  chance: Mass
  /** Likeliest first; they add up to `chance`. */
  rows: RowView[]
}

/** Each group by its place in the goal; null is a position no group fills. */
export interface RowView {
  prefix: number | null
  suffix: number | null
  chance: Mass
}
