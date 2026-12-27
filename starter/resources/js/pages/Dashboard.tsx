import { toast } from 'react-toastify';

import { Can } from '@/components/Can';
import { NotificationBell } from '@/components/NotificationBell';
import { Link, useNavigate } from '@/router';
import { apiRequest } from '@/services/api';
import { useAppDispatch, useAppSelector } from '@/store/hooks';
import { logoutUser } from '@/store/slices/authSlice';

import taohLogo from '../../images/taoh-logo.png';

export default function Dashboard() {
    const dispatch = useAppDispatch();
    const navigate = useNavigate();
    const { user } = useAppSelector((state) => state.auth);
    const { roles, permissions } = useAppSelector((state) => state.rbac);
    const { name, environment } = useAppSelector((state) => state.app);

    const handleLogout = async () => {
        await dispatch(logoutUser());
        navigate('/');
    };

    const handleResendVerification = async () => {
        const res = await apiRequest<{ message: string }>('/api/auth/email/verification-notification', {
            method: 'POST',
        });
        toast.success(res.message);
    };

    return (
        <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <header className="border-b border-[#e3e3e0] bg-white dark:border-[#3E3A3A] dark:bg-[#161615]">
                <div className="mx-auto flex max-w-5xl items-center justify-between px-6 py-4">
                    <div className="flex items-center gap-6">
                        <Link to="/" className="inline-flex items-center rounded-md dark:bg-white dark:px-2 dark:py-1">
                            <img src={taohLogo} alt="TAOH" className="h-7 w-auto" />
                        </Link>
                        <nav className="flex items-center gap-4 text-sm">
                            <Link to="/dashboard" className="font-medium text-[#DC2626]">
                                Dashboard
                            </Link>
                            <Link
                                to="/settings/profile"
                                className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                            >
                                Profil & Token
                            </Link>
                            <Link
                                to="/admin/rbac"
                                className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                            >
                                RBAC
                            </Link>
                            <Link
                                to="/admin/monitor"
                                className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                            >
                                Monitor
                            </Link>
                            {import.meta.env.DEV && (
                                <Link
                                    to="/dev/mail"
                                    className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                                >
                                    Dev Mail
                                </Link>
                            )}
                        </nav>
                    </div>

                    <div className="flex items-center gap-3 text-xs">
                        <NotificationBell />
                        <span className="text-[#706f6c] dark:text-[#A1A09A]">{user?.email}</span>
                        <button
                            type="button"
                            onClick={() => void handleLogout()}
                            className="cursor-pointer rounded-sm border border-[#e3e3e0] px-3 py-1.5 font-medium hover:border-black dark:border-[#3E3A3A] dark:hover:border-white"
                        >
                            Keluar
                        </button>
                    </div>
                </div>
            </header>

            <main className="mx-auto max-w-5xl px-6 py-10">
                {user && user.emailVerified === false && (
                    <div className="mb-6 flex flex-wrap items-center justify-between gap-3 rounded-lg border border-amber-300 bg-amber-50 px-4 py-3 text-xs text-amber-900 dark:border-amber-800 dark:bg-amber-950/40 dark:text-amber-200">
                        <span>Email Anda belum terverifikasi. Verifikasi untuk mengaktifkan penuh akun Anda.</span>
                        <button
                            type="button"
                            onClick={() => void handleResendVerification()}
                            className="cursor-pointer rounded bg-amber-600 px-3 py-1 font-medium text-white hover:bg-amber-700"
                        >
                            Kirim Tautan Verifikasi
                        </button>
                    </div>
                )}

                <div className="mb-8">
                    <h1 className="text-2xl font-semibold">Halo, {user?.name ?? 'Pengguna'}</h1>
                    <p className="mt-1 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        Anda masuk ke <strong>{name}</strong> (env: <code>{environment}</code>).
                    </p>
                </div>

                <div className="grid gap-6 md:grid-cols-2">
                    <section className="rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3A3A] dark:bg-[#161615]">
                        <h2 className="mb-3 text-sm font-semibold">Role Aktif</h2>
                        {roles.length === 0 ? (
                            <p className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                Belum ada role yang ditetapkan. Jalankan <code>taoh db:seed</code> atau tetapkan role
                                melalui RBAC.
                            </p>
                        ) : (
                            <div className="flex flex-wrap gap-2">
                                {roles.map((role) => (
                                    <span
                                        key={role}
                                        className="rounded-full bg-[#DC2626]/10 px-3 py-1 text-xs font-medium text-[#DC2626]"
                                    >
                                        {role}
                                    </span>
                                ))}
                            </div>
                        )}
                    </section>

                    <section className="rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3A3A] dark:bg-[#161615]">
                        <h2 className="mb-3 text-sm font-semibold">Permission Aktif</h2>
                        {permissions.length === 0 ? (
                            <p className="text-xs text-[#706f6c] dark:text-[#A1A09A]">Tidak ada permission khusus.</p>
                        ) : (
                            <div className="flex flex-wrap gap-2">
                                {permissions.map((perm) => (
                                    <span
                                        key={perm}
                                        className="rounded-sm border border-[#e3e3e0] px-2.5 py-0.5 font-mono text-xs dark:border-[#3E3A3A]"
                                    >
                                        {perm}
                                    </span>
                                ))}
                            </div>
                        )}
                    </section>
                </div>

                <Can permission="roles.view">
                    <div className="mt-6 rounded-lg border border-[#DC2626]/30 bg-[#DC2626]/5 p-5 text-sm">
                        Anda memiliki akses <code>roles.view</code>.{' '}
                        <Link to="/admin/rbac" className="font-medium text-[#DC2626] underline underline-offset-4">
                            Buka Manajemen RBAC →
                        </Link>
                    </div>
                </Can>
            </main>
        </div>
    );
}
