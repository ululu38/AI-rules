import { defineConfig, loadEnv } from 'vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig(({ mode }) => {
  // Load env file based on `mode` in the current working directory.
  // Set the third parameter to '' to load all env vars instead of just those starting with `VITE_`.
  const env = loadEnv(mode, process.cwd(), '');

  return {
    plugins: [vue()],
    server: {
      host: '0.0.0.0',
      port: 5173,
      proxy: {
        '/api': { 
          target: env.VITE_API_TARGET || 'http://backend:8080', 
          changeOrigin: true 
        },
        '/ws': { 
          target: env.VITE_WS_TARGET || 'ws://backend:8080', 
          ws: true, 
          changeOrigin: true 
        },
      }
    }
  }
})
