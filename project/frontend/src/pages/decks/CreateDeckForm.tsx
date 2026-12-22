import { PagedList } from '../../components/ui/PagedList'
import { useState } from 'react'
import { FileUp } from 'lucide-react'
import { Alert, Button, Field, Input, Select, Switch, Textarea } from '../../components/ui'
import type { CreateDeckInput, Language } from '../../services/decks/types'
import { parseDeckImport, type ImportedDeck } from '../../services/decks/import'
import s from './Decks.module.css'

export function CreateDeckForm({
    languages,
    cancel,
    onSubmit,
}: {
    languages: Language[]
    cancel: () => void
    onSubmit: (input: CreateDeckInput) => Promise<void>
}) {
    const [error, setError] = useState('')
    const [busy, setBusy] = useState(false)
    const [tags, setTags] = useState<string[]>([])
    const [tagDraft, setTagDraft] = useState('')
    const [publicDeck, setPublicDeck] = useState(false)
    const [bulk, setBulk] = useState(false)
    const [sourceText, setSourceText] = useState('')
    const [parsed, setParsed] = useState<ImportedDeck>()
    const [parseError, setParseError] = useState('')
    const [title, setTitle] = useState('')
    const [source, setSource] = useState('')
    const [target, setTarget] = useState('')
    const sortedLanguages = languages.toSorted((a, b) => a.name.localeCompare(b.name, 'ru'))
    function addTags(raw = tagDraft) {
        const additions = raw
            .split(',')
            .map((value) => value.trim().replace(/^#+/, ''))
            .filter(Boolean)
        setTags((current) => [
            ...current,
            ...additions.filter(
                (value) =>
                    !current.some((old) => old.toLocaleLowerCase() === value.toLocaleLowerCase()),
            ),
        ])
        setTagDraft('')
    }
    function readImport(text: string, fileName = '') {
        setSourceText(text)
        try {
            const result = parseDeckImport(text, fileName)
            setParsed(result)
            setParseError('')
            if (result.title) setTitle((current) => current || result.title || '')
            if (result.source_code) setSource(result.source_code)
            if (result.target_code) setTarget(result.target_code)
        } catch (reason) {
            setParsed(undefined)
            setParseError(
                reason instanceof Error ? reason.message : 'Не удалось распознать карточки',
            )
        }
    }
    async function chooseFile(file?: File) {
        if (!file) return
        if (file.size > 5 * 1024 * 1024) {
            setParseError('Размер файла не должен превышать 5 МБ.')
            return
        }
        if (!/\.(lexi|txt|csv|tsv)$/i.test(file.name)) {
            setParseError('Поддерживаются файлы .lexi, .txt, .csv и .tsv.')
            return
        }
        readImport(await file.text(), file.name)
    }
    async function submit(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault()
        const form = new FormData(event.currentTarget)
        setError('')
        setBusy(true)
        try {
            const cards = bulk
                ? parseDeckImport(sourceText).cards
                : [
                      {
                          term: String(form.get('term') || '').trim(),
                          translation: String(form.get('translation') || '').trim(),
                      },
                  ]
            await onSubmit({
                title: String(form.get('title') || '').trim(),
                source_code: String(form.get('source') || ''),
                target_code: String(form.get('target') || ''),
                is_public: publicDeck,
                tags: [
                    ...tags,
                    ...tagDraft
                        .split(',')
                        .map((value) => value.trim().replace(/^#+/, ''))
                        .filter(Boolean),
                ],
                cards,
            })
        } catch (reason) {
            setError(reason instanceof Error ? reason.message : 'Не удалось создать словарь')
        } finally {
            setBusy(false)
        }
    }
    return (
        <form className={s['deck-form']} onSubmit={submit}>
            <div className={s['deck-form__header']}>
                <h2>Новый словарь</h2>
                <Button type="button" onClick={cancel}>
                    Отмена
                </Button>
            </div>
            <Field label="Название" htmlFor="new-title">
                <Input
                    id="new-title"
                    name="title"
                    value={title}
                    onChange={(event) => setTitle(event.target.value)}
                    maxLength={255}
                    required
                    placeholder="Например, английский для путешествий"
                />
            </Field>
            <div className={s['deck-form__columns']}>
                <Field label="Изучаемый язык (термин)" htmlFor="new-source">
                    <Select
                        id="new-source"
                        name="source"
                        value={source}
                        onChange={(event) => setSource(event.target.value)}
                        required
                    >
                        <option value="" disabled>
                            Выберите язык
                        </option>
                        {sortedLanguages.map((x) => (
                            <option key={x.code} value={x.code}>
                                {x.name}
                            </option>
                        ))}
                    </Select>
                </Field>
                <Field label="Язык перевода" htmlFor="new-target">
                    <Select
                        id="new-target"
                        name="target"
                        value={target}
                        onChange={(event) => setTarget(event.target.value)}
                        required
                    >
                        <option value="" disabled>
                            Выберите язык
                        </option>
                        {sortedLanguages.map((x) => (
                            <option key={x.code} value={x.code}>
                                {x.name}
                            </option>
                        ))}
                    </Select>
                </Field>
            </div>
            <div className={s['deck-form__import-mode']}>
                <Button
                    type="button"
                    variant={!bulk ? 'primary' : 'secondary'}
                    onClick={() => setBulk(false)}
                >
                    Одна карточка
                </Button>
                <Button
                    type="button"
                    variant={bulk ? 'primary' : 'secondary'}
                    iconLeft={<FileUp size={15} />}
                    onClick={() => setBulk(true)}
                >
                    Вставить список или файл
                </Button>
            </div>
            {bulk ? (
                <>
                    <Field
                        label="Список карточек"
                        hint="Вставьте экспорт Quizlet или пары термин–перевод через табуляцию, запятую, точку с запятой или тире."
                        htmlFor="new-bulk-cards"
                    >
                        <Textarea
                            id="new-bulk-cards"
                            value={sourceText}
                            onChange={(event) => readImport(event.target.value)}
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
                                void chooseFile(event.target.files?.[0])
                                event.target.value = ''
                            }}
                        />
                    </label>
                    {parseError && (
                        <Alert tone="warning" title="Проверьте источник">
                            {parseError}
                        </Alert>
                    )}
                    {parsed && (
                        <div className={s['deck-form__import-preview']}>
                            <strong>
                                Распознано: {parsed.cards.length} карточек · {parsed.format}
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
                            {parsed.cards.length > 3 && (
                                <small>и ещё {parsed.cards.length - 3}</small>
                            )}
                        </div>
                    )}
                </>
            ) : (
                <div className={s['deck-form__columns']}>
                    <Field label="Термин" hint="Слово на изучаемом языке." htmlFor="new-term">
                        <Input
                            id="new-term"
                            name="term"
                            required
                            maxLength={2000}
                            placeholder="Например, travel"
                        />
                    </Field>
                    <Field
                        label="Перевод"
                        hint="Значение на знакомом языке."
                        htmlFor="new-translation"
                    >
                        <Input
                            id="new-translation"
                            name="translation"
                            required
                            maxLength={2000}
                            placeholder="Например, путешествовать"
                        />
                    </Field>
                </div>
            )}
            <Field
                label="Хэштеги"
                hint="Введите любые темы, уровни или ключевые слова; несколько разделяйте запятой."
            >
                <div className={s['deck-form__tag-entry']}>
                    <Input
                        id="new-tags"
                        value={tagDraft}
                        onChange={(event) => setTagDraft(event.target.value)}
                        onKeyDown={(event) => {
                            if (event.key === 'Enter') {
                                event.preventDefault()
                                addTags()
                            }
                        }}
                        placeholder="#A2, путешествия"
                    />
                    <Button type="button" onClick={() => addTags()} disabled={!tagDraft.trim()}>
                        Добавить
                    </Button>
                </div>
                {tags.length > 0 && (
                    <div className={s['deck-tags']}>
                        {tags.map((tag) => (
                            <button
                                type="button"
                                key={tag}
                                onClick={() =>
                                    setTags((current) => current.filter((value) => value !== tag))
                                }
                                aria-label={`Удалить тег ${tag}`}
                            >
                                #{tag} ×
                            </button>
                        ))}
                    </div>
                )}
            </Field>
            <Switch
                checked={publicDeck}
                onChange={setPublicDeck}
                label="Опубликовать в каталоге"
                description="Публичный словарь смогут найти и сохранить другие пользователи."
            />
            {error && <Alert tone="danger">{error}</Alert>}
            <Button type="submit" variant="primary" loading={busy}>
                {bulk ? 'Создать словарь и импортировать карточки' : 'Создать'}
            </Button>
        </form>
    )
}
