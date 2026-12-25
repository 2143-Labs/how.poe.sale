// The filters the user saved, kept in this browser only.

import type { Block, Kind, Line } from './types'

/**
 * What an item has to have, under a name. It holds no item level and no orbs: those belong to
 * whatever makes the item, so a craft can name a filter by its id and bring its own.
 */
export interface SavedFilter {
  id: string
  name: string
  /** The pool its stats come from. */
  base: string
  /** As the engine reads them. */
  blocks: Block[]
}

export const STORAGE_KEY = 'how.poe.sale:poe2:filters'

/** Energy shield boots, the only base so far. */
export const BOOTS = 'boots_int'

const KINDS: Kind[] = ['and', 'or', 'count', 'sum']

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function isLine(value: unknown): value is Line {
  return (
    isRecord(value) &&
    typeof value.stat === 'string' &&
    (value.min === null || typeof value.min === 'number') &&
    typeof value.weight === 'number'
  )
}

function isBlock(value: unknown): value is Block {
  return (
    isRecord(value) &&
    KINDS.some((kind) => kind === value.kind) &&
    typeof value.min === 'number' &&
    Array.isArray(value.lines) &&
    value.lines.length > 0 &&
    value.lines.every(isLine)
  )
}

function isFilter(value: unknown): value is SavedFilter {
  return (
    isRecord(value) &&
    typeof value.id === 'string' &&
    typeof value.name === 'string' &&
    typeof value.base === 'string' &&
    Array.isArray(value.blocks) &&
    value.blocks.every(isBlock)
  )
}

/** Every saved filter. Throws on a value it cannot read, so that nothing writes over it. */
export function readFilters(storage: Storage | null): SavedFilter[] {
  if (!storage) return []
  let stored: unknown
  try {
    const text = storage.getItem(STORAGE_KEY)
    if (text === null) return []
    stored = JSON.parse(text)
  } catch {
    stored = null
  }
  if (isRecord(stored) && stored.version === 1 && Array.isArray(stored.filters) && stored.filters.every(isFilter)) {
    return stored.filters
  }
  throw new Error('Your saved filters could not be read. They were left as they are, so nothing new can be saved.')
}

function write(storage: Storage | null, filters: SavedFilter[]): SavedFilter[] {
  try {
    if (!storage) throw new Error('no storage')
    storage.setItem(STORAGE_KEY, JSON.stringify({ version: 1, filters }))
  } catch {
    throw new Error('This browser did not let the page save your filters.')
  }
  return filters
}

/**
 * Adds a filter, or replaces the one with its id, and returns the new list. The list is read again
 * first, so a filter saved in another tab is kept.
 */
export function saveFilter(storage: Storage | null, filter: SavedFilter): SavedFilter[] {
  const filters = readFilters(storage)
  if (filters.some((other) => other.name === filter.name && other.id !== filter.id)) {
    throw new Error(`You already have a filter called "${filter.name}". Give this one another name.`)
  }
  const at = filters.findIndex((other) => other.id === filter.id)
  return write(storage, at < 0 ? [...filters, filter] : filters.with(at, filter))
}

export function deleteFilter(storage: Storage | null, id: string): SavedFilter[] {
  return write(
    storage,
    readFilters(storage).filter((filter) => filter.id !== id),
  )
}

/** A new filter's id, in the form the craft planner's presets use. */
export function freshId(): string {
  const [number] = crypto.getRandomValues(new Uint32Array(1))
  return `user:filter:${number.toString(16).padStart(8, '0')}`
}
