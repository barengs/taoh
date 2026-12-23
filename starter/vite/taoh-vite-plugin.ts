import fs from 'node:fs';
import type { AddressInfo } from 'node:net';
import path from 'node:path';
import process from 'node:process';

import { loadEnv, type Plugin, type ResolvedConfig, type UserConfig } from 'vite-plus';

const PLACEHOLDER_ORIGIN = 'http://__taoh_vite_placeholder__.test';
const DEFAULT_CORS_ORIGINS: Array<string | RegExp> = [
    /^https?:\/\/(?:(?:[^:]+\.)?localhost|127\.0\.0\.1|\[::1\])(?::\d+)?$/,
    /^https?:\/\/.*\.test(?::\d+)?$/,
];

export interface TaohVitePluginOptions {
    /** Entry point(s) relative to the project root, e.g. `'resources/js/app.tsx'`. */
    input: string | string[];
    /** Public directory served by the Taoh backend. Defaults to `'public'`. */
    publicDirectory?: string;
    /** Build output directory inside `publicDirectory`. Defaults to `'build'`. */
    buildDirectory?: string;
    /** Path to the hot file written while the dev server is running. Defaults to `'public/hot'`. */
    hotFile?: string;
    /** Paths or glob prefixes that trigger a full browser reload when modified. */
    refresh?: boolean | string | string[];
}

interface NormalizedOptions {
    input: string[];
    publicDirectory: string;
    buildDirectory: string;
    hotFile: string;
    refreshPaths: string[];
}

let exitHandlersBound = false;

export default function taoh(options: TaohVitePluginOptions): Plugin {
    const config = normalizeOptions(options);
    let resolvedConfig: ResolvedConfig;
    let devServerUrl = '';
    let appUrl = 'http://localhost:8000';

    return {
        name: 'taoh',
        enforce: 'post',

        config(userConfig, { command, mode }): UserConfig {
            const env = loadEnv(mode, userConfig.envDir || process.cwd(), '');
            appUrl = env.APP_URL || 'http://localhost:8000';

            const corsOrigins: Array<string | RegExp> = [...DEFAULT_CORS_ORIGINS];
            if (env.APP_URL) {
                corsOrigins.push(env.APP_URL);
            }

            return {
                base: userConfig.base ?? (command === 'build' ? `/${config.buildDirectory}/` : ''),
                publicDir: userConfig.publicDir ?? false,
                build: {
                    manifest: userConfig.build?.manifest ?? 'manifest.json',
                    outDir: userConfig.build?.outDir ?? path.join(config.publicDirectory, config.buildDirectory),
                    assetsInlineLimit: userConfig.build?.assetsInlineLimit ?? 0,
                    rolldownOptions: {
                        input:
                            userConfig.build?.rolldownOptions?.input ??
                            userConfig.build?.rollupOptions?.input ??
                            config.input,
                    },
                },
                optimizeDeps: {
                    entries: userConfig.optimizeDeps?.entries ?? config.input,
                },
                server: {
                    origin: userConfig.server?.origin ?? PLACEHOLDER_ORIGIN,
                    cors: userConfig.server?.cors ?? { origin: corsOrigins },
                },
            };
        },

        configResolved(resolved) {
            resolvedConfig = resolved;
        },

        transform(code) {
            if (resolvedConfig.command === 'serve' && devServerUrl) {
                return code.replaceAll(PLACEHOLDER_ORIGIN, devServerUrl);
            }

            return undefined;
        },

        configureServer(server) {
            const hotFilePath = path.resolve(server.config.root, config.hotFile);

            server.httpServer?.once('listening', () => {
                const address = server.httpServer?.address();
                if (!address || typeof address === 'string') {
                    return;
                }

                devServerUrl = resolveDevServerUrl(address, server.config);

                fs.mkdirSync(path.dirname(hotFilePath), { recursive: true });
                fs.writeFileSync(hotFilePath, devServerUrl);

                setTimeout(() => {
                    server.config.logger.info(`\n  \x1b[36m\x1b[1mTAOH\x1b[0m  \x1b[2mvite plugin\x1b[0m`);
                    server.config.logger.info(`  \x1b[32m➜\x1b[0m  \x1b[1mAPP_URL\x1b[0m: \x1b[36m${appUrl}\x1b[0m\n`);
                }, 100);
            });

            if (!exitHandlersBound) {
                const cleanupHotFile = () => {
                    if (fs.existsSync(hotFilePath)) {
                        fs.rmSync(hotFilePath, { force: true });
                    }
                };

                process.on('exit', cleanupHotFile);
                process.on('SIGINT', () => {
                    cleanupHotFile();
                    process.exit();
                });
                process.on('SIGTERM', () => {
                    cleanupHotFile();
                    process.exit();
                });
                process.on('SIGHUP', () => {
                    cleanupHotFile();
                    process.exit();
                });

                exitHandlersBound = true;
            }

            if (config.refreshPaths.length > 0) {
                const root = server.config.root;
                const matchers = config.refreshPaths.map((pattern) => compilePathMatcher(root, pattern));

                const triggerReload = (filePath: string) => {
                    if (matchers.some((matches) => matches(filePath))) {
                        server.ws.send({ type: 'full-reload', path: '*' });
                    }
                };

                server.watcher.on('change', triggerReload);
                server.watcher.on('add', triggerReload);
                server.watcher.on('unlink', triggerReload);
            }

            return () => {
                server.middlewares.use((req, res, next) => {
                    if (req.url === '/' || req.url === '/index.html') {
                        res.statusCode = 200;
                        res.setHeader('Content-Type', 'text/html; charset=utf-8');
                        res.end(devServerPlaceholderHtml(appUrl));
                        return;
                    }

                    next();
                });
            };
        },
    };
}

