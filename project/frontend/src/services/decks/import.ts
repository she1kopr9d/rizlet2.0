export type ImportedCard = { term: string; translation: string }
export type ImportedDeck = {
    title?: string
    source_code?: string
    target_code?: string
    cards: ImportedCard[]
    format: string
}

function csvRow(line: string, delimiter: string) {
    const cells: string[] = []
    let value = '',
        quoted = false
    for (let i = 0; i < line.length; i++) {
        const ch = line[i]
        if (ch === '"' && line[i + 1] === '"' && quoted) {
            value += '"'
            i++
        } else if (ch === '"') {
            quoted = !quoted
        } else if (ch === delimiter && !quoted) {
            cells.push(value.trim())
            value = ''
        } else value += ch
    }
    cells.push(value.trim())
    return cells
}

export function parseDeckImport(text: string, fileName = ''): ImportedDeck {
    const input = text.replace(/^\uFEFF/, '').trim()
    if (!input) throw new Error('В источнике нет карточек.')
    const isLexi = fileName.toLowerCase().endsWith('.lexi') || input.startsWith('{')
    if (isLexi) {
        let data: unknown
        try {
            data = JSON.parse(input)
        } catch {
            throw new Error('Файл .lexi повреждён: не удалось прочитать JSON.')
        }
        if (!data || typeof data !== 'object' || !('format' in data) || !('decks' in data))
            throw new Error('Ожидается экспорт Rizlet в формате .lexi.')
        const file = data as { format?: unknown; version?: unknown; decks?: unknown }
        if (
            file.format !== 'lexi' ||
            file.version !== 1 ||
            !Array.isArray(file.decks) ||
            file.decks.length !== 1
        )
            throw new Error('Поддерживается версия .lexi 1 с одним словарём в файле.')
        const deck = file.decks[0] as {
            title?: unknown
            src_lang?: unknown
            dst_lang?: unknown
            cards?: unknown
        }
        if (!deck || !Array.isArray(deck.cards))
            throw new Error('В файле .lexi не найден список карточек.')
        const cards = deck.cards.map((raw, index) => {
            const card = raw as { term?: unknown; definition?: unknown }
            if (typeof card.term !== 'string' || typeof card.definition !== 'string')
                throw new Error(`В карточке ${index + 1} отсутствуют термин или перевод.`)
            return { term: card.term.trim(), translation: card.definition.trim() }
        })
        return {
            title: typeof deck.title === 'string' ? deck.title : undefined,
            source_code: typeof deck.src_lang === 'string' ? deck.src_lang : undefined,
            target_code: typeof deck.dst_lang === 'string' ? deck.dst_lang : undefined,
            cards: validate(cards),
            format: '.lexi',
        }
    }
    const lines = input
        .split(/\r?\n/)
        .map((line) => line.trim())
        .filter(Boolean)
    const first = lines.find((line) => !/^\s*#/.test(line)) ?? ''
    // В строке «like — любить; нравится» точка с запятой относится к переводу.
    const firstSeparator = first
        .match(/"(?:""|[^"])*"|[;,—–:|]|\s{2,}/g)
        ?.find((part) => !part.startsWith('"'))
    const delimiter = first.includes('\t')
        ? '\t'
        : firstSeparator === ';' || firstSeparator === ','
          ? firstSeparator
          : ''
    const cards: ImportedCard[] = []
    for (const [index, raw] of lines.entries()) {
        if (raw.startsWith('#')) continue
        let cells: string[]
        if (delimiter) cells = csvRow(raw, delimiter)
        else {
            const line = raw.replace(/^\s*\d+[.)]\s*/, ''),
                match = line.match(/^(.+?)(?:\s*(?:—|–|:|\|)\s*|\s{2,})(.+)$/)
            cells = match ? [match[1], match[2]] : []
        }
        if (
            cards.length === 0 &&
            /^(term|word|front)$/i.test(cells[0] ?? '') &&
            /^(translation|definition|back)$/i.test(cells[1] ?? '')
        )
            continue
        if (cells.length < 2 || !cells[0] || !cells[1])
            throw new Error(
                `Строка ${index + 1}: нужны термин и перевод, разделённые табуляцией, запятой, точкой с запятой или тире.`,
            )
        cards.push({
            term: cells[0],
            translation: cells.slice(1).join(delimiter === ';' ? '; ' : delimiter || ' '),
        })
    }
    return {
        cards: validate(cards),
        format: delimiter === '\t' ? 'TSV' : delimiter ? 'CSV' : 'список',
    }
}
function validate(cards: ImportedCard[]) {
    if (!cards.length) throw new Error('В источнике нет карточек.')
    if (cards.length > 500) throw new Error('Можно импортировать не более 500 карточек за раз.')
    for (const [index, card] of cards.entries()) {
        if (!card.term || !card.translation)
            throw new Error(`Карточка ${index + 1}: термин и перевод не могут быть пустыми.`)
        if (card.term.length > 2000 || card.translation.length > 2000)
            throw new Error(`Карточка ${index + 1}: длина поля превышает 2000 символов.`)
    }
    return cards
}
