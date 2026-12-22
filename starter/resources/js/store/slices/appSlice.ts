import { createAsyncThunk, createSlice, type PayloadAction } from '@reduxjs/toolkit';

import { apiRequest } from '@/services/api';
import type { ApiVersionResponse, AppBootstrap, PluginMeta } from '@/types/app';

export interface AppState {
    name: string;
    taohVersion: string;
    environment: string;
    status: string | null;
    plugins: PluginMeta[];
    currentPath: string;
    syncStatus: 'idle' | 'loading' | 'succeeded' | 'failed';
    lastSyncedAt: string | null;
    error: string | null;
}

function getInitialBootstrap(): AppBootstrap {
    if (typeof window !== 'undefined' && window.__APP_BOOTSTRAP__) {
        return window.__APP_BOOTSTRAP__;
    }

    return {
        name: 'Taoh',
        taohVersion: '',
        environment: 'local',
        status: null,
        plugins: [],
    };
}

function getInitialPath(): string {
    if (typeof window === 'undefined') {
        return '/';
    }

    return window.location.pathname || '/';
}

const initialBootstrap = getInitialBootstrap();

const initialState: AppState = {
    name: initialBootstrap.name,
    taohVersion: initialBootstrap.taohVersion,
    environment: initialBootstrap.environment,
    status: initialBootstrap.status,
    plugins: initialBootstrap.plugins,
    currentPath: getInitialPath(),
    syncStatus: 'idle',
    lastSyncedAt: null,
    error: null,
};

export const fetchAppBootstrap = createAsyncThunk<AppBootstrap>('app/fetchBootstrap', async () =>
    apiRequest<AppBootstrap>('/api/bootstrap'),
);

export const fetchApiVersion = createAsyncThunk<ApiVersionResponse>('app/fetchVersion', async () =>
    apiRequest<ApiVersionResponse>('/api/version'),
);

const appSlice = createSlice({
    name: 'app',
    initialState,
    reducers: {
        setPath(state, action: PayloadAction<string>) {
            state.currentPath = action.payload || '/';
        },
        setStatus(state, action: PayloadAction<string | null>) {
            state.status = action.payload;
        },
        clearError(state) {
            state.error = null;
        },
    },
    extraReducers: (builder) => {
        builder
            .addCase(fetchAppBootstrap.pending, (state) => {
                state.syncStatus = 'loading';
                state.error = null;
            })
            .addCase(fetchAppBootstrap.fulfilled, (state, action) => {
                state.name = action.payload.name;
                state.taohVersion = action.payload.taohVersion;
                state.environment = action.payload.environment;
                state.status = action.payload.status;
                state.plugins = action.payload.plugins;
                state.syncStatus = 'succeeded';
                state.lastSyncedAt = new Date().toISOString();
            })
            .addCase(fetchAppBootstrap.rejected, (state, action) => {
                state.syncStatus = 'failed';
                state.error = action.error.message ?? 'Failed to synchronize application state.';
            })
            .addCase(fetchApiVersion.fulfilled, (state, action) => {
                state.taohVersion = action.payload.taoh;
            });
    },
});

export const { setPath, setStatus, clearError } = appSlice.actions;

export default appSlice.reducer;
