# Medina

The core that [ROCI](https://github.com/nerdstep/roci), [Tightbeam](https://github.com/nerdstep/tightbeam) and Tycho share. It holds what they have in common, so each app keeps only what makes it that app.

The name is borrowed from Medina Station in the science fiction series *The Expanse*, the hub that every system connects through. The apps borrow their names from it too. None of them is connected to the series.

Medina is early. [PLAN.md](PLAN.md) says what it will hold, what's built so far and why it's shaped this way.

## What's in it

| Folder | What it holds |
| --- | --- |
| `theme/` | The theme: colors, fonts, the Tailwind mapping and base styles |
| `ui/` | shadcn components that more than one app uses |
| `shell/` | What sits around settings and updates, built from those components |
| `lib/` | Small helpers for the components, and the Theme setting |
| `config/` | Presets for TypeScript, oxlint, oxfmt and Vite |
| `gallery/` | A page that shows the theme and every component, for working on Medina |
| `crate/` | The Rust crate, `medina` |
| `.github/workflows/ci.yml` | The checks every app runs, for an app's own workflow to call |

There's no build step. Medina is TypeScript, CSS and Rust as written, and the app's Vite and Cargo compile it. The Vite preset is JavaScript, since Node loads it from the app's `node_modules` as it is.

## Use it in an app

An app names the tag it uses, in both places:

```jsonc
// package.json
"@nerdstep/medina": "github:nerdstep/medina#v0.10.0"
```

```toml
# Cargo.toml
medina = { git = "https://github.com/nerdstep/medina", tag = "v0.10.0", features = ["desktop", "login", "updates"] }
```

The app's stylesheet imports Tailwind, then the theme, then sets what's its own:

```css
@import "tailwindcss";
@import "@nerdstep/medina/theme.css";
```

Components come from `@nerdstep/medina/ui/<name>`, and Rust from `medina::<module>`.

Every app is light or dark as the system has it, and has a **Theme** setting to choose one. The app starts it before its first render, and puts `ColorSchemeMenu` in its settings menu:

```tsx
// main.tsx
import { startColorScheme } from '@nerdstep/medina/lib/color-scheme'
import { setTheme } from '@tauri-apps/api/app'

// The title bar follows too. Needs the `core:app:allow-set-app-theme` permission.
startColorScheme((scheme) => void setTheme(scheme === 'system' ? null : scheme))

// in the settings menu, inside its DropdownMenuContent
import { ColorSchemeMenu } from '@nerdstep/medina/shell/color-scheme-menu'
;<ColorSchemeMenu />
```

`shell/` also has the update bar and the settings items that the apps share. Each takes what it shows and callbacks, so the app decides where its settings are saved and how a failure is shown:

```tsx
import { UpdateBar } from '@nerdstep/medina/shell/update-bar'
import {
  AutoUpdateItem,
  CheckForUpdatesItem,
  StartAtLoginItem,
} from '@nerdstep/medina/shell/settings-items'

// across the top of the window, while an update is ready
;<UpdateBar name="ROCI" version={version} onInstall={install} onWhatsNew={openRelease} />

// in the settings menu, inside its DropdownMenuContent
;<StartAtLoginItem checked={startsAtLogin} onChange={saveStartsAtLogin} />
;<AutoUpdateItem checked={autoUpdates} onChange={saveAutoUpdates} />
;<CheckForUpdatesItem onCheck={checkForUpdates} />
```

An app with a panel on the desktop, a small card behind all windows, turns on the `panel` feature. It needs Windows and not Tauri. The app paints what the panel shows, and hears what's pressed on it; the window, the card, its place and docking with the other apps' panels are Medina's:

```rust
use medina::panel::{Card, Content, Event, Options, PADDING, Panel, Text};

struct Chat {
    peer: String,
}

impl Content for Chat {
    type Spot = (); // the whole card is one button
    fn paint(&mut self, card: &mut Card, _pointed: Option<()>) {
        let line = [PADDING, PADDING, card.width() - PADDING, PADDING + 18.0];
        card.text(&self.peer, line, Text { bold: true, ..Text::default() });
    }
    fn spot(&self, _x: f32, _y: f32) -> Option<()> {
        Some(())
    }
}

let options = Options { pointer: true, ..Options::new("Tightbeam panel", 64.0) };
let panel = Panel::start(options, Chat { peer: "Alex".into() }, |event| {
    if let Event::Press { .. } = event { /* open the window */ }
})?;
panel.show(Chat { peer: "Alex, away".into() }); // drawn when it can be seen
```

`cargo run --example panel --features panel` in `crate/` shows a made-up one, and `-- --png card.png` draws it into a file instead.

Releases go through Medina too: the app's `release.yml` calls `.github/workflows/release.yml` here, and `bun run release 1.2.3` runs `scripts/release.ps1`. "Releases" in `PLAN.md` has both.

The theme's colors are `light-dark()` pairs. Code that needs one as a value, to draw on a canvas for example, reads the color an element gets from it and not the custom property, which holds the whole pair.

The tooling config comes from presets, which the app extends with what's its own:

```jsonc
// tsconfig.json
{
  "extends": "@nerdstep/medina/config/tsconfig.base.json",
  "compilerOptions": { "paths": { "@/*": ["./ui/src/*"] } },
  "include": ["ui/src", "vite.config.ts"]
}

// .oxlintrc.json: a path, not a package name. `env` and `ignorePatterns` stay in the app.
{ "extends": ["./node_modules/@nerdstep/medina/config/oxlintrc.json"] }
```

```ts
// vite.config.ts
import medina from '@nerdstep/medina/config/vite'

export default medina({ port: 1421 })

// oxfmt.config.ts, since oxfmt has no `extends`
import medina from '@nerdstep/medina/config/oxfmtrc.json' with { type: 'json' }

export default medina
```

"Tooling presets" in [PLAN.md](PLAN.md) says what each one holds and what stays in the app.

## Develop

You need [Bun](https://bun.sh) and Rust.

```sh
bun install
bun run check        # types, lint, format, Markdown
bun run gallery      # the theme and every component, at http://localhost:1429
cd crate
cargo test
```

To try a change in an app before tagging it, see "Working on Medina and an app together" in [PLAN.md](PLAN.md).

## License

[MIT](LICENSE)
