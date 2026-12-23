import { configureStore } from '@reduxjs/toolkit';

import appReducer from '@/store/slices/appSlice';
import authReducer from '@/store/slices/authSlice';
import rbacReducer from '@/store/slices/rbacSlice';

export const store = configureStore({
    reducer: {
        app: appReducer,
        auth: authReducer,
        rbac: rbacReducer,
    },
});

export type RootState = ReturnType<typeof store.getState>;
export type AppDispatch = typeof store.dispatch;
