import { useEffect } from 'react';

import { useAppDispatch, useAppSelector } from '@/store/hooks';
import { dismissToast, type ToastTone } from '@/store/slices/toastSlice';

const TONE_CLASSES: Record<ToastTone, string> = {
    info: 'border-[#e3e3e0] bg-white text-[#1b1b18] dark:border-[#3E3A3A] dark:bg-[#161615] dark:text-[#EDEDEC]',
    success:
        'border-emerald-300 bg-emerald-50 text-emerald-900 dark:border-emerald-900/60 dark:bg-emerald-950/80 dark:text-emerald-200',
    error: 'border-red-300 bg-red-50 text-red-800 dark:border-red-900/60 dark:bg-red-950/80 dark:text-red-200',
};

export function ToastContainer() {
    const dispatch = useAppDispatch();
    const items = useAppSelector((state) => state.toast.items);

    useEffect(() => {
        if (items.length === 0) {
            return;
        }
        const timer = window.setTimeout(() => {
            dispatch(dismissToast(items[0].id));
        }, 4200);
        return () => window.clearTimeout(timer);
    }, [dispatch, items]);

    if (items.length === 0) {
        return null;
    }

    return (
        <div className="fixed right-4 bottom-4 z-50 flex max-w-sm flex-col gap-2">
            {items.map((item) => (
                <div
                    key={item.id}
                    role="status"
                    className={`flex items-center justify-between gap-3 rounded-md border px-4 py-2.5 text-xs shadow-lg ${TONE_CLASSES[item.tone]}`}
                >
                    <span>{item.message}</span>
                    <button
                        type="button"
                        onClick={() => dispatch(dismissToast(item.id))}
                        className="cursor-pointer font-semibold opacity-70 hover:opacity-100"
                    >
                        ×
                    </button>
                </div>
            ))}
        </div>
    );
}
