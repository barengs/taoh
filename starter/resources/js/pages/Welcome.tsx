import { useState } from 'react';

import { LanguageSwitcher, useTranslation } from '@/i18n';
import { Link } from '@/router';
import { useAppDispatch, useAppSelector } from '@/store/hooks';
import { clearError, fetchAppBootstrap } from '@/store/slices/appSlice';
import { TaohArtwork } from '@/welcome/artwork';

import taohLogo from '../../images/taoh-logo.png';

const STACK_ITEMS = ['React', 'Redux Toolkit', 'TypeScript', 'Tailwind CSS v4', 'Vite Plus', 'Rust API'] as const;

export default function Welcome() {
    const dispatch = useAppDispatch();
    const { t } = useTranslation();
    const { name, taohVersion, environment, status, syncStatus, error } = useAppSelector((state) => state.app);
    const { user } = useAppSelector((state) => state.auth);
    const [mobileMenuOpen, setMobileMenuOpen] = useState(false);

    const versionLabel = `Taoh v${taohVersion || '0.1.0'}`;
    const syncLabel =
        syncStatus === 'loading'
            ? t('welcome.syncing')
            : syncStatus === 'succeeded'
              ? t('welcome.syncSuccess')
              : syncStatus === 'failed'
                ? t('welcome.syncFailed')
                : t('welcome.syncReady');

    const handleSync = () => {
        void dispatch(fetchAppBootstrap());
    };

    const closeMobileMenu = () => {
        setMobileMenuOpen(false);
    };

    return (
        <div className="flex min-h-screen flex-col bg-white text-zinc-900 dark:bg-[#0a0a0a] dark:text-zinc-100">
            <header className="sticky top-0 z-30 border-b border-zinc-200/80 bg-white/85 backdrop-blur-md dark:border-zinc-800 dark:bg-[#0f0f0f]/85">
                <div className="mx-auto flex h-16 max-w-6xl items-center justify-between gap-4 px-4 sm:px-6 lg:px-8">
                    <div className="flex items-center gap-8">
                        <Link to="/" className="inline-flex shrink-0 items-center" onClick={closeMobileMenu}>
                            <TaohWordmark />
                        </Link>

                        <nav aria-label={t('welcome.navLabel')} className="hidden items-center gap-6 text-sm md:flex">
                            <a
                                href="#resources"
                                className="text-zinc-600 transition-colors hover:text-zinc-950 dark:text-zinc-400 dark:hover:text-white"
                            >
                                {t('welcome.navResources')}
                            </a>
                            <a
                                href="https://barengs.github.io/taoh"
                                target="_blank"
                                rel="noreferrer"
                                className="inline-flex items-center gap-1 text-zinc-600 transition-colors hover:text-zinc-950 dark:text-zinc-400 dark:hover:text-white"
                            >
                                <span>{t('welcome.docs')}</span>
                                <ArrowUpRightIcon />
                            </a>
                            <a
                                href="https://redux-toolkit.js.org"
                                target="_blank"
                                rel="noreferrer"
                                className="inline-flex items-center gap-1 text-zinc-600 transition-colors hover:text-zinc-950 dark:text-zinc-400 dark:hover:text-white"
                            >
                                <span>Redux Toolkit</span>
                                <ArrowUpRightIcon />
                            </a>
                        </nav>
                    </div>

                    <div className="flex items-center gap-2.5 sm:gap-3">
                        <LanguageSwitcher />

                        <div className="hidden items-center gap-2 md:flex">
                            {user ? (
                                <Link
                                    to="/dashboard"
                                    className="inline-flex items-center rounded-lg bg-[#DC2626] px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-[#B91C1C]"
                                >
                                    {t('welcome.dashboard')}
                                </Link>
                            ) : (
                                <>
                                    <Link
                                        to="/login"
                                        className="inline-flex items-center rounded-lg px-3.5 py-2 text-sm font-medium text-zinc-700 transition-colors hover:bg-zinc-100 hover:text-zinc-950 dark:text-zinc-300 dark:hover:bg-zinc-800 dark:hover:text-white"
                                    >
                                        {t('welcome.login')}
                                    </Link>
                                    <Link
                                        to="/register"
                                        className="inline-flex items-center rounded-lg bg-[#DC2626] px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-[#B91C1C]"
                                    >
                                        {t('welcome.register')}
                                    </Link>
                                </>
                            )}
                        </div>

                        <button
                            type="button"
                            onClick={() => setMobileMenuOpen((prev) => !prev)}
                            aria-expanded={mobileMenuOpen}
                            aria-controls="welcome-mobile-nav"
                            aria-label={mobileMenuOpen ? t('welcome.menuClose') : t('welcome.menuOpen')}
                            className="inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg border border-zinc-200 text-zinc-700 transition-colors hover:bg-zinc-100 md:hidden dark:border-zinc-700 dark:text-zinc-300 dark:hover:bg-zinc-800"
                        >
                            {mobileMenuOpen ? <CloseIcon /> : <MenuIcon />}
                        </button>
                    </div>
                </div>

                {mobileMenuOpen && (
                    <nav
                        id="welcome-mobile-nav"
                        aria-label={t('welcome.navLabel')}
                        className="border-t border-zinc-200 bg-white px-4 py-4 md:hidden dark:border-zinc-800 dark:bg-[#0f0f0f]"
                    >
                        <div className="flex flex-col gap-1 text-sm">
                            <a
                                href="#resources"
                                onClick={closeMobileMenu}
                                className="rounded-lg px-3 py-2 text-zinc-700 transition-colors hover:bg-zinc-100 dark:text-zinc-300 dark:hover:bg-zinc-800"
                            >
                                {t('welcome.navResources')}
                            </a>
                            <a
                                href="https://barengs.github.io/taoh"
                                target="_blank"
                                rel="noreferrer"
                                className="inline-flex items-center justify-between rounded-lg px-3 py-2 text-zinc-700 transition-colors hover:bg-zinc-100 dark:text-zinc-300 dark:hover:bg-zinc-800"
                            >
                                <span>{t('welcome.docs')}</span>
                                <ArrowUpRightIcon />
                            </a>
                            <a
                                href="https://redux-toolkit.js.org"
                                target="_blank"
                                rel="noreferrer"
                                className="inline-flex items-center justify-between rounded-lg px-3 py-2 text-zinc-700 transition-colors hover:bg-zinc-100 dark:text-zinc-300 dark:hover:bg-zinc-800"
                            >
                                <span>Redux Toolkit</span>
                                <ArrowUpRightIcon />
                            </a>
                        </div>

                        <div className="mt-3 flex flex-col gap-2 border-t border-zinc-200 pt-3 dark:border-zinc-800">
                            {user ? (
                                <Link
                                    to="/dashboard"
                                    onClick={closeMobileMenu}
                                    className="inline-flex items-center justify-center rounded-lg bg-[#DC2626] px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-[#B91C1C]"
                                >
                                    {t('welcome.dashboard')}
                                </Link>
                            ) : (
                                <>
                                    <Link
                                        to="/login"
                                        onClick={closeMobileMenu}
                                        className="inline-flex items-center justify-center rounded-lg border border-zinc-200 px-4 py-2 text-sm font-medium text-zinc-800 transition-colors hover:bg-zinc-100 dark:border-zinc-700 dark:text-zinc-200 dark:hover:bg-zinc-800"
                                    >
                                        {t('welcome.login')}
                                    </Link>
                                    <Link
                                        to="/register"
                                        onClick={closeMobileMenu}
                                        className="inline-flex items-center justify-center rounded-lg bg-[#DC2626] px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-[#B91C1C]"
                                    >
                                        {t('welcome.register')}
                                    </Link>
                                </>
                            )}
                        </div>
                    </nav>
                )}
            </header>

            <main className="flex-1">
                <section className="relative overflow-hidden bg-gradient-to-b from-zinc-50 via-white to-white dark:from-[#121212] dark:via-[#0a0a0a] dark:to-[#0a0a0a]">
                    <div className="mx-auto grid max-w-6xl items-center gap-10 px-4 py-12 sm:px-6 sm:py-16 lg:grid-cols-12 lg:gap-12 lg:px-8 lg:py-20">
                        <div className="lg:col-span-6">
                            <div className="mb-5 inline-flex flex-wrap items-center gap-2 rounded-full border border-zinc-200 bg-white px-3 py-1 text-xs text-zinc-600 shadow-xs dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-300">
                                <span className="h-2 w-2 rounded-full bg-[#DC2626]" />
                                <span className="font-medium text-zinc-900 dark:text-white">{versionLabel}</span>
                                <span className="text-zinc-300 dark:text-zinc-700">·</span>
                                <span>
                                    Env:{' '}
                                    <strong className="font-medium text-zinc-900 dark:text-white">{environment}</strong>
                                </span>
                            </div>

                            <h1 className="text-4xl font-semibold tracking-tight text-zinc-950 sm:text-5xl dark:text-white">
                                {name}
                            </h1>

                            <p className="mt-4 max-w-xl text-base leading-relaxed text-zinc-600 sm:text-lg dark:text-zinc-400">
                                {t('welcome.tagline')}
                                <span className="mt-1 block text-zinc-500 dark:text-zinc-400">
                                    {t('welcome.poweredBy')}
                                </span>
                            </p>

                            {status && (
                                <p className="mt-5 rounded-lg border border-zinc-200 bg-zinc-50 px-4 py-2.5 text-sm text-zinc-800 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-200">
                                    {status}
                                </p>
                            )}

                            {error && (
                                <div className="mt-5 flex items-center justify-between gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-2.5 text-sm text-red-700 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300">
                                    <span>{error}</span>
                                    <button
                                        type="button"
                                        onClick={() => dispatch(clearError())}
                                        className="shrink-0 cursor-pointer font-medium underline underline-offset-4 hover:text-red-900 dark:hover:text-red-100"
                                    >
                                        {t('welcome.dismiss')}
                                    </button>
                                </div>
                            )}

                            <div className="mt-7 flex flex-wrap items-center gap-3">
                                <button
                                    type="button"
                                    onClick={handleSync}
                                    disabled={syncStatus === 'loading'}
                                    className="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-zinc-900 px-5 py-2.5 text-sm font-medium text-white shadow-xs transition-colors hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-60 dark:bg-zinc-100 dark:text-zinc-900 dark:hover:bg-white"
                                >
                                    <RefreshIcon spinning={syncStatus === 'loading'} />
                                    <span>
                                        {syncStatus === 'loading' ? t('welcome.syncing') : t('welcome.syncButton')}
                                    </span>
                                </button>

                                {user ? (
                                    <Link
                                        to="/dashboard"
                                        className="inline-flex items-center gap-1.5 rounded-lg border border-[#DC2626] px-5 py-2.5 text-sm font-medium text-[#DC2626] transition-colors hover:bg-[#DC2626] hover:text-white"
                                    >
                                        {t('welcome.dashboard')}
                                    </Link>
                                ) : (
                                    <a
                                        href="https://barengs.github.io/taoh"
                                        target="_blank"
                                        rel="noreferrer"
                                        className="inline-flex items-center gap-1.5 rounded-lg border border-zinc-300 bg-white px-5 py-2.5 text-sm font-medium text-zinc-800 transition-colors hover:border-zinc-400 hover:bg-zinc-50 dark:border-zinc-700 dark:bg-zinc-900 dark:text-zinc-200 dark:hover:border-zinc-600 dark:hover:bg-zinc-800"
                                    >
                                        <span>{t('welcome.docs')}</span>
                                        <ArrowUpRightIcon />
                                    </a>
                                )}
                            </div>

                            <div className="mt-8 flex flex-wrap items-center gap-2">
                                {STACK_ITEMS.map((item) => (
                                    <span
                                        key={item}
                                        className="rounded-md border border-zinc-200 bg-zinc-50 px-2.5 py-1 text-xs font-medium text-zinc-600 dark:border-zinc-800 dark:bg-zinc-900 dark:text-zinc-400"
                                    >
                                        {item}
                                    </span>
                                ))}
                            </div>
                        </div>

                        <div className="lg:col-span-6">
                            <div className="group relative h-[360px] w-full overflow-hidden rounded-2xl border border-red-900/20 shadow-xl shadow-red-950/10 sm:h-[390px] lg:h-[420px] dark:border-white/10 dark:shadow-none">
                                <TaohArtwork />
                                <div className="pointer-events-none absolute inset-0 z-20 rounded-2xl ring-1 ring-inset ring-white/15" />
                            </div>
                        </div>
                    </div>
                </section>

                <section
                    id="resources"
                    className="border-t border-zinc-200/80 bg-zinc-50/50 dark:border-zinc-800 dark:bg-[#0d0d0d]"
                >
                    <div className="mx-auto max-w-6xl px-4 py-12 sm:px-6 sm:py-16 lg:px-8">
                        <div className="mb-8 max-w-2xl">
                            <h2 className="text-xl font-semibold tracking-tight text-zinc-950 sm:text-2xl dark:text-white">
                                {t('welcome.resourcesHeading')}
                            </h2>
                            <p className="mt-1.5 text-sm text-zinc-600 dark:text-zinc-400">
                                {t('welcome.resourcesSubheading')}
                            </p>
                        </div>

                        <div className="grid gap-5 md:grid-cols-3">
                            <a
                                href="https://barengs.github.io/taoh"
                                target="_blank"
                                rel="noreferrer"
                                className="group flex flex-col justify-between rounded-xl border border-zinc-200 bg-white p-6 transition-colors hover:border-[#DC2626]/50 hover:shadow-sm dark:border-zinc-800 dark:bg-[#141414] dark:hover:border-[#DC2626]/60"
                            >
                                <div>
                                    <div className="mb-4 inline-flex h-10 w-10 items-center justify-center rounded-lg bg-[#DC2626]/10 text-[#DC2626]">
                                        <BookIcon />
                                    </div>
                                    <h3 className="text-base font-semibold text-zinc-950 dark:text-white">
                                        {t('welcome.readThe')} {t('welcome.docs')}
                                    </h3>
                                    <p className="mt-2 text-sm leading-relaxed text-zinc-600 dark:text-zinc-400">
                                        {t('welcome.docsDesc')}
                                    </p>
                                </div>
                                <span className="mt-5 inline-flex items-center gap-1.5 text-sm font-medium text-[#DC2626] group-hover:underline">
                                    <span>barengs.github.io/taoh</span>
                                    <ArrowUpRightIcon />
                                </span>
                            </a>

                            <a
                                href="https://redux-toolkit.js.org"
                                target="_blank"
                                rel="noreferrer"
                                className="group flex flex-col justify-between rounded-xl border border-zinc-200 bg-white p-6 transition-colors hover:border-[#DC2626]/50 hover:shadow-sm dark:border-zinc-800 dark:bg-[#141414] dark:hover:border-[#DC2626]/60"
                            >
                                <div>
                                    <div className="mb-4 inline-flex h-10 w-10 items-center justify-center rounded-lg bg-zinc-100 text-zinc-800 dark:bg-zinc-800 dark:text-zinc-200">
                                        <LayersIcon />
                                    </div>
                                    <h3 className="text-base font-semibold text-zinc-950 dark:text-white">
                                        {t('welcome.explore')} Redux Toolkit
                                    </h3>
                                    <p className="mt-2 text-sm leading-relaxed text-zinc-600 dark:text-zinc-400">
                                        {t('welcome.reduxDesc')}
                                    </p>
                                </div>
                                <span className="mt-5 inline-flex items-center gap-1.5 text-sm font-medium text-zinc-900 group-hover:underline dark:text-zinc-100">
                                    <span>redux-toolkit.js.org</span>
                                    <ArrowUpRightIcon />
                                </span>
                            </a>

                            <div className="flex flex-col justify-between rounded-xl border border-zinc-200 bg-white p-6 dark:border-zinc-800 dark:bg-[#141414]">
                                <div>
                                    <div className="mb-4 inline-flex h-10 w-10 items-center justify-center rounded-lg bg-zinc-100 text-zinc-800 dark:bg-zinc-800 dark:text-zinc-200">
                                        <ActivityIcon />
                                    </div>
                                    <h3 className="text-base font-semibold text-zinc-950 dark:text-white">
                                        {t('welcome.runtimeTitle')}
                                    </h3>
                                    <p className="mt-2 text-sm leading-relaxed text-zinc-600 dark:text-zinc-400">
                                        {t('welcome.runtimeDesc')}
                                    </p>
                                </div>

                                <dl className="mt-5 space-y-2 border-t border-zinc-100 pt-4 text-xs dark:border-zinc-800">
                                    <div className="flex items-center justify-between gap-2">
                                        <dt className="text-zinc-500 dark:text-zinc-400">Env</dt>
                                        <dd className="font-mono font-medium text-zinc-900 dark:text-zinc-100">
                                            {environment}
                                        </dd>
                                    </div>
                                    <div className="flex items-center justify-between gap-2">
                                        <dt className="text-zinc-500 dark:text-zinc-400">Framework</dt>
                                        <dd className="font-mono font-medium text-zinc-900 dark:text-zinc-100">
                                            {versionLabel}
                                        </dd>
                                    </div>
                                    <div className="flex items-center justify-between gap-2">
                                        <dt className="text-zinc-500 dark:text-zinc-400">API Sync</dt>
                                        <dd
                                            className={`font-medium ${
                                                syncStatus === 'succeeded'
                                                    ? 'text-emerald-600 dark:text-emerald-400'
                                                    : syncStatus === 'failed'
                                                      ? 'text-red-600 dark:text-red-400'
                                                      : 'text-zinc-700 dark:text-zinc-300'
                                            }`}
                                        >
                                            {syncLabel}
                                        </dd>
                                    </div>
                                </dl>
                            </div>
                        </div>
                    </div>
                </section>
            </main>

            <footer className="border-t border-zinc-200 bg-white dark:border-zinc-800 dark:bg-[#0f0f0f]">
                <div className="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-8 sm:flex-row sm:items-center sm:justify-between sm:px-6 lg:px-8">
                    <div className="space-y-1.5">
                        <div className="flex items-center gap-2.5">
                            <span className="inline-flex h-2 w-2 rounded-full bg-[#DC2626]" />
                            <span className="text-sm font-semibold text-zinc-900 dark:text-white">{name}</span>
                            <span className="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-[11px] text-zinc-600 dark:bg-zinc-800 dark:text-zinc-400">
                                Env: {environment}
                            </span>
                        </div>
                        <p className="text-xs text-zinc-500 dark:text-zinc-400">
                            {versionLabel} · Pure React + Redux SPA
                        </p>
                    </div>

                    <div className="flex flex-wrap items-center gap-x-5 gap-y-2 text-sm text-zinc-600 dark:text-zinc-400">
                        <a
                            href="https://barengs.github.io/taoh"
                            target="_blank"
                            rel="noreferrer"
                            className="transition-colors hover:text-zinc-950 dark:hover:text-white"
                        >
                            {t('welcome.docs')}
                        </a>
                        <a
                            href="https://redux-toolkit.js.org"
                            target="_blank"
                            rel="noreferrer"
                            className="transition-colors hover:text-zinc-950 dark:hover:text-white"
                        >
                            Redux Toolkit
                        </a>
                        {user ? (
                            <Link
                                to="/dashboard"
                                className="transition-colors hover:text-zinc-950 dark:hover:text-white"
                            >
                                {t('welcome.dashboard')}
                            </Link>
                        ) : (
                            <>
                                <Link
                                    to="/login"
                                    className="transition-colors hover:text-zinc-950 dark:hover:text-white"
                                >
                                    {t('welcome.login')}
                                </Link>
                                <Link
                                    to="/register"
                                    className="transition-colors hover:text-zinc-950 dark:hover:text-white"
                                >
                                    {t('welcome.register')}
                                </Link>
                            </>
                        )}
                    </div>
                </div>
            </footer>
        </div>
    );
}

