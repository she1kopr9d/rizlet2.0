import { get_auth_client } from '../../../services/_token_service'
import type { PaginationParams } from '../../contracts'
import type { PermissionResponse } from './types'

export const permissions_api = async (
    params: PaginationParams & { role_id?: number; available?: boolean },
    signal?: AbortSignal,
) => (await get_auth_client()).getPage<PermissionResponse>('/admin/permissions', params, signal)
