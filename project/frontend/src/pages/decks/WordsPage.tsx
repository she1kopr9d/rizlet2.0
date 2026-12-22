import { useMemo, useState } from 'react'
import { Link } from 'react-router-dom'
import { BookOpen, Search } from 'lucide-react'
import { Alert, Button, EmptyState, Field, Input, Loader, Select } from '../../components/ui'
import { deckDirection } from '../../lib/deck-languages'
import { useResource } from '../../hooks/useResource'
import { catalog as loadCatalog, loadWords } from '../../services/decks/deck-service'
import s from './Decks.module.css'

const russianWordPlural = new Intl.PluralRules('ru')
const wordCount = (count: number) =>
    `${count} ${russianWordPlural.select(count) === 'one' ? 'слово' : russianWordPlural.select(count) === 'few' ? 'слова' : 'слов'}`

export default function WordsPage() {
    const words = useResource(loadWords)
    const catalog = useResource(loadCatalog)
    const [query, setQuery] = useState('')
    const [sourceCode, setSourceCode] = useState('')
    const [targetCode, setTargetCode] = useState('')
    const filtered = useMemo(() => {
        const needle = query.trim().toLocaleLowerCase()
        return (words.data ?? []).filter(
            ({ term, translation, deck }) =>
                (!needle ||
                    `${term ?? ''} ${translation ?? ''} ${deck.title}`
                        .toLocaleLowerCase()
                        .includes(needle)) &&
                (!sourceCode || deck.source_code === sourceCode) &&
                (!targetCode || deck.target_code === targetCode),
        )
    }, [words.data, query, sourceCode, targetCode])
    const languageNames = new Map(
        (catalog.data?.languages ?? []).map((language) => [language.code, language.name]),
    )
    const availableSourceCodes = [
        ...new Set((words.data ?? []).map((word) => word.deck.source_code)),
    ].toSorted((a, b) => (languageNames.get(a) ?? a).localeCompare(languageNames.get(b) ?? b, 'ru'))
    const availableTargetCodes = [
        ...new Set((words.data ?? []).map((word) => word.deck.target_code)),
    ].toSorted((a, b) => (languageNames.get(a) ?? a).localeCompare(languageNames.get(b) ?? b, 'ru'))

    return (
        <main className={s['deck-page']}>
            <h1 className={s['deck-page__title']}>Вокабуляр</h1>
            {words.loading ? (
                <Loader />
            ) : words.error ? (
                <Alert
                    tone="danger"
                    title="Не удалось загрузить слова"
                    action={<Button onClick={words.reload}>Повторить</Button>}
                >
                    {words.error}
                </Alert>
            ) : (
                <>
                    <div className={s['words-page__toolbar']}>
                        <Field label="Поиск по словам и словарям" htmlFor="my-words-search">
                            <Input
                                id="my-words-search"
                                icon={<Search size={16} />}
                                value={query}
                                onChange={(event) => setQuery(event.target.value)}
                                placeholder="Найти слово или словарь"
                            />
                        </Field>
                        <Field label="Язык термина" htmlFor="my-words-source">
                            <Select
                                id="my-words-source"
                                value={sourceCode}
                                onChange={(event) => setSourceCode(event.target.value)}
                            >
                                <option value="">Все языки</option>
                                {availableSourceCodes.map((code) => (
                                    <option key={code} value={code}>
                                        {languageNames.get(code) ?? code.toUpperCase()}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field label="Язык перевода" htmlFor="my-words-target">
                            <Select
                                id="my-words-target"
                                value={targetCode}
                                onChange={(event) => setTargetCode(event.target.value)}
                            >
                                <option value="">Все языки</option>
                                {availableTargetCodes.map((code) => (
                                    <option key={code} value={code}>
                                        {languageNames.get(code) ?? code.toUpperCase()}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <span>{wordCount(filtered.length)}</span>
                    </div>
                    {filtered.length ? (
                        <div className={s['words-page__table-container']}>
                            <table className={s['words-page__table']}>
                                <thead>
                                    <tr>
                                        <th>Термин</th>
                                        <th>Перевод</th>
                                        <th>Словарь</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {filtered.map((word) => (
                                        <tr key={`${word.deck.deck_id}-${word.card_id}`}>
                                            <td>{word.term || '—'}</td>
                                            <td>{word.translation || '—'}</td>
                                            <td>
                                                <Link to={`/decks/${word.deck.deck_id}`}>
                                                    <span>{word.deck.title}</span>
                                                    <small>{deckDirection(word.deck)}</small>
                                                </Link>
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    ) : (
                        <EmptyState
                            icon={<BookOpen size={22} />}
                            title={words.data?.length ? 'Ничего не найдено' : 'Пока нет слов'}
                            description={
                                words.data?.length
                                    ? 'Попробуйте изменить поисковый запрос.'
                                    : 'Создайте словарь или подпишитесь на словарь из каталога, чтобы собрать свой список слов.'
                            }
                            action={
                                !words.data?.length ? (
                                    <Link className={s['words-page__action']} to="/decks/mine">
                                        Открыть мои словари
                                    </Link>
                                ) : undefined
                            }
                        />
                    )}
                </>
            )}
        </main>
    )
}
