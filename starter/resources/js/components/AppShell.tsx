import { useEffect } from 'react';

import { DevDebugbar } from '@/components/DevDebugbar';
import { DevErrorOverlay } from '@/components/DevErrorOverlay';
import { ToastContainer } from '@/components/ui/ToastContainer';
import { I18nProvider } from '@/i18n';
import SystemMonitor from '@/pages/admin/Monitor';
import RbacAdmin from '@/pages/admin/Rbac';
import ForgotPassword from '@/pages/auth/ForgotPassword';
import Login from '@/pages/auth/Login';
import Register from '@/pages/auth/Register';
import ResetPassword from '@/pages/auth/ResetPassword';
import VerifyEmail from '@/pages/auth/VerifyEmail';
import Dashboard from '@/pages/Dashboard';
import DevMail from '@/pages/dev/DevMail';
import ErrorPage from '@/pages/Error';
import ProfileSettings from '@/pages/settings/Profile';
import Welcome from '@/pages/Welcome';
import { matchPluginRoute } from '@/plugins';
import { matchRoute, ProtectedRoute, RouterProvider, useNavigate } from '@/router';
import { useAppDispatch, useAppSelector } from '@/store/hooks';
import { fetchAppBootstrap } from '@/store/slices/appSlice';
import { fetchCurrentUser } from '@/store/slices/authSlice';

function RoutedViews() {
    const dispatch = useAppDispatch();
    const navigate = useNavigate();
    const { name, taohVersion, currentPath } = useAppSelector((state) => state.app);
    const { initialized } = useAppSelector((state) => state.auth);

    useEffect(() => {
        if (!taohVersion) {
            void dispatch(fetchAppBootstrap());
        }
    }, [dispatch, taohVersion]);

    useEffect(() => {
        if (!initialized) {
            void dispatch(fetchCurrentUser());
        }
    }, [dispatch, initialized]);

    const pluginRoute = matchPluginRoute(currentPath);

    useEffect(() => {
        if (currentPath === '/') {
            document.title = name;
        } else if (matchRoute('/login', currentPath)) {
            document.title = `Login · ${name}`;
        } else if (matchRoute('/register', currentPath)) {
            document.title = `Register · ${name}`;
        } else if (matchRoute('/forgot-password', currentPath)) {
            document.title = `Lupa Password · ${name}`;
        } else if (matchRoute('/reset-password', currentPath)) {
            document.title = `Reset Password · ${name}`;
        } else if (matchRoute('/verify-email', currentPath)) {
            document.title = `Verifikasi Email · ${name}`;
        } else if (import.meta.env.DEV && matchRoute('/dev/mail', currentPath)) {
            document.title = `Dev Mail · ${name}`;
        } else if (matchRoute('/dashboard', currentPath)) {
            document.title = `Dashboard · ${name}`;
        } else if (matchRoute('/settings/profile', currentPath)) {
            document.title = `Profil · ${name}`;
        } else if (matchRoute('/admin/rbac', currentPath)) {
            document.title = `RBAC · ${name}`;
        } else if (matchRoute('/admin/monitor', currentPath)) {
            document.title = `Monitor · ${name}`;
        } else if (pluginRoute) {
            document.title = `${pluginRoute.title} · ${name}`;
        } else {
            document.title = `404 · ${name}`;
        }
    }, [currentPath, name, pluginRoute]);

    if (currentPath === '/') {
        return <Welcome />;
    }

    if (matchRoute('/login', currentPath)) {
        return <Login />;
    }

    if (matchRoute('/register', currentPath)) {
        return <Register />;
    }

    if (matchRoute('/forgot-password', currentPath)) {
        return <ForgotPassword />;
    }

    if (matchRoute('/reset-password', currentPath)) {
        return <ResetPassword />;
    }

    if (matchRoute('/verify-email', currentPath)) {
        return <VerifyEmail />;
    }

    if (import.meta.env.DEV && matchRoute('/dev/mail', currentPath)) {
        return <DevMail />;
    }

    if (matchRoute('/dashboard', currentPath)) {
        return (
            <ProtectedRoute>
                <Dashboard />
            </ProtectedRoute>
        );
    }

    if (matchRoute('/settings/profile', currentPath)) {
        return (
            <ProtectedRoute>
                <ProfileSettings />
            </ProtectedRoute>
        );
    }

    if (matchRoute('/admin/rbac', currentPath)) {
        return (
            <ProtectedRoute>
                <RbacAdmin />
            </ProtectedRoute>
        );
    }

    if (matchRoute('/admin/monitor', currentPath)) {
        return (
            <ProtectedRoute>
                <SystemMonitor />
            </ProtectedRoute>
        );
    }

    if (pluginRoute) {
        const PluginComponent = pluginRoute.component;
        return <PluginComponent onNavigate={navigate} />;
    }

    return (
        <ErrorPage
            error={{ status: 404, message: 'Not Found' }}
            onNavigateHome={() => {
                navigate('/');
            }}
        />
    );
}

export default function AppShell() {
    return (
        <I18nProvider>
            <RouterProvider>
                <RoutedViews />
                <ToastContainer />
                {import.meta.env.DEV && <DevDebugbar />}
                {import.meta.env.DEV && <DevErrorOverlay />}
            </RouterProvider>
        </I18nProvider>
    );
}
