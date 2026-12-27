import { useState, type FormEvent } from 'react';
import { toast } from 'react-toastify';

import { useFormErrors } from '@/hooks/useFormErrors';
import { Link } from '@/router';
import { apiRequest } from '@/services/api';

import taohLogo from '../../../images/taoh-logo.png';

export default function ForgotPassword() {
    const [email, setEmail] = useState('');
    const [submitting, setSubmitting] = useState(false);
    const [sentMessage, setSentMessage] = useState<string | null>(null);
    const { fieldError, generalError, setFromError, clearField, reset } = useFormErrors();

    const handleSubmit = async (event: FormEvent) => {
        event.preventDefault();
        reset();
        setSubmitting(true);
        try {
            const res = await apiRequest<{ message: string }>('/api/auth/forgot-password', {
                method: 'POST',
                body: JSON.stringify({ email }),
            });
            setSentMessage(res.message);
            toast.success(res.message);
        } catch (err) {
            setFromError(err);
        } finally {
            setSubmitting(false);
        }
    };

    return (
        <div className="flex min-h-screen flex-col items-center justify-center bg-[#FDFDFC] p-6 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <div className="w-full max-w-md rounded-lg border border-[#e3e3e0] bg-white p-8 shadow-xs dark:border-[#3E3A3A] dark:bg-[#161615]">
                <div className="mb-6 flex items-center justify-between">
                    <Link to="/" className="inline-flex items-center rounded-md dark:bg-white dark:px-2 dark:py-1">
                        <img src={taohLogo} alt="TAOH" className="h-8 w-auto" />
                    </Link>
                    <Link
                        to="/login"
                        className="text-xs text-[#706f6c] underline underline-offset-4 hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                    >
                        Kembali ke Login
                    </Link>
                </div>

                <h1 className="mb-1 text-lg font-semibold">Lupa Password</h1>
                <p className="mb-6 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                    Masukkan alamat email Anda untuk menerima tautan pengaturan ulang kata sandi.
                </p>

                {sentMessage && (
                    <div className="mb-4 rounded-sm border border-emerald-300 bg-emerald-50 px-3 py-2 text-xs text-emerald-800 dark:border-emerald-900 dark:bg-emerald-950/40 dark:text-emerald-300">
                        {sentMessage}
                        {import.meta.env.DEV && (
                            <div className="mt-1">
                                Mode dev: buka{' '}
                                <Link to="/dev/mail" className="font-semibold underline">
                                    /dev/mail
                                </Link>{' '}
                                untuk melihat email yang terkirim.
                            </div>
                        )}
                    </div>
                )}

                {generalError && (
                    <div className="mb-4 rounded-sm border border-red-300 bg-red-50 px-3 py-2 text-xs text-red-700 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300">
                        {generalError}
                    </div>
                )}

                <form onSubmit={(e) => void handleSubmit(e)} className="space-y-4">
                    <div>
                        <label htmlFor="email" className="mb-1 block text-xs font-medium">
                            Email
                        </label>
                        <input
                            id="email"
                            type="email"
                            value={email}
                            onChange={(e) => {
                                setEmail(e.target.value);
                                clearField('email');
                            }}
                            required
                            autoComplete="email"
                            className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                        />
                        {fieldError('email') && (
                            <p className="mt-1 text-xs text-red-600 dark:text-red-400">{fieldError('email')}</p>
                        )}
                    </div>

                    <button
                        type="submit"
                        disabled={submitting}
                        className="w-full cursor-pointer rounded-sm bg-[#DC2626] px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-[#B91C1C] disabled:opacity-60"
                    >
                        {submitting ? 'Mengirim...' : 'Kirim Tautan Reset Password'}
                    </button>
                </form>
            </div>
        </div>
    );
}
