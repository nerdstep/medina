# Changelog

What changed for an app that uses Medina, and what the app has to do about it.

## Unreleased

## 0.10.0 (2026-12-07)

Nothing changes for an app that doesn't turn the new feature on.

- **`medina::panel`,** behind the `panel` feature: a panel on the desktop, the small card behind all windows that ROCI and Tycho have. It needs Windows and not Tauri, and on macOS only `ScreenCorner` is there. The app implements `Content` (`paint` on a `Card`, and `spot` and `next_change` if it needs them), starts a `Panel` with `Options` (its class, corner and height, whether it takes the pointer, a hotkey) and a function that hears each `Event` (`Press`, `Wheel`, `Moved`), then calls `show`, `shake` and `come_forward`. Dropping it closes it. `render` paints a `Content` without a window, for tests and for a look at it as a PNG.
- **Panels dock in one order,** nearest the corner first: ROCI's, Tycho's, Tightbeam's (`panel::ORDER`). An app passes the window class its released copies used, which says where it goes. ROCI and Tycho still have their own copies, so they change nothing yet. When one moves onto this, its `ScreenCorner` replaces its own `Corner`, saved the same way.
- **A command that calls `updates::check` has to be an `async fn` that awaits it.** A plain function that blocks on it panics, and the window's "Check for updates" stays on "Checking…". ROCI had that since its first release, and Tycho copied it. Both are fixed in the apps. Nothing changes in Medina but the comment that says so.

## 0.9.0 (2026-12-06)

Nothing changes for an app that doesn't turn the new feature on.

- **`medina::updates`,** behind the `updates` feature: automatic updates from GitHub Releases. The app makes an `Updates` (`saved_in(available, folder)`, or `new(available, auto)` if it keeps the setting itself), adds what's its own (`on_ready`, `before_exit`, `unseen_unless`), gives it to `app.manage`, and calls `updates::start`. `check`, `install(app, open)`, `Updates::info`, `set_auto` and `ready` are what its commands call. `updates::plugin()` goes in the builder, in place of the app's own `tauri-plugin-updater` dependency. The app still has `plugins.updater` in its `tauri.conf.json`, with its own public key and address.
- **`desktop::starts_open(args)`, `MINIMIZED_ARG` and `SHOW_ARG`:** whether to open the window at the start. An app that can be updated unseen, or started at login, asks this in place of always opening its window. `login::MINIMIZED_ARG` is the same constant.
- The `login` feature now turns `desktop` on.

## 0.8.0 (2026-12-06)

Nothing changes for an app that has no releases yet.

- **A release workflow that apps call:** `.github/workflows/release.yml`. The app's own `release.yml` keeps its `v*` tag trigger, calls its own `ci.yml`, then calls this with its `name`, the `os` list it builds on, `small` if it wants a smaller program, and the signing key as a secret. The calling job needs `contents: write`. Release titles are "`name` 1.2.3", without a `v`. Release builds have no cache.
- **A dry run of a release:** add `workflow_dispatch` to the app's `release.yml` and pass `dry-run: ${{ github.event_name != 'push' }}`. Started by hand, it builds everything and releases nothing.
- **`scripts/release.ps1`,** in place of each app's own. The app adds `"release": "pwsh -NoProfile -File node_modules/@nerdstep/medina/scripts/release.ps1 -Name <its name>"` to its `package.json` and deletes its copy. `bun run release 1.2.3` cuts a release, and `bun run release 1.2.3 -DryRun` shows what it would commit. New changelog headings are `## 1.2.3 (2026-12-06)` in every app.
- An app that calls `ci.yml` from its `release.yml` should name the workflow in its `concurrency` group (`ci-${{ github.workflow }}-${{ github.ref }}`), or a dry run on `main` and a push to `main` cancel each other.

## 0.7.0 (2026-12-06)

The Rust crate gets the window, the tray and "start at login". An app that only uses `store` changes nothing but the tag.

