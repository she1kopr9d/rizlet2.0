import { usersApi } from '../../api/admin/users'

export const {
    list: listUsers,
    get: getUser,
    updateEmail: updateUserEmail,
    delete: deleteUser,
} = usersApi
export type { AdminUser } from '../../api/admin/users'
