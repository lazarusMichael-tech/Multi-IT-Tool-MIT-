import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';

export default defineConfig({
  clearScreen: false,
  plugins: [tailwindcss()],
  build: {
    target: 'esnext',
    sourcemap: false,
  },
  server: {
    port: 1420,
    strictPort: true,
    host: 'localhost',
    watch: {
      ignored: ['**/src-tauri/**', '**/target/**'],
    },
  },
  preview: {
    port: 1420,
    strictPort: true,
    host: 'localhost',
  },
});
