import { useCallback, useState } from 'react';

import { ApiError } from '@/services/api';

export type FieldErrors = Record<string, string[]>;

export interface ValidationPayload {
    message?: string;
    errors?: Record<string, string | string[]>;
}

/**
 * Extracts per-field validation messages from a Taoh `422` response payload.
 */
export function extractValidationErrors(error: unknown): {
    generalError: string | null;
    fieldErrors: FieldErrors;
} {
    const payload: unknown =
        error instanceof ApiError
            ? error.payload
            : typeof error === 'object' && error !== null && 'payload' in error
              ? (error as { payload?: unknown }).payload
              : error;

    const fieldErrors: FieldErrors = {};

    if (typeof payload === 'object' && payload !== null && 'errors' in payload) {
        const raw = (payload as ValidationPayload).errors;
        if (raw && typeof raw === 'object') {
            for (const [field, value] of Object.entries(raw)) {
                if (Array.isArray(value)) {
                    const messages = value.filter((item): item is string => typeof item === 'string');
                    if (messages.length > 0) {
                        fieldErrors[field] = messages;
                    }
                } else if (typeof value === 'string' && value.length > 0) {
                    fieldErrors[field] = [value];
                }
            }
        }
    }

    const message =
        typeof payload === 'object' &&
        payload !== null &&
        'message' in payload &&
        typeof (payload as ValidationPayload).message === 'string'
            ? ((payload as ValidationPayload).message ?? null)
            : error instanceof Error
              ? error.message
              : typeof error === 'string'
                ? error
                : 'Request failed. Please check your input.';

    return {
        generalError: Object.keys(fieldErrors).length > 0 ? null : message,
        fieldErrors,
    };
}

export function useFormErrors() {
    const [fieldErrors, setFieldErrors] = useState<FieldErrors>({});
    const [generalError, setGeneralError] = useState<string | null>(null);

    const setFromError = useCallback((error: unknown) => {
        const parsed = extractValidationErrors(error);
        setFieldErrors(parsed.fieldErrors);
        setGeneralError(parsed.generalError);
    }, []);

    const clearField = useCallback((field: string) => {
        setFieldErrors((prev) => {
            if (!(field in prev)) {
                return prev;
            }
            const next = { ...prev };
            delete next[field];
            return next;
        });
    }, []);

    const reset = useCallback(() => {
        setFieldErrors({});
        setGeneralError(null);
    }, []);

    const fieldError = useCallback((field: string): string | null => fieldErrors[field]?.[0] ?? null, [fieldErrors]);

    return {
        fieldErrors,
        generalError,
        fieldError,
        setFromError,
        clearField,
        reset,
    };
}
