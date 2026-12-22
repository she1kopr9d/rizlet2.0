import assert from 'node:assert/strict'
import test from 'node:test'
import { parseDeckImport } from '../src/services/decks/import.ts'
import { deckDirection } from '../src/lib/deck-languages.ts'

test('.lexi keeps the Italian term and Russian translation on their corresponding sides', () => {
    const file = {
        format: 'lexi',
        version: 1,
        decks: [
            {
                title: 'Фрукты',
                src_lang: 'it',
                dst_lang: 'ru',
                cards: [{ term: 'mela', definition: 'яблоко' }],
            },
        ],
    }

    const deck = parseDeckImport(JSON.stringify(file), 'fruit.lexi')
    assert.equal(deck.source_code, 'it')
    assert.equal(deck.target_code, 'ru')
    assert.deepEqual(deck.cards, [{ term: 'mela', translation: 'яблоко' }])
    assert.equal(deckDirection(deck), 'русский → итальянский')
})

test('tabular imports still take the term from the first column', () => {
    const deck = parseDeckImport('mela\tяблоко\npera\tгруша')
    assert.deepEqual(deck.cards, [
        { term: 'mela', translation: 'яблоко' },
        { term: 'pera', translation: 'груша' },
    ])
})