- **`medina::desktop`,** behind the `desktop` feature. An app's own `desktop.rs` keeps what's its own and calls these:
  - `show_main(app, build)` opens the window or brings it to the front, on a thread of its own, and builds at most one. `build` is the app's `WebviewWindowBuilder`. `open_main` is the same without the thread, for an app with more to do afterwards.
  - `setup_tray(app, name, between, open, on_item)` makes the tray icon and its menu: "Open `name`", the app's items, "Quit `name`". The ids `open` and `quit` are Medina's. `tray(app)` gives the icon back, to change its tooltip or picture.
  - `stay_in_tray(&event)` goes at the start of the callback given to `run`, in place of the app's own `ExitRequested` arm.
  - `fit_screen`, `in_background`, `is_open`, `MAIN_WINDOW`, and `with_dot(icon, color, corner)` with the red `ALERT`.
- **`medina::login`,** behind the `login` feature: `plugin()` for the app's builder, `MINIMIZED_ARG`, `is_on` and `set`. The app drops its own `tauri-plugin-autostart` dependency and keeps its permission for it.
- **Tauri is now a dependency of the crate,** as `2.12` or later, when either feature is on. An app's lockfile keeps the version it has.
- **Moving the tag changes more of `Cargo.lock` than one line** when an app turns a feature on, since the crate's own dependencies are listed there. Let Cargo write it (`cargo check`), then look at the diff: only `medina`'s entry should change.

## 0.6.0 (2026-12-06)

- **Four more components:** `tooltip`, `alert-dialog`, `empty` and `spinner`, at `@nerdstep/medina/ui/<name>`. They're the copies the apps had, so an app deletes its own and changes the imports. `tooltip` still needs one `TooltipProvider` around the app.
- **`UpdateBar`,** at `@nerdstep/medina/shell/update-bar`, in place of each app's own. It takes `name`, `version`, `onInstall` and `onWhatsNew`. It's a strip in the card's color with the main button, which says "Restart to update". An app that had a teal bar, or a button that said "Update now" or "Restart", looks and reads differently, and says so in its own changelog.
- **Settings items,** at `@nerdstep/medina/shell/settings-items`: `StartAtLoginItem`, `AutoUpdateItem` and `CheckForUpdatesItem`, for the app's own settings menu. The switches take `checked`, which is null while the app doesn't know, and `onChange`. `CheckForUpdatesItem` takes `onCheck`, which resolves to true, false, or undefined if looking failed. The setting is called "Update automatically" in every app.
- **Callbacks don't reject.** `onInstall` and `onCheck` show their own failure, the way the app shows any other, and then resolve.
- **The orange `secondary` is brighter in light:** `#e06a1a` in place of `#b04a12`, which looked burnt. Its text is dark in light now, as it is in dark. Nothing for an app to do.

## 0.5.1 (2026-12-06)

For an app moving from 0.5.0, nothing has to change.

- **An app's dev server works with the 0.5.0 components.** At 0.5.0 the page was blank in `bun run dev` once the app imported `dropdown-menu`, and the Theme setting didn't reach Tauri. Builds were fine. The Vite preset now sets `optimizeDeps`: Medina is served as source, and the packages it imports are bundled ahead of time.

## 0.5.0 (2026-12-06)

- **Every app gets a Theme setting: System, Light or Dark.** The app calls `startColorScheme` from `@nerdstep/medina/lib/color-scheme` before its first render, and puts `ColorSchemeMenu` from `@nerdstep/medina/shell/color-scheme-menu` in its settings menu. To make the title bar follow, it passes `startColorScheme` a function that calls Tauri's `setTheme`, and adds the `core:app:allow-set-app-theme` permission.
- **`class="light"` on `<html>` is light even when the system is dark,** as `class="dark"` is the other way round. An app that was always dark takes `class="dark"` off its `<html>` and gives its own colors light values.
- `useIsDark()`, for code that reads colors out of the theme and has to read them again when light and dark change.
- The `dropdown-menu` component, at `@nerdstep/medina/ui/dropdown-menu`. It's shadcn's whole file, so it has `DropdownMenuPortal`, `DropdownMenuGroup`, `DropdownMenuLabel` and `DropdownMenuShortcut`, which ROCI's and Tycho's copies lacked. An app deletes its own copy.
- The secondary button's focus ring is orange, not the theme's teal.

