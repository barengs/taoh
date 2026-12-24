import { useEffect, useState, type FormEvent } from 'react';

import { Can } from '@/components/Can';
import { DataTable } from '@/components/ui/DataTable';
import { useFormErrors } from '@/hooks/useFormErrors';
import { Link } from '@/router';
import { apiRequest } from '@/services/api';
import { useAppDispatch, useAppSelector } from '@/store/hooks';
import { createPermission, createRole, fetchPermissions, fetchRoles } from '@/store/slices/rbacSlice';
import { pushToast } from '@/store/slices/toastSlice';

import taohLogo from '../../../images/taoh-logo.png';

interface RbacUserRow {
    id: number;
    name: string;
    email: string;
    roles: string[];
}

export default function RbacAdmin() {
    const dispatch = useAppDispatch();
    const { availableRoles, availablePermissions } = useAppSelector((state) => state.rbac);
    const { fieldError, generalError, setFromError, reset } = useFormErrors();

    const [roleName, setRoleName] = useState('');
    const [rolePermissions, setRolePermissions] = useState('');
    const [permissionName, setPermissionName] = useState('');
    const [notice, setNotice] = useState<string | null>(null);
    const [users, setUsers] = useState<RbacUserRow[]>([]);

    useEffect(() => {
        void dispatch(fetchRoles());
        void dispatch(fetchPermissions());
        void apiRequest<RbacUserRow[]>('/api/rbac/users')
            .then(setUsers)
            .catch(() => {});
    }, [dispatch]);

    const handleToggleUserRole = async (userRow: RbacUserRow, role: string) => {
        const nextRoles = userRow.roles.includes(role)
            ? userRow.roles.filter((r) => r !== role)
            : [...userRow.roles, role];
        await apiRequest(`/api/rbac/users/${userRow.id}/roles`, {
            method: 'POST',
            body: JSON.stringify({ roles: nextRoles }),
        });
        setUsers((prev) => prev.map((u) => (u.id === userRow.id ? { ...u, roles: nextRoles } : u)));
        dispatch(pushToast({ message: `Role untuk ${userRow.name} diperbarui.`, tone: 'success' }));
    };

    const handleDeleteRole = async (id: number, name: string) => {
        await apiRequest(`/api/rbac/roles/${id}`, { method: 'DELETE' });
        void dispatch(fetchRoles());
        dispatch(pushToast({ message: `Role "${name}" dihapus.`, tone: 'info' }));
    };

    const handleCreateRole = async (event: FormEvent) => {
        event.preventDefault();
        reset();
        setNotice(null);

        const permissions = rolePermissions
            .split(',')
            .map((p) => p.trim())
            .filter(Boolean);

        const result = await dispatch(createRole({ name: roleName, permissions }));
        if (createRole.fulfilled.match(result)) {
            setRoleName('');
            setRolePermissions('');
            setNotice(`Role "${result.payload.name}" berhasil disimpan.`);
        } else {
            setFromError(result.error);
        }
    };

    const handleCreatePermission = async (event: FormEvent) => {
        event.preventDefault();
        reset();
        setNotice(null);

        const result = await dispatch(createPermission({ name: permissionName }));
        if (createPermission.fulfilled.match(result)) {
            setPermissionName('');
            setNotice(`Permission "${result.payload.name}" berhasil ditambahkan.`);
        } else {
            setFromError(result.error);
        }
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
                            <Link to="/admin/rbac" className="font-medium text-[#DC2626]">
                                RBAC
                            </Link>
                        </nav>
                    </div>
                </div>
            </header>

            <main className="mx-auto max-w-5xl px-6 py-10">
                <h1 className="text-2xl font-semibold">Manajemen Role & Permission (RBAC)</h1>
                <p className="mt-1 mb-6 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    Terhubung langsung ke <code>/api/rbac/*</code> dan dilindungi middleware permission Taoh.
                </p>

                {notice && (
                    <div className="mb-4 rounded-sm border border-emerald-300 bg-emerald-50 px-3 py-2 text-xs text-emerald-800 dark:border-emerald-900/60 dark:bg-emerald-950/40 dark:text-emerald-300">
                        {notice}
                    </div>
                )}

                {generalError && (
                    <div className="mb-4 rounded-sm border border-red-300 bg-red-50 px-3 py-2 text-xs text-red-700 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300">
                        {generalError}
                    </div>
                )}

                <Can
                    permission="roles.view"
                    fallback={
                        <div className="rounded-lg border border-amber-300 bg-amber-50 p-5 text-sm text-amber-900 dark:border-amber-900/60 dark:bg-amber-950/40 dark:text-amber-200">
                            Akun Anda belum memiliki permission <code>roles.view</code>. Tetapkan role{' '}
                            <code>super-admin</code> atau <code>admin</code> untuk mengelola RBAC.
                        </div>
                    }
                >
                    <div className="grid gap-6 md:grid-cols-2">
                        <section className="rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3A3A] dark:bg-[#161615]">
                            <h2 className="mb-4 text-sm font-semibold">Daftar Role ({availableRoles.length})</h2>
                            <ul className="space-y-3 text-sm">
                                {availableRoles.map((role) => (
                                    <li
                                        key={role.id}
                                        className="rounded-sm border border-[#e3e3e0] p-3 dark:border-[#3E3A3A]"
                                    >
                                        <div className="flex items-center justify-between font-medium">
                                            <span>{role.name}</span>
                                            <Can permission="roles.manage">
                                                <button
                                                    type="button"
                                                    onClick={() => void handleDeleteRole(role.id, role.name)}
                                                    className="cursor-pointer text-xs text-red-600 hover:underline"
                                                >
                                                    Hapus
                                                </button>
                                            </Can>
                                        </div>
                                        <div className="mt-1 flex flex-wrap gap-1.5">
                                            {role.permissions.map((perm) => (
                                                <span
                                                    key={perm}
                                                    className="rounded bg-[#DC2626]/10 px-2 py-0.5 font-mono text-[11px] text-[#DC2626]"
                                                >
                                                    {perm}
                                                </span>
                                            ))}
                                        </div>
                                    </li>
                                ))}
                            </ul>

                            <Can permission="roles.manage">
                                <form
                                    onSubmit={(e) => void handleCreateRole(e)}
                                    className="mt-6 space-y-3 border-t border-[#e3e3e0] pt-4 dark:border-[#3E3A3A]"
                                >
                                    <h3 className="text-xs font-semibold uppercase tracking-wide text-[#706f6c]">
                                        Tambah / Perbarui Role
                                    </h3>
                                    <input
                                        type="text"
                                        placeholder="Nama role (mis. editor)"
                                        value={roleName}
                                        onChange={(e) => setRoleName(e.target.value)}
                                        required
                                        className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-1.5 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                                    />
                                    {fieldError('name') && <p className="text-xs text-red-600">{fieldError('name')}</p>}
                                    <input
                                        type="text"
                                        placeholder="Permissions pisah koma (mis. posts.view, posts.edit)"
                                        value={rolePermissions}
                                        onChange={(e) => setRolePermissions(e.target.value)}
                                        className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-1.5 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                                    />
                                    <button
                                        type="submit"
                                        className="cursor-pointer rounded-sm bg-[#DC2626] px-4 py-1.5 text-xs font-medium text-white hover:bg-[#B91C1C]"
                                    >
                                        Simpan Role
                                    </button>
                                </form>
                            </Can>
                        </section>

                        <section className="rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3A3A] dark:bg-[#161615]">
                            <h2 className="mb-4 text-sm font-semibold">
                                Daftar Permission ({availablePermissions.length})
                            </h2>
                            <div className="flex flex-wrap gap-2">
                                {availablePermissions.map((perm) => (
                                    <span
                                        key={perm.id}
                                        className="rounded-sm border border-[#e3e3e0] px-2.5 py-1 font-mono text-xs dark:border-[#3E3A3A]"
                                    >
                                        {perm.name}
                                    </span>
                                ))}
                            </div>

                            <Can permission="roles.manage">
                                <form
                                    onSubmit={(e) => void handleCreatePermission(e)}
                                    className="mt-6 space-y-3 border-t border-[#e3e3e0] pt-4 dark:border-[#3E3A3A]"
                                >
                                    <h3 className="text-xs font-semibold uppercase tracking-wide text-[#706f6c]">
                                        Tambah Permission Baru
                                    </h3>
                                    <input
                                        type="text"
                                        placeholder="Nama permission (mis. reports.export)"
                                        value={permissionName}
                                        onChange={(e) => setPermissionName(e.target.value)}
                                        required
                                        className="w-full rounded-sm border border-[#e3e3e0] bg-white px-3 py-1.5 text-sm outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                                    />
                                    <button
                                        type="submit"
                                        className="cursor-pointer rounded-sm bg-[#1b1b18] px-4 py-1.5 text-xs font-medium text-white hover:bg-black dark:bg-[#eeeeec] dark:text-[#1C1C1A]"
                                    >
                                        Tambah Permission
                                    </button>
                                </form>
                            </Can>
                        </section>
                    </div>

                    <section className="mt-6 rounded-lg border border-[#e3e3e0] bg-white p-6 dark:border-[#3E3A3A] dark:bg-[#161615]">
                        <h2 className="mb-4 text-sm font-semibold">Penugasan Role Pengguna ({users.length})</h2>
                        <DataTable
                            rows={users}
                            getRowKey={(u) => u.id}
                            searchPlaceholder="Cari nama atau email pengguna..."
                            searchFilter={(u, q) =>
                                u.name.toLowerCase().includes(q) || u.email.toLowerCase().includes(q)
                            }
                            columns={[
                                {
                                    key: 'name',
                                    header: 'Pengguna',
                                    render: (u) => <span className="font-medium">{u.name}</span>,
                                },
                                { key: 'email', header: 'Email', render: (u) => u.email },
                                {
                                    key: 'roles',
                                    header: 'Role',
                                    render: (u) => (
                                        <div className="flex flex-wrap gap-1.5">
                                            {availableRoles.map((r) => {
                                                const active = u.roles.includes(r.name);
                                                return (
                                                    <button
                                                        key={r.id}
                                                        type="button"
                                                        onClick={() => void handleToggleUserRole(u, r.name)}
                                                        className={`cursor-pointer rounded-full px-2.5 py-0.5 text-[11px] font-medium transition-colors ${
                                                            active
                                                                ? 'bg-[#DC2626] text-white'
                                                                : 'border border-[#e3e3e0] text-[#706f6c] hover:border-[#DC2626] dark:border-[#3E3A3A]'
                                                        }`}
                                                    >
                                                        {r.name}
                                                    </button>
                                                );
                                            })}
                                        </div>
                                    ),
                                },
                            ]}
                        />
                    </section>
                </Can>
            </main>
        </div>
    );
}
