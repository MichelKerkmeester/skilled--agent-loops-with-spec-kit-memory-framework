# Iteration 2: RQ2 — how others organise styling, components, galleries and folders

## Focus

RQ2: read the ten context repos under `specs/system-skilled-bots/context` and the named outside projects, and record how each organises styling, named components, component galleries and folder layout, and which of them has a terminal part and where. The reducer set this as next focus after iteration 1 answered RQ1.

## Actions Taken

1. `ls -d */` over `specs/system-skilled-bots/context` to confirm the ten repos, then `find` over `openhuman-main/crates/openhuman-tui` for its file set.
2. `wc -l` and `grep -n "pub fn |pub const |pub struct |pub enum |pub trait "` over `openhuman-main/crates/openhuman-tui/src/theme.rs`, plus `ls src/` and `ls src/render/`.
3. `sed -n '1,60p'` of `openhuman-main/crates/openhuman-tui/src/theme.rs` and `head -30` of `src/render.rs`.
4. `ls` and `grep -n "^#"` over `orca-main/docs/STYLEGUIDE.md`, `orca-main/docs/styleguide/*.md`, `orca-main/docs/reference/plugin-theme-tokens.md`, `head -40` of `orca-main/components.json`, and `ls orca-main/src/renderer`.
5. A per-repo `grep -rl 'ratatui'`/`'crossterm'` over every `Cargo.toml` in the ten context repos, plus a `find` for `*tui*`/`*terminal*`/`*cli*` directories, to answer "which of them has a terminal part and where".
6. `curl` of `https://textual.textualize.io/guide/CSS/` and `https://textual.textualize.io/guide/selectors/`, stripped of tags, grepped for selector and stylesheet vocabulary.
7. `curl` of `https://raw.githubusercontent.com/charmbracelet/lipgloss/master/README.md`.
8. `curl` of `https://raw.githubusercontent.com/vadimdemedes/ink/master/readme.md`, grepped for its component and prop list.
9. `curl` of `https://ratatui.rs/templates/` and `https://ratatui.rs/concepts/application-patterns/component-architecture/`, grepped for the Component trait vocabulary.
10. `curl` of `https://raw.githubusercontent.com/helix-editor/helix/master/runtime/themes/dark_plus.toml`, `https://raw.githubusercontent.com/sxyazi/yazi/main/yazi-config/preset/theme-dark.toml`, and `https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/Config.md`.
11. `curl` of `https://raw.githubusercontent.com/mitsuhiko/insta/master/README.md` and `https://raw.githubusercontent.com/charmbracelet/vhs/main/README.md`.
12. `curl` of `https://docs.claude.com/en/docs/claude-code/settings`, which returned no theme or outputStyle text.

## Findings

1. `openhuman-tui` is the only context repo with a ratatui terminal app, and its theme is a four-variant enum: `pub enum Theme { System, Dark, Light, Mono }` at `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:5`, with `Theme::ALL: [Self; 4]` at `:27`, `name()` at `:28` and `palette()` at `:36`. That is the same four-palette shape child 020.005 TX-17 owns, already built in a ratatui crate. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:5]

2. `openhuman-tui`'s `Palette` is nine semantic slots, not per-widget colours: `background`, `surface`, `text`, `muted`, `border`, `accent`, `success`, `warning`, `error` at `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:14-24`. Every widget reads a role, never a literal. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:14]

3. `openhuman-tui`'s folder layout is flat modules plus two subdirectories and co-located test files: 44 `.rs` files directly in `src/`, a `src/render/` holding `overlay.rs` and `views.rs`, a `src/app/` directory, and a `_tests.rs` sibling for each module (`render.rs` with `render_tests.rs`, `theme.rs` with no test file, `composer.rs` with `composer_tests.rs`). [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:1]

4. `openhuman-tui`'s `draw` takes `(&mut Frame, &TranscriptState, &mut UiState)` at `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:22`, reads `ui.theme.palette()` at `:24`, clears `ui.hits` at `:25`, paints one full-area background block at `:26-29`, and applies the same 24x8 minimum at `:30` that our crate uses. Its module doc says "each frame owns its cell-based input targets", so hit rectangles are rebuilt per frame rather than stored in a component. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:22]

5. `orca-main` keeps its styleguide as a folder of focused documents rather than one file: `docs/styleguide/color.md`, `components.md`, `native-chat.md`, `ux-review-rubric.md`, `ux-rules.md`, with `docs/STYLEGUIDE.md` as the index whose sections are Tokens, Color, Typography, Radius and elevation, Components, UX rules, Cross-platform, When this guide is silent. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:21]

