import type { PaginationParams } from '../../api/contracts'
import { detail, list } from '../../api/decks'
import type { Card, Deck } from './types'

export {
    catalog,
    detail,
    create,
    update,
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

type WordRow = Card & { deck: Deck }
export async function loadWords(signal: AbortSignal): Promise<WordRow[]> {
    const firstPage = await listMine({ page: 1, per_page: 100 }, signal)
    const pages = await Promise.all(
        Array.from({ length: Math.max(0, firstPage.meta.total_pages - 1) }, (_, index) =>
            listMine({ page: index + 2, per_page: 100 }, signal),
        ),
    )
    const decks = [firstPage, ...pages].flatMap((page) => page.data)
    const details = await Promise.all(decks.map((deck) => detail(deck.deck_id, signal)))
    return details.flatMap(({ deck, cards }) => cards.map((card) => ({ ...card, deck })))
}
