import { PageControls } from '../../components/ui/PageControls'
import { usePagination } from '../../hooks/usePagination'
import type { PageLoader } from '../../api/contracts'
import { useCallback, useState } from 'react'
import { Link } from 'react-router-dom'
import { BookOpen, Search } from 'lucide-react'
import { Alert, Button, EmptyState, Field, Input, Loader, Select } from '../../components/ui'
import { deckDirection } from '../../lib/deck-languages'
import { useResource } from '../../hooks/useResource'
import { catalog as loadCatalog, loadWords, type WordRow } from '../../services/decks/deck-service'
import s from './Decks.module.css'

const russianWordPlural = new Intl.PluralRules('ru')
const wordCount = (count: number) =>
    `${count} ${russianWordPlural.select(count) === 'one' ? 'слово' : russianWordPlural.select(count) === 'few' ? 'слова' : 'слов'}`

export default function WordsPage() {
    const catalog = useResource(loadCatalog)
    const [query, setQuery] = useState('')
    const [sourceCode, setSourceCode] = useState('')
    const [targetCode, setTargetCode] = useState('')
    const words = usePagination(
        useCallback<PageLoader<WordRow>>(
            (params, signal) =>
                loadWords({ ...params, q: query, source: sourceCode, target: targetCode }, signal),
            [query, sourceCode, targetCode],
        ),
    )
    const filtered = words.data
    const searching = query.trim() || sourceCode || targetCode
    const languageNames = new Map(
        (catalog.data?.languages ?? []).map((language) => [language.code, language.name]),
    )
    const codes = [...languageNames.keys()].sort((a, b) =>
        languageNames.get(a)!.localeCompare(languageNames.get(b)!, 'ru'),
    )
    return (
        <main className={s['deck-page']}>
            <h1 className={s['deck-page__title']}>Вокабуляр</h1>
            <div className={s['words-page__toolbar']}>
                <Field label="Поиск по словам и словарям" htmlFor="my-words-search">
                    <Input
                        id="my-words-search"
                        icon={<Search size={16} />}
                        value={query}
                        onChange={(event) => {
                            words.setPage(1)
                            setQuery(event.target.value)
                        }}
                        placeholder="Найти слово или словарь"
                    />
                </Field>
                <Field label="Язык термина" htmlFor="my-words-source">
                    <Select
                        id="my-words-source"
                        value={sourceCode}
                        onChange={(event) => {
                            words.setPage(1)
                            setSourceCode(event.target.value)
                        }}
                    >
                        <option value="">Все языки</option>
                        {codes.map((code) => (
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
                        onChange={(event) => {
                            words.setPage(1)
                            setTargetCode(event.target.value)
                        }}
                    >
                        <option value="">Все языки</option>
                        {codes.map((code) => (
                            <option key={code} value={code}>
                                {languageNames.get(code) ?? code.toUpperCase()}
                            </option>
                        ))}
                    </Select>
                </Field>
                <span>{wordCount(words.meta?.total ?? 0)}</span>
            </div>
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
                                        <tr key={`${word.deck_id}-${word.card_id}`}>
                                            <td>{word.term || '—'}</td>
                                            <td>{word.translation || '—'}</td>
                                            <td>
                                                <Link to={`/decks/${word.deck_id}`}>
                                                    <span>{word.title}</span>
                                                    <small>{deckDirection(word)}</small>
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
                            title={searching ? 'Ничего не найдено' : 'Пока нет слов'}
                            description={
                                searching
                                    ? 'Попробуйте изменить поисковый запрос.'
                                    : 'Создайте словарь или подпишитесь на словарь из каталога, чтобы собрать свой список слов.'
                            }
                            action={
                                !searching ? (
                                    <Link className={s['words-page__action']} to="/decks/mine">
                                        Открыть мои словари
                                    </Link>
                                ) : undefined
                            }
                        />
                    )}
                </>
            )}
            <PageControls meta={words.meta} onChange={words.setPage} />
        </main>
    )
}