6. `orca-main`'s token reference is a generated table with four columns, `Token | Paints | Required | When omitted`, and every optional token names its fallback chain, for example `--muted-foreground` falls back to `--foreground` mixed 70% into `--background`. The file header says it is generated from `src/shared/plugins` and must not be edited. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:1]

7. `orca-main`'s `components.json` is a shadcn web config, not a terminal component registry: `"style": "new-york-v4"`, `"tailwind": { "cssVariables": true }`, and aliases for `components`, `ui`, `lib`, `hooks`. Its component library is React and does not carry over. [SOURCE: specs/system-skilled-bots/context/orca-main/components.json:1]

8. `orca-main`'s `src/renderer/` holds one HTML entry point per surface (`fixtures.html`, `index.html`, `popout.html`, `space.html`, `web-index.html`), which is a gallery-by-fixture-page pattern rather than a component gallery. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/index.html:1]

9. Of the ten context repos, only `openhuman-main` declares `ratatui` or `crossterm` in a `Cargo.toml` (two files each). `OpenBot-main`, `OpenGhost-main`, `turnstone-main`, `hermes-muse-main`, `rakazo-main` and `OpenMausBot-main` declare neither. `buzz-main` has `crates/buzz-cli`, `tinychannels-main` has `crates/tinychannels-client` and `orca-main` has `native/orca-terminal-host`, but none of those three declares `ratatui` or `crossterm`, so they are CLI or host processes, not terminal UIs. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml:1]

