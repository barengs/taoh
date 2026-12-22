import type { ComponentType } from 'react';

export interface PluginRoute {
    path: string;
    title: string;
    component: ComponentType<{ onNavigate: (path: string) => void }>;
}

export interface PluginNavItem {
    label: string;
    path: string;
}

export interface FrontendPlugin {
    id: string;
    name: string;
    version: string;
    routes?: PluginRoute[];
    navItems?: PluginNavItem[];
}
