import { defineConfig } from 'vite';

export default defineConfig({
  base: './',
  clearScreen: false,
  assetsInclude: ['**/*.svg', '**/*.ttf'],
  server: {
    fs: { allow: ['..'] },
    host: '0.0.0.0',
    allowedHosts: ['.e2b.app'],
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: {
    target: 'es2022',
    sourcemap: false,
    chunkSizeWarningLimit: 5000,
  },
});