10. Textual's TCSS is a real CSS dialect for a terminal UI: the guide's own table of contents lists Stylesheets, CSS files, Type selector, ID selector and CSS Variables, so a terminal app can carry a stylesheet with selectors and variables rather than a Rust constant table. [SOURCE: https://textual.textualize.io/guide/CSS/]

11. Lip Gloss is a declarative style builder whose README says "Users familiar with CSS will feel at home", and it ships four colour profiles: ANSI 16 (4-bit), ANSI 256 (8-bit), truecolor (24-bit) and a 1-bit ASCII profile. The four-tier colour model is therefore a solved problem in a peer library, not a novel requirement. [SOURCE: https://github.com/charmbracelet/lipgloss]

12. Ink's component model is two components with style props: `<Text>` takes `color`, `backgroundColor`, `bold`, `italic`, `underline`, `strikethrough` and `inverse`, and `<Box>` carries Flexbox layout. Style is a prop on a named component, not a global table. [SOURCE: https://github.com/vadimdemedes/ink]

13. ratatui itself publishes a Component Architecture concept page and a Component Template cargo-generate template. The page describes a `Component` trait that "encapsulates its own state, event handlers, and rendering logic", with `init`, `handle_events`/`handle_key_events`/`handle_mouse_events` and a draw step, and an `Action` type so a component only deals with the events it is interested in. [SOURCE: https://ratatui.rs/concepts/application-patterns/component-architecture/]

14. Helix's theme is a TOML file mapping semantic scope names to palette names, for example `"comment" = "dark_green"` and `"keyword" = "blue2"`, so the theme names roles and the palette resolves them. [SOURCE: https://github.com/helix-editor/helix/blob/master/runtime/themes/dark_plus.toml]

15. Yazi's theme is a TOML file with a `[flavor]` section carrying `dark` and `light` keys and an `[app]` section, and it publishes a JSON schema at `https://yazi-rs.github.io/schemas/theme.json` that the file references with a `#:schema` comment. A published schema is how a style file stays checkable without a bespoke parser. [SOURCE: https://github.com/sxyazi/yazi/blob/main/yazi-config/preset/theme-dark.toml]

16. lazygit puts its theme inside the main YAML config under `gui.theme`, with keys `activeBorderColor`, `inactiveBorderColor` and `selectedLineBgColor`, and its docs carry a recipe section showing how to change the selection style. The theme is a subtree of the app config, not a separate file. [SOURCE: https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md]

17. insta is a Rust snapshot-testing library with inline snapshots stored in the source file and a `cargo insta review` workflow, and VHS renders a `.tape` script to a GIF or PNG. Together they cover the two halves of a gallery: a checked-in expected frame and a rendered image of it. [SOURCE: https://github.com/mitsuhiko/insta]

18. Claude Code's public theme and output-style settings could not be read: `https://docs.claude.com/en/docs/claude-code/settings` returned no `theme`, `outputStyle` or `statusLine` text to a plain fetch. UNKNOWN. [SOURCE: https://docs.claude.com/en/docs/claude-code/settings]

## Ruled Out

- Reading `orca-main`'s `components.json` as a terminal component registry: it is a shadcn web config with Tailwind CSS variables and React aliases, so it says nothing about terminal components.
- Treating the six context repos without `ratatui`/`crossterm` as terminal references: they declare neither dependency, so they cannot show a terminal styling pattern.
- Fetching `https://ratatui.rs/recipes/layout/styling/` and `https://ratatui.rs/concepts/style/`: both return 404, so the styling vocabulary was taken from `docs.rs/ratatui/0.30.0` and the concept pages that do resolve.

## Dead Ends

- `https://raw.githubusercontent.com/gitui-org/gitui/master/assets/theme.ron` and two other guessed paths all return 404, so gitui's theme file path is UNKNOWN from a plain fetch.
- `https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/assets/themes/default.yaml` returns 404, so zellij's theme asset path is UNKNOWN from a plain fetch.
- `https://docs.claude.com/en/docs/claude-code/settings` yields no theme text, so Claude Code's theme settings are UNKNOWN.

## Edge Cases

- Ambiguous input: RQ2 asks for "any storybook or gallery for terminal components". Selected interpretation: a gallery is any mechanism that renders every component in every state from fixtures, so ratatui's Component Template, orca's per-surface HTML fixture pages, insta snapshots and VHS tapes all count, and each is recorded with what it actually provides.
- Contradictory evidence: none. The context-repo dependency scan and the directory scan agree that only `openhuman-main` has a ratatui crate.
- Missing dependencies: three outside sources (gitui theme, zellij themes, Claude Code settings) could not be fetched. Each is recorded as UNKNOWN rather than guessed, and no finding rests on them.
- Partial success: 15 of 18 findings rest on a fetched or opened source; finding 18 is an explicit UNKNOWN. Status is `complete` because every in-scope question is answered with cited evidence and the three gaps are named.

## Sources Consulted

- `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:5`, `:14`, `:27`, `:36`
- `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:1`, `:22`, `:24`, `:30`
- `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml:1`
- `specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:21`
- `specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:1`
- `specs/system-skilled-bots/context/orca-main/components.json:1`
- `specs/system-skilled-bots/context/orca-main/src/renderer/index.html:1`
- `https://textual.textualize.io/guide/CSS/`
- `https://github.com/charmbracelet/lipgloss`
- `https://github.com/vadimdemedes/ink`
- `https://ratatui.rs/concepts/application-patterns/component-architecture/`
- `https://ratatui.rs/templates/`
- `https://github.com/helix-editor/helix/blob/master/runtime/themes/dark_plus.toml`
- `https://github.com/sxyazi/yazi/blob/main/yazi-config/preset/theme-dark.toml`
- `https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md`
- `https://github.com/mitsuhiko/insta`
- `https://github.com/charmbracelet/vhs`
- `https://docs.claude.com/en/docs/claude-code/settings`

## Assessment

- New information ratio: 1.0
- Questions addressed: RQ2 (how others organise styling, components, galleries and folders; which context repos have a terminal part)
- Questions answered: RQ2

## Reflection

- What worked and why: the per-repo `grep -rl` over `Cargo.toml` answered "which of them has a terminal part" in one call and with a hard fact rather than a directory-name guess. The same call also eliminated six repos from further reading, which is why the iteration stayed inside budget.
- What did not work and why: three guessed raw-file paths (gitui, zellij, Claude Code docs) returned 404 or empty. The root cause is that a raw path is a guess about a repository's layout, and a 404 costs a call without producing evidence.
- What I would do differently: fetch a repository's file listing or its docs index before guessing a raw path, and prefer `docs.rs` and the project's own concept pages, which resolved on the first try.

## Recommended Next Focus

RQ3: what ratatui 0.30 plus std and the crate's existing dependencies already give for style patching, `Stylize`, `Style` and `Modifier`, `Block`, symbol sets, `Widget` and `StatefulWidget`, `TestBackend` and buffer assertions, and which existing dependency already parses a file format. Read the vendored ratatui 0.30.2 source under `~/.cargo/registry/src` rather than the docs site, because the crate's exact version is what carries over.
