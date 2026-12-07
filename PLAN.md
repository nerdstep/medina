# Medina plan

Medina is the shared core of a family of desktop apps: ROCI, Tycho and Tightbeam today, and the ones that come next. It holds what they have in common (the theme, the UI components, the tooling config, the Rust code around the tray and updates, and the release machinery), so each app keeps only what makes it that app.

The name is borrowed from Medina Station in *The Expanse*, the hub that every system connects through. The apps borrow their names from the series too, and none of them is connected to it. It's "Medina" in text and `medina` in code.

Status: 7 December 2026. Milestones 0 to 4 are done, milestone 5 is waiting for Tycho's second release to try the updater, and Medina is at the `v0.10.0` tag. It has the theme, the Theme setting, six components, the update bar and the settings items, `medina::store`, `desktop`, `login`, `updates` and `panel`, the tooling presets, the CI and release workflows that apps call, the release script and a gallery page. ROCI uses all of them. Tightbeam doesn't use `store` or the workflow. Tycho has no CI, no updates and no start at login yet, so it has no workflow, update bar or `login`. Each app's move is merged ([roci#6](https://github.com/nerdstep/roci/pull/6), [tightbeam#23](https://github.com/nerdstep/tightbeam/pull/23), [tycho#1](https://github.com/nerdstep/tycho/pull/1)), and none has been released since. All of it was checked in headless Chromium, not yet in a real window. Since the tag, `medina::panel` holds the panel on the desktop, for the next one: Tightbeam's panel is its first user, and ROCI and Tycho keep their own copies until they move.

## Why build it

The three apps are one template, copied twice, and the copies are drifting apart:

| Layer | What the comparison found |
| --- | --- |
| Toolchain | Bun, Vite 8, React 19, Tailwind 4, shadcn (`base-nova`), oxlint, oxfmt and Tauri 2 in all three. ROCI's and Tycho's `package.json` differ only in the name. Tightbeam's has drifted (Tauri pinned to `~2.12`, an older `tsrs` beta). |
| Config | `.editorconfig`, `.gitattributes`, `.oxfmtrc.json` and `components.json` are the same byte for byte. `tsconfig.json`, `.oxlintrc.json` and `vite.config.ts` differ by a few lines: the port, the ES target, one lint rule. |
| `styles.css` | The fonts, the neutral colors, the `@theme inline` block and the base layer are shared. What really differs is `--primary`, `--accent` and `--ring`, Tycho being dark only, and a few tokens of each app's own. |
| shadcn components | `button`, `alert-dialog`, `empty`, `spinner`, `tooltip` and `utils.ts` are identical wherever they exist. `dropdown-menu` has already forked in Tightbeam. |
| App shell | `UpdateBar` and the settings menu do the same job in ROCI and Tightbeam, written twice around different state. |
| Rust shell | `store.rs` is the same in ROCI and Tycho apart from the app's name in one message. `desktop.rs` (tray, window, the dot on the icon) and `updates.rs` have the same shape, written separately each time. |
| Releases | `release.ps1`, `ci.yml` and `release.yml` in Tightbeam and ROCI are copies with small differences, such as two formats for a changelog heading. |

Fixes don't travel either. Tightbeam has a scrollbar fallback for WebKit and a pointer cursor on menu items that the other two never got.

Tycho shows what a new app costs today. It has no CI, no release script, no updater and no `AGENTS.md`, because each one has to be copied over and adapted by hand.

## What Medina must stay

- **Small.** Something moves in when a second app needs it, not before. A component only one app uses stays in that app.
- **Ignorant of the apps.** No app names, no app state, no state library. The one exception is the order panels dock in, see the decisions. Components take props and callbacks. An app differs through CSS variables and props, never by editing its copy.
- **Source only.** TypeScript, CSS and Rust as written, with no build step of its own. The app's Vite and Cargo compile it.
- **Pinned.** Every release is a tag, and each app names the tag it uses. A change in Medina reaches an app when that app moves to the new tag, so a release of one app can't be broken by work meant for another.
- **Public.** The app repos are public and their CI has to fetch Medina without a login. The same rule applies as in the apps: nothing machine-specific and no secrets.

## Scope

**In:**

1. **Theme:** the tokens, fonts, Tailwind mapping and base styles.
2. **Components:** the shadcn primitives two or more apps use, and the shell pieces around updates and settings.
3. **Tooling presets:** TypeScript, oxlint, oxfmt and Vite.
4. **A Rust crate:** saved settings, the tray and window, the dot on the icon, updates, the panel on the desktop.
5. **Release machinery:** reusable CI and release workflows, and one release script.
6. **A template** that a new app starts from.

**Not planned:**

- **One repo for all the apps.** Installed copies of ROCI and Tightbeam look for updates at `github.com/nerdstep/<app>/releases/latest/download/latest.json`, and a repo has only one latest release. Releases are started by `v*` tags in each repo, each app has its own changelog, and Tightbeam has its own issues and a macOS build. Revisit this only if most changes to Medina turn out to need a change in every app at the same moment.
- **Publishing to npm or crates.io.** Tags in the git repo are enough for three apps and one person.
- **A layer over Tauri.** Medina has helpers that apps call. It doesn't own `main`, the commands or the app's state.
- **Anything about a single app's subject:** chat bubbles, the star field, the monitor's gauges.

## Design

### One repo, pinned by tag

One repo serves both ecosystems, and one tag versions both:

```jsonc
// An app's package.json
"@nerdstep/medina": "github:nerdstep/medina#v0.1.0"
```

```toml
# An app's Cargo.toml
medina = { git = "https://github.com/nerdstep/medina", tag = "v0.1.0" }
```