function TaohWordmark({ className = '' }: { className?: string }) {
    return (
        <div className={`inline-flex items-center rounded-md dark:bg-white dark:px-2 dark:py-1 ${className}`}>
            <img src={taohLogo} alt="TAOH" className="h-7 w-auto select-none sm:h-8" />
        </div>
    );
}

function ArrowUpRightIcon() {
    return (
        <svg
            width="12"
            height="12"
            viewBox="0 0 12 12"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            aria-hidden="true"
            className="h-3 w-3"
        >
            <path
                d="M3.5 8.5L8.5 3.5M8.5 3.5H4.5M8.5 3.5V7.5"
                stroke="currentColor"
                strokeWidth="1.4"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

function RefreshIcon({ spinning = false }: { spinning?: boolean }) {
    return (
        <svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            aria-hidden="true"
            className={`h-4 w-4 ${spinning ? 'animate-spin' : ''}`}
        >
            <path
                d="M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

function MenuIcon() {
    return (
        <svg
            width="20"
            height="20"
            viewBox="0 0 24 24"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            aria-hidden="true"
            className="h-5 w-5"
        >
            <path
                d="M4 6h16M4 12h16M4 18h16"
                stroke="currentColor"
                strokeWidth="1.8"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

function CloseIcon() {
    return (
        <svg
            width="20"
            height="20"
            viewBox="0 0 24 24"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            aria-hidden="true"
            className="h-5 w-5"
        >
            <path
                d="M6 6l12 12M18 6L6 18"
                stroke="currentColor"
                strokeWidth="1.8"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

function BookIcon() {
    return (
        <svg
            width="20"
            height="20"
            viewBox="0 0 24 24"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            aria-hidden="true"
            className="h-5 w-5"
        >
            <path
                d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20M4 19.5V6.5A2.5 2.5 0 0 1 6.5 4H20v16H6.5A2.5 2.5 0 0 0 4 19.5Z"
                stroke="currentColor"
                strokeWidth="1.75"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

function LayersIcon() {
    return (
        <svg
            width="20"
            height="20"
            viewBox="0 0 24 24"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            aria-hidden="true"
            className="h-5 w-5"
        >
            <path
                d="M12 3l9 4.5-9 4.5-9-4.5L12 3ZM3 12l9 4.5 9-4.5M3 16.5l9 4.5 9-4.5"
                stroke="currentColor"
                strokeWidth="1.75"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}

function ActivityIcon() {
    return (
        <svg
            width="20"
            height="20"
            viewBox="0 0 24 24"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            aria-hidden="true"
            className="h-5 w-5"
        >
            <path
                d="M3 12h4l3-7 4 14 3-7h4"
                stroke="currentColor"
                strokeWidth="1.75"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}
