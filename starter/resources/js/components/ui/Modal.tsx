import type { ReactNode } from 'react';

interface ModalProps {
    open: boolean;
    title: string;
    onClose: () => void;
    children: ReactNode;
}

export function Modal({ open, title, onClose, children }: ModalProps) {
    if (!open) {
        return null;
    }

    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4 backdrop-blur-xs"
            role="dialog"
            aria-modal="true"
            aria-label={title}
        >
            <div className="w-full max-w-lg rounded-lg border border-[#e3e3e0] bg-white p-6 shadow-xl dark:border-[#3E3A3A] dark:bg-[#161615]">
                <div className="mb-4 flex items-center justify-between">
                    <h2 className="text-base font-semibold">{title}</h2>
                    <button
                        type="button"
                        onClick={onClose}
                        className="cursor-pointer text-sm text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                    >
                        ✕
                    </button>
                </div>
                {children}
            </div>
        </div>
    );
}