A git dependency in `package.json` needs the `package.json` at the root of the repo, so the JS package is the root. Cargo finds a crate by name anywhere in a repo, so the crate can sit in a folder.

### The folder

Medina and the apps sit side by side in one folder on disk:

```text
medina/
roci/
tightbeam/
tycho/
```

The folder isn't a repo, and each one inside it still is. Everything in it is either Medina or an app that uses Medina, which is what `bump.ps1` and `new-app.ps1` count on. It's also the folder to open for work that touches Medina and an app at once.

### Layout

```text
medina/
  package.json         @nerdstep/medina, with an exports map
  theme/               theme.css
  ui/                  shadcn primitives
  shell/               UpdateBar, the shared settings menu items
  lib/                 cn, the Theme setting
  config/              tsconfig.base.json, oxlintrc.json, oxfmtrc.json, vite.js
  gallery/             a page that shows the theme and every component
  crate/               the Rust crate, `medina`
  scripts/             release.ps1, new-app.ps1, bump.ps1
  template/            a minimal app
  .github/workflows/   ci.yml and release.yml for apps to call, and Medina's own checks
```

### The theme

`theme/theme.css` has everything the three `styles.css` files share: the font imports, `tw-animate-css` and shadcn's CSS, the neutral tokens for light and dark, `success`, `warning`, `data`, `violet` and `magenta`, the `@theme inline` mapping, the radius scale and the base layer. It also takes Tightbeam's two fixes, the WebKit scrollbar fallback and the pointer cursor on menu items.

An app's `styles.css` shrinks to an import and what's its own:

```css
@import "tailwindcss";
@import "@nerdstep/medina/theme.css";

/* What only this app has: Tycho's colors for stars. */
:root {
  --star: #e6f8ff;
  --star-faded: #2c5066;
}
```

The accent (`--primary`, `--primary-foreground`, `--accent`, `--ring`) is the same teal in every app. It was Tightbeam's, the first of the apps. An app sets only the tokens that the theme doesn't have, like Tycho's for stars or ROCI's `--breakpoint-wide`.

`--secondary` is orange, and it's for buttons: the one that has to stand apart from the outline button without being the main one. It isn't a surface. Something that wants a quiet fill uses `card` or `muted`, or a token of the app's own, as Tightbeam does for the other person's bubbles.

`--data` is cyan, and it's for measurements, so `primary` can keep meaning "press this". `--violet` and `--magenta` are spare. They mean nothing yet, and are there for an app that has one more thing to tell apart, like a second line on a chart.

Two things need care:

- **Tailwind doesn't scan `node_modules`.** The classes in Medina's components aren't generated unless a `@source` line points at them. `theme.css` carries that line itself, so no app can forget it. Tailwind reads the path from where the theme's file is, so it works wherever Medina is installed. Each new folder of components needs its own line.
- **Every app is light or dark, as the system has it or as the person chose.** Each token is written once with `light-dark()`, such as `--background: light-dark(#f5f6fa, #0b0d1a)`, and `:root` has `color-scheme: light dark`. The oldest macOS the apps run on is 15.3, which has Safari 18.3, and `light-dark()` needs 17.5. A class on `<html>` overrides the system: `.light` sets `color-scheme: light` and `.dark` sets `color-scheme: dark`. The one definition of the `dark:` variant matches when the system is dark and nothing above the element is `.light`, or under `.dark`. That writes each `dark:` rule twice, which costs about 3 kB of CSS. Part of a page can be `.dark` on its own, as Tightbeam's picture viewer is. A `.light` part inside a `.dark` page isn't handled: its tokens would be light and its `dark:` rules would still apply.
- **A token isn't a color until an element uses it.** `getPropertyValue('--background')` gives the whole `light-dark()` pair. Code that needs the color, as Tycho's star field does to draw on a canvas, sets the token as an element's `color` and reads the computed value.

### The Theme setting

Every app has the same setting, **Theme**: System, Light or Dark. `lib/color-scheme.ts` holds it:

- `startColorScheme(tell)` runs once, before the app's first render. It puts the saved choice on `<html>` as a class.
- `setColorScheme(scheme)` saves a new choice and shows it straight away.
- `useColorScheme()` is the choice, and `useIsDark()` is whether the app is dark right now, for code that reads colors out of the theme.

The choice is saved in the webview's `localStorage`, under the same key in every app. Each app has its own storage, so they don't share it, and every window of one app does: a change in one window reaches the others through the `storage` event.

Medina doesn't call Tauri, so the app passes `startColorScheme` a function that does. It hears the choice at the start and on every change, and calls Tauri's `setTheme`, which makes the title bar and the system's own menus match. That needs the `core:app:allow-set-app-theme` permission.

`shell/color-scheme-menu.tsx` is the setting as a submenu, for the app's own settings menu.

The window is created before any of this runs, so an app set to the opposite of the system shows the system's colors for a moment in the first window of a run. Later windows are right, since Tauri keeps the theme the page set. Fixing the first one means Rust knowing the choice before it builds the window: the page would save it through a command as well as in its own storage. Nobody has asked for that yet.

Two things an app's window builder has to get right, which Tycho's shows: it gives the window no theme of its own, because a window's own theme wins over the app's and the Theme setting then never reaches its title bar; and it builds the window hidden, sets the background to the theme's `--background` for `window.theme()`, and lets `show_main` show it. That lives in Tycho until a second app does the same.

### Components

