import type { PaginationParams } from '../../api/contracts'
import { list } from '../../api/decks'
export { loadWords, type WordRow } from '../../api/decks'

export {
    catalog,
    detail,
    create,
    update,
    undo,
    removeDeck,
    adminRemoveDeck,
    card as addCard,
    importCards,
    addTag,
    removeTag,
    removeCard,
    subscribe,
    unsubscribe,
    fork,
} from '../../api/decks'
export type { CreateDeckInput, Deck, Language } from './types'

type BrowseFilters = { q: string; source: string; target: string; tag: string; sort: string }

export function listMine(pagination: PaginationParams, signal?: AbortSignal) {
    return list('/decks/mine', pagination, signal)
}

export function browse(filters: BrowseFilters, pagination: PaginationParams, signal?: AbortSignal) {
    return list('/decks/browse', { ...pagination, ...filters }, signal)
}

export function listAvailable(params: PaginationParams, signal?: AbortSignal) {
    return list('/decks/mine', { ...params, available: 'true' }, signal)
}
