import {
    get_own_activity,
    get_public_activity,
    get_public_decks,
    get_public_profile,
} from '../api/profiles'
import { me_request } from './auth_service'

export {
    avatarUrl,
    changeAvatar,
    type ActivityDay,
    type PublicDeck,
    type PublicProfile,
} from '../api/profiles'

export async function loadProfile(username?: string) {
    const name = username ?? (await me_request()).username
    const [profile, decks] = await Promise.all([get_public_profile(name), get_public_decks(name)])
    return { profile, decks }
}

export async function loadProfileActivity(username?: string) {
    if (username === undefined) return get_own_activity()
    const days = await get_public_activity(username)
    return { days, max_day_streak: 0 }
}