`ui/` holds the shadcn primitives that two or more apps use: `button`, `dropdown-menu`, `tooltip`, `alert-dialog`, `empty` and `spinner`. `dropdown-menu` came from Tightbeam's copy, which has the parts ROCI's lacked. `tooltip` isn't shadcn's: it's the card that ROCI and Tycho both had, which can hold a title and a line about it. Generic ones that one app uses so far (`input`, `label`, `textarea` and `separator` in Tightbeam, `alert` in Tycho) move in when a second app wants them. The chat ones (`bubble`, `message`, `message-scroller`, `marker`, `item`) stay in Tightbeam, along with its `Tightbeam:` edits.

New primitives are added with the shadcn CLI inside Medina, not in an app. shadcn's generated code imports `@/lib/utils`, and `@` means the app's `ui/src`, so inside Medina those imports become relative ones.

`shell/` holds what sits around updates and settings:

- **`UpdateBar`** (`shell/update-bar.tsx`): a strip in the card's color across the top of the window, with "What's new" as a link and "Restart to update" as the main button. It takes the app's name, the version, `onInstall` and `onWhatsNew`. ROCI passes them from its props, and Tightbeam wraps it in a few lines that read its store.
- **Settings menu items** (`shell/settings-items.tsx`): `StartAtLoginItem`, `AutoUpdateItem` and `CheckForUpdatesItem`, which an app puts in its own menu. The menus themselves differ too much to share. The two switches take `checked` and `onChange`, and are disabled while `checked` is null. "Check for updates" takes `onCheck` and says what it found in its own label.

A callback that can fail shows the failure itself, the way that app shows any other, and resolves. Neither component has a place for an error.

Shell components take callbacks instead of calling `@tauri-apps/api`. Medina then doesn't depend on Tauri's npm packages, and Tightbeam's pin on their version stays Tightbeam's business.

The error banners (`Problem` in ROCI and Tycho, `Notice` in Tightbeam) are three different designs today. They stay in the apps until there's a reason to make them one.

React and Tailwind are peer dependencies. Base UI, `class-variance-authority`, `cn`, `lucide-react`, `tw-animate-css`, `shadcn` and the two fonts are Medina's dependencies, and no app names them in its own `package.json`: one place to keep them up to date. An app's own code still imports some of them, `lucide-react` above all, from the copies installed with Medina. That works because Bun puts a package's dependencies where the app can import them, so Medina can't drop one without the apps' builds saying so.

### The gallery

`gallery/` is a page for whoever is working on Medina: `bun run gallery` serves it. It shows every color token with the color it works out to, the radius scale and the fonts, then each component in `ui/` in every variant and state it has. A component that moves into Medina adds its own section.

**Theme**, at the top, is the apps' own setting: System, Light or Dark. The Dropdown menu section has it as the submenu an app shows.

A color can be tried there before it goes into the theme: a few lines in the gallery's own stylesheet override a token under an attribute on `<html>`, and a switch at the top of the page sets it, so the color can be judged on every component. A choice that's made moves into `theme.css`, and its lines and its switch are deleted. Nothing is being tried now.

It's built like an app, with Tailwind, then the theme, then its own few lines, so it's also the first place a mistake in the theme shows. Medina's checks build it. It has its own small Vite config and not the preset, which is shaped for an app's folders and port. Apps never see it: nothing exports it, and the theme's `@source` doesn't point at it.

### Tooling presets

| File | How an app uses it | What stays in the app |
| --- | --- | --- |
| `config/tsconfig.base.json` | `"extends": "@nerdstep/medina/config/tsconfig.base.json"` | `paths` and `include`, which are relative to the app |
| `config/oxlintrc.json` | `"extends": ["./node_modules/@nerdstep/medina/config/oxlintrc.json"]` | `env`, `ignorePatterns` and its own rule changes |
| `config/oxfmtrc.json` | Imported by the app's `oxfmt.config.ts` | Nothing |
| `config/vite.js` | `export default medina({ port: 1421 })` | The port, and `targets` if the app needs other browsers |
| `.editorconfig`, `.gitattributes`, `.markdownlint-cli2.jsonc` | Copied from the template | The whole file, kept in step by `bump.ps1` |

What each one found:

- **TypeScript:** one target for all, ES2024, which Safari 18.3 has all of. The base has `types` (`vite/client`, `node`, `bun`), so an app installs `@types/node` and `@types/bun`. TypeScript resolves `types` from the app's folder even when the base is in a linked Medina elsewhere on disk. An app that wants other ones sets its own `types`.
- **oxlint:** `extends` takes a path from the file that names it, not a package name, so an app names the file inside `node_modules`. It carries plugins, categories, rules, overrides and options, `typeAware` included. It doesn't carry `env`, `globals`, `settings` or `ignorePatterns`, which is why those stay in the app. An app's `plugins` are added to Medina's, not put in their place.
- **oxfmt:** it has no `extends`, and 0.81 ignores the key without a word. It does read an `oxfmt.config.ts`, through Node, so the app's is two lines that import Medina's JSON and export it. The command line and `oxfmt --lsp` both read it. That needs Node 22.18 or later, for the types, and the JSON must stay strict JSON: no comments, no trailing commas.
- **Vite:** the preset is JavaScript with a `vite.d.ts` written by hand. Medina's `tsc` checks `vite.js` against Vite's types, with its options typed from `vite.d.ts`. Vite bundles the app's `vite.config.ts` but leaves package imports for Node to load from where they're installed, and Node won't strip types from a file inside `node_modules`. A `.ts` preset worked linked and failed installed, with `ERR_UNSUPPORTED_NODE_MODULES_TYPE_STRIPPING`. Its paths start from the folder Vite runs in, the app's, as Vite's `root` does.

The Vite preset also sets two things that milestone 0 showed an app needs:

