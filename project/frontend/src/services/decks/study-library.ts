import type { Card } from './types'

export interface StudyNode {
    readonly label: string
    children(): readonly StudyNode[]
}

export class StudyBlock implements StudyNode {
    readonly label: string
    readonly cardId: number
    readonly side: 'term' | 'translation'
    readonly text: string
    constructor(cardId: number, side: 'term' | 'translation', text: string) {
        this.cardId = cardId
        this.side = side
        this.text = text
        this.label = side
    }
    children(): readonly StudyNode[] {
        return []
    }
}

export class StudyCard implements StudyNode {
    readonly label: string
    readonly term: StudyBlock
    readonly translation: StudyBlock
    readonly cardId: number
    constructor(cardId: number, term: string, translation: string) {
        this.cardId = cardId
        this.label = `card:${cardId}`
        this.term = new StudyBlock(cardId, 'term', term)
        this.translation = new StudyBlock(cardId, 'translation', translation)
    }
    children(): readonly StudyNode[] {
        return [this.term, this.translation]
    }
}

export class StudyDeck implements StudyNode {
    readonly label = 'deck'
    readonly cards: readonly StudyCard[]
    constructor(cards: readonly Card[]) {
        this.cards = cards.map(
            (card) => new StudyCard(card.card_id, card.term ?? '', card.translation ?? ''),
        )
    }
    children(): readonly StudyNode[] {
        return this.cards
    }
}

export class StudyLibrary implements StudyNode {
    readonly label = 'library'
    private readonly decks: readonly StudyDeck[]
    constructor(cards: readonly Card[]) {
        this.decks = [new StudyDeck(cards)]
    }
    children(): readonly StudyNode[] {
        return this.decks
    }
}

export class MeaningIterator implements Iterator<StudyCard> {
    private cursor = 0
    private readonly cards: readonly StudyCard[]
    constructor(library: StudyLibrary) {
        const deck = library.children()[0]
        this.cards = deck ? (deck.children() as readonly StudyCard[]) : []
    }
    next(): IteratorResult<StudyCard> {
        if (this.cursor >= this.cards.length) return { done: true, value: undefined }
        return { done: false, value: this.cards[this.cursor++] }
    }
}

export function createMeaningIterator(cards: readonly Card[]): MeaningIterator {
    return new MeaningIterator(new StudyLibrary(cards))
}
