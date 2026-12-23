import { createContext, useCallback, useContext, useEffect, type AnchorHTMLAttributes, type ReactNode } from 'react';

import { useAppDispatch, useAppSelector } from '@/store/hooks';
import { setPath } from '@/store/slices/appSlice';

export type RouteParams = Record<string, string>;

interface RouterContextValue {
    pathname: string;
    params: RouteParams;
    navigate: (to: string, options?: { replace?: boolean }) => void;
}

const RouterContext = createContext<RouterContextValue>({
    pathname: '/',
    params: {},
    navigate: () => {},
});

/**
 * Matches a route pattern (e.g. `/users/:id`) against a concrete pathname.
 */
export function matchRoute(pattern: string, pathname: string): RouteParams | null {
    const normPattern = pattern === '/' ? '/' : pattern.replace(/\/+$/, '');
    const normPath = pathname === '/' ? '/' : pathname.replace(/\/+$/, '');

    const patternParts = normPattern.split('/').filter(Boolean);
    const pathParts = normPath.split('/').filter(Boolean);

    if (patternParts.length !== pathParts.length) {
        return null;
    }

    const params: RouteParams = {};
    for (let i = 0; i < patternParts.length; i += 1) {
        const expected = patternParts[i];
        const actual = pathParts[i];
        if (expected.startsWith(':')) {
            params[expected.slice(1)] = decodeURIComponent(actual);
        } else if (expected !== actual) {
            return null;
        }
    }

    return params;
}

export function RouterProvider({ children, params = {} }: { children: ReactNode; params?: RouteParams }) {
    const dispatch = useAppDispatch();
    const pathname = useAppSelector((state) => state.app.currentPath);

    const navigate = useCallback(
        (to: string, options?: { replace?: boolean }) => {
            const target = to.startsWith('/') ? to : `/${to}`;
            if (typeof window !== 'undefined' && window.location.pathname !== target) {
                if (options?.replace) {
                    window.history.replaceState({}, '', target);
                } else {
                    window.history.pushState({}, '', target);
                }
            }
            dispatch(setPath(target));
        },
        [dispatch],
    );

    useEffect(() => {
        const onPopState = () => {
            dispatch(setPath(window.location.pathname || '/'));
        };

        window.addEventListener('popstate', onPopState);
        return () => window.removeEventListener('popstate', onPopState);
    }, [dispatch]);

    return <RouterContext.Provider value={{ pathname, params, navigate }}>{children}</RouterContext.Provider>;
}

export function useNavigate() {
    return useContext(RouterContext).navigate;
}

export function usePathname() {
    return useContext(RouterContext).pathname;
}

export function useParams(): RouteParams {
    return useContext(RouterContext).params;
}

interface LinkProps extends Omit<AnchorHTMLAttributes<HTMLAnchorElement>, 'href'> {
    to: string;
    replace?: boolean;
}

export function Link({ to, replace = false, onClick, children, ...rest }: LinkProps) {
    const navigate = useNavigate();

    return (
        <a
            href={to}
            onClick={(event) => {
                onClick?.(event);
                if (
                    event.defaultPrevented ||
                    event.button !== 0 ||
                    event.metaKey ||
                    event.ctrlKey ||
                    event.shiftKey ||
                    event.altKey
                ) {
                    return;
                }
                event.preventDefault();
                navigate(to, { replace });
            }}
            {...rest}
        >
            {children}
        </a>
    );
}

export function ProtectedRoute({ children, redirectTo = '/login' }: { children: ReactNode; redirectTo?: string }) {
    const { user, initialized } = useAppSelector((state) => state.auth);
    const navigate = useNavigate();

    useEffect(() => {
        if (initialized && !user) {
            navigate(redirectTo, { replace: true });
        }
    }, [initialized, user, navigate, redirectTo]);

    if (!initialized) {
        return (
            <div className="flex min-h-screen items-center justify-center bg-[#FDFDFC] text-sm text-[#706f6c] dark:bg-[#0a0a0a] dark:text-[#A1A09A]">
                Memuat sesi...
            </div>
        );
    }

    if (!user) {
        return null;
    }

    return <>{children}</>;
}
