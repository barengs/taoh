import type { FrontendPlugin, PluginNavItem, PluginRoute } from '@/plugins/types';

const registeredPlugins: FrontendPlugin[] = [];

export function registerPlugin(plugin: FrontendPlugin): void {
    if (registeredPlugins.some((existing) => existing.id === plugin.id)) {
        return;
    }

    registeredPlugins.push(plugin);
}

export function getFrontendPlugins(): readonly FrontendPlugin[] {
    return registeredPlugins;
}

export function matchPluginRoute(pathname: string): PluginRoute | undefined {
    for (const plugin of registeredPlugins) {
        const matched = plugin.routes?.find((route) => route.path === pathname);
        if (matched) {
            return matched;
        }
    }

    return undefined;
}

export function getPluginNavItems(): PluginNavItem[] {
    return registeredPlugins.flatMap((plugin) => plugin.navItems ?? []);
}
