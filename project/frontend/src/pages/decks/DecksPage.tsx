import { useCallback, useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router-dom'
import { BookOpen, Filter, Plus, Search, Tag as TagIcon, X } from 'lucide-react'
import { Button, EmptyState, Field, Input, Pagination, Select } from '../../components/ui'
import { deckDirection } from '../../lib/deck-languages'
import { useResource } from '../../hooks/useResource'
import { useSessionProfile } from '../../hooks/useSessionProfile'
import * as decks from '../../services/decks/deck-service'
import type { CreateDeckInput, Deck } from '../../services/decks/types'
import { CreateDeckForm } from './CreateDeckForm'
import { DeckLoading } from './DeckLoading'
import s from './Decks.module.css'

function DeckCard({ deck, own = false }: { deck: Deck; own?: boolean }) {
    return (
        <Link className={s['deck-card']} to={`/decks/${deck.deck_id}`}>
            <div className={s['deck-card__header']}>
                <span className={s['deck-card__language']}>{deckDirection(deck)}</span>
                <span>{deck.card_count} карточек</span>
            </div>
            <h3>{deck.title}</h3>
            <p>Автор: {deck.creator_name}</p>
            {deck.tags && (
                <div className={s['deck-tags']}>
                    {deck.tags.split(', ').map((t) => (
                        <span key={t}>
                            <TagIcon size={12} />
                            {t}
                        </span>
                    ))}
                </div>
            )}
            <div className={s['deck-card__footer']}>
                {own
                    ? deck.parent_deck_id
                        ? 'Моя копия'
                        : 'Мой словарь'
                    : deck.subscribed
                      ? 'Подписка'
                      : 'Открыть словарь'}{' '}
                <span>→</span>
            </div>
        </Link>
    )
}
export default function DecksPage({ mode }: { mode: 'mine' | 'browse' }) {
    const [params, setParams] = useSearchParams()
    const [page, setPage] = useState(1)
    const profile = useSessionProfile()
    const q = params.get('q') ?? '',
        source = params.get('source') ?? '',
        target = params.get('target') ?? '',
        tag = params.get('tag') ?? '',
        sort = params.get('sort') ?? 'new'
    const cats = useResource(decks.catalog)
    const load = useCallback(
        (signal: AbortSignal) => {
            const pagination = { page, per_page: 12 }
            if (mode === 'mine') return decks.listMine(pagination, signal)
            return decks.browse({ q, source, target, tag, sort }, pagination, signal)
        },
        [mode, page, q, source, target, tag, sort],
    )
    const result = useResource(load)
    const navigate = useNavigate()
    async function createDeck(input: CreateDeckInput) {
        const id = await decks.create(input)
        navigate(`/decks/${id}`)
    }

    const set = (key: string, value: string) => {
        const next = new URLSearchParams(params)
        if (value) next.set(key, value)
        else next.delete(key)
        setParams(next)
        setPage(1)
    }
    const [showCreate, setShowCreate] = useState(false)
    const [showFilters, setShowFilters] = useState(false)
    const sortedLanguages =
        cats.data?.languages.toSorted((a, b) => a.name.localeCompare(b.name, 'ru')) ?? []
    const activeFilters =
        Number(Boolean(source)) +
        Number(Boolean(target)) +
        Number(Boolean(tag)) +
        Number(sort !== 'new')
    return (
        <main className={s['deck-page']}>
            {mode === 'browse' && <h1 className={s['deck-page__title']}>Каталог словарей</h1>}
            {mode === 'mine' && (
                <div className={s['deck-page__actions']}>
                    <p>Собственные и скопированные словари, а также ваши подписки</p>
                    <Button
                        variant="primary"
                        iconLeft={<Plus size={16} />}
                        onClick={() => setShowCreate((x) => !x)}
                    >
                        Создать словарь
                    </Button>
                </div>
            )}
            {showCreate && cats.data && (
                <CreateDeckForm
                    languages={cats.data.languages}
                    cancel={() => setShowCreate(false)}
                    onSubmit={createDeck}
                />
            )}
            {mode === 'browse' && (
                <section className={s['deck-search']}>
                    <Field label="Поиск по названию, карточкам и темам" htmlFor="deck-q">
                        <Input
                            id="deck-q"
                            icon={<Search size={16} />}
                            placeholder="Например, путешествия или airport"
                            value={q}
                            onChange={(e) => set('q', e.target.value)}
                        />
                    </Field>
                    <Button
                        variant="secondary"
                        iconLeft={<Filter size={16} />}
                        onClick={() => setShowFilters((value) => !value)}
                        aria-expanded={showFilters}
                    >
                        Фильтры{activeFilters > 0 ? ` · ${activeFilters}` : ''}
                    </Button>
                    {showFilters && (
                        <div className={s['deck-search__filters']}>
                            <Field label="Изучаемый язык (термин)" htmlFor="deck-source">
                                <Select
                                    id="deck-source"
                                    value={source}
                                    onChange={(e) => set('source', e.target.value)}
                                >
                                    <option value="">Любой язык</option>
                                    {sortedLanguages.map((x) => (
                                        <option key={x.code} value={x.code}>
                                            {x.name}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            <Field label="Язык перевода" htmlFor="deck-target">
                                <Select
                                    id="deck-target"
                                    value={target}
                                    onChange={(e) => set('target', e.target.value)}
                                >
                                    <option value="">Любой язык</option>
                                    {sortedLanguages.map((x) => (
                                        <option key={x.code} value={x.code}>
                                            {x.name}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            <Field label="Тема" htmlFor="deck-tag">
                                <Select
                                    id="deck-tag"
                                    value={tag}
                                    onChange={(e) => set('tag', e.target.value)}
                                >
                                    <option value="">Все темы</option>
                                    {cats.data?.tags
                                        .toSorted((a, b) => a.name.localeCompare(b.name, 'ru'))
                                        .map((x) => (
                                            <option key={x.slug} value={x.slug}>
                                                {x.name}
                                            </option>
                                        ))}
                                </Select>
                            </Field>
                            <Field label="Сортировка" htmlFor="deck-sort">
                                <Select
                                    id="deck-sort"
                                    value={sort}
                                    onChange={(e) => set('sort', e.target.value)}
                                >
                                    <option value="new">Сначала новые</option>
                                    <option value="popular">Популярные</option>
                                </Select>
                            </Field>
                            {activeFilters > 0 && (
                                <Button
                                    variant="ghost"
                                    iconLeft={<X size={15} />}
                                    onClick={() => {
                                        setParams(q ? { q } : {})
                                        setPage(1)
                                    }}
                                >
                                    Сбросить фильтры
                                </Button>
                            )}
                        </div>
                    )}
                </section>
            )}
            {mode === 'browse' && (
                <div className={s['deck-page__result-count']}>
                    {result.data?.meta.total ?? '…'} словарей
                </div>
            )}
            {result.loading ? (
                <DeckLoading error={result.error} reload={result.reload} />
            ) : result.error ? (
                <DeckLoading error={result.error} reload={result.reload} />
            ) : result.data?.data.length ? (
                <>
                    <div className={s['deck-page__grid']}>
                        {result.data.data.map((deck) => (
                            <DeckCard
                                key={deck.deck_id}
                                deck={deck}
                                own={mode === 'mine' && deck.owner_id === profile?.id}
                            />
                        ))}
                    </div>
                    {result.data.meta.total_pages > 1 && (
                        <Pagination
                            page={page}
                            pages={result.data.meta.total_pages}
                            total={result.data.meta.total}
                            perPage={12}
                            onChange={setPage}
                        />
                    )}
                </>
            ) : (
                <EmptyState
                    icon={<BookOpen size={22} />}
                    title={mode === 'mine' ? 'Пока нет словарей' : 'Ничего не найдено'}
                    description={
                        mode === 'mine'
                            ? 'Создайте первый словарь или найдите подходящий в каталоге.'
                            : 'Измените запрос или снимите один из фильтров.'
                    }
                    action={
                        mode === 'mine' ? (
                            <Button onClick={() => navigate('/decks/browse')}>
                                Открыть каталог
                            </Button>
                        ) : undefined
                    }
                />
            )}
        </main>
    )
}
