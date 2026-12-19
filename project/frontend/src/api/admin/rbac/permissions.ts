import { get_auth_client } from '../../../services/_token_service';
import type { PageLoader } from '../../contracts';
import type { PermissionResponse } from './types';

export const permissions_api: PageLoader<PermissionResponse> = async (params, signal) =>
  (await get_auth_client()).getPage<PermissionResponse>('/admin/permissions', params, signal);
