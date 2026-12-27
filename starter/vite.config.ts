import { fileURLToPath, URL } from 'node:url';

import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig, lazyPlugins } from 'vite-plus';

import taoh from './vite/taoh-vite-plugin';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'storage/**', 'target/**', 'e2e/**', 'playwright.config.ts'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    plugins: lazyPlugins(() => [
        taoh({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
        }),
        react(),
        tailwindcss(),
    ]),
    resolve: {
        alias: {
            '@': fileURLToPath(new URL('./resources/js', import.meta.url)),
        },
    },
    optimizeDeps: {
        entries: ['resources/js/app.tsx'],
        include: [
            'react',
            'react-dom',
            'react-dom/client',
            'react/jsx-dev-runtime',
            'react-redux',
            '@reduxjs/toolkit',
            '@tanstack/react-table',
            'react-toastify',
        ],
    },
    server: {
        host: 'localhost',
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
