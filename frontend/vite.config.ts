import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'

// https://vite.dev/config/
export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: { dedupe: ['react', 'react-dom'] },
  server: { allowedHosts: ['pulsar.tail3275e2.ts.net'], host: '0.0.0.0', port: 5173, proxy: { '/api': { target: 'http://127.0.0.1:8080', ws: true } } },
})
