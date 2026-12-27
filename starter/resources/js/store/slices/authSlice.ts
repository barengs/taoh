import { createAsyncThunk, createSlice } from '@reduxjs/toolkit';

import { ApiError, apiRequest } from '@/services/api';
import { clearAccess, setAccess } from '@/store/slices/rbacSlice';

export interface AuthUser {
    id: number;
    name: string;
    email: string;
    emailVerified?: boolean;
}

export interface AuthSessionPayload {
    user: AuthUser | null;
    roles: string[];
    permissions: string[];
}

export interface LoginPayload {
    email: string;
    password: string;
    remember?: boolean;
}

export interface RegisterPayload {
    name: string;
    email: string;
    password: string;
    password_confirmation: string;
}

export interface SerializedApiError {
    status: number;
    message: string;
    payload?: unknown;
}

export interface AuthState {
    user: AuthUser | null;
    initialized: boolean;
    status: 'idle' | 'loading' | 'succeeded' | 'failed';
    error: string | null;
}

const initialState: AuthState = {
    user: null,
    initialized: false,
    status: 'idle',
    error: null,
};

function serializeError(error: unknown): SerializedApiError {
    if (error instanceof ApiError) {
        return { status: error.status, message: error.message, payload: error.payload };
    }
    if (error instanceof Error) {
        return { status: 0, message: error.message };
    }
    return { status: 0, message: 'Unexpected authentication error.' };
}

export const fetchCurrentUser = createAsyncThunk<AuthSessionPayload, void, { rejectValue: SerializedApiError }>(
    'auth/fetchCurrentUser',
    async (_, { dispatch, rejectWithValue }) => {
        try {
            const session = await apiRequest<AuthSessionPayload>('/api/auth/me');
            if (session.user) {
                dispatch(setAccess({ roles: session.roles, permissions: session.permissions }));
            } else {
                dispatch(clearAccess());
            }
            return session;
        } catch (error) {
            return rejectWithValue(serializeError(error));
        }
    },
);

export const loginUser = createAsyncThunk<AuthSessionPayload, LoginPayload, { rejectValue: SerializedApiError }>(
    'auth/login',
    async (credentials, { dispatch, rejectWithValue }) => {
        try {
            const session = await apiRequest<AuthSessionPayload>('/api/auth/login', {
                method: 'POST',
                body: JSON.stringify(credentials),
            });
            dispatch(setAccess({ roles: session.roles, permissions: session.permissions }));
            return session;
        } catch (error) {
            return rejectWithValue(serializeError(error));
        }
    },
);

export const registerUser = createAsyncThunk<AuthSessionPayload, RegisterPayload, { rejectValue: SerializedApiError }>(
    'auth/register',
    async (payload, { dispatch, rejectWithValue }) => {
        try {
            const session = await apiRequest<AuthSessionPayload>('/api/auth/register', {
                method: 'POST',
                body: JSON.stringify(payload),
            });
            dispatch(setAccess({ roles: session.roles, permissions: session.permissions }));
            return session;
        } catch (error) {
            return rejectWithValue(serializeError(error));
        }
    },
);

export const logoutUser = createAsyncThunk<AuthSessionPayload, void, { rejectValue: SerializedApiError }>(
    'auth/logout',
    async (_, { dispatch, rejectWithValue }) => {
        try {
            const session = await apiRequest<AuthSessionPayload>('/api/auth/logout', { method: 'POST' });
            dispatch(clearAccess());
            return session;
        } catch (error) {
            return rejectWithValue(serializeError(error));
        }
    },
);

const authSlice = createSlice({
    name: 'auth',
    initialState,
    reducers: {},
    extraReducers: (builder) => {
        builder
            .addCase(fetchCurrentUser.pending, (state) => {
                state.status = 'loading';
            })
            .addCase(fetchCurrentUser.fulfilled, (state, action) => {
                state.user = action.payload.user;
                state.initialized = true;
                state.status = 'succeeded';
                state.error = null;
            })
            .addCase(fetchCurrentUser.rejected, (state) => {
                state.user = null;
                state.initialized = true;
                state.status = 'failed';
            })
            .addCase(loginUser.pending, (state) => {
                state.status = 'loading';
                state.error = null;
            })
            .addCase(loginUser.fulfilled, (state, action) => {
                state.user = action.payload.user;
                state.initialized = true;
                state.status = 'succeeded';
                state.error = null;
            })
            .addCase(loginUser.rejected, (state, action) => {
                state.status = 'failed';
                state.error = action.payload?.message ?? 'Login failed.';
            })
            .addCase(registerUser.pending, (state) => {
                state.status = 'loading';
                state.error = null;
            })
            .addCase(registerUser.fulfilled, (state, action) => {
                state.user = action.payload.user;
                state.initialized = true;
                state.status = 'succeeded';
                state.error = null;
            })
            .addCase(registerUser.rejected, (state, action) => {
                state.status = 'failed';
                state.error = action.payload?.message ?? 'Registration failed.';
            })
            .addCase(logoutUser.fulfilled, (state) => {
                state.user = null;
                state.status = 'idle';
                state.error = null;
            });
    },
});

export default authSlice.reducer;
