import { createContext, useCallback, useContext, useState, type ReactNode } from 'react';

export type Locale = 'id' | 'en';

const MESSAGES = {
    id: {
        'welcome.tagline': 'React + Redux Toolkit + TypeScript + Tailwind CSS v4 + Vite Plus',
        'welcome.poweredBy': 'didukung penuh oleh Taoh Rust API.',
        'welcome.readThe': 'Baca',
        'welcome.docs': 'Dokumentasi',
        'welcome.docsDesc': 'Pelajari instalasi, arsitektur, routing, ORM, plugin, RBAC, dan deployment Taoh.',
        'welcome.explore': 'Jelajahi',
        'welcome.reduxDesc': 'Kelola state aplikasi yang terprediksi dengan slices, async thunks, dan TypeScript.',
        'welcome.resourcesHeading': 'Sumber Daya & Runtime',
        'welcome.resourcesSubheading': 'Tautan utama dan ringkasan status aplikasi aktif Anda.',
        'welcome.runtimeTitle': 'Status Aplikasi',
        'welcome.runtimeDesc': 'Terhubung langsung dengan endpoint bootstrap Taoh Rust API.',
        'welcome.syncReady': 'Siap disinkronkan',
        'welcome.syncSuccess': 'Tersinkronisasi',
        'welcome.syncFailed': 'Gagal sinkronisasi',
        'welcome.syncButton': 'Sinkronisasi API',
        'welcome.syncing': 'Menyinkronkan...',
        'welcome.dismiss': 'Tutup',
        'welcome.login': 'Masuk',
        'welcome.register': 'Daftar',
        'welcome.dashboard': 'Dashboard',
        'welcome.menuOpen': 'Buka menu navigasi',
        'welcome.menuClose': 'Tutup menu navigasi',
        'welcome.navResources': 'Sumber Daya',
        'welcome.navLabel': 'Navigasi utama',
    },
    en: {
        'welcome.tagline': 'React + Redux Toolkit + TypeScript + Tailwind CSS v4 + Vite Plus',
        'welcome.poweredBy': 'powered by Taoh Rust API.',
        'welcome.readThe': 'Read the',
        'welcome.docs': 'Documentation',
        'welcome.docsDesc': 'Learn installation, architecture, routing, ORM, plugins, RBAC, and deployment in Taoh.',
        'welcome.explore': 'Explore',
        'welcome.reduxDesc': 'Manage predictable application state with slices, async thunks, and TypeScript.',
        'welcome.resourcesHeading': 'Resources & Runtime',
        'welcome.resourcesSubheading': 'Essential links and a quick overview of your running application.',
        'welcome.runtimeTitle': 'Application Status',
        'welcome.runtimeDesc': 'Connected directly to the Taoh Rust API bootstrap endpoint.',
        'welcome.syncReady': 'Ready to sync',
        'welcome.syncSuccess': 'Synced',
        'welcome.syncFailed': 'Sync failed',
        'welcome.syncButton': 'Sync API State',
        'welcome.syncing': 'Syncing...',
        'welcome.dismiss': 'Dismiss',
        'welcome.login': 'Login',
        'welcome.register': 'Register',
        'welcome.dashboard': 'Dashboard',
        'welcome.menuOpen': 'Open navigation menu',
        'welcome.menuClose': 'Close navigation menu',
        'welcome.navResources': 'Resources',
        'welcome.navLabel': 'Primary navigation',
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
            className="inline-flex items-center overflow-hidden rounded-md border border-zinc-200 bg-zinc-50 text-[11px] font-medium dark:border-zinc-700 dark:bg-zinc-900"
        >
            <button
                type="button"
                onClick={() => setLocale('id')}
                className={`cursor-pointer px-2 py-1 transition-colors ${
                    locale === 'id'
                        ? 'bg-[#DC2626] text-white'
                        : 'text-zinc-600 hover:text-zinc-950 dark:text-zinc-400 dark:hover:text-white'
                }`}
            >
                ID
            </button>
            <button
                type="button"
                onClick={() => setLocale('en')}
                className={`cursor-pointer px-2 py-1 transition-colors ${
                    locale === 'en'
                        ? 'bg-[#DC2626] text-white'
                        : 'text-zinc-600 hover:text-zinc-950 dark:text-zinc-400 dark:hover:text-white'
                }`}
            >
                EN
            </button>
        </div>
    );
}
