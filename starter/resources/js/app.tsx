import '../css/app.css';

import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { Provider } from 'react-redux';

import AppShell from '@/components/AppShell';
import { DevErrorBoundary } from '@/components/DevErrorBoundary';
import { store } from '@/store';
import { fetchAppBootstrap } from '@/store/slices/appSlice';

const rootElement = document.getElementById('root');

if (!rootElement) {
    throw new Error('Root element #root was not found.');
}

createRoot(rootElement).render(
    <StrictMode>
        <DevErrorBoundary>
            <Provider store={store}>
                <AppShell />
            </Provider>
        </DevErrorBoundary>
    </StrictMode>,
);

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('taoh:restarted', (event) => {
        event.preventDefault();
        void store.dispatch(fetchAppBootstrap());
    });
}
