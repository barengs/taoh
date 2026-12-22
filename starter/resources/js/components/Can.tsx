import type { ReactNode } from 'react';

import { useAppSelector } from '@/store/hooks';

interface CanProps {
    role?: string;
    anyRole?: readonly string[];
    permission?: string;
    anyPermission?: readonly string[];
    fallback?: ReactNode;
    children: ReactNode;
}

export function Can({ role, anyRole, permission, anyPermission, fallback = null, children }: CanProps) {
    const { roles, permissions } = useAppSelector((state) => state.rbac);
    const hasWildcard = permissions.includes('*');

    const roleOk =
        (!role || roles.includes(role)) && (!anyRole || anyRole.some((candidate) => roles.includes(candidate)));

    const permissionOk =
        (!permission || hasWildcard || permissions.includes(permission)) &&
        (!anyPermission || hasWildcard || anyPermission.some((candidate) => permissions.includes(candidate)));

    return roleOk && permissionOk ? <>{children}</> : <>{fallback}</>;
}
