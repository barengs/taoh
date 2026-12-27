import { useState, type FormEvent } from 'react';
import { toast } from 'react-toastify';

import { useFormErrors } from '@/hooks/useFormErrors';
import { Link, useNavigate } from '@/router';
import { apiRequest } from '@/services/api';

import taohLogo from '../../../images/taoh-logo.png';

function readQueryParam(key: string): string {
    if (typeof window === 'undefined') {
        return '';
    }
    return new URLSearchParams(window.location.search).get(key) ?? '';
}

export default function ResetPassword() {
    const navigate = useNavigate();
    const [email, setEmail] = useState(() => readQueryParam('email'));
    const [token, setToken] = useState(() => readQueryParam('token'));
    const [password, setPassword] = useState('');
    const [passwordConfirmation, setPasswordConfirmation] = useState('');
    const [submitting, setSubmitting] = useState(false);
    const { fieldError, generalError, setFromError, clearField, reset } = useFormErrors();

    const handleSubmit = async (event: FormEvent) => {
        event.preventDefault();
        reset();
        setSubmitting(true);
        try {
            const res = await apiRequest<{ message: string }>('/api/auth/reset-password', {
                method: 'POST',
                body: JSON.stringify({
                    email,
                    token,
                    password,
                    password_confirmation: passwordConfirmation,
                }),
            });
            toast.success(res.message);
            navigate('/login');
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
                        Login
                    </Link>
                </div>

                <h1 className="mb-1 text-lg font-semibold">Atur Ulang Password</h1>
                <p className="mb-6 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                    Masukkan password baru Anda (minimal 8 karakter).
                </p>

                {generalError && (
                    <div className="mb-4 rounded-sm border border-red-300 bg-red-50 px-3 py-2 text-xs text-red-700 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300">
                        {generalError}
                    </div>
                )}

                <form onSubmit={(e) => void handleSubmit(e)} className="space-y-4">
                    <div>
                        <label htmlFor="reset-email" className="mb-1 block text-xs font-medium">
                            Email
                        </label>
                        <input
                            id="reset-email"
                            type="email"
                            value={email}
                            onChange={(e) => {
                                setEmail(e.target.value);
                                clearField('email');
                            }}
                            required
                            className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                        />
                        {fieldError('email') && <p className="mt-1 text-xs text-red-600">{fieldError('email')}</p>}
                    </div>

                    <div>
                        <label htmlFor="reset-token" className="mb-1 block text-xs font-medium">
                            Token Reset
                        </label>
                        <input
                            id="reset-token"
                            type="text"
                            value={token}
                            onChange={(e) => {
                                setToken(e.target.value);
                                clearField('token');
                            }}
                            required
                            className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 font-mono text-xs outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                        />
                        {fieldError('token') && <p className="mt-1 text-xs text-red-600">{fieldError('token')}</p>}
                    </div>

                    <div>
                        <label htmlFor="reset-password" className="mb-1 block text-xs font-medium">
                            Password Baru
                        </label>
                        <input
                            id="reset-password"
                            type="password"
                            value={password}
                            onChange={(e) => {
                                setPassword(e.target.value);
                                clearField('password');
                            }}
                            required
                            minLength={8}
                            className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                        />
                        {fieldError('password') && (
                            <p className="mt-1 text-xs text-red-600">{fieldError('password')}</p>
                        )}
                    </div>

                    <div>
                        <label htmlFor="reset-password-confirm" className="mb-1 block text-xs font-medium">
                            Konfirmasi Password Baru
                        </label>
                        <input
                            id="reset-password-confirm"
                            type="password"
                            value={passwordConfirmation}
                            onChange={(e) => setPasswordConfirmation(e.target.value)}
                            required
                            minLength={8}
                            className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                        />
                    </div>

                    <button
                        type="submit"
                        disabled={submitting}
                        className="w-full cursor-pointer rounded-sm bg-[#DC2626] px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-[#B91C1C] disabled:opacity-60"
                    >
                        {submitting ? 'Menyimpan...' : 'Simpan Password Baru'}
                    </button>
                </form>
            </div>
        </div>
    );
}