- **`resolve.dedupe`** for every package that Medina and the app both install. The preset works the list out: React and Medina's dependencies, where the app has its own copy. A linked Medina has its own `node_modules`, and without this the app bundles a second copy of each. A second React breaks hooks, and a second Base UI can't see the app's contexts. An installed Medina doesn't have the problem.
- **`optimizeDeps`** when Medina is installed and not linked. An app's dev server bundles each package the app imports ahead of time, and it gets an installed Medina wrong: it bundles the `.ts` files and serves the `.tsx` ones as they are. A file that both kinds import then loads twice, and what the `.tsx` files import isn't bundled at all, which breaks packages that aren't ES modules. The preset leaves Medina as source and lists what it imports, read from the files in `ui/`, `shell/` and `lib/`. A build has none of this, and the gallery imports by relative path, so only an app's dev server shows a mistake here.
- **`build.cssTarget`** as well as `build.target`, both Chrome 123 and Safari 18.3 unless the app passes `targets`. Chrome 123 is the first with `light-dark()`. Setting only `build.target` isn't enough: Vite turns an `es2022` there into that year's browsers for CSS, and the minifier then rewrites every `light-dark()` into something longer.

One default suits all three apps. For an app that runs only in WebView2, Safari in the list costs three `-webkit-` prefixes, about 100 bytes of CSS, and no JavaScript. For one that runs on macOS too, they're needed: WebKit still wants `-webkit-user-select` for `select-none`.

Vite and its two plugins are peer dependencies, and Medina's dev dependencies too. An installed Medina uses the app's copies. A linked one loads the plugins, and the Vite they import, from its own `node_modules`, so its versions should match the app's.

Dev ports, so apps can run side by side: Tightbeam 1420, ROCI 1421, Tycho 1423. A new app takes the next free one.

### The Rust crate

`crate/` is a library named `medina`. `store` needs nothing from Tauri. `desktop`, `login` and `updates` do, so each is behind a Cargo feature of the same name, and an app turns on the ones it uses: Tycho has no "start at login", and doesn't get the autostart plugin. `panel` is behind a feature too, for Windows' own API rather than Tauri, which it doesn't need: ROCI's and Tycho's live in crates that don't know Tauri. The crate depends on `tauri` by range (`2.12` or later, the oldest any app has), so each app's lockfile picks the version.

| Module | What it holds | Where it comes from |
| --- | --- | --- |
| `store` | Load and save small JSON files, through a second file so a crash can't leave half of one | ROCI and Tycho, identical |
| `desktop` | Show or build the main window, the tray icon with "Open" and "Quit" around the app's own items, staying in the tray when the window closes, `in_background`, and a colored dot on the tray icon | The common parts of all three `desktop.rs` |
| `login` | The autostart plugin with its `--minimized` argument, and reading and changing "start at login" | ROCI and Tightbeam |
| `updates` | Check on a schedule, download, verify, install, never from a copy that wasn't installed, and install unseen when the app says nobody would notice | ROCI's, with Tightbeam's hooks |
| `panel` | A small card on the desktop behind all windows, docked with the other apps' | ROCI's overlay and Tycho's panel, which were copies of each other |

`updates` was the hard one, and was written last, when Tycho needed an updater and there was a third case to shape it. ROCI installs by itself when its window is closed and waits a day after a failure. Tightbeam tells the window and waits for the person. Tycho wants what ROCI has, with "nothing is playing" where ROCI has "nothing is being recorded". So the shared part is the loop, the checks, the download, the install and the day's wait, and the app passes in what differs:

- **whether this copy may update itself** (`updates::installed()`, or the app's own rule, as Tightbeam's is "a release build outside test mode");
- **where "Update automatically" is kept:** `Updates::saved_in(folder)` keeps it in `updates.json`, the file ROCI already has, and `Updates::new` leaves it to an app that keeps it elsewhere, as Tightbeam does in its database;
- **`on_ready`,** to tell an open window;
- **`before_exit`,** for what the app's normal exit would do, since on Windows the installer ends it without one;
- **`unseen_unless(busy)`,** for an app that should update by itself when nobody would notice. Only on Windows: the installer there can bring the app back in the tray, and macOS can't be told to.

Whether the app comes back with its window open is an argument, `--minimized` or `--show`, where the last one counts. That's `desktop::starts_open`, which start at login uses too.

**Tycho uses it first, and ROCI and Tightbeam keep their own updaters until it has installed a real update there.** An updater that breaks can't be fixed by an update, and Tycho has no installed copies to strand.

The lessons in the apps' `AGENTS.md` go into the crate so a new app gets them for free:

- **Windows are built on their own thread.** `show_main` does that, and holds a lock so two quick clicks build one window. That lock was Tightbeam's; ROCI and Tycho could try to build two.
- **Closing the window destroys it,** which frees the webview's memory, and the app stays in the tray: `stay_in_tray`.

What the app keeps is what's its own: how its window is built (`show_main` takes that as a function), its items in the tray menu, what its dot means, and its commands. Medina has no commands: the apps' differ (ROCI's "start at login" also ticks a tray item, Tightbeam's is off in test mode), and a shared one would need a flag for each.

The crate's own checks run on Windows and macOS, the systems the apps are built for, so a mistake that only macOS sees shows up before Tightbeam finds it.

### The panel on the desktop

ROCI has an overlay on the desktop, Tycho's panel began as a copy of it, and Tightbeam's was the third. `medina::panel` is the part they share, and Tightbeam's is the first built on it.

**What's Medina's:** the window, behind all others, never active, out of the taskbar and kept right above the desktop, since "Show desktop" raises the desktop over everything; its thread and message loop; DPI; its place in a corner of the main screen's work area; knowing whether it can be seen, and drawing nothing while it's covered; following changes to the screens, their scale and the taskbar; the card it's drawn on, with fills with round corners, shapes, pictures and text, and the look they share (a see-through dark card 236 units wide, its corners, padding, font and colors); the pointer, for a panel that takes it; coming in front for a moment, from a hotkey or the app; a shake; and docking.

