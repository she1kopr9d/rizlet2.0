import { base_api } from './base'

export interface PublicProfile {
  username: string
}

export function get_public_profile(username: string): Promise<PublicProfile> {
  return base_api.get<PublicProfile>(`/profiles/${encodeURIComponent(username)}`)
}
