import { defineConfig } from 'vite';

// Стандартная конфигурация Vite для Tauri 2.x (фиксированный порт 1420)
export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: '127.0.0.1',
    watch: {
      // Не перезапускать Vite при изменениях в Rust-части
      ignored: ['**/src-tauri/**'],
    },
  },
  build: {
    target: ['es2022', 'chrome105', 'safari13'],
    minify: 'esbuild',
    sourcemap: false,
    outDir: 'dist',
    emptyOutDir: true,
  },
});