## 0.4.0 (2026-12-06)

For an app moving from 0.3.0, nothing has to change.

- Two spare colors, `--violet` and `--magenta`, with `text-violet`, `bg-magenta` and the rest. They mean nothing yet. An app uses one when it has one more thing to tell apart.
- `--data` stays cyan. The gallery no longer has colors to try in its place.

## 0.3.0 (2026-12-06)

- **`secondary` is orange.** `--secondary` and `--secondary-foreground` were a near-white fill with the text color, and are now `light-dark(#b04a12, #f0833f)` with text to match. Every secondary button turns orange. An app that used `bg-secondary` as a quiet surface, not a button, moves that to `bg-card`, `bg-muted` or a token of its own first.

## 0.2.0 (2026-12-06)

- **The accent is teal in every app.** `--primary`, `--primary-foreground`, `--accent` and `--ring` take the colors that Tightbeam had. An app that set those four itself deletes them from its `styles.css`. An app that used the old orange changes color and has nothing to do.
- Medina has a gallery, `bun run gallery`, that shows the theme and every component. Apps don't see it.

## 0.1.0 (2026-12-06)

For an app moving from 0.0.1, nothing has to change.

Presets for the tooling config that the apps repeat. Each one is optional, and an app adopts it by replacing its own file:

- `@nerdstep/medina/config/tsconfig.base.json`, the compiler options. The app's `tsconfig.json` is `"extends"` with it, plus its own `paths` and `include`. The target becomes ES2024 for every app, and `types` comes from the base, so the app keeps `@types/node` and `@types/bun`.
- `config/oxlintrc.json`, the lint rules. The app's `.oxlintrc.json` has `"extends": ["./node_modules/@nerdstep/medina/config/oxlintrc.json"]`, a path and not a package name, and keeps `env`, `ignorePatterns` and its own rule changes, since `extends` doesn't carry those.
- `@nerdstep/medina/config/oxfmtrc.json`, the formatting. oxfmt has no `extends`, so the app deletes `.oxfmtrc.json` and adds an `oxfmt.config.ts` that imports this file `with { type: 'json' }` and exports it. oxfmt then needs Node 22.18 or later.
- `@nerdstep/medina/config/vite`, the Vite config. The app's `vite.config.ts` becomes `export default medina({ port })`, with `targets` only for browsers other than Chrome 123 and Safari 18.3. It sets `root`, the plugins, the `@` alias, `resolve.dedupe`, the dev server and the build. The app can drop `@vitejs/plugin-react` and `@tailwindcss/vite` from its own `package.json`. CSS gains the `-webkit-` prefixes that Safari needs.

For an app taking the theme for the first time:

- The colors are `light-dark()` pairs. Code that read a token with `getPropertyValue` and parsed it as a hex color gets the whole pair instead. Set the token as an element's `color` and read the computed color.
- An app that's always dark keeps `class="dark"` on `<html>` and drops its own `dark` variant and `color-scheme`. Its `dark:` rules then have no extra specificity, so a rule they used to override by weight alone can now win.

## 0.0.1 (2026-12-06)

The first tag, to prove that an app can use Medina at all.

- The theme, at `@nerdstep/medina/theme.css`.
- The `button` component, at `@nerdstep/medina/ui/button`.
- `medina::store`, for small JSON files in the app's data folder.
- `.github/workflows/ci.yml`, the checks an app's own workflow calls.
