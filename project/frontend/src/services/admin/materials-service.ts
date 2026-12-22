import {
    adminDelete,
    adminGet,
    adminWrite,
    type DeckDetails,
    type Language,
    type Tag,
} from '../../api/admin/education'

export { deckPage } from '../../api/admin/education'

export function getCatalog(signal: AbortSignal) {
    return adminGet<{ languages: Language[]; tags: Tag[] }>('/catalog', signal)
}

export function createDeck(input: {
    title: string
    creator_id: number
    source_code: string
    target_code: string
    is_public: boolean
}) {
    return adminWrite<number>('post', '/decks', input)
}

export function saveTag(input: { slug: string; name: string }) {
    return adminWrite('put', '/catalog/tags', input)
}

export function getDeck(id: string | undefined, page: number, signal: AbortSignal) {
    return adminGet<DeckDetails>(`/decks/${id}?per_page=20&page=${page}`, signal)
}

export function removeDeck(id: string | undefined) {
    return adminDelete(`/decks/${id}`)
}

export function addCard(id: string | undefined, input: { term: string; translation: string }) {
    return adminWrite('post', `/decks/${id}/cards`, input)
}

export function attachTag(id: string | undefined, tag: string) {
    return adminWrite('put', `/decks/${id}/tags/${encodeURIComponent(tag)}`)
}
