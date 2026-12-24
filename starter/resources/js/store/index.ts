import { configureStore } from '@reduxjs/toolkit';

import appReducer from '@/store/slices/appSlice';
import authReducer from '@/store/slices/authSlice';
import rbacReducer from '@/store/slices/rbacSlice';
import toastReducer from '@/store/slices/toastSlice';

export const store = configureStore({
    reducer: {
        app: appReducer,
        auth: authReducer,
        rbac: rbacReducer,
        toast: toastReducer,
    },
});

export type RootState = ReturnType<typeof store.getState>;
export type AppDispatch = typeof store.dispatch;
