import { createAsyncThunk, createSlice, type PayloadAction } from '@reduxjs/toolkit';

import { apiRequest } from '@/services/api';
import type { RootState } from '@/store';

export interface RoleRecord {
    id: number;
    name: string;
    guardName: string;
    permissions: string[];
}

export interface PermissionRecord {
    id: number;
    name: string;
    guardName: string;
}

export interface UserAccessPayload {
    userId: number;
    roles: string[];
    permissions: string[];
}

export interface RbacState {
    roles: string[];
    permissions: string[];
    availableRoles: RoleRecord[];
    availablePermissions: PermissionRecord[];
    status: 'idle' | 'loading' | 'succeeded' | 'failed';
    error: string | null;
}

const initialState: RbacState = {
    roles: [],
    permissions: [],
    availableRoles: [],
    availablePermissions: [],
    status: 'idle',
    error: null,
};

export const fetchMyAccess = createAsyncThunk<UserAccessPayload>('rbac/fetchMyAccess', async () =>
    apiRequest<UserAccessPayload>('/api/rbac/me'),
);

export const fetchRoles = createAsyncThunk<RoleRecord[]>('rbac/fetchRoles', async () =>
    apiRequest<RoleRecord[]>('/api/rbac/roles'),
);

export const fetchPermissions = createAsyncThunk<PermissionRecord[]>('rbac/fetchPermissions', async () =>
    apiRequest<PermissionRecord[]>('/api/rbac/permissions'),
);

export const createRole = createAsyncThunk<RoleRecord, { name: string; permissions: string[] }>(
    'rbac/createRole',
    async (payload) =>
        apiRequest<RoleRecord>('/api/rbac/roles', {
            method: 'POST',
            body: JSON.stringify(payload),
        }),
);

export const createPermission = createAsyncThunk<PermissionRecord, { name: string }>(
    'rbac/createPermission',
    async (payload) =>
        apiRequest<PermissionRecord>('/api/rbac/permissions', {
            method: 'POST',
            body: JSON.stringify(payload),
        }),
);

const rbacSlice = createSlice({
    name: 'rbac',
    initialState,
    reducers: {
        setAccess(state, action: PayloadAction<{ roles: string[]; permissions: string[] }>) {
            state.roles = action.payload.roles;
            state.permissions = action.payload.permissions;
            state.status = 'succeeded';
            state.error = null;
        },
        clearAccess(state) {
            state.roles = [];
            state.permissions = [];
            state.status = 'idle';
            state.error = null;
        },
    },
    extraReducers: (builder) => {
        builder
            .addCase(fetchMyAccess.pending, (state) => {
                state.status = 'loading';
                state.error = null;
            })
            .addCase(fetchMyAccess.fulfilled, (state, action) => {
                state.roles = action.payload.roles;
                state.permissions = action.payload.permissions;
                state.status = 'succeeded';
            })
            .addCase(fetchMyAccess.rejected, (state, action) => {
                state.status = 'failed';
                state.error = action.error.message ?? 'Failed to load access permissions.';
            })
            .addCase(fetchRoles.fulfilled, (state, action) => {
                state.availableRoles = action.payload;
            })
            .addCase(fetchPermissions.fulfilled, (state, action) => {
                state.availablePermissions = action.payload;
            })
            .addCase(createRole.fulfilled, (state, action) => {
                const idx = state.availableRoles.findIndex((r) => r.id === action.payload.id);
                if (idx >= 0) {
                    state.availableRoles[idx] = action.payload;
                } else {
                    state.availableRoles.push(action.payload);
                }
            })
            .addCase(createPermission.fulfilled, (state, action) => {
                if (!state.availablePermissions.some((p) => p.id === action.payload.id)) {
                    state.availablePermissions.push(action.payload);
                }
            });
    },
});

export const { setAccess, clearAccess } = rbacSlice.actions;

export const selectHasRole = (role: string) => (state: RootState) => state.rbac.roles.includes(role);

export const selectHasAnyRole = (roles: readonly string[]) => (state: RootState) =>
    roles.some((role) => state.rbac.roles.includes(role));

export const selectHasPermission = (permission: string) => (state: RootState) =>
    state.rbac.permissions.includes('*') || state.rbac.permissions.includes(permission);

export const selectHasAnyPermission = (permissions: readonly string[]) => (state: RootState) =>
    state.rbac.permissions.includes('*') ||
    permissions.some((permission) => state.rbac.permissions.includes(permission));

export default rbacSlice.reducer;
