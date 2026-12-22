import { createAsyncThunk, createSlice } from '@reduxjs/toolkit';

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

const rbacSlice = createSlice({
    name: 'rbac',
    initialState,
    reducers: {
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
            });
    },
});

export const { clearAccess } = rbacSlice.actions;

export const selectHasRole = (role: string) => (state: RootState) => state.rbac.roles.includes(role);

export const selectHasAnyRole = (roles: readonly string[]) => (state: RootState) =>
    roles.some((role) => state.rbac.roles.includes(role));

export const selectHasPermission = (permission: string) => (state: RootState) =>
    state.rbac.permissions.includes('*') || state.rbac.permissions.includes(permission);

export const selectHasAnyPermission = (permissions: readonly string[]) => (state: RootState) =>
    state.rbac.permissions.includes('*') ||
    permissions.some((permission) => state.rbac.permissions.includes(permission));

export default rbacSlice.reducer;