function normalizeOptions(options: TaohVitePluginOptions): NormalizedOptions {
    const publicDirectory = (options.publicDirectory ?? 'public').replace(/^\/+|\/+$/g, '');
    const buildDirectory = (options.buildDirectory ?? 'build').replace(/^\/+|\/+$/g, '');
    const hotFile = options.hotFile ?? path.join(publicDirectory, 'hot');
    const input = Array.isArray(options.input) ? options.input : [options.input];

    let refreshPaths: string[] = [];
    if (options.refresh === true || options.refresh === undefined) {
        refreshPaths = ['resources/views/**'];
    } else if (typeof options.refresh === 'string') {
        refreshPaths = [options.refresh];
    } else if (Array.isArray(options.refresh)) {
        refreshPaths = options.refresh;
    }

    return {
        input,
        publicDirectory,
        buildDirectory,
        hotFile,
        refreshPaths,
    };
}

function resolveDevServerUrl(address: AddressInfo, config: ResolvedConfig): string {
    const configuredOrigin = config.server.origin;
    if (configuredOrigin && configuredOrigin !== PLACEHOLDER_ORIGIN) {
        return configuredOrigin.replace(/\/+$/, '');
    }

    const protocol = config.server.https ? 'https' : 'http';
    const configuredHost = typeof config.server.host === 'string' ? config.server.host : undefined;
    const rawHost =
        configuredHost && configuredHost !== '0.0.0.0' && configuredHost !== '::'
            ? configuredHost
            : address.address === '::' || address.address === '0.0.0.0' || address.address === '::1'
              ? 'localhost'
              : address.address;
    const host = rawHost.includes(':') && !rawHost.startsWith('[') ? `[${rawHost}]` : rawHost;

    return `${protocol}://${host}:${address.port}`;
}

function compilePathMatcher(root: string, pattern: string): (filePath: string) => boolean {
    const normalizedPattern = pattern.replace(/\\/g, '/').replace(/^\.\//, '');

    if (normalizedPattern.endsWith('/**')) {
        const prefix = path.resolve(root, normalizedPattern.slice(0, -3)).replace(/\\/g, '/');
        return (filePath) => {
            const normalized = path.resolve(filePath).replace(/\\/g, '/');
            return normalized === prefix || normalized.startsWith(`${prefix}/`);
        };
    }

    if (normalizedPattern.endsWith('/*')) {
        const dir = path.resolve(root, normalizedPattern.slice(0, -2)).replace(/\\/g, '/');
        return (filePath) => {
            const normalized = path.resolve(filePath).replace(/\\/g, '/');
            return path.posix.dirname(normalized) === dir;
        };
    }

    const exact = path.resolve(root, normalizedPattern).replace(/\\/g, '/');
    return (filePath) => path.resolve(filePath).replace(/\\/g, '/') === exact;
}

function devServerPlaceholderHtml(appUrl: string): string {
    const escapedUrl = appUrl
        .replaceAll('&', '&amp;')
        .replaceAll('<', '&lt;')
        .replaceAll('>', '&gt;')
        .replaceAll('"', '&quot;');

    return `<!doctype html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <title>Taoh Vite Dev Server</title>
    <style>
        body { font-family: system-ui, sans-serif; display: grid; place-items: center; min-height: 100vh; margin: 0; background: #0f172a; color: #e2e8f0; }
        main { max-width: 32rem; padding: 2rem; border: 1px solid #334155; border-radius: 0.75rem; background: #1e293b; }
        a { color: #38bdf8; }
        code { background: #0f172a; padding: 0.15rem 0.4rem; border-radius: 0.25rem; }
    </style>
</head>
<body>
    <main>
        <h1>Taoh Vite Dev Server</h1>
        <p>Asset server is running. Open your Taoh application at <a href="${escapedUrl}">${escapedUrl}</a>.</p>
    </main>
</body>
</html>`;
}
