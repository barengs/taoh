import { useCallback, useEffect, useState } from 'react';
import { toast } from 'react-toastify';

import { Link } from '@/router';
import { apiRequest } from '@/services/api';

import taohLogo from '../../../images/taoh-logo.png';

interface CapturedEmail {
    id: number;
    to: string;
    subject: string;
    textBody: string;
    htmlBody: string;
    sentAt: string;
}

export default function DevMail() {
    const [emails, setEmails] = useState<CapturedEmail[]>([]);
    const [selectedId, setSelectedId] = useState<number | null>(null);
    const [mode, setMode] = useState<'html' | 'text'>('html');

    const loadEmails = useCallback(async () => {
        try {
            const list = await apiRequest<CapturedEmail[]>('/api/_taoh/dev-mail');
            setEmails(list);
            setSelectedId((prev) => (prev && list.some((e) => e.id === prev) ? prev : (list[0]?.id ?? null)));
        } catch {
            setEmails([]);
        }
    }, []);

    useEffect(() => {
        void loadEmails();
    }, [loadEmails]);

    const handleClear = async () => {
        await apiRequest('/api/_taoh/dev-mail', { method: 'DELETE' });
        setEmails([]);
        setSelectedId(null);
        toast.info('Dev mailbox dibersihkan.');
    };

    const selected = emails.find((e) => e.id === selectedId) ?? emails[0] ?? null;

    return (
        <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <header className="border-b border-[#e3e3e0] bg-white dark:border-[#3E3A3A] dark:bg-[#161615]">
                <div className="mx-auto flex max-w-6xl items-center justify-between px-6 py-4">
                    <div className="flex items-center gap-4">
                        <Link to="/" className="inline-flex items-center rounded-md dark:bg-white dark:px-2 dark:py-1">
                            <img src={taohLogo} alt="TAOH" className="h-7 w-auto" />
                        </Link>
                        <span className="rounded bg-[#DC2626] px-2 py-0.5 font-mono text-xs font-bold text-white">
                            DEV MAIL VIEWER
                        </span>
                    </div>
                    <div className="flex items-center gap-2 text-xs">
                        <button
                            type="button"
                            onClick={() => void loadEmails()}
                            className="cursor-pointer rounded-sm border border-[#e3e3e0] px-3 py-1.5 hover:border-black dark:border-[#3E3A3A]"
                        >
                            Refresh
                        </button>
                        <button
                            type="button"
                            onClick={() => void handleClear()}
                            className="cursor-pointer rounded-sm border border-[#e3e3e0] px-3 py-1.5 hover:border-[#DC2626] dark:border-[#3E3A3A]"
                        >
                            Bersihkan
                        </button>
                        <Link to="/dashboard" className="rounded-sm bg-[#DC2626] px-3 py-1.5 text-white">
                            Dashboard
                        </Link>
                    </div>
                </div>
            </header>

            <main className="mx-auto grid max-w-6xl gap-6 px-6 py-8 md:grid-cols-3">
                <aside className="overflow-hidden rounded-lg border border-[#e3e3e0] bg-white dark:border-[#3E3A3A] dark:bg-[#161615]">
                    <div className="border-b border-[#e3e3e0] px-4 py-3 text-xs font-semibold dark:border-[#3E3A3A]">
                        Email Tertangkap ({emails.length})
                    </div>
                    {emails.length === 0 ? (
                        <p className="p-4 text-xs text-[#706f6c]">
                            Belum ada email keluar. Coba fitur Lupa Password atau Verifikasi Email.
                        </p>
                    ) : (
                        <ul className="divide-y divide-[#e3e3e0] dark:divide-[#3E3A3A]">
                            {emails.map((email) => (
                                <li key={email.id}>
                                    <button
                                        type="button"
                                        onClick={() => setSelectedId(email.id)}
                                        className={`w-full cursor-pointer px-4 py-3 text-left text-xs transition hover:bg-neutral-50 dark:hover:bg-neutral-900 ${
                                            selected?.id === email.id ? 'bg-rose-50 dark:bg-rose-950/30' : ''
                                        }`}
                                    >
                                        <div className="truncate font-semibold">{email.subject}</div>
                                        <div className="mt-0.5 truncate text-[11px] text-[#706f6c]">
                                            Kepada: {email.to}
                                        </div>
                                        <div className="mt-0.5 font-mono text-[10px] text-[#706f6c]">
                                            {email.sentAt}
                                        </div>
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </aside>

                <section className="overflow-hidden rounded-lg border border-[#e3e3e0] bg-white md:col-span-2 dark:border-[#3E3A3A] dark:bg-[#161615]">
                    {selected ? (
                        <>
                            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#e3e3e0] px-5 py-4 dark:border-[#3E3A3A]">
                                <div>
                                    <h2 className="text-sm font-semibold">{selected.subject}</h2>
                                    <p className="text-xs text-[#706f6c]">
                                        To: <span className="font-mono">{selected.to}</span> · {selected.sentAt}
                                    </p>
                                </div>
                                <div className="flex items-center gap-1 font-mono text-xs">
                                    <button
                                        type="button"
                                        onClick={() => setMode('html')}
                                        className={`cursor-pointer rounded px-2.5 py-1 ${
                                            mode === 'html'
                                                ? 'bg-[#DC2626] text-white'
                                                : 'border border-[#e3e3e0] dark:border-[#3E3A3A]'
                                        }`}
                                    >
                                        HTML
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setMode('text')}
                                        className={`cursor-pointer rounded px-2.5 py-1 ${
                                            mode === 'text'
                                                ? 'bg-[#DC2626] text-white'
                                                : 'border border-[#e3e3e0] dark:border-[#3E3A3A]'
                                        }`}
                                    >
                                        Text
                                    </button>
                                </div>
                            </div>
                            {mode === 'html' ? (
                                <iframe
                                    title={selected.subject}
                                    srcDoc={selected.htmlBody}
                                    sandbox="allow-popups allow-top-navigation-by-user-activation"
                                    className="h-[420px] w-full bg-white"
                                />
                            ) : (
                                <pre className="m-0 overflow-x-auto p-5 font-mono text-xs whitespace-pre-wrap">
                                    {selected.textBody}
                                </pre>
                            )}
                        </>
                    ) : (
                        <div className="p-8 text-center text-xs text-[#706f6c]">
                            Pilih email di sebelah kiri untuk melihat pratinjau.
                        </div>
                    )}
                </section>
            </main>
        </div>
    );
}
