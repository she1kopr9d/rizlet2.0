import type { PaginationMeta } from '../../api/contracts'
export type Language = { code: string; name: string; native_name: string }
export type Tag = { slug: string; name: string }
export type Deck = {
    deck_id: number
    title: string
    creator_id: number
    owner_id: number
    parent_deck_id: number | null
    source_code: string
    target_code: string
    is_public: boolean
    card_count: number
    subscribed: boolean
    used_in_learning: boolean
    creator_name: string
    tags: string
}
export type Card = {
    card_id: number
    position: number
    term: string | null
    translation: string | null
}
export type DeckUndo = { id: string; kind: 'create' | 'update' }
export type Details = {
    undo: DeckUndo | null
    cards_meta: PaginationMeta
    deck: Deck
    cards: Card[]
    editable: boolean
}
export type CreateDeckInput = {
    title: string
    source_code: string
    target_code: string
    is_public: boolean
    tags: string[]
    cards: { term: string; translation: string }[]
}
