import { useState, type FormEvent } from 'react';

import { useFormErrors } from '@/hooks/useFormErrors';
import { Link, useNavigate } from '@/router';
import { useAppDispatch, useAppSelector } from '@/store/hooks';
import { registerUser } from '@/store/slices/authSlice';

import taohLogo from '../../../images/taoh-logo.png';

export default function Register() {
    const dispatch = useAppDispatch();
    const navigate = useNavigate();
    const { status } = useAppSelector((state) => state.auth);
    const { fieldError, generalError, setFromError, clearField, reset } = useFormErrors();

    const [name, setName] = useState('');
    const [email, setEmail] = useState('');
    const [password, setPassword] = useState('');
    const [passwordConfirmation, setPasswordConfirmation] = useState('');

    const handleSubmit = async (event: FormEvent) => {
        event.preventDefault();
        reset();

        const result = await dispatch(
            registerUser({
                name,
                email,
                password,
                password_confirmation: passwordConfirmation,
            }),
        );
        if (registerUser.fulfilled.match(result)) {
            navigate('/dashboard');
        } else {
            setFromError(result.payload ?? result.error);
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
                        to="/"
                        className="text-xs text-[#706f6c] underline underline-offset-4 hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                    >
                        Kembali
                    </Link>
                </div>

                <h1 className="mb-1 text-lg font-semibold">Buat Akun Baru</h1>
                <p className="mb-6 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                    Validasi otomatis oleh backend Rust (`Valid&lt;RegisterInput&gt;`).
                </p>

                {generalError && (
                    <div className="mb-4 rounded-sm border border-red-300 bg-red-50 px-3 py-2 text-xs text-red-700 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300">
                        {generalError}
                    </div>
                )}

                <form onSubmit={(e) => void handleSubmit(e)} className="space-y-4">
                    <div>
                        <label htmlFor="name" className="mb-1 block text-xs font-medium">
                            Nama Lengkap
                        </label>
                        <input
                            id="name"
                            type="text"
                            value={name}
                            onChange={(e) => {
                                setName(e.target.value);
                                clearField('name');
                            }}
                            required
                            autoComplete="name"
                            className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                        />
                        {fieldError('name') && (
                            <p className="mt-1 text-xs text-red-600 dark:text-red-400">{fieldError('name')}</p>
                        )}
                    </div>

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

                    <div>
                        <label htmlFor="password" className="mb-1 block text-xs font-medium">
                            Password (minimal 8 karakter)
                        </label>
                        <input
                            id="password"
                            type="password"
                            value={password}
                            onChange={(e) => {
                                setPassword(e.target.value);
                                clearField('password');
                            }}
                            required
                            minLength={8}
                            autoComplete="new-password"
                            className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                        />
                        {fieldError('password') && (
                            <p className="mt-1 text-xs text-red-600 dark:text-red-400">{fieldError('password')}</p>
                        )}
                    </div>

                    <div>
                        <label htmlFor="password_confirmation" className="mb-1 block text-xs font-medium">
                            Konfirmasi Password
                        </label>
                        <input
                            id="password_confirmation"
                            type="password"
                            value={passwordConfirmation}
                            onChange={(e) => {
                                setPasswordConfirmation(e.target.value);
                                clearField('password');
                            }}
                            required
                            minLength={8}
                            autoComplete="new-password"
                            className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                        />
                    </div>

                    <button
                        type="submit"
                        disabled={status === 'loading'}
                        className="w-full cursor-pointer rounded-sm bg-[#DC2626] px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-[#B91C1C] disabled:cursor-not-allowed disabled:opacity-60"
                    >
                        {status === 'loading' ? 'Mendaftarkan...' : 'Daftar'}
                    </button>
                </form>

                <p className="mt-6 text-center text-xs text-[#706f6c] dark:text-[#A1A09A]">
                    Sudah punya akun?{' '}
                    <Link to="/login" className="font-medium text-[#DC2626] underline underline-offset-4">
                        Masuk di sini
                    </Link>
                </p>
            </div>
        </div>
    );
}
