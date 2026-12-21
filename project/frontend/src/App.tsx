import { Suspense, lazy } from 'react'
import DecksPage, { DeckDetailPage } from './features/decks/DecksPage'
import WordsPage from './features/decks/WordsPage'
import LearningPage from './features/learning/LearningPage'
import ExamPage from './features/learning/ExamPage'
import ReviewPage from './features/learning/ReviewPage'
import { LessonPage, LessonPreviewPage, LearningHistoryPage, ModuleCurriculumPage } from './features/learning/CurriculumPages'
import LearningUsersPage from './features/admin/LearningUsersPage'
import MaterialsPage, { MaterialDetailPage } from './features/admin/MaterialsPage'
import AdminLearningPage from './features/admin/LearningPage'
import { Routes, Route, Navigate, useParams } from 'react-router-dom'

import LoginPage from './pages/auth/Login'
import RegisterPage from './pages/auth/Register'
const ForgotPasswordPage = lazy(() => import('./pages/auth/ForgotPassword'))
const ResetPasswordPage = lazy(() => import('./pages/auth/ResetPasswordPage'))
const LegalPage = lazy(() => import('./pages/LegalPage'))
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
import BuildInfoPage from './features/admin/BuildInfoPage'
import AnalyticsPage, { AnalyticsUserPage } from './features/admin/AnalyticsPage'
import TestToolsPage from './features/admin/TestToolsPage'
import UsersPage from './features/admin/UsersPage'
import UserDetailPage from './features/admin/UserDetailPage'
import AppLayout from './layout/AppLayout'

function PublicProfileRoute() {
    const { username = '' } = useParams()
    return <PublicProfilePage key={username} username={username} />
}

function LessonRoute() {
    const { lessonId = '0' } = useParams()
    return <LessonPage key={lessonId} />
}

function LegacyAdminPath({ section }: { section: 'roles' | 'users' }) {
    const { id } = useParams()
    return <Navigate to={'/admin/' + section + '/' + encodeURIComponent(id ?? '')} replace />
}

export default function App() {
    return (
        <>
            <Suspense fallback={null}><Routes>
                <Route path="/register" element={<RegisterPage />} />
                <Route path="/terms" element={<LegalPage />} />
                <Route path="/privacy" element={<LegalPage />} />
                <Route path="/consent" element={<LegalPage />} />
                <Route path="/forgot-password" element={<ForgotPasswordPage />} />
                <Route path="/reset-password" element={<ResetPasswordPage />} />
                <Route path="/check-email" element={<CheckEmailPage />} />
                <Route path="/verify-email" element={<VerifyEmailPage />} />
                <Route path="/login" element={<LoginPage />} />
                <Route path="/2fa" element={<TwoFactorPage />} />
                <Route element={<AppLayout />}>
                    <Route path="/" element={<Navigate to="/decks/browse" replace />} />
                    <Route path="/profile" element={<DashboardPage />} />
                    <Route path="/decks/mine" element={<DecksPage mode="mine" />} />
                    <Route path="/decks/words" element={<WordsPage />} />
                    <Route path="/decks/browse" element={<DecksPage mode="browse" />} />
                    <Route path="/progress" element={<LearningPage />} />
                    <Route path="/learning/modules/:id" element={<ModuleCurriculumPage />} />
                    <Route path="/learning/modules/:id/history" element={<LearningHistoryPage />} />
                    <Route path="/learning/modules/:id/exam" element={<ExamPage />} />
                    <Route path="/review" element={<ReviewPage />} />
                    <Route path="/learning/lessons/:lessonId/preview" element={<LessonPreviewPage />} />
                    <Route path="/learning/lessons/:lessonId" element={<LessonRoute />} />
                    <Route path="/decks/:id" element={<DeckDetailPage />} />
                    <Route path="/settings/sessions" element={<SessionsPage />} />
                    <Route path="/:username" element={<PublicProfileRoute />} />
                    <Route path="/admin" element={<AdminLayout />}>
                        <Route path="reference" element={null} />
                        <Route path="technical" element={null} />
                        <Route path="users" element={<UsersPage />} />
                        <Route path="build-info" element={<BuildInfoPage />} />
                        <Route path="testing" element={<TestToolsPage />} />
                        <Route path="users/:id" element={<UserDetailPage />} />
                        <Route path="roles" element={<RolesPage />} />
                        <Route path="roles/:id" element={<RoleDetailPage />} />
                        <Route path="permissions" element={<PermissionsPage />} />
                        <Route path="materials" element={<MaterialsPage />} />
                        <Route path="materials/:id" element={<MaterialDetailPage />} />
                        <Route path="learning" element={<LearningUsersPage />} />
                        <Route path="learning/:id" element={<AdminLearningPage />} />
                    </Route>
                    <Route path="/admin/analytics" element={<AnalyticsPage />} />
                    <Route path="/admin/analytics/users/:id" element={<AnalyticsUserPage />} />
                    <Route path="/rbac/permissions" element={<Navigate to="/admin/permissions" replace />} />
                    <Route path="/rbac/roles" element={<Navigate to="/admin/roles" replace />} />
                    <Route path="/rbac/roles/:id" element={<LegacyAdminPath section="roles" />} />
                    <Route path="/rbac/users/:id/roles" element={<LegacyAdminPath section="users" />} />
                </Route>
                <Route path="*" element={<NotFoundPage />} />
            </Routes></Suspense>
        </>
    )
}
