import { useOutletContext } from 'react-router-dom'
import type { MeResponse } from '../services/auth_service'

export function useSessionProfile() {
    return useOutletContext<MeResponse | undefined>()
}
