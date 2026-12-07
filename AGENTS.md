# AGENTS.md

Medina is the core that ROCI, Tightbeam and Tycho share: a JS package of source files (`@nerdstep/medina`: `theme/`, `ui/`, `shell/`, `lib/`, `config/`), a Rust crate (`crate/`), the workflows that apps call (`ci.yml` and `release.yml` in `.github/workflows/`) and the script that cuts an app's release (`scripts/release.ps1`). `PLAN.md` has the design, the milestones and the decisions: read the section about a part before changing it, and "What Medina must stay" before adding one.

## Done

- A change is done when the checks in `.github/workflows/check.yml` pass locally: `bun run check` and `bun run gallery:build` from the root, and `cargo fmt --check`, `cargo clippy --all-targets --all-features --locked -- -D warnings` and `cargo test --all-features --locked` in `crate/`.
- A component in `ui/` has a section in `gallery/` that shows every variant and state it has. Adding a component adds its section, in `gallery/sections/` and the list in `gallery/Gallery.tsx`. Look at a change to the theme or a component there (`bun run gallery`), with **Theme** on Light and on Dark, each against a system set the other way.
- A change to something an app uses is also tried in an app. Link Medina into it ("Working on Medina and an app together" in `PLAN.md`), then run that app's checks and build. A component is also loaded in an app's dev server from a tagged or `file:` install, not a link: the dev server treats an installed Medina differently from a build, and the gallery can't show it.
- A change to how the panel on the desktop looks is looked at as a picture: `cargo run --example panel --features panel -- --png card.png` in `crate/`.
- A change an app will notice gets a line under `## Unreleased` in `CHANGELOG.md`, with what the app has to do about it.
- A change to how something works also updates its section in `PLAN.md`.
- A change to `release.yml` or `scripts/release.ps1` is tried with a dry run in an app: `gh workflow run release.yml` there, with the app's `release.yml` pointed at the commit, and `-DryRun` for the script. Neither releases anything.
- Commit messages follow Conventional Commits (`feat:`, `fix:`, `refactor:`, `docs:`, `chore:` …).

## Gotchas

- Nothing reaches an app until a tag is pushed and the app moves to it. `package.json` and `crate/Cargo.toml` carry the same version as the tag. Let Cargo write the new version into `crate/Cargo.lock` (`cargo check --all-features`): other packages in it have the same version numbers, so a search and replace changes them too.
- Imports inside Medina are relative. `@/` is the app's `ui/src`.
- Apps reach files through `exports` in `package.json`, and Tailwind finds classes through the `@source` lines in `theme/theme.css`. A new folder of components needs both.
- A linked Medina brings its own `node_modules`, so the app would bundle two copies of every package the two share. The Vite preset `dedupe`s them. It also loads Vite's plugins from Medina's `node_modules` then, so keep Medina's versions of `vite` and the plugins the same as the apps'. An installed Medina has neither problem.
- An app's dev server serves an installed Medina as source and bundles the packages it imports ahead of time. The preset reads that list from the files in `ui/`, `shell/` and `lib/`, so a new folder of components is added there too. Without it a file can load twice, and a package that isn't ES modules fails in the browser.
- `config/vite.js` is JavaScript because Node won't strip types from a file inside `node_modules`, where an installed Medina is. A `.ts` preset works linked and fails installed. Change `vite.d.ts` with it.
- `config/oxfmtrc.json` is imported by Node, so it stays strict JSON: no comments, no trailing commas.
- oxlint's `extends` doesn't carry `env`, `globals`, `settings` or `ignorePatterns`. Something that needs one of those can't live only in `config/oxlintrc.json`.
- `medina::panel` is Windows-only, apart from `ScreenCorner` and `ORDER`: the rest is behind `cfg(windows)`. The macOS run of the checks fails on anything only Windows uses, so code that's only there for Windows is behind it too.
- `ui/` is shadcn's generated code, left as the CLI writes it apart from the imports. An edit there carries a `Medina:` comment: reapply it after `shadcn add` overwrites the file.
- The theme's color tokens are `light-dark()` pairs, which only an element can pick from. A custom property read from code is the whole pair, not a color.

## Public repo

Everything committed is public. Machine-specific notes go in gitignored `*.local.md` files.
