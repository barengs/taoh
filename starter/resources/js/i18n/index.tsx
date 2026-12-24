import { createContext, useCallback, useContext, useState, type ReactNode } from 'react';

export type Locale = 'id' | 'en';

const MESSAGES = {
    id: {
        'welcome.tagline': 'React + Redux Toolkit + TypeScript + Tailwind CSS v4 + Vite Plus',
        'welcome.poweredBy': 'didukung penuh oleh Taoh Rust API.',
        'welcome.readThe': 'Baca',
        'welcome.docs': 'Dokumentasi',
        'welcome.explore': 'Jelajahi',
        'welcome.syncButton': 'Sinkronisasi API',
        'welcome.syncing': 'Menyinkronkan...',
        'welcome.login': 'Masuk',
        'welcome.register': 'Daftar',
        'welcome.dashboard': 'Dashboard',
    },
    en: {
        'welcome.tagline': 'React + Redux Toolkit + TypeScript + Tailwind CSS v4 + Vite Plus',
        'welcome.poweredBy': 'powered by Taoh Rust API.',
        'welcome.readThe': 'Read the',
        'welcome.docs': 'Documentation',
        'welcome.explore': 'Explore',
        'welcome.syncButton': 'Sync API State',
        'welcome.syncing': 'Syncing...',
        'welcome.login': 'Login',
        'welcome.register': 'Register',
        'welcome.dashboard': 'Dashboard',
    },
} as const;

export type TranslationKey = keyof (typeof MESSAGES)['id'];

interface I18nContextValue {
    locale: Locale;
    setLocale: (locale: Locale) => void;
    t: (key: TranslationKey) => string;
}

const STORAGE_KEY = 'taoh.locale';

function readInitialLocale(): Locale {
    if (typeof window === 'undefined') {
        return 'id';
    }
    const stored = window.localStorage.getItem(STORAGE_KEY);
    return stored === 'en' ? 'en' : 'id';
}

const I18nContext = createContext<I18nContextValue>({
    locale: 'id',
    setLocale: () => {},
    t: (key) => MESSAGES.id[key],
});

export function I18nProvider({ children }: { children: ReactNode }) {
    const [locale, setLocaleState] = useState<Locale>(readInitialLocale);

    const setLocale = useCallback((next: Locale) => {
        setLocaleState(next);
        if (typeof window !== 'undefined') {
            window.localStorage.setItem(STORAGE_KEY, next);
        }
    }, []);

    const t = useCallback((key: TranslationKey) => MESSAGES[locale][key], [locale]);

    return <I18nContext.Provider value={{ locale, setLocale, t }}>{children}</I18nContext.Provider>;
}

export function useTranslation() {
    return useContext(I18nContext);
}

export function LanguageSwitcher() {
    const { locale, setLocale } = useTranslation();

    return (
        <div
            role="group"
            aria-label="Language"
            className="inline-flex items-center overflow-hidden rounded-sm border border-[#e3e3e0] text-[11px] font-medium dark:border-[#3E3A3A]"
        >
            <button
                type="button"
                onClick={() => setLocale('id')}
                className={`cursor-pointer px-2 py-0.5 ${
                    locale === 'id' ? 'bg-[#DC2626] text-white' : 'text-[#706f6c] hover:text-black dark:text-[#A1A09A]'
                }`}
            >
                ID
            </button>
            <button
                type="button"
                onClick={() => setLocale('en')}
                className={`cursor-pointer px-2 py-0.5 ${
                    locale === 'en' ? 'bg-[#DC2626] text-white' : 'text-[#706f6c] hover:text-black dark:text-[#A1A09A]'
                }`}
            >
                EN
            </button>
        </div>
    );
}
