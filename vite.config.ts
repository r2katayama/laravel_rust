import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            // Rust のサーバは既定で HTTP で動く。
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
        wgslVitePlugin(),
    ]),
    server: {
        // Docker コンテナ内で動かすため全インタフェースで待ち受け、ブラウザには localhost の公開ポートを案内する
        host: '0.0.0.0',
        port: 5182,
        strictPort: true,
        hmr: { host: 'localhost' },
        // storage/ にはアプリケーションが、target/ には Cargo が書き込む。どちらもフロントエンドの変更ではない。
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