**What's the app's:** what it shows, what can be pressed on it, and what a press does. The app gives `Panel::start` a `Content`, which paints itself on the card and says what's under the pointer (`spot`) and when it changes by itself (`next_change`, for a note that goes away), and a function that hears what happened: a press on a spot, the wheel, or a move to another corner. Turning it on and off, and saving that, stay in the app, like its commands.

Windows draws it, as both did, because a second webview would cost well over 100 MB for the part that's always there. Text shapes come from GDI and are colored on the card, since GDI knows nothing about transparency. `render` paints a `Content` without a window, so an app's tests can look at the pixels, and the example writes them to a PNG.

**Docking.** `panel::ORDER` lists the panels' window classes, nearest the corner first: ROCI's, Tycho's, Tightbeam's. These are the classes their released copies use, since copies of ROCI and Tycho 0.1.0 are in use and can't change. A panel looks only at those before it in the order: without them it's in its own corner; with them it's in the first one's corner, in line with it, and beyond each one it would overlap, 8 units apart. That's what Tycho 0.1.0 already does next to ROCI's overlay, so a panel built on this and the released copies agree. Each one also stays right above the desktop and the panels before it, so none of them trade places. It looks again every two seconds and when windows change, so panels coming and going move the ones after them. The placement is arithmetic on rectangles (`dock.rs`), tested without windows.

**What ROCI and Tycho need when they move.** Each passes its class from `ORDER` and keeps its saved corner, as `ScreenCorner` reads the same snake_case names their own `Corner` does.

- **ROCI:** `pointer: false`, so clicks go through, and its own height. Its readings move into its `Content`: since nothing is painted while it's covered, it measures in `paint` and says when it wants the next one in `next_change`, which keeps "nothing is measured while covered". Its cached background, painted once for every reading, goes: the whole card is redrawn each time, which costs little at that size.
- **Tycho:** `pointer: true`, its hotkey, and `Spot` for its buttons, the bar and the song. The bar is one spot whose press carries `x`, so the pointer moving along it doesn't redraw. The cover is a `picture`, with Tycho's own resizing and dimming, so Medina needs no `image` dependency. The wheel gives notches, which Tycho adds up into volume steps. Its volume note becomes part of its content, with `next_change` for when it goes. Docking next to ROCI is now Medina's, and moving to ROCI's corner arrives as `Moved`.

### Releases

`ci.yml` and `release.yml` in `.github/workflows/` are workflows that apps call at a tag. An app's own two files hold only when they run and what's the app's:

```yaml
# The app's release.yml
on:
  push:
    tags: ['v*']
  workflow_dispatch: # a dry run
jobs:
  ci:
    uses: ./.github/workflows/ci.yml
  release:
    needs: ci
    permissions:
      contents: write
    uses: nerdstep/medina/.github/workflows/release.yml@v0.10.0
    with:
      name: Tightbeam
      os: '["windows-latest", "macos-latest"]'
      dry-run: ${{ github.event_name != 'push' }}
    secrets:
      TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
      TAURI_SIGNING_PRIVATE_KEY_PASSWORD: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY_PASSWORD }}
```

The inputs cover how the apps differ: which systems to build on, where the Cargo workspace is (the root in ROCI and Tycho, `src-tauri` in Tightbeam), extra arguments for `cargo test`, and whether a release is built smaller and slower, as ROCI's is.

**What the release workflow does.** It checks that the tag is the version in `Cargo.toml`, writes the release's text from that version's section of the app's `CHANGELOG.md` plus its `.github/release-footer.md`, makes one draft release, and builds each system's installer into it with the updater's files. Nobody is offered the result until someone has looked at the draft and published it. It's Tightbeam's shape, which already built for two systems without making two drafts. Release builds have no cache, as ROCI's didn't: what ends up on people's computers is built from scratch. Tightbeam's asked for one and never found it, see the decisions.

**A dry run** is the same workflow started by hand (`gh workflow run release.yml`). It takes the text from "Unreleased", checks nothing against a tag, makes no draft, and keeps the installers with the run. It's how a change to this workflow is tried without releasing anything.

**`scripts/release.ps1`** is the one script that cuts a release: it checks that `main` is pushed and its checks passed, moves "Unreleased" under the new version, sets the version, commits, tags and pushes. An app runs it from its own folder through a `release` script in its `package.json`, which names the app: `bun run release 0.3.0`. With `-DryRun` it does every check and edit, shows what would be committed, and puts the files back.

The changelog heading is one format, ROCI's: `## 0.2.1 (2026-12-04)`. Tightbeam's older headings stay as they are. The workflow reads either.

The actions in both workflows are pinned to commits, and Medina's own Dependabot moves the pins, since an app's no longer sees them.

### The template

`template/` is the smallest real app: a tray icon, a window with one page, the update bar, a settings menu, the workflows, and `AGENTS.md`, `CHANGELOG.md` and `README.md` with the shared sections filled in. `scripts/new-app.ps1 <name> <port>` copies it next to the other apps and puts the name in.

The template is built by Medina's own CI, so it can't quietly stop working.

### Working on Medina and an app together

The repos sit side by side in one folder, so an app can use the local copy while both change:

- **JS:** `bun link` in Medina, then `bun link @nerdstep/medina` in the app, with the app's `package.json` naming `"link:@nerdstep/medina"` in place of the tag. Without that line the next `bun install` puts the tagged copy back. Medina needs its own `bun install` too, since the theme's imports then come from its `node_modules`.
- **Rust:** a `[patch]` for Medina's git URL in the app's `.cargo/config.toml`, pointing at `../medina/crate`. That file stays out of git.

