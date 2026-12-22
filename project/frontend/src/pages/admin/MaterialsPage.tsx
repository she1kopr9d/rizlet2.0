import { PagedList } from '../../components/ui/PagedList'
import { PageControls } from '../../components/ui/PageControls'
import { useCallback, useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router-dom'
import {
    Alert,
    Button,
    EmptyState,
    Field,
    ListGroup,
    ListRow,
    Loader,
    Pagination,
    Select,
    Switch,
} from '../../components/ui'
import { deckDirection } from '../../lib/deck-languages'
import { useResource } from '../../hooks/useResource'
import { useSessionProfile } from '../../hooks/useSessionProfile'
import {
    getCatalog,
    deckPage,
    createDeck,
    saveTag,
    getDeck,
    removeDeck,
    addCard,
    attachTag,
} from '../../services/admin/materials-service'
import { EditForm, TextField } from './EducationForms'
import { field } from './form-data'
import s from './Admin.module.css'

export default function MaterialsPage() {
    const catalog = useResource(getCatalog)
    const [page, setPage] = useState(1)
    const load = useCallback((signal: AbortSignal) => deckPage(page, signal), [page])
    const decks = useResource(load)
    const editable = useSessionProfile()?.permissions.includes('content.manage')
    const navigate = useNavigate()
    const data = catalog.data
    const languages = data?.languages.toSorted((a, b) => a.name.localeCompare(b.name, 'ru')) ?? []
    const [showReferences, setShowReferences] = useState(false)
    const [publicDeck, setPublicDeck] = useState(false)
    return (
        <section className={s.section}>
            <header className={s.sectionBar}>
                <div>
                    <h2>Учебные материалы</h2>
                    <p>Словари и карточки</p>
                </div>
                <Button onClick={() => setShowReferences((value) => !value)}>
                    {showReferences ? 'Скрыть справочники' : 'Языки и темы'}
                </Button>
            </header>
            {(catalog.error || decks.error) && (
                <Alert tone="danger">{catalog.error || decks.error}</Alert>
            )}
            {(catalog.loading || decks.loading) && <Loader />}
            {editable && data && (
                <EditForm
                    title="Новый словарь"
                    label="Создать словарь"
                    reload={decks.reload}
                    save={async (form) => {
                        const id = await createDeck({
                            title: field(form, 'title'),
                            creator_id: Number(field(form, 'creator_id')),
                            source_code: field(form, 'source_code'),
                            target_code: field(form, 'target_code'),
                            is_public: field(form, 'is_public') === 'true',
                        })
                        navigate('/admin/materials/' + id)
                    }}
                >
                    <TextField name="title" label="Название" maxLength={255} />
                    <TextField name="creator_id" label="ID создателя" type="number" min={1} />
                    {(
                        [
                            ['source_code', 'Изучаемый язык (термин)'],
                            ['target_code', 'Язык перевода'],
                        ] as const
                    ).map(([name, label]) => (
                        <Field label={label} key={name}>
                            <Select name={name} required defaultValue="">
                                <option value="" disabled>
                                    Выберите язык
                                </option>
                                {languages.map((language) => (
                                    <option key={language.code} value={language.code}>
                                        {language.name}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                    ))}
                    <input type="hidden" name="is_public" value={publicDeck ? 'true' : 'false'} />
                    <Switch
                        checked={publicDeck}
                        onChange={setPublicDeck}
                        label="Публичный словарь"
                        description="Словарь появится в каталоге для других пользователей."
                    />
                </EditForm>
            )}
            {decks.data &&
                (decks.data.data.length ? (
                    <>
                        <ListGroup>
                            {decks.data.data.map((deck) => (
                                <Link
                                    className={s.userLink}
                                    key={deck.deck_id}
                                    to={String(deck.deck_id)}
                                >
                                    <ListRow
                                        title={deck.title}
                                        subtitle={`${deckDirection(deck)} · создатель №${deck.creator_id}`}
                                        meta={deck.is_public ? 'Публичный' : 'Личный'}
                                        chevron
                                    />
                                </Link>
                            ))}
                        </ListGroup>
                        {decks.data.meta.total_pages > 1 && (
                            <Pagination
                                page={page}
                                pages={decks.data.meta.total_pages}
                                onChange={setPage}
                            />
                        )}
                    </>
                ) : (
                    <EmptyState compact title="Словарей пока нет" />
                ))}
            {showReferences && data && (
                <section className={s.referenceGrid}>
                    <div className={s.referenceCard}>
                        <div className={s.referenceHeading}>
                            <h3>Языки</h3>
                            <span>{languages.length}</span>
                        </div>
                        <PagedList items={languages}>
                            {(rows) => (
                                <div className={s.languageList}>
                                    {rows.map((language) => (
                                        <div className={s.languageRow} key={language.code}>
                                            <span className={s.languageCode}>
                                                {language.code.toUpperCase()}
                                            </span>
                                            <span>{language.name}</span>
                                            <span className={s.languageNative}>
                                                {language.native_name}
                                            </span>
                                        </div>
                                    ))}
                                </div>
                            )}
                        </PagedList>
                    </div>
                    <div className={s.referenceCard}>
                        <div className={s.referenceHeading}>
                            <h3>Темы каталога</h3>
                            <span>{data.tags.length}</span>
                        </div>
                        <PagedList items={data.tags}>
                            {(rows) => (
                                <div className={s.tagList}>
                                    {data.tags.length ? (
                                        rows.map((tag) => (
                                            <span className={s.referenceTag} key={tag.slug}>
                                                {tag.name}
                                            </span>
                                        ))
                                    ) : (
                                        <p>Пока нет тем</p>
                                    )}
                                </div>
                            )}
                        </PagedList>
                        {editable && (
                            <EditForm
                                title="Добавить тему"
                                label="Добавить"
                                reload={catalog.reload}
                                reset
                                save={(form) =>
                                    saveTag({
                                        slug: field(form, 'slug'),
                                        name: field(form, 'name'),
                                    })
                                }
                            >
                                <TextField name="slug" label="Код темы" maxLength={80} />
                                <TextField name="name" label="Название" maxLength={100} />
                            </EditForm>
                        )}
                    </div>
                </section>
            )}
        </section>
    )
}

export function MaterialDetailPage() {
    const { id } = useParams()
    const navigate = useNavigate()
    const [page, setPage] = useState(1)
    const [deleting, setDeleting] = useState(false)
    const [deleteError, setDeleteError] = useState('')
    const load = useCallback((signal: AbortSignal) => getDeck(id, page, signal), [id, page])
    const resource = useResource(load, { keepPreviousFor: id })
    const catalog = useResource(getCatalog)
    const editable = useSessionProfile()?.permissions.includes('content.manage')
    const data = resource.data
    return (
        <section className={s.section}>
            <Link to="/admin/materials">Все словари</Link>
            {resource.loading && <Loader />}
            {resource.error && <Alert tone="danger">{resource.error}</Alert>}
            {data && (
                <>
                    <header className={s.sectionBar}>
                        <div>
                            <h2>{data.deck.title}</h2>
                            <p>
                                {deckDirection(data.deck)} · Подписчиков {data.subscriber_count} ·
                                Создатель №{data.deck.creator_id}
                                {data.deck.owner_id !== data.deck.creator_id && (
                                    <> · Владелец №{data.deck.owner_id}</>
                                )}
                            </p>
                        </div>
                        {editable && (
                            <Button
                                variant="danger"
                                loading={deleting}
                                onClick={async () => {
                                    if (
                                        !window.confirm(
                                            `Удалить словарь «${data.deck.title}»? Его карточки и связанное обучение будут удалены.`,
                                        )
                                    )
                                        return
                                    setDeleteError('')
                                    setDeleting(true)
                                    try {
                                        await removeDeck(id)
                                        navigate('/admin/materials')
                                    } catch (reason) {
                                        setDeleteError(
                                            reason instanceof Error
                                                ? reason.message
                                                : 'Не удалось удалить словарь',
                                        )
                                        setDeleting(false)
                                    }
                                }}
                            >
                                Удалить словарь
                            </Button>
                        )}
                    </header>
                    {deleteError && (
                        <Alert tone="danger" title="Не удалось удалить словарь">
                            {deleteError}
                        </Alert>
                    )}
                    <PagedList items={data.tags}>
                        {(rows) => (
                            <div className={s.chips}>
                                {rows.map((t) => (
                                    <span key={t.slug}>{t.name}</span>
                                ))}
                            </div>
                        )}
                    </PagedList>
                    {data.cards.length ? (
                        <ListGroup>
                            {data.cards.map((card) => (
                                <ListRow
                                    key={card.card_id}
                                    title={card.term ?? 'Нет текстового термина'}
                                    subtitle={card.translation ?? 'Нет текстового перевода'}
                                    meta={`№${card.position}`}
                                />
                            ))}
                        </ListGroup>
                    ) : (
                        <EmptyState
                            compact
                            title={
                                page === 1
                                    ? 'Добавьте первую карточку'
                                    : 'На этой странице нет карточек'
                            }
                        />
                    )}
                    <PageControls meta={data.cards_meta} onChange={setPage} />
                    {editable && (
                        <div className={s.grid}>
                            <EditForm
                                title="Новая карточка"
                                label="Добавить карточку"
                                reset
                                reload={resource.reload}
                                save={(form) =>
                                    addCard(id, {
                                        term: field(form, 'term'),
                                        translation: field(form, 'translation'),
                                    })
                                }
                            >
                                <TextField
                                    name="term"
                                    label={`Термин · ${data.deck.source_code.toUpperCase()}`}
                                    maxLength={2000}
                                />
                                <TextField
                                    name="translation"
                                    label={`Перевод · ${data.deck.target_code.toUpperCase()}`}
                                    maxLength={2000}
                                />
                            </EditForm>
                            <EditForm
                                title="Теги словаря"
                                label="Привязать тег"
                                reset
                                reload={resource.reload}
                                save={(form) => attachTag(id, field(form, 'tag'))}
                            >
                                {catalog.error && <Alert tone="danger">{catalog.error}</Alert>}
                                <Field label="Тег">
                                    <Select name="tag" required defaultValue="">
                                        <option value="" disabled>
                                            Выберите тег
                                        </option>
                                        {catalog.data?.tags
                                            .filter(
                                                (tag) =>
                                                    !data.tags.some(
                                                        (assigned) => assigned.slug === tag.slug,
                                                    ),
                                            )
                                            .map((tag) => (
                                                <option key={tag.slug} value={tag.slug}>
                                                    {tag.name}
                                                </option>
                                            ))}
                                    </Select>
                                </Field>
                            </EditForm>
                        </div>
                    )}
                </>
            )}
        </section>
    )
}
