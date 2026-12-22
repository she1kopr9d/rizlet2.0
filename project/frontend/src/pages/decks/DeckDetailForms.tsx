import { PagedList } from '../../components/ui/PagedList'
import { useId, useState } from 'react'
import { Alert, Button, Field, Input, Select, Switch, Textarea } from '../../components/ui'
import type { Deck, Language } from '../../services/decks/types'
import { parseDeckImport, type ImportedDeck } from '../../services/decks/import'
import s from './Decks.module.css'

export function ImportCardsForm({
    onSubmit,
    cancel,
}: {
    onSubmit: (cards: ImportedDeck['cards']) => Promise<void>
    cancel: () => void
}) {
    const inputId = useId()
    const [text, setText] = useState('')
    const [error, setError] = useState('')
    const [busy, setBusy] = useState(false)
    const [parsed, setParsed] = useState<ImportedDeck>()
    function update(value: string, name = '') {
        setText(value)
        try {
            setParsed(parseDeckImport(value, name))
            setError('')
        } catch (reason) {
            setParsed(undefined)
            setError(reason instanceof Error ? reason.message : 'Не удалось распознать карточки')
        }
    }
    async function choose(file?: File) {
        if (!file) return
        if (file.size > 5 * 1024 * 1024) {
            setError('Размер файла не должен превышать 5 МБ.')
            return
        }
        if (!/\.(lexi|txt|csv|tsv)$/i.test(file.name)) {
            setError('Поддерживаются файлы .lexi, .txt, .csv и .tsv.')
            return
        }
        update(await file.text(), file.name)
    }
    async function submit(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault()
        setBusy(true)
        setError('')
        try {
            const result = parseDeckImport(text)
            await onSubmit(result.cards)
        } catch (reason) {
            setError(reason instanceof Error ? reason.message : 'Не удалось добавить карточки')
        } finally {
            setBusy(false)
        }
    }
    return (
        <form className={s['deck-form']} onSubmit={submit}>
            <div className={s['deck-form__header']}>
                <h2>Импорт карточек</h2>
                <Button type="button" onClick={cancel}>
                    Отмена
                </Button>
            </div>
            <Field
                label="Список карточек"
                hint="Quizlet, TSV, CSV или .lexi. До 500 карточек за импорт."
                htmlFor={inputId}
            >
                <Textarea
                    id={inputId}
                    value={text}
                    onChange={(event) => update(event.target.value)}
                    rows={8}
                    placeholder={'apple\tяблоко\nto run\tбежать'}
                />
            </Field>
            <label className={s['deck-form__file-picker']}>
                Выбрать файл
                <input
                    type="file"
                    accept=".lexi,.txt,.csv,.tsv,application/json,text/plain,text/csv,text/tab-separated-values"
                    onChange={(event) => {
                        void choose(event.target.files?.[0])
                        event.target.value = ''
                    }}
                />
            </label>
            {error && (
                <Alert tone="warning" title="Источник пока не распознан">
                    {error}
                </Alert>
            )}
            {parsed && (
                <div className={s['deck-form__import-preview']}>
                    <strong>
                        Будет добавлено: {parsed.cards.length} карточек · {parsed.format}
                    </strong>
                    <PagedList items={parsed.cards}>
                        {(rows) => (
                            <>
                                {rows.map((card, index) => (
                                    <span key={`${index}-${card.term}`}>
                                        {card.term} · {card.translation}
                                    </span>
                                ))}
                            </>
                        )}
                    </PagedList>
                    {parsed.format === '.lexi' && (
                        <small>
                            Термины и определения перенесутся. Примеры и история интервального
                            повторения не входят в текущую модель карточки.
                        </small>
                    )}
                </div>
            )}
            <Button type="submit" variant="primary" disabled={!parsed || busy} loading={busy}>
                Импортировать карточки
            </Button>
        </form>
    )
}

export function EditDeckForm({
    deck,
    languages,
    cancel,
    save,
}: {
    deck: Deck
    languages?: Language[]
    cancel: () => void
    save: (input: {
        title: string
        source_code: string
        target_code: string
        is_public: boolean
    }) => void
}) {
    const [title, setTitle] = useState(deck.title)
    const [source, setSource] = useState(deck.source_code)
    const [target, setTarget] = useState(deck.target_code)
    const [isPublic, setIsPublic] = useState(deck.is_public)
    return (
        <form
            className={s['deck-form']}
            onSubmit={(event) => {
                event.preventDefault()
                void save({
                    title: title.trim(),
                    source_code: source,
                    target_code: target,
                    is_public: isPublic,
                })
            }}
        >
            <div className={s['deck-form__header']}>
                <h2>Параметры словаря</h2>
                <Button type="button" onClick={cancel}>
                    Отмена
                </Button>
            </div>
            <Field label="Название" htmlFor="edit-deck-title">
                <Input
                    id="edit-deck-title"
                    value={title}
                    onChange={(event) => setTitle(event.target.value)}
                    required
                    maxLength={255}
                />
            </Field>
            {languages && (
                <div className={s['deck-form__columns']}>
                    <Field label="Изучаемый язык (термин)" htmlFor="edit-deck-source">
                        <Select
                            id="edit-deck-source"
                            value={source}
                            onChange={(event) => setSource(event.target.value)}
                        >
                            {languages
                                .toSorted((a, b) => a.name.localeCompare(b.name, 'ru'))
                                .map((language) => (
                                    <option key={language.code} value={language.code}>
                                        {language.name}
                                    </option>
                                ))}
                        </Select>
                    </Field>
                    <Field label="Язык перевода" htmlFor="edit-deck-target">
                        <Select
                            id="edit-deck-target"
                            value={target}
                            onChange={(event) => setTarget(event.target.value)}
                        >
                            {languages
                                .toSorted((a, b) => a.name.localeCompare(b.name, 'ru'))
                                .map((language) => (
                                    <option key={language.code} value={language.code}>
                                        {language.name}
                                    </option>
                                ))}
                        </Select>
                    </Field>
                </div>
            )}
            <Switch
                checked={isPublic}
                onChange={setIsPublic}
                label="Опубликовать в каталоге"
                description="Публичный словарь смогут найти другие пользователи."
            />
            <Button type="submit" variant="primary" disabled={source === target}>
                Сохранить параметры
            </Button>
        </form>
    )
}
