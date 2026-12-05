import {
    createBrowserRouter,
    createRoutesFromElements,
    Outlet,
    Route,
    RouterProvider,
} from 'react-router'
import { ErrorPage } from '@/pages/ErrorPage'
import { HomePage } from '@/pages/HomePage'
import { OnboardingPage } from '@/pages/OnboardingPage'

const Layout = () => (
    <main className="mx-auto max-w-3xl p-6">
        <Outlet />
    </main>
)

const router = createBrowserRouter(
    createRoutesFromElements(
        <Route element={<Layout />} errorElement={<ErrorPage />}>
            <Route path="/" element={<HomePage />} />
            <Route path="/onboarding/:id" element={<OnboardingPage />} />
        </Route>,
    ),
)

export const App = () => <RouterProvider router={router} />