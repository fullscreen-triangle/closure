import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import { fileURLToPath, URL } from 'node:url'

// The dev server proxies /v1 to closure-server so the browser sees one
// origin and CORS stays out of the way during development.
export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) },
  },
  server: {
    // Bind IPv4 explicitly. Left to itself Vite binds whatever `localhost`
    // resolves to first, which on Windows is the IPv6 loopback `::1` — the
    // server then answers on `http://[::1]:5173` and *not* on
    // `http://127.0.0.1:5173`. A browser opening `localhost` tries the IPv4
    // address first, gets nothing, and reports the site as unreachable while
    // the terminal still says "ready". Naming the address removes the
    // ambiguity rather than depending on resolver order.
    host: '127.0.0.1',
    port: 5173,
    // Fail instead of silently moving to 5174. A stale socket on 5173 would
    // otherwise send the player to a port the printed instructions do not
    // mention, which looks identical to the app being broken.
    strictPort: true,
    proxy: {
      '/v1': {
        // Literal 127.0.0.1 for the same reason, in the other direction: the
        // server defaults to 127.0.0.1:8080, so a `localhost` target that
        // resolved to `::1` would find nothing listening there.
        target: process.env.CLOSURE_API ?? 'http://127.0.0.1:8080',
        changeOrigin: true,
      },
    },
  },
  build: {
    outDir: 'dist',
    sourcemap: true,
    target: 'es2022',
  },
})
