import type { InputHTMLAttributes } from 'react';

interface FormFieldProps extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    error?: string | null;
}

export function FormField({ label, id, error, className = '', ...props }: FormFieldProps) {
    return (
        <div>
            <label htmlFor={id} className="mb-1 block text-xs font-medium">
                {label}
            </label>
            <input
                id={id}
                className={`w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A] ${className}`}
                {...props}
            />
            {error && <p className="mt-1 text-xs text-red-600 dark:text-red-400">{error}</p>}
        </div>
    );
}
