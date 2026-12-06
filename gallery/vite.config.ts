import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// The gallery is Medina's own page. The preset in config/vite.js is shaped for an app, with its
// `ui` folder and its port, so this doesn't use it.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  // The apps have 1420 to 1423.
  server: { port: 1429, strictPort: true },
  build: {
    outDir: '../dist/gallery',
    emptyOutDir: true,
    // The preset's defaults, so the theme is built the way an app builds it.
    target: ['chrome123', 'safari18.3'],
    cssTarget: ['chrome123', 'safari18.3'],
  },
})
