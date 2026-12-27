import { useEffect, useState } from 'react';
import { toast } from 'react-toastify';

import { Link, useNavigate } from '@/router';
import { apiRequest } from '@/services/api';
import { useAppDispatch } from '@/store/hooks';
import { fetchCurrentUser } from '@/store/slices/authSlice';

import taohLogo from '../../../images/taoh-logo.png';

export default function VerifyEmail() {
    const dispatch = useAppDispatch();
    const navigate = useNavigate();
    const [status, setStatus] = useState<'idle' | 'verifying' | 'verified' | 'error'>('idle');
    const [message, setMessage] = useState('');

    useEffect(() => {
        const token = typeof window !== 'undefined' ? new URLSearchParams(window.location.search).get('token') : null;
        if (!token) {
            setStatus('error');
            setMessage('Token verifikasi tidak ditemukan di URL.');
            return;
        }

        setStatus('verifying');
        void apiRequest<{ message: string }>('/api/auth/email/verify', {
            method: 'POST',
            body: JSON.stringify({ token }),
        })
            .then((res) => {
                setStatus('verified');
                setMessage(res.message);
                toast.success(res.message);
                void dispatch(fetchCurrentUser());
            })
            .catch((err: unknown) => {
                setStatus('error');
                setMessage(err instanceof Error ? err.message : 'Verifikasi email gagal.');
            });
    }, [dispatch]);

    return (
        <div className="flex min-h-screen flex-col items-center justify-center bg-[#FDFDFC] p-6 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <div className="w-full max-w-md rounded-lg border border-[#e3e3e0] bg-white p-8 text-center shadow-xs dark:border-[#3E3A3A] dark:bg-[#161615]">
                <div className="mb-5 flex justify-center">
                    <Link to="/" className="inline-flex items-center rounded-md dark:bg-white dark:px-2 dark:py-1">
                        <img src={taohLogo} alt="TAOH" className="h-8 w-auto" />
                    </Link>
                </div>

                <h1 className="mb-2 text-lg font-semibold">Verifikasi Email</h1>
                <p className="mb-6 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                    {status === 'verifying' ? 'Memverifikasi token email Anda...' : message}
                </p>

                <button
                    type="button"
                    onClick={() => navigate('/dashboard')}
                    className="cursor-pointer rounded-sm bg-[#DC2626] px-4 py-2 text-xs font-medium text-white hover:bg-[#B91C1C]"
                >
                    Ke Dashboard
                </button>
            </div>
        </div>
    );
}
