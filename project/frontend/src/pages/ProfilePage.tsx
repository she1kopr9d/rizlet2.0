import { useEffect, useRef, useState } from 'react'
import { BookOpen, CalendarDays, Camera, Flame, Layers3, Sparkles } from 'lucide-react'
import { Link } from 'react-router-dom'
import { Alert, Avatar, Button, Loader, Skeleton } from '../components/ui'
import { me_api } from '../api/auth/me'
import { avatarUrl, changeAvatar, get_public_decks, get_public_profile, type PublicDeck, type PublicProfile } from '../api/profiles'
import s from './ProfilePage.module.css'

type State =
  | { kind: 'loading' }
  | { kind: 'success'; profile: PublicProfile; decks: PublicDeck[] }
  | { kind: 'not_found' }
  | { kind: 'error'; message: string }

export default function ProfilePage({ username }: { username?: string }) {
  const ownProfile = username === undefined
  const picker = useRef<HTMLInputElement>(null)
  const [state, setState] = useState<State>({ kind: 'loading' })
  const [busy, setBusy] = useState(false)
  const [avatarError, setAvatarError] = useState('')

  useEffect(() => {
    let alive = true
    async function load() {
      try {
        const name = username ?? (await me_api()).username
        const [profile, decks] = await Promise.all([get_public_profile(name), get_public_decks(name)])
        if (alive) setState({ kind: 'success', profile, decks })
      } catch (reason) {
        if (!alive) return
        if (reason instanceof Error && /404|не найден/i.test(reason.message)) setState({ kind: 'not_found' })
        else setState({ kind: 'error', message: reason instanceof Error ? reason.message : 'Не удалось загрузить профиль' })
      }
    }
    void load()
    return () => { alive = false }
  }, [username])

  async function updateAvatar(file: File | null) {
    if (busy || state.kind !== 'success') return
    setAvatarError('')
    if (file && (!['image/png', 'image/jpeg'].includes(file.type) || file.size > 2 * 1024 * 1024)) {
      setAvatarError('Выберите PNG или JPEG размером до 2 МБ.')
      return
    }
    setBusy(true)
    try {
      const avatar_asset_id = await changeAvatar(file)
      setState({ ...state, profile: { ...state.profile, avatar_asset_id } })
    } catch (reason) {
      setAvatarError(reason instanceof Error ? reason.message : 'Не удалось изменить фото')
    } finally {
      setBusy(false)
    }
  }

  if (state.kind === 'loading') return <main className={s.page}><Skeleton width="100%" height={230} radius={24} /><div className={s.loadingRow}><Skeleton width={90} height={90} circle /><Skeleton width={240} height={32} /></div><Loader /></main>
  if (state.kind === 'not_found') return <main className={s.page}><Alert tone="warning" title="Профиль не найден">Проверьте никнейм в адресе.</Alert></main>
  if (state.kind === 'error') return <main className={s.page}><Alert tone="danger" title="Не удалось открыть профиль">{state.message}</Alert></main>

  const profile = state.profile
  const joined = new Intl.DateTimeFormat('ru', { month: 'long', year: 'numeric' }).format(new Date(profile.created_at))
  return <main className={s.page}>
    <header className={s.hero}>
      <div className={s.cover}><div className={s.coverGlow} /><span className={s.coverMark}>r</span></div>
      <div className={s.identity}>
        <div className={s.avatarWrap}><Avatar name={profile.display_name} src={avatarUrl(profile.avatar_asset_id)} size={104} />{ownProfile&&<button className={s.avatarEdit} type="button" aria-label="Изменить фото профиля" onClick={()=>picker.current?.click()} disabled={busy}><Camera size={16}/></button>}</div>
        <div className={s.nameBlock}><span className={s.eyebrow}>ПРОФИЛЬ УЧЕНИКА</span><h1>{profile.display_name}</h1><p>@{profile.username}</p></div>
        {ownProfile&&<Button className={s.editButton} variant="secondary" size="sm" loading={busy} onClick={()=>picker.current?.click()}>{profile.avatar_asset_id?'Изменить фото':'Добавить фото'}</Button>}
      </div>
    </header>

    {ownProfile&&<input ref={picker} className={s.fileInput} type="file" accept="image/png,image/jpeg" onChange={event=>{const file=event.target.files?.[0];event.target.value='';if(file)void updateAvatar(file)}} />}
    {avatarError&&<Alert tone="danger" title="Фото не изменено">{avatarError}</Alert>}

    <div className={s.layout}>
      <section className={s.dictionarySection}>
        <div className={s.sectionHead}><h2>{ownProfile?'Мои словари':'Словари пользователя'}</h2><span className={s.count}>{profile.public_deck_count}</span></div>
        {state.decks.length ? <div className={s.deckGrid}>{state.decks.map(deck=><Link className={s.deckCard} key={deck.deck_id} to={`/decks/${deck.deck_id}`}>
          <span className={s.deckLanguages}>{deck.source_code.toUpperCase()} <span>→</span> {deck.target_code.toUpperCase()}</span><h3>{deck.title}</h3><span className={s.deckMeta}><BookOpen size={14}/>{deck.card_count} карточек</span>
          {deck.tags&&<div className={s.tags}>{deck.tags.split(', ').slice(0,3).map(tag=><span key={tag}>#{tag}</span>)}</div>}
        </Link>)}</div> : <div className={s.empty}><div className={s.emptyIcon}><BookOpen size={21}/></div><h3>Публичных словарей пока нет</h3><p>{ownProfile?'Опубликуйте словарь, чтобы он появился в профиле.':'Автор пока не поделился словарями.'}</p>{ownProfile&&<Link to="/decks/mine">Открыть мои словари <span>→</span></Link>}</div>}
      </section>

      <aside className={s.statsCard}>
        <div className={s.statsTitle}><span className={s.statsIcon}><Sparkles size={17}/></span><div><span className={s.eyebrow}>ПРОГРЕСС</span><h2>На Rizlet</h2></div></div>
        <div className={s.stat}><span className={s.statIcon}><Layers3 size={17}/></span><div><strong>{profile.public_deck_count}</strong><span>публичных словарей</span></div></div>
        <div className={s.stat}><span className={s.statIcon}><BookOpen size={17}/></span><div><strong>{profile.public_card_count}</strong><span>карточек опубликовано</span></div></div>
        <div className={s.stat}><span className={s.statIcon}><Flame size={17}/></span><div><strong>{profile.day_streak}</strong><span>дней подряд</span></div></div>
        <div className={s.joined}><CalendarDays size={15}/><span>На Rizlet с {joined}</span></div>
        {busy&&<span className={s.saving} role="status"><Loader size={13}/>Сохраняем фото</span>}
      </aside>
    </div>
  </main>
}
