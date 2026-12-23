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
