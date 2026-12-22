export interface PluginMeta {
    id: string;
    name: string;
    version: string;
    description: string;
}

export interface AppBootstrap {
    name: string;
    taohVersion: string;
    environment: string;
    status: string | null;
    plugins: PluginMeta[];
}

export interface ApiVersionResponse {
    taoh: string;
}

declare global {
    interface Window {
        __APP_BOOTSTRAP__?: AppBootstrap;
    }
}
