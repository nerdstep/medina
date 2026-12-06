// The Vite config that the apps share. An app's `vite.config.ts` is `export default medina({ port })`.
// It's JavaScript, not TypeScript: Vite has Node import it from where it's installed, and Node
// won't strip types from a file inside node_modules.
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'

// WebView2 is evergreen, and 123 is the first Chrome with `light-dark()`. Safari 18.3 is the
// WebKit of macOS 15.3, the oldest macOS the apps run on.
const defaultTargets = ['chrome123', 'safari18.3']

// What Medina's components import: React, and Medina's own dependencies.
const medinaPackage = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'))
const medinaPackages = ['react', 'react-dom', ...Object.keys(medinaPackage.dependencies)]

// Every package that a file in these folders imports, read from the files themselves, so a new
// component can't be forgotten. Each is named as Vite wants it: found from Medina's folder.
const medinaImports = [
  ...new Set(
    ['ui', 'shell', 'lib'].flatMap((folder) => {
      const here = new URL(`../${folder}/`, import.meta.url)
      return readdirSync(here).flatMap((file) =>
        [...readFileSync(new URL(file, here), 'utf8').matchAll(/ from '([^.'][^']*)'/g)].map(
          (found) => `${medinaPackage.name} > ${found[1]}`,
        ),
      )
    }),
  ),
]

// A linked Medina is outside node_modules, and Vite treats it as part of the app.
const installed = fileURLToPath(import.meta.url)
  .split(path.sep)
  .includes('node_modules')

/**
 * @param {import('./vite').MedinaOptions} options
 * @returns {import('vite').UserConfig}
 */
export default function medina({ port, targets = defaultTargets }) {
  // Vite runs from the app's folder, and resolves `root` from there too.
  const app = process.cwd()
  return {
    root: 'ui',
    plugins: [react(), tailwindcss()],
    resolve: {
      alias: { '@': path.join(app, 'ui/src') },
      // A linked Medina has its own node_modules, so a package that the app installs as well
      // would be bundled twice. This takes it from the app's: a second React breaks hooks, a
      // second Base UI can't see the app's contexts, and the rest only add weight.
      dedupe: medinaPackages.filter((name) => existsSync(path.join(app, 'node_modules', name))),
    },
    // The dev server bundles each package the app imports ahead of time, and it gets an installed
    // Medina wrong: it bundles the `.ts` files and serves the `.tsx` ones as they are. A file
    // that both kinds import is then loaded twice, and what the `.tsx` files import isn't
    // bundled at all, which breaks the ones that aren't ES modules. So Medina is left as source,
    // and what it imports is listed. A build doesn't do any of this.
    optimizeDeps: installed ? { exclude: [medinaPackage.name], include: medinaImports } : {},
    clearScreen: false,
    server: {
      port,
      strictPort: true,
      watch: { ignored: ['**/src-tauri/**'] },
    },
    // Tauri loads the dev server in development and `dist` in builds.
    build: {
      outDir: '../dist',
      emptyOutDir: true,
      target: targets,
      // Set as well in case `targets` has an `es20xx`: for CSS, Vite turns that into that year's
      // browsers, and the minifier then rewrites every `light-dark()`.
      cssTarget: targets,
    },
  }
}
