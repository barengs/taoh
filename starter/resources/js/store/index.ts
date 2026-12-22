import { configureStore } from '@reduxjs/toolkit';

import appReducer from '@/store/slices/appSlice';
import rbacReducer from '@/store/slices/rbacSlice';

export const store = configureStore({
    reducer: {
        app: appReducer,
        rbac: rbacReducer,
    },
});

export type RootState = ReturnType<typeof store.getState>;
export type AppDispatch = typeof store.dispatch;
