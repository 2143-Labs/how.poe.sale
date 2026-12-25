import { describe, expect, it } from 'vitest'
import { draftsOf, parse } from '../poe2/drafts'
import { BOOTS, deleteFilter, freshId, readFilters, type SavedFilter, saveFilter, STORAGE_KEY } from '../poe2/filters'
import type { Block } from '../poe2/types'

/** Local storage, in memory. */
function memory(): Storage {
  const items = new Map<string, string>()
  return {
    get length() {
      return items.size
    },
    clear: () => items.clear(),
    getItem: (key) => items.get(key) ?? null,
    key: (at) => [...items.keys()][at] ?? null,
    removeItem: (key) => void items.delete(key),
    setItem: (key, value) => void items.set(key, value),
  }
}

const blocks: Block[] = [
  {
    kind: 'count',
    min: 1,
    lines: [
      { stat: '#% increased Movement Speed', min: 30, weight: 1 },
      { stat: '+# to maximum Life', min: null, weight: 1 },
    ],
  },
  { kind: 'sum', min: 60, lines: [{ stat: '+# to maximum Life', min: null, weight: 0.25 }] },
]

const filter = (id: string, name: string): SavedFilter => ({ id, name, base: BOOTS, blocks })

describe('saved Path of Exile 2 filters', () => {
  it('come back as they were saved, and open as the same blocks', () => {
    const storage = memory()
    saveFilter(storage, filter('a', 'Speed boots'))
    const [read] = readFilters(storage)
    expect(read).toEqual(filter('a', 'Speed boots'))
    expect(parse(draftsOf(read.blocks))).toEqual(blocks)
  })

  it('replace the one with the same id and keep the others', () => {
    const storage = memory()
    saveFilter(storage, filter('a', 'One'))
    saveFilter(storage, filter('b', 'Two'))
    expect(saveFilter(storage, filter('a', 'Renamed')).map((f) => f.name)).toEqual(['Renamed', 'Two'])
    expect(deleteFilter(storage, 'a').map((f) => f.id)).toEqual(['b'])
    expect(readFilters(storage).map((f) => f.id)).toEqual(['b'])
  })

  it('refuse a name another filter has', () => {
    const storage = memory()
    saveFilter(storage, filter('a', 'One'))
    expect(() => saveFilter(storage, filter('b', 'One'))).toThrow('already have a filter called "One"')
  })

  it('never overwrite a value that cannot be read', () => {
    const line = { stat: 'x', min: null, weight: 1 }
    const bad = { ...filter('a', 'One'), blocks: [{ kind: 'not', min: 1, lines: [line] }] }
    const unreadable = ['{', '[]', JSON.stringify({ version: 2, filters: [] }), JSON.stringify({ version: 1, filters: [bad] })]
    for (const text of unreadable) {
      const storage = memory()
      storage.setItem(STORAGE_KEY, text)
      expect(() => readFilters(storage)).toThrow('could not be read')
      expect(() => saveFilter(storage, filter('b', 'Two'))).toThrow('could not be read')
      expect(() => deleteFilter(storage, 'a')).toThrow('could not be read')
      expect(storage.getItem(STORAGE_KEY)).toBe(text)
    }
  })

  it('say so when the browser refuses to store them', () => {
    const full = memory()
    full.setItem = () => {
      throw new Error('quota')
    }
    for (const storage of [null, full]) {
      expect(() => saveFilter(storage, filter('a', 'One'))).toThrow('did not let the page save')
    }
  })

  it('get ids in the form the craft planner uses', () => {
    expect(freshId()).toMatch(/^user:filter:[0-9a-f]{8}$/)
  })
})
