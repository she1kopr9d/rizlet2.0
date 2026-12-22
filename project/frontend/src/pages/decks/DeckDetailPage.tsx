import { PageControls } from '../../components/ui/PageControls'
import { useCallback, useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router-dom'
import { FileUp, Tag as TagIcon } from 'lucide-react'
import {
    Alert,
    Button,
    EmptyState,
    Field,
    Input,
    ListGroup,
    ListRow,
    Loader,
    Textarea,
} from '../../components/ui'
import { useResource, useMutation } from '../../hooks/useResource'
import { useSessionProfile } from '../../hooks/useSessionProfile'
import { deckDirection } from '../../lib/deck-languages'
import * as decks from '../../services/decks/deck-service'
import {
    createMeaningIterator,
    type MeaningIterator,
    type StudyCard,
} from '../../services/decks/study-library'
import { EditDeckForm, ImportCardsForm } from './DeckDetailForms'
import s from './Decks.module.css'

export default function DeckDetailPage() {
    const { id = '0' } = useParams()
    const deckId = Number(id)
    const profile = useSessionProfile()
    const [previewBusy, setPreviewBusy] = useState(false)
    const [previewError, setPreviewError] = useState('')
    const [page, setPage] = useState(1)
    const load = useCallback(
        async (signal: AbortSignal) => {
            const detail = await decks.detail(deckId, signal, page)
            const last = Math.max(1, detail.cards_meta.total_pages)
            if (!signal.aborted && page > last) setPage(last)
            return detail
        },
        [deckId, page],
    )
    const data = useResource(load, { keepPreviousFor: id })
    const action = useMutation(data.reload)
    const [adding, setAdding] = useState(false)
    const [importing, setImporting] = useState(false)
    const [addingTag, setAddingTag] = useState(false)
    const [editing, setEditing] = useState(false)
    const owned = data.data !== undefined && data.data.deck.owner_id === profile?.id
    const loadLanguages = useCallback(
        async (signal: AbortSignal) => {
            if (!editing || !owned) return undefined
            const catalog = await decks.catalog(signal)
            return catalog.languages
        },
        [editing, owned],
    )
    const languages = useResource(loadLanguages)
    const [study, setStudy] = useState<{
        batch: number
        iterator: MeaningIterator
        current: StudyCard
        seen: number
    }>()
    const [studyDone, setStudyDone] = useState<number>()
    const [revealed, setRevealed] = useState(false)
    const navigate = useNavigate()
    async function addCard(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault()
        const form = event.currentTarget
        const fields = new FormData(form)
        const ok = await action.run(() =>
            decks.addCard(
                deckId,
                String(fields.get('term') || ''),
                String(fields.get('translation') || ''),
            ),
        )
        if (ok) {
            form.reset()
            setAdding(false)
        }
    }
    if (data.loading && !data.data)
        return (
            <main className={s['deck-page']}>
                <Loader />
            </main>
        )
    if (data.error && !data.data)
        return (
            <main className={s['deck-page']}>
                <Alert tone="danger">{data.error}</Alert>
            </main>
        )
    const item = data.data!
    const canManageContent =
        profile?.permissions.includes('content.manage') === true &&
        profile.permissions.includes('admin.panel')
    async function undoCommand() {
        const command = item.undo
        if (!command || action.busy) return
        const creating = command.kind === 'create'
        if (
            creating &&
            !window.confirm(
                `Отменить создание словаря «${item.deck.title}»? Словарь и его карточки будут удалены.`,
            )
        )
            return
        const done = await action.run(() => decks.undo(deckId, command))
        if (!done) {
            data.reload()
            return
        }
        if (creating) navigate('/decks/mine', { replace: true })
        else setEditing(false)
    }

    async function deleteDeck() {
        if (
            !window.confirm(
                `Удалить словарь «${item.deck.title}»? Его карточки и связанное обучение будут удалены.`,
            )
        )
            return
        const ok = await action.run(() =>
            owned ? decks.removeDeck(deckId) : decks.adminRemoveDeck(deckId),
        )
        if (ok) navigate('/decks/mine')
    }
    async function addTag(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault()
        const form = event.currentTarget
        const value = new FormData(form).get('tag')
        if (typeof value !== 'string') return

        const saved = await action.run(() => decks.addTag(deckId, value))
        if (saved) {
            form.reset()
            setAddingTag(false)
        }
    }

    async function saveDeck(input: Parameters<typeof decks.update>[1]) {
        const saved = await action.run(() => decks.update(deckId, input))
        if (saved) setEditing(false)
    }

    async function importCards(cards: Parameters<typeof decks.importCards>[1]) {
        await decks.importCards(deckId, cards)
        setImporting(false)
        data.reload()
    }

    async function forkDeck() {
        await action.run(async () => {
            const forkId = await decks.fork(deckId)
            navigate(`/decks/${forkId}`)
        })
    }

    async function openBatch(batch: number, seen: number) {
        setPreviewBusy(true)
        setPreviewError('')
        try {
            const detail =
                batch === item.cards_meta.page ? item : await decks.detail(deckId, undefined, batch)
            const iterator = createMeaningIterator(detail.cards)
            const first = iterator.next()
            if (first.done) {
                finishPreview()
                setStudyDone(seen)
                return
            }

            setStudy({ batch, iterator, current: first.value, seen: seen + 1 })
            setStudyDone(undefined)
            setRevealed(false)
        } catch {
            setPreviewError('Не удалось загрузить карточки. Попробуйте ещё раз.')
        } finally {
            setPreviewBusy(false)
        }
    }
    function finishPreview() {
        setStudy(undefined)
        setRevealed(false)
    }

    function showNextCard() {
        if (!study) return

        const next = study.iterator.next()
        if (next.done) {
            if (study.batch < item.cards_meta.total_pages) {
                void openBatch(study.batch + 1, study.seen)
                return
            }
            setStudy(undefined)
            setStudyDone(study.seen)
            return
        }

        setStudy({ ...study, current: next.value, seen: study.seen + 1 })
        setRevealed(false)
    }

    return (
        <main className={s['deck-page']}>
            <Link className={s['deck-detail__back']} to="/decks/mine">
                ← К словарям
            </Link>
            <header className={s['deck-detail__header']}>
                <div>
                    <span className={s['deck-detail__eyebrow']}>{deckDirection(item.deck)}</span>
                    <h1>{item.deck.title}</h1>
                    <p>
                        Автор: {item.deck.creator_name} · {item.deck.card_count} карточек
                    </p>
                    {item.deck.tags && (
                        <div className={s['deck-tags']}>
                            {item.deck.tags.split(', ').map((t) =>
                                owned ? (
                                    <button
                                        type="button"
                                        key={t}
                                        aria-label={`Удалить хэштег ${t}`}
                                        title={`Удалить хэштег ${t}`}
                                        disabled={action.busy}
                                        onClick={() =>
                                            void action.run(() => decks.removeTag(deckId, t))
                                        }
                                    >
                                        <TagIcon size={12} />
                                        {t} ×
                                    </button>
                                ) : (
                                    <span key={t}>
                                        <TagIcon size={12} />
                                        {t}
                                    </span>
                                ),
                            )}
                        </div>
                    )}
                </div>
                <div className={s['deck-detail__actions']}>
                    {item.cards.length > 0 && (
                        <Button
                            variant="secondary"
                            loading={previewBusy}
                            onClick={() => openBatch(1, 0)}
                        >
                            Просмотреть карточки
                        </Button>
                    )}
                    {owned ? (
                        <>
                            <Button variant="secondary" onClick={() => setEditing((x) => !x)}>
                                {editing ? 'Закрыть' : 'Изменить словарь'}
                            </Button>
                            {item.undo && (
                                <Button
                                    variant="secondary"
                                    disabled={action.busy || data.loading}
                                    onClick={() => void undoCommand()}
                                >
                                    {item.undo.kind === 'create'
                                        ? 'Отменить создание'
                                        : 'Отменить изменение'}
                                </Button>
                            )}
                            <Button variant="secondary" onClick={() => setAddingTag((x) => !x)}>
                                {addingTag ? 'Закрыть' : 'Добавить хэштег'}
                            </Button>
                            <Button
                                variant="secondary"
                                iconLeft={<FileUp size={15} />}
                                onClick={() => setImporting((x) => !x)}
                            >
                                {importing ? 'Закрыть импорт' : 'Импортировать список'}
                            </Button>
                            <Button variant="primary" onClick={() => setAdding((x) => !x)}>
                                {adding ? 'Закрыть' : 'Добавить карточку'}
                            </Button>
                        </>
                    ) : (
                        <>
                            <Button
                                variant={item.deck.subscribed ? 'secondary' : 'primary'}
                                loading={action.busy}
                                onClick={() =>
                                    void action.run(() =>
                                        item.deck.subscribed
                                            ? decks.unsubscribe(deckId)
                                            : decks.subscribe(deckId),
                                    )
                                }
                            >
                                {item.deck.subscribed ? 'Отписаться' : 'Добавить в мою библиотеку'}
                            </Button>
                            <Button
                                disabled={!item.deck.is_public || action.busy}
                                onClick={() => void forkDeck()}
                            >
                                Создать копию
                            </Button>
                        </>
                    )}
                    {(owned || canManageContent) && (
                        <Button
                            variant="danger"
                            disabled={action.busy}
                            onClick={() => void deleteDeck()}
                        >
                            Удалить словарь
                        </Button>
                    )}
                </div>
            </header>
            {previewError && <Alert tone="danger">{previewError}</Alert>}
            {action.mutationError && <Alert tone="danger">{action.mutationError}</Alert>}
            {owned && editing && (
                <EditDeckForm
                    deck={item.deck}
                    languages={languages.data}
                    cancel={() => setEditing(false)}
                    save={saveDeck}
                />
            )}
            {owned && importing && (
                <ImportCardsForm cancel={() => setImporting(false)} onSubmit={importCards} />
            )}
            {owned && addingTag && (
                <form className={s['deck-form']} onSubmit={addTag}>
                    <Field
                        label="Новый хэштег"
                        hint="Можно писать на русском или английском, например A2, travel или путешествия."
                        htmlFor="deck-tag-add"
                    >
                        <Input
                            id="deck-tag-add"
                            name="tag"
                            required
                            maxLength={80}
                            placeholder="#A2 или путешествия"
                        />
                    </Field>
                    <Button type="submit" variant="primary" loading={action.busy}>
                        Добавить хэштег
                    </Button>
                </form>
            )}
            {adding && (
                <form className={s['deck-form']} onSubmit={addCard}>
                    <Field label={`Термин · ${item.deck.source_code.toUpperCase()}`} htmlFor="term">
                        <Input id="term" name="term" required maxLength={2000} />
                    </Field>
                    <Field
                        label={`Перевод · ${item.deck.target_code.toUpperCase()}`}
                        htmlFor="translation"
                    >
                        <Textarea id="translation" name="translation" required maxLength={2000} />
                    </Field>
                    <Button type="submit" variant="primary" loading={action.busy}>
                        Сохранить карточку
                    </Button>
                </form>
            )}
            {study && (
                <section className={s['deck-form']}>
                    <span className={s['deck-detail__eyebrow']}>
                        КАРТОЧКА {study.seen} ИЗ {item.cards_meta.total}
                    </span>
                    <h2 lang={item.deck.target_code}>{study.current.translation.text}</h2>
                    {revealed ? (
                        <p lang={item.deck.source_code}>{study.current.term.text}</p>
                    ) : (
                        <Button variant="secondary" onClick={() => setRevealed(true)}>
                            Показать термин
                        </Button>
                    )}
                    <div className={s['deck-detail__actions']}>
                        <Button variant="secondary" disabled={previewBusy} onClick={finishPreview}>
                            Завершить просмотр
                        </Button>
                        <Button
                            variant="primary"
                            disabled={!revealed || previewBusy}
                            onClick={showNextCard}
                        >
                            Следующая карточка
                        </Button>
                    </div>
                </section>
            )}
            {studyDone !== undefined && (
                <Alert tone="success" title="Просмотр завершён">
                    Вы перебрали все {studyDone} карточек по одному разу.
                </Alert>
            )}
            <section className={s['deck-detail__cards']}>
                <h2>Карточки</h2>
                {item.cards.length ? (
                    <ListGroup>
                        {item.cards.map((card) => (
                            <ListRow
                                key={card.card_id}
                                title={card.term || '—'}
                                subtitle={card.translation || '—'}
                                meta={String(card.position).padStart(2, '0')}
                                trailing={
                                    owned ? (
                                        <Button
                                            variant="danger"
                                            size="sm"
                                            disabled={action.busy}
                                            onClick={() =>
                                                void action.run(() =>
                                                    decks.removeCard(deckId, card.card_id),
                                                )
                                            }
                                        >
                                            Удалить
                                        </Button>
                                    ) : undefined
                                }
                            />
                        ))}
                    </ListGroup>
                ) : (
                    <EmptyState
                        compact
                        title="Карточек пока нет"
                        description={
                            owned ? 'Добавьте первую карточку.' : 'Автор пока не добавил карточки.'
                        }
                    />
                )}
                {data.loading && <Loader />}
                {data.error && (
                    <Alert tone="danger" action={<Button onClick={data.reload}>Повторить</Button>}>
                        {data.error}
                    </Alert>
                )}
                <PageControls meta={item.cards_meta} onChange={setPage} />
            </section>
        </main>
    )
}
