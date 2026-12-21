import { useMemo, useState } from 'react'
import { Link } from 'react-router-dom'
import { BookOpen, Search } from 'lucide-react'
import { Alert, Button, EmptyState, Field, Input, Loader, Select } from '../../components/ui'
import { deckDirection } from '../../lib/deck-languages'
import { useResource } from '../../hooks/useResource'
import { studyFacade as api } from './study-service'
import type { Card, Deck } from './api'
import s from './Decks.module.css'

type WordRow = Card & { deck: Deck }
const russianWordPlural = new Intl.PluralRules('ru')
const wordCount = (count: number) => `${count} ${russianWordPlural.select(count) === 'one' ? 'слово' : russianWordPlural.select(count) === 'few' ? 'слова' : 'слов'}`

async function loadWords(signal: AbortSignal): Promise<WordRow[]> {
  const firstPage = await api.list('/decks/mine', { page: 1, per_page: 100 }, signal)
  const pages = await Promise.all(Array.from({ length: Math.max(0, firstPage.meta.total_pages - 1) }, (_, index) =>
    api.list('/decks/mine', { page: index + 2, per_page: 100 }, signal),
  ))
  const decks = [firstPage, ...pages].flatMap(page => page.data)
  const details = await Promise.all(decks.map(deck => api.detail(deck.deck_id)))
  return details.flatMap(({ deck, cards }) => cards.map(card => ({ ...card, deck })))
}

export default function WordsPage() {
  const words = useResource(loadWords)
  const catalog = useResource(api.catalog)
  const [query, setQuery] = useState('')
  const [sourceCode, setSourceCode] = useState('')
  const [targetCode, setTargetCode] = useState('')
  const filtered = useMemo(() => {
    const needle = query.trim().toLocaleLowerCase()
    return (words.data ?? []).filter(({ term, translation, deck }) =>
      (!needle || `${term ?? ''} ${translation ?? ''} ${deck.title}`.toLocaleLowerCase().includes(needle)) &&
      (!sourceCode || deck.source_code === sourceCode) &&
      (!targetCode || deck.target_code === targetCode),
    )
  }, [words.data, query, sourceCode, targetCode])
  const languageNames = new Map((catalog.data?.languages ?? []).map(language => [language.code, language.name]))
  const availableSourceCodes = [...new Set((words.data ?? []).map(word => word.deck.source_code))]
    .toSorted((a, b) => (languageNames.get(a) ?? a).localeCompare(languageNames.get(b) ?? b, 'ru'))
  const availableTargetCodes = [...new Set((words.data ?? []).map(word => word.deck.target_code))]
    .toSorted((a, b) => (languageNames.get(a) ?? a).localeCompare(languageNames.get(b) ?? b, 'ru'))

  return <main className={s.page}>
    <header className={s.header}><div><span className={s.eyebrow}>ВАША БИБЛИОТЕКА</span><h1>Мои слова</h1><p>Все карточки из ваших словарей и подписок в одном списке</p></div><div className={s.headerIcon}><BookOpen/></div></header>
    <nav className={s.tabs} aria-label="Разделы словарей"><Link to="/decks/mine">Мои словари</Link><Link className={s.active} to="/decks/words" aria-current="page">Мои слова</Link><Link to="/decks/browse">Каталог</Link></nav>
    {words.loading ? <Loader/> : words.error ? <Alert tone="danger" title="Не удалось загрузить слова" action={<Button onClick={words.reload}>Повторить</Button>}>{words.error}</Alert> : <>
      <div className={s.wordsToolbar}><Field label="Поиск по словам и словарям" htmlFor="my-words-search"><Input id="my-words-search" icon={<Search size={16}/>} value={query} onChange={event => setQuery(event.target.value)} placeholder="Найти слово или словарь"/></Field><Field label="Язык термина" htmlFor="my-words-source"><Select id="my-words-source" value={sourceCode} onChange={event => setSourceCode(event.target.value)}><option value="">Все языки</option>{availableSourceCodes.map(code => <option key={code} value={code}>{languageNames.get(code) ?? code.toUpperCase()}</option>)}</Select></Field><Field label="Язык перевода" htmlFor="my-words-target"><Select id="my-words-target" value={targetCode} onChange={event => setTargetCode(event.target.value)}><option value="">Все языки</option>{availableTargetCodes.map(code => <option key={code} value={code}>{languageNames.get(code) ?? code.toUpperCase()}</option>)}</Select></Field><span>{wordCount(filtered.length)}</span></div>
      {filtered.length ? <div className={s.wordsTableWrap}><table className={s.wordsTable}><thead><tr><th>Термин</th><th>Перевод</th><th>Словарь</th></tr></thead><tbody>{filtered.map(word => <tr key={`${word.deck.deck_id}-${word.card_id}`}><td>{word.term || '—'}</td><td>{word.translation || '—'}</td><td><Link to={`/decks/${word.deck.deck_id}`}><span>{word.deck.title}</span><small>{deckDirection(word.deck)}</small></Link></td></tr>)}</tbody></table></div> : <EmptyState icon={<BookOpen size={22}/>} title={words.data?.length ? 'Ничего не найдено' : 'Пока нет слов'} description={words.data?.length ? 'Попробуйте изменить поисковый запрос.' : 'Создайте словарь или подпишитесь на словарь из каталога, чтобы собрать свой список слов.'} action={!words.data?.length ? <Link className={s.wordsAction} to="/decks/mine">Открыть мои словари</Link> : undefined}/>}
    </>}
  </main>
}