Neither is committed, and CI can't build either. An app's `main` always names a tag.

### Versions

Tags are `v0.x.y` while the apps are being moved over: `y` for additions and fixes, `x` for anything an app has to change for. `CHANGELOG.md` says what an app has to do for each `x`.

`scripts/bump.ps1` moves every app in the folder to a tag, in `package.json`, `Cargo.toml` and the workflow references, and copies the config files that can't be extended. Pinning is what lets apps lag, so the script is what keeps them from lagging long.

## Milestones

### 0. Prove the risky parts

Done on 6 December 2026. ROCI takes its theme, `button`, `store` and CI checks from Medina `v0.0.1` in [roci#6](https://github.com/nerdstep/roci/pull/6), and looks the same as before. Each question has an answer:

- [x] **Does a `@source` line inside `theme.css` make Tailwind generate the classes that Medina's components use?** Yes. Taking the line out removes them. A tagged install in `node_modules` builds the same CSS, byte for byte, as a linked one.
- [x] **Can one definition of the `dark:` variant serve both an app that follows the system and one that's always dark?** Yes, see [The theme](#the-theme). Checked with ROCI's CSS in a browser, not yet with Tycho itself.
- [x] **Does `bun install --frozen-lockfile` work in CI with a git tag dependency?** Yes. The lockfile records the tag's own hash.
- [x] **Does a linked Medina give one React or two?** Two, and two of every other package both install. `resolve.dedupe` brings each back to one. An installed Medina gives one without it.
- [x] **Does Cargo find `medina` in `crate/` from a git dependency?** Yes. `Cargo.lock` records the commit behind the tag.
- [x] **Can a public repo call a reusable workflow in Medina at a tag?** Yes. The checks are then named after the calling job, such as `CI / UI`.

What it also showed:

- `light-dark()` needs `build.cssTarget`, see [Tooling presets](#tooling-presets).
- An installed Medina is the whole repo, with this plan and the crate in the app's `node_modules`. It costs nothing in the built app.
- An app's ES target and its `tsc` see Medina's source as their own, so Medina's code has to pass each app's settings.

### 1. Theme and tooling

Done on 6 December 2026, at `v0.1.0`. Each app's `styles.css` is now its accent and its own tokens, and nothing else: ROCI's is 8 lines, Tightbeam's 11, and Tycho's keeps only its star colors, base styles and components.

- [x] **The presets.** TypeScript, oxlint, oxfmt and Vite, see [Tooling presets](#tooling-presets). All three apps use all four, from a tagged install, and their checks, tests and builds pass.
- [x] **ROCI**, in [roci#6](https://github.com/nerdstep/roci/pull/6) with milestone 0. Its built JavaScript is the same as before, and its CSS gains three `-webkit-` prefixes.
- [x] **Tightbeam**, in [tightbeam#23](https://github.com/nerdstep/tightbeam/pull/23). It overrode the four accent tokens until `v0.2.0`, when its accent became the theme's. Every class in its old CSS computed to the same style in that build, in light and in dark, in Chromium. At `v0.3.0` its secondary buttons turn orange, and the other person's bubbles keep their fill through a token of its own, `--bubble`. Its oldest macOS moves from 11.0 to 15.3 with this.
- [x] **Tycho**, in [tycho#1](https://github.com/nerdstep/tycho/pull/1). It overrides no token and adds four of its own.

What it showed:

- **Tycho's star field read its colors as text.** See "A token isn't a color" in [The theme](#the-theme). Nothing in ROCI or Tightbeam reads a token from code.
- **The shared `dark:` variant has no extra weight, and Tycho's old one had.** Four button states in Tycho change: styles that were written but hidden now show, as they always did in the other two apps.
- **The theme needed no change to fit either app.**
- **`lucide-react` can end up installed twice.** Medina asks for a newer one than Tightbeam has. Nothing bundles the second copy yet, because `button` has no icons. Tightbeam moves to Medina's version before it takes a component that does.

### 2. Components

The six primitives, then `UpdateBar` and the settings items. ROCI and Tightbeam drop their copies. Tycho gets `alert-dialog`, `empty` and `spinner` for free.

- [x] `dropdown-menu`, from Tightbeam's copy, and the Theme setting's submenu, `shell/color-scheme-menu.tsx`. All three apps use both, and Tightbeam and Tycho take `button` too.
- [x] `tooltip`, `alert-dialog`, `empty` and `spinner`, from ROCI's copies, which were the same as the others'.
- [x] `UpdateBar`. ROCI's was a card with the main button, and Tightbeam's a teal bar with a white one. The shared one is ROCI's, see the decisions.
- [x] The other settings items: "Start at login", "Update automatically" and "Check for updates".

### 3. The Rust crate

`store` first, since it's already identical. Then `desktop` and `login`.

- [x] `store`, which ROCI uses.
- [x] `desktop` and `login`, at `v0.7.0`. ROCI was moved onto a local copy before the tag, to see that nothing needed a flag. A test copy of ROCI then opened its window, closed it, and stayed running without one.
- [x] The three apps on `v0.7.0`: [roci#8](https://github.com/nerdstep/roci/pull/8), [tightbeam#25](https://github.com/nerdstep/tightbeam/pull/25) and [tycho#3](https://github.com/nerdstep/tycho/pull/3), all merged. Nothing needed a flag. A test copy of each opened its window, closed it, and stayed running without one. Tycho takes `store` too, and its window is no longer built dark.
- [ ] Opening the window again from the tray, and the tray menus, tried by hand in each app. Nothing here can click a tray icon.
- [x] `panel`, built with Tightbeam's panel, which uses it first. See [The panel on the desktop](#the-panel-on-the-desktop). A demo next to the owner's ROCI and Tycho went to their corner and under both, 8 units apart at 150%, without covering either, and shook. At `v0.10.0`, and in Tightbeam since [tightbeam#31](https://github.com/nerdstep/tightbeam/pull/31).
- [ ] ROCI and Tycho on `panel`, in place of their copies.

### 4. Releases

The reusable workflows and `release.ps1`. ROCI and Tightbeam switch to them, with one changelog format.

- [x] `release.yml`, `scripts/release.ps1` and their dry runs. The script's dry run was tried in ROCI and Tightbeam before the tag.
- [x] ROCI and Tightbeam call both workflows and run the shared script, in [roci#9](https://github.com/nerdstep/roci/pull/9) and [tightbeam#27](https://github.com/nerdstep/tightbeam/pull/27). Tightbeam's checks moved to `ci.yml` too. Neither names a package that Medina brings any more, and nor does Tycho ([tycho#4](https://github.com/nerdstep/tycho/pull/4)).
- [x] A dry run of each app's release, on GitHub, from a branch before the tag. Both passed: the checks inside the release workflow, the text from "Unreleased", and signed installers for Windows (ROCI, 3.8 MB, built small) and for Windows and macOS (Tightbeam), each about the size of its last release.
- [x] A real release through it: [Tycho 0.1.0](https://github.com/nerdstep/tycho/releases/tag/v0.1.0), on 6 December 2026. The tag check, the draft, and both systems' installers, signatures and `latest.json` in it all worked the first time. ROCI's and Tightbeam's next releases use the same steps.

### 5. Tycho, through Medina

Tycho gets its CI, releases and updater from Medina alone, and `updates` is extracted as part of it. This is the test of the whole plan: if Tycho needs something copied from ROCI, that thing belongs in Medina.

- [x] `medina::updates`, at `v0.9.0`. Tycho's side of it is about 70 lines: when nobody would notice, what to save before the installer ends it, and five commands.
- [x] Tycho builds and passes its checks on Windows and macOS, in CI ([tycho#5](https://github.com/nerdstep/tycho/pull/5)). Its panel and media keys are Windows-only for now. Nobody has run the macOS build.
- [x] Tycho's updater, update bar and settings items, its release workflow, and a signing key of its own, in [tycho#6](https://github.com/nerdstep/tycho/pull/6). The owner made the key. Its public half is in `tauri.conf.json`, and every installed copy trusts it from the first release on.
- [x] A dry run of Tycho's release, and its first real one, 0.1.0.
- [ ] Tycho's second release, which is what tries the updater: a copy of 0.1.0 has to find it, download it and install it.
- [ ] Tycho run on a Mac. Nobody has yet.
- [ ] ROCI and Tightbeam move to `medina::updates`, once Tycho has updated itself with it.

Its CI checks macOS as well as Windows, as Tightbeam's does: the owner asked for that on 6 December 2026. The first macOS run failed inside the `windows` crate, so that and the panel and media keys built on it became Windows-only. What the run couldn't show, since it only compiles and tests: covers came from an address only WebView2 has (fixed from reading Tauri's code), whether Core Audio converts sample rates as Windows does, and where the play key goes.

### 6. The template

`template/` and `new-app.ps1`, written from what milestone 5 taught.

## Risks and open questions

- **ROCI and Tycho still hold their own copies of the panel.** `medina::panel` came from them and Tightbeam uses it, but until they move, a fix there doesn't reach them, and theirs don't reach it. They dock with it already, by the classes their released copies use. What each needs to move is in [The panel on the desktop](#the-panel-on-the-desktop).
- **Copying spreads a bug as well as a fix.** Tycho's five updater commands were copied from ROCI, one of them broken: "Check for updates" blocked on async work from a command's thread, which panics, so the menu stayed on "Checking…". ROCI had it for three releases unnoticed, and Tycho showed it on its first day. It's the argument for the template in milestone 6 holding those commands once.
- **What Tycho copied from ROCI anyway.** Milestone 5's test was that nothing would be. Five small things were: `.markdownlint-cli2.jsonc`, `.github/dependabot.yml`, `tauri.release.conf.json`, the shape of `release-footer.md`, and five thin updater commands in `updates.rs`. The first three are files a tool reads from the app's own folder, which Medina can't hold for it. They're what the template in milestone 6 is for.
- **A flaky test in Tycho,** `player::tests::what_is_prepared_already_can_still_change`, failed once on Windows in CI and passed on a rerun.
- **A `light:` variant.** Tycho has one of its own, the mirror of the theme's `dark:`, for covers that pale in light where they dim in dark. It moves into the theme when a second app wants it.
- **The apps in a real window.** A test copy of each app has opened its window, closed it and stayed running, read through Win32. Not seen by anyone yet: opening the window again from the tray, the tray menus, the title bar following the Theme setting, a light system, a second launch, and any of it on a Mac.
- **An update through the shared updater.** Tycho 0.1.0 is out with it. Whether a copy updates itself is seen with 0.1.1, and only then do ROCI and Tightbeam move to it.
- **The theme in a real window.** Each app's move was checked in headless Chromium, not in WebView2, and Tightbeam's not in WebKit at all. `light-dark()` inside `color-mix()` and `oklch(from …)`, the scrollbar rules and unprefixed `backdrop-filter` are what to look at on a Mac.
- **A Mac below the new minimum.** Tightbeam's next release needs macOS 15.3. How Tauri's updater treats an older Mac with updates turned on isn't checked.
- **oxfmt's config goes through Node.** The apps' `oxfmt.config.ts` needs Node 22.18 or later. GitHub's runners have it today, and nothing pins it.
- **Types that drift.** Medina and an app each install `@types/react`. They're the same version today, so TypeScript treats them as one. If they drift while linked, the fix is a `paths` entry in the app's `tsconfig.json`.
- **Can Dependabot move a git tag dependency?** If so, it replaces part of `bump.ps1`.
- **Sharing too early.** The settings menus and error banners look alike from a distance and aren't. The rule is two real uses first, and the test is whether the shared version needs a flag for each app.
- **A change in Medina that breaks an app nobody opened.** Pinning contains it. Medina's CI builds the template, and `bump.ps1` runs each app's checks after moving it.
- **Tauri versions.** Tightbeam keeps Tauri's npm packages on the crate's minor version. Medina's crate must not force a newer `tauri` than an app has chosen.

## Decisions

- **5 December 2026: a shared repo, not a monorepo.** The updaters, release tags, changelogs and issues all belong to the app repos. See [Scope](#scope).
- **5 December 2026: a package the apps depend on, not a shadcn registry that copies files in.** The goal is that the apps stay the same, and copies are how `dropdown-menu` forked. The cost is that an app can't edit a primitive in place.
- **5 December 2026: the name is Medina.**
- **6 December 2026: MIT, like ROCI.** One license across the apps and Medina, so code can move between them without a second thought.
- **6 December 2026: a gallery page in Medina, not a separate tool.** A page built from the theme and the components themselves shows them as an app would, with nothing new to install or keep up to date.
- **6 December 2026: one accent for every app, Tightbeam's teal.** The theme first kept ROCI's orange and let an app set its own. The apps looking alike matters more than that, Tightbeam is the first of them, and its buttons and focus ring read better.
- **6 December 2026: `secondary` is orange, and means a button.** It was a near-white fill that made the secondary button look like the outline one. Orange tells them apart and keeps the old accent in the apps. Tightbeam drew the other person's bubbles with the old fill, so they moved to a token of Tightbeam's own and look as they did.
- **6 December 2026: measurements stay cyan.** Cyan was chosen to stand apart from an orange accent, and it's close to teal, most of all in light mode. Violet and magenta were tried in its place. Cyan still looks best in ROCI, where most of the measurements are, so it stays. The other two are in the theme as spare colors.
- **6 December 2026: every app has light and dark, and a Theme setting to choose.** Tycho was always dark, because brightness means something there. One setting in every app matters more, so Tycho gets a light mode that keeps that meaning. The setting is a class on `<html>` and not only Tauri's window theme, so it works the same in the gallery, in a browser and on every platform.
- **6 December 2026: the secondary button has an orange focus ring.** The theme's ring is teal, which clashes with an orange fill. It's the first edit to shadcn's code in `ui/`, and it's marked `Medina:`.
- **6 December 2026: the orange is brighter in light, with dark text.** `#b04a12` was chosen so white text could be read on it, and it looked burnt. `#e06a1a` with the dark mode's near-black text reads at 5.6 to 1, and stands out from the page at 3.1 to 1. Any orange dark enough for white text at 4.5 to 1 is as burnt.
- **6 December 2026: the update bar is a strip in the card's color.** Tightbeam's teal bar needed a button with its colors swapped and a focus ring of its own, in light and in dark. On a card, the theme's main button works as it is, and the bar is calm until someone looks at it. Both apps say "Restart to update" now: ROCI said "Update now" and Tightbeam "Restart", and each left out half of what happens.
- **6 December 2026: "Update automatically" is the setting's name.** Tightbeam called it "Automatic updates". The other settings in these menus say what the app does.
- **6 December 2026: the crate shares functions, not commands.** See [The Rust crate](#the-rust-crate). An app's commands stay a few lines each, in the app.
- **6 December 2026: every app opens its window the way Tightbeam did.** Always on a thread of its own, behind a lock, and shown after it's built. ROCI and Tycho showed a window that was already there straight from the event handler. It's the one that had run on both systems.
- **6 December 2026: release builds don't ask for a cache.** Tightbeam's did, and its v0.8.0 log says "No cache found" on both systems. A tag's run can only read caches saved from `main`, and nothing on `main` runs the build job, so every release started cold and then saved a cache nobody could read. Without that step, its Windows build went from 10m49s to 6m14s. A cache that worked would mean building the release on every push to `main`.
- **6 December 2026: no app names the packages Medina brings.** The owner's call: fewer places to keep up to date. See [Components](#components).
- **6 December 2026: the shared updater is tried in Tycho before ROCI and Tightbeam take it.** See [The Rust crate](#the-rust-crate).
- **6 December 2026: an update installs unseen only on Windows.** The Windows installer starts the new version with an argument that keeps it in the tray. On macOS the app restarts with the arguments it had, so its window would open by itself.
- **7 December 2026: the panels' docking order is in Medina, and it names the apps.** Three panels need one order, and the only place all three read is here. It lists the window classes their released copies already use, so nothing in use has to change.
- **7 December 2026: the `panel` feature needs neither Tauri nor `desktop`.** ROCI's and Tycho's panels live in their core crates, which don't know Tauri.
- **5 December 2026: Medina and the apps live side by side in one folder.** It's a folder and not a repo. See [The folder](#the-folder).
- **5 December 2026: the oldest macOS is 15.3, so the oldest WebKit is Safari 18.3.** The `safari16.4` in Tightbeam's Vite config was only the oldest that Tailwind 4 runs on, not a version anyone chose. The theme can use `light-dark()` and anything else Safari 18.3 has without a fallback.
