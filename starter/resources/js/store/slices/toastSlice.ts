import { createSlice, type PayloadAction } from '@reduxjs/toolkit';

export type ToastTone = 'info' | 'success' | 'error';

export interface ToastItem {
    id: string;
    message: string;
    tone: ToastTone;
}

interface ToastState {
    items: ToastItem[];
}

const initialState: ToastState = {
    items: [],
};

let nextToastId = 1;

const toastSlice = createSlice({
    name: 'toast',
    initialState,
    reducers: {
        pushToast(state, action: PayloadAction<{ message: string; tone?: ToastTone }>) {
            state.items.push({
                id: `toast-${nextToastId++}`,
                message: action.payload.message,
                tone: action.payload.tone ?? 'info',
            });
        },
        dismissToast(state, action: PayloadAction<string>) {
            state.items = state.items.filter((item) => item.id !== action.payload);
        },
    },
});

export const { pushToast, dismissToast } = toastSlice.actions;

export default toastSlice.reducer;
