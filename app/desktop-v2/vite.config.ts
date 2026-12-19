import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// Config partilhado por `tauri dev` (HMR!) e `tauri build`.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  server: {
    // 5173 está ocupada por outros projectos (dashboard_logistica); a v2 usa
    // uma porta exclusiva para o modo dev não carregar o frontend errado.
    port: 5299,
    strictPort: true,
  },
  envPrefix: ['VITE_', 'TAURI_'],
  build: {
    target: 'es2022',
    minify: 'esbuild',
    sourcemap: false,
    outDir: 'dist',
  },
})