import { Routes, Route } from 'react-router-dom'

import ShowcasePage from './pages/Showcase'
import LoginPage from './pages/auth/Login'
import RegisterPage from './pages/auth/Register'
// import ForgotPasswordPage from './pages/auth/ForgotPassword'
import NotFoundPage from './pages/NotFoundPage'
import CheckEmailPage from './pages/auth/CheckEmailPage'
import VerifyEmailPage from './pages/auth/VerifyEmailPage'
import TwoFactorPage from './pages/auth/TwoFactor'
import DashboardPage from './pages/auth/DashboardPage'
import PermissionsPage from './features/rbac/pages/PermissionsPage'
import RolesPage from './features/rbac/pages/RolesPage'
import RoleDetailPage from './features/rbac/pages/RoleDetailPage'
import UserRolesPage from './features/rbac/pages/UserRolesPage'
// import { Navigate } from 'react-router-dom'
// import RbacLayout from './layout/RbacLayout'
import AppLayout from './layout/AppLayout'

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
                    <Route path="/showcase" element={<ShowcasePage />} />
                    <Route path="/" element={<DashboardPage />} />
                    <Route path="/rbac/permissions" element={<PermissionsPage />} />
                    <Route path="/rbac/roles" element={<RolesPage />} />
                    <Route path="/rbac/roles/:id" element={<RoleDetailPage />} />
                    <Route path="/rbac/users/:id/roles" element={<UserRolesPage />} />
                </Route>
                {/* <Route path="/forgot-password" element={<ForgotPasswordPage />} /> */}
                <Route path="*" element={<NotFoundPage />} />
            </Routes>
        </>
    )
}