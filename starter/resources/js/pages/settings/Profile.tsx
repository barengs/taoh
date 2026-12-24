import { useEffect, useState, type FormEvent } from 'react';

import { FormField } from '@/components/ui/FormField';
import { useFormErrors } from '@/hooks/useFormErrors';
import { Link } from '@/router';
import { apiRequest } from '@/services/api';
import { useAppDispatch, useAppSelector } from '@/store/hooks';
import { fetchCurrentUser } from '@/store/slices/authSlice';
import { pushToast } from '@/store/slices/toastSlice';

import taohLogo from '../../../images/taoh-logo.png';

interface TokenItem {
    id: number;
    name: string;
    abilities: string[];
    createdAt: string;
}

interface IssuedTokenResponse extends TokenItem {
    plainTextToken: string;
}

export default function ProfileSettings() {
    const dispatch = useAppDispatch();
    const { user } = useAppSelector((state) => state.auth);
    const profileErrors = useFormErrors();
    const passwordErrors = useFormErrors();

    const [name, setName] = useState(user?.name ?? '');
    const [email, setEmail] = useState(user?.email ?? '');
    const [currentPassword, setCurrentPassword] = useState('');
    const [password, setPassword] = useState('');
    const [passwordConfirmation, setPasswordConfirmation] = useState('');

    const [tokens, setTokens] = useState<TokenItem[]>([]);
    const [tokenName, setTokenName] = useState('');
    const [latestPlainToken, setLatestPlainToken] = useState<string | null>(null);

    useEffect(() => {
        if (user) {
            setName(user.name);
            setEmail(user.email);
        }
    }, [user]);

    useEffect(() => {
        void apiRequest<TokenItem[]>('/api/auth/tokens').then(setTokens);
    }, []);

    const handleSaveProfile = async (event: FormEvent) => {
        event.preventDefault();
        profileErrors.reset();
        try {
            await apiRequest('/api/auth/profile', {
                method: 'PATCH',
                body: JSON.stringify({ name, email }),
            });
            await dispatch(fetchCurrentUser());
            dispatch(pushToast({ message: 'Profil berhasil diperbarui.', tone: 'success' }));
        } catch (error) {
            profileErrors.setFromError(error);
        }
    };

    const handleChangePassword = async (event: FormEvent) => {
        event.preventDefault();
        passwordErrors.reset();
        try {
            await apiRequest('/api/auth/password', {
                method: 'PUT',
                body: JSON.stringify({
                    current_password: currentPassword,
                    password,
                    password_confirmation: passwordConfirmation,
                }),
            });
            setCurrentPassword('');
            setPassword('');
            setPasswordConfirmation('');
            dispatch(pushToast({ message: 'Password berhasil diperbarui.', tone: 'success' }));
        } catch (error) {
            passwordErrors.setFromError(error);
        }
    };

    const handleCreateToken = async (event: FormEvent) => {
        event.preventDefault();
        if (!tokenName.trim()) {
            return;
        }
        const issued = await apiRequest<IssuedTokenResponse>('/api/auth/tokens', {
            method: 'POST',
            body: JSON.stringify({ name: tokenName.trim(), abilities: ['*'] }),
        });
        setLatestPlainToken(issued.plainTextToken);
        setTokens((prev) => [issued, ...prev]);
        setTokenName('');
        dispatch(pushToast({ message: `Token "${issued.name}" dibuat.`, tone: 'success' }));
    };

    const handleRevokeToken = async (id: number) => {
        await apiRequest(`/api/auth/tokens/${id}`, { method: 'DELETE' });
        setTokens((prev) => prev.filter((item) => item.id !== id));
        dispatch(pushToast({ message: 'Token berhasil dicabut.', tone: 'info' }));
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
                            <Link
                                to="/dashboard"
                                className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                            >
                                Dashboard
                            </Link>
                            <Link to="/settings/profile" className="font-medium text-[#DC2626]">
                                Profil & Token
                            </Link>
                            <Link
                                to="/admin/rbac"
                                className="text-[#706f6c] hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                            >
                                RBAC
                            </Link>
                        </nav>
                    </div>
                </div>
            </header>

            <main className="mx-auto max-w-5xl space-y-6 px-6 py-10">
                <h1 className="text-2xl font-semibold">Pengaturan Profil & API Token</h1>

                <div className="grid gap-6 md:grid-cols-2">
                    <section className="rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3A3A] dark:bg-[#161615]">
                        <h2 className="mb-4 text-sm font-semibold">Informasi Profil</h2>
                        <form onSubmit={(e) => void handleSaveProfile(e)} className="space-y-4">
                            <FormField
                                id="profile-name"
                                label="Nama"
                                value={name}
                                onChange={(e) => setName(e.target.value)}
                                error={profileErrors.fieldError('name')}
                                required
                            />
                            <FormField
                                id="profile-email"
                                type="email"
                                label="Email"
                                value={email}
                                onChange={(e) => setEmail(e.target.value)}
                                error={profileErrors.fieldError('email')}
                                required
                            />
                            <button
                                type="submit"
                                className="cursor-pointer rounded-sm bg-[#DC2626] px-4 py-2 text-xs font-medium text-white hover:bg-[#B91C1C]"
                            >
                                Simpan Profil
                            </button>
                        </form>
                    </section>

                    <section className="rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3A3A] dark:bg-[#161615]">
                        <h2 className="mb-4 text-sm font-semibold">Ubah Password</h2>
                        <form onSubmit={(e) => void handleChangePassword(e)} className="space-y-4">
                            <FormField
                                id="current-password"
                                type="password"
                                label="Password Saat Ini"
                                value={currentPassword}
                                onChange={(e) => setCurrentPassword(e.target.value)}
                                error={passwordErrors.fieldError('current_password')}
                                required
                            />
                            <FormField
                                id="new-password"
                                type="password"
                                label="Password Baru"
                                value={password}
                                onChange={(e) => setPassword(e.target.value)}
                                error={passwordErrors.fieldError('password')}
                                required
                                minLength={8}
                            />
                            <FormField
                                id="confirm-password"
                                type="password"
                                label="Konfirmasi Password Baru"
                                value={passwordConfirmation}
                                onChange={(e) => setPasswordConfirmation(e.target.value)}
                                required
                                minLength={8}
                            />
                            <button
                                type="submit"
                                className="cursor-pointer rounded-sm bg-[#1b1b18] px-4 py-2 text-xs font-medium text-white hover:bg-black dark:bg-[#eeeeec] dark:text-[#1C1C1A]"
                            >
                                Perbarui Password
                            </button>
                        </form>
                    </section>
                </div>

                <section className="rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3A3A] dark:bg-[#161615]">
                    <h2 className="mb-2 text-sm font-semibold">Personal Access Tokens (API / Mobile)</h2>
                    <p className="mb-4 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                        Token disimpan sebagai hash SHA-256 di database; plaintext hanya ditampilkan sekali saat dibuat.
                    </p>

                    {latestPlainToken && (
                        <div className="mb-4 rounded-sm border border-emerald-300 bg-emerald-50 p-3 font-mono text-xs text-emerald-900 dark:border-emerald-900/60 dark:bg-emerald-950/40 dark:text-emerald-200">
                            Salin token sekarang: <strong>{latestPlainToken}</strong>
                        </div>
                    )}

                    <form onSubmit={(e) => void handleCreateToken(e)} className="mb-4 flex gap-2">
                        <input
                            type="text"
                            placeholder="Nama token (mis. mobile-app)"
                            value={tokenName}
                            onChange={(e) => setTokenName(e.target.value)}
                            className="flex-1 rounded-sm border border-[#e3e3e0] bg-white px-3 py-1.5 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                        />
                        <button
                            type="submit"
                            className="cursor-pointer rounded-sm bg-[#DC2626] px-4 py-1.5 text-xs font-medium text-white hover:bg-[#B91C1C]"
                        >
                            Buat Token
                        </button>
                    </form>

                    <ul className="divide-y divide-[#e3e3e0] text-xs dark:divide-[#3E3A3A]">
                        {tokens.map((tok) => (
                            <li key={tok.id} className="flex items-center justify-between py-2.5">
                                <div>
                                    <span className="font-medium">{tok.name}</span>
                                    <span className="ml-2 text-[#706f6c]">({tok.abilities.join(', ')})</span>
                                </div>
                                <button
                                    type="button"
                                    onClick={() => void handleRevokeToken(tok.id)}
                                    className="cursor-pointer text-red-600 hover:underline"
                                >
                                    Cabut
                                </button>
                            </li>
                        ))}
                    </ul>
                </section>
            </main>
        </div>
    );
}
