import { useEffect, useRef, useState } from 'react'
import { Link } from 'react-router-dom'
import { BookOpen, Clock3, GraduationCap, Sparkles } from 'lucide-react'
import { Alert, Button, Field, Loader, ProgressBar, Select } from '../../components/ui'
import * as api from './api'
import { useSessionProfile } from '../admin/access'
import s from './LearningPage.module.css'

function duration(seconds: number) {
  const minutes = Math.floor(seconds / 60), rest = seconds % 60
  return minutes ? `${minutes} мин ${rest ? `${rest} сек` : ''}`.trim() : `${rest} сек`
}

export default function LearningPage() {
  const profile = useSessionProfile()
  const [decks, setDecks] = useState<api.Deck[]>([])
  const [modules, setModules] = useState<api.LearnerModule[]>([])
  const [loading, setLoading] = useState(true)
  const [revision, setRevision] = useState(0)
  const [previewRevision, setPreviewRevision] = useState(0)
  const [deckId, setDeckId] = useState('')
  const [preview, setPreview] = useState<api.ModulePreview>()
  const [started, setStarted] = useState<api.StartedModule>()
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const startLocked = useRef(false)

  useEffect(() => {
    const controller = new AbortController()
    void Promise.all([api.listDecks(controller.signal), api.modules(controller.signal)])
      .then(([deckResult, moduleResult]) => { setDecks(deckResult.data); setModules(moduleResult) })
      .catch(reason => { if (!controller.signal.aborted) setError(reason instanceof Error ? reason.message : 'Не удалось загрузить обучение') })
      .finally(() => { if (!controller.signal.aborted) setLoading(false) })
    return () => controller.abort()
  }, [revision])

  useEffect(() => {
    if (!deckId) return
    const controller = new AbortController()
    void api.preview(Number(deckId), controller.signal)
      .then(setPreview)
      .catch(reason => { if (!controller.signal.aborted) setError(reason instanceof Error ? reason.message : 'Не удалось рассчитать план') })
    return () => controller.abort()
  }, [deckId, previewRevision])

  async function begin() {
    if (!preview || startLocked.current) return
    startLocked.current = true
    setBusy(true); setError('')
    try { setStarted(await api.start(Number(deckId))); setModules(await api.modules()) }
    catch (reason) { setError(reason instanceof Error ? reason.message : 'Не удалось создать модуль') }
    finally { startLocked.current = false; setBusy(false) }
  }

  if (loading) return <main className={s.page}><Loader /></main>
  const availableDecks = decks.filter(deck => deck.owner_id === profile?.id || deck.subscribed)
  return <main className={s.page}>
    <header className={s.header}><div><span className={s.eyebrow}>ВАШ СЛЕДУЮЩИЙ ШАГ</span><h1>Обучение</h1><p>Выберите свой словарь или словарь из подписок, чтобы собрать план уроков.</p></div><span className={s.headerIcon}><GraduationCap size={24}/></span></header>
    {error && <><Alert tone="danger" title="Не удалось подготовить обучение">{error}</Alert><Button variant="secondary" onClick={() => { setError(''); setLoading(true); setRevision(value => value + 1); if (deckId) setPreviewRevision(value => value + 1) }}>Повторить загрузку</Button></>}
    {modules.length > 0 && <section className={s.moduleList}><h2>Мои учебные планы</h2>{modules.map(module => {
      const completed = module.lessons.filter(lesson => lesson.completed).length
      const total = module.lessons.length
      const percent = total ? Math.round(completed / total * 100) : 0
      return <Link className={s.moduleLink} key={module.module_id} to={`/learning/modules/${module.module_id}`}><span className={s.moduleInfo}><strong>{module.title}</strong><small>{completed} из {total} уроков · {percent}%</small><ProgressBar className={s.moduleProgress} value={completed} max={total || 1} size="sm" tone={percent === 100 ? 'success' : 'accent'} label={`Прогресс ${module.title}: ${percent}%`}/></span><span className={s.moduleOpen}>Открыть →</span></Link>
    })}</section>}
    <section className={s.panel}><Field label="Словарь для обучения" htmlFor="learning-deck"><Select id="learning-deck" value={deckId} onChange={event => { setDeckId(event.target.value); setPreview(undefined); setStarted(undefined); setError('') }}><option value="">Выберите словарь</option>{availableDecks.map(deck => <option key={deck.deck_id} value={deck.deck_id} disabled={deck.used_in_learning}>{deck.title} · {deck.card_count} карточек{deck.subscribed && deck.owner_id !== profile?.id ? ' · подписка' : ''}{deck.used_in_learning ? ' · уже в учебном модуле' : ''}</option>)}</Select></Field>
      {preview && <div className={s.preview}><div className={s.previewHeading}><span><Sparkles size={18}/></span><div><h2>{preview.deck_title}</h2><p>Порог экзамена {Math.round(preview.pass_threshold * 100)}% · ответ до {Math.round(preview.max_answer_seconds)} сек учитывается в оценке</p></div></div><div className={s.metrics}><div><BookOpen size={17}/><strong>{preview.meaning_count}</strong><span>смыслов</span></div><div><Clock3 size={17}/><strong>{duration(preview.estimated_seconds)}</strong><span>примерное время</span></div><div><GraduationCap size={17}/><strong>{preview.iterations}</strong><span>встреч до экзамена</span></div></div><div className={s.lessonPlan}><strong>Уроки</strong><span>{preview.lesson_sizes.map(size => `${size} заданий`).join(' · ')}</span><small>Экзамен: {preview.exam_size} вопросов</small></div>{started ? <Alert tone="success" title="Учебный модуль создан">Модуль №{started.module_id} сохранён. <Link to={`/learning/modules/${started.module_id}`}>Открыть уроки по порядку →</Link></Alert> : <Button variant="primary" loading={busy} onClick={() => void begin()}>Создать план обучения</Button>}</div>}
      {!availableDecks.length && !error && <Alert tone="info" title="Пока нет словарей">Создайте словарь или подпишитесь на публичный словарь, чтобы начать обучение.</Alert>}
    </section>
  </main>
}
