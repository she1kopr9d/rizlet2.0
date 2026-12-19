import { Routes, Route, Navigate, useParams } from 'react-router-dom'

import LoginPage from './pages/auth/Login'
import RegisterPage from './pages/auth/Register'
// import ForgotPasswordPage from './pages/auth/ForgotPassword'
import NotFoundPage from './pages/NotFoundPage'
import CheckEmailPage from './pages/auth/CheckEmailPage'
import VerifyEmailPage from './pages/auth/VerifyEmailPage'
import TwoFactorPage from './pages/auth/TwoFactor'
import DashboardPage from './pages/auth/DashboardPage'
import SessionsPage from './pages/auth/SessionsPage'
import PublicProfilePage from './pages/PublicProfilePage'
import PermissionsPage from './features/rbac/pages/PermissionsPage'
import RolesPage from './features/rbac/pages/RolesPage'
import RoleDetailPage from './features/rbac/pages/RoleDetailPage'
import AdminLayout from './features/admin/AdminLayout'
import UsersPage from './features/admin/UsersPage'
import UserDetailPage from './features/admin/UserDetailPage'
import AppLayout from './layout/AppLayout'

function PublicProfileRoute() {
    const { username = '' } = useParams()
    return <PublicProfilePage key={username} username={username} />
}

function LegacyAdminPath({ section }: { section: 'roles' | 'users' }) {
    const { id } = useParams()
    return <Navigate to={'/admin/' + section + '/' + encodeURIComponent(id ?? '')} replace />
}

export default function App() {
    return (
        <>
            <Routes>
                <Route path="/register" element={<RegisterPage />} />
                <Route path="/check-email" element={<CheckEmailPage />} />
                <Route path="/verify-email" element={<VerifyEmailPage />} />
                <Route path="/login" element={<LoginPage />} />
                <Route path="/2fa" element={<TwoFactorPage />} />
                <Route element={<AppLayout />}>
                    <Route path="/" element={<Navigate to="/profile" replace />} />
                    <Route path="/profile" element={<DashboardPage />} />
                    <Route path="/settings/sessions" element={<SessionsPage />} />
                    <Route path="/:username" element={<PublicProfileRoute />} />
                    <Route path="/admin" element={<AdminLayout />}>
                        <Route path="users" element={<UsersPage />} />
                        <Route path="users/:id" element={<UserDetailPage />} />
                        <Route path="roles" element={<RolesPage />} />
                        <Route path="roles/:id" element={<RoleDetailPage />} />
                        <Route path="permissions" element={<PermissionsPage />} />
                    </Route>
                    <Route path="/rbac/permissions" element={<Navigate to="/admin/permissions" replace />} />
                    <Route path="/rbac/roles" element={<Navigate to="/admin/roles" replace />} />
                    <Route path="/rbac/roles/:id" element={<LegacyAdminPath section="roles" />} />
                    <Route path="/rbac/users/:id/roles" element={<LegacyAdminPath section="users" />} />
                </Route>
                {/* <Route path="/forgot-password" element={<ForgotPasswordPage />} /> */}
                <Route path="*" element={<NotFoundPage />} />
            </Routes>
        </>
    )
}