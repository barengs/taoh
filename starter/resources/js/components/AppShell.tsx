import { useCallback, useEffect } from 'react';

import ErrorPage from '@/pages/Error';
import Welcome from '@/pages/Welcome';
import { matchPluginRoute } from '@/plugins';
import { useAppDispatch, useAppSelector } from '@/store/hooks';
import { fetchAppBootstrap, setPath } from '@/store/slices/appSlice';

export default function AppShell() {
    const dispatch = useAppDispatch();
    const { name, taohVersion, currentPath } = useAppSelector((state) => state.app);

    const navigate = useCallback(
        (path: string) => {
            if (window.location.pathname !== path) {
                window.history.pushState({}, '', path);
            }

            dispatch(setPath(path));
        },
        [dispatch],
    );

    useEffect(() => {
        const handlePopState = () => {
            dispatch(setPath(window.location.pathname || '/'));
        };

        window.addEventListener('popstate', handlePopState);

        return () => window.removeEventListener('popstate', handlePopState);
    }, [dispatch]);

    useEffect(() => {
        if (!taohVersion) {
            void dispatch(fetchAppBootstrap());
        }
    }, [dispatch, taohVersion]);

    const pluginRoute = matchPluginRoute(currentPath);

    useEffect(() => {
        if (currentPath === '/') {
            document.title = name;
        } else if (pluginRoute) {
            document.title = `${pluginRoute.title} · ${name}`;
        } else {
            document.title = `404 · ${name}`;
        }
    }, [currentPath, name, pluginRoute]);

    if (currentPath === '/') {
        return <Welcome />;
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
