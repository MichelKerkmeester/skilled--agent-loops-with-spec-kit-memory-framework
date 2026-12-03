# Iteration 2: RQ2 how others organise styling, components, galleries and folders

## Focus

RQ2 part one: what the read-only context repositories under `specs/system-skilled-bots/context` actually contain, which of them has a terminal part, and how the ones that do split styling, components, galleries and folders; then the outside projects named in the topic, fetched from their own documentation, to name the styling mechanism each uses (stylesheet, code builder, typed theme file, per-element config) and whether a component gallery exists.

## Actions Taken

1. Listed every context repository and grepped each for a terminal stack: `ratatui` in any `Cargo.toml`, `ink`/`blessed`/`chalk` in any `package.json`, and a `tui` directory.
2. Read `openhuman-main/crates/openhuman-tui/src/theme.rs`, its `render.rs` module shape, its `README.md`, and its `Cargo.toml` licence line.
3. Read `orca-main/docs/STYLEGUIDE.md`, `orca-main/components.json`, `orca-main/docs/reference/plugin-theme-tokens.md`, and the `component-fixtures` folder plus `config/scripts/component-fixtures/fixtures-shot.mjs`.
4. Collected each context repository's licence file or manifest licence field.
5. Fetched the fetched-page evidence for Textual TCSS, Lip Gloss, Bubbles, Ink, Claude Code terminal configuration, Helix themes, gitui themes, lazygit config, bottom, yazi, zellij, atuin, television, ratatui templates, tui-scrollview, VHS and insta, and read the passages that name each mechanism.

## Findings

1. Exactly one context repository has a terminal part: `openhuman-main/crates/openhuman-tui`, a ratatui + crossterm binary, and it is the only `Cargo.toml` under `specs/system-skilled-bots/context` that declares `ratatui`. `openhuman-full/` carries the same crate as a duplicate checkout. No context repository declares `ink` or `blessed`, and the only `tui` directories are the two openhuman checkouts. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml:1] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:1]

2. `openhuman-tui`'s theme model is a four-variant enum plus a nine-field palette, which is the same four-palette idea child 020.005 TX-17 names: `pub enum Theme { System, Dark, Light, Mono }`, `Theme::ALL`, `Theme::name()`, and `Theme::palette()` returning a `Palette { background, surface, text, muted, border, accent, success, warning, error }`; System leaves surfaces to the terminal with `Color::Reset` and Mono resets every colour. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:4] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:22] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:33]

3. `openhuman-tui`'s drawing is split by composition, not by one flat file: `render.rs` declares `mod overlay; mod views;`, exposes one `pub fn draw(frame, state, ui)`, and keeps small drawing helpers (`fn text(...)`, `fn button(...)`) beside region functions (`fn chat(...)`, `fn composer(...)`), each taking the `Palette` as a parameter rather than reading a global. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:8] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:18] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:111] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:114] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:142]

4. `openhuman-tui` ships an offline fixture mode as a first-class flag: `--demo` runs "an offline interactive preview using the production renderer and pointer geometry with clearly labeled sample events", opening no core, writing no conversation and calling no model. That is a gallery by another name, and it proves a renderer can be driven from fixtures without a rebuild per screen. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:9]

5. Orca's styling rule is a role guide over a token file: `docs/STYLEGUIDE.md` says token values live in `src/renderer/src/assets/main.css` as canonical and the document records "roles and rules, not values"; code must use CSS variables rather than hardcoded hex, a new token goes in `main.css` in both `:root` and `.dark`, is exposed in `@theme inline`, and only then used. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:1] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:19]

6. Orca's component vocabulary is a named primitive set with a machine-readable manifest: `components.json` declares `cssVariables: true`, aliases `components` and `ui`, and the styleguide requires the primitives in `src/renderer/src/components/ui/` before anything custom. [SOURCE: specs/system-skilled-bots/context/orca-main/components.json:1] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:49]

7. Orca publishes a closed theme-token vocabulary with documented fallbacks: `docs/reference/plugin-theme-tokens.md` is generated from a schema, states "Every key an app theme may set in `tokens` ... Any other key is refused", and gives each token a `Paints` role and a `When omitted` fallback chain. That is the pattern a terminal style file needs if it must be safe against unknown keys. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:1] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:5]

8. Orca has a real component gallery: a `src/renderer/src/component-fixtures/` folder holding `*.fixture.tsx` files, a `component-fixture-registry.ts` that discovers them with `import.meta.glob('../**/*.fixture.tsx')` and maps file to component id, a `component-fixture-explorer.tsx` browser, and a `fixtures:shot` script that takes `<id|glob>`, `--theme dark|light|both`, `--scale`, `--out` and `--list`. This is the closest working model found for the gallery RQ5 asks for. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-registry.ts:1] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-registry.ts:14] [SOURCE: specs/system-skilled-bots/context/orca-main/config/scripts/component-fixtures/fixtures-shot.mjs:1] [SOURCE: specs/system-skilled-bots/context/orca-main/package.json:133]

9. Orca also encodes a precedence exception: dialogs that ask the user to trust, approve, run or remove code use `DialogContent surface="security"` so plugin themes cannot restyle them. A styling system that a user or plugin can override needs at least one such fixed surface. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:55]

10. The other eight context repositories have no terminal part at all: `OpenBot-main` (agent packages), `OpenGhost-main` (JS UI components such as `approval-card.js`), `turnstone-main` (Python server plus web assets), `hermes-muse-main` (dashboard/desktop), `rakazo-main` (apps), `buzz-main` (Rust services), `OpenMausBot-main` (apps and HTML previews) and `tinychannels-main` (Rust crates) contain no `ratatui` manifest and no `tui` directory, so nothing in them answers the styling question for a terminal. [SOURCE: specs/system-skilled-bots/context/tinychannels-main/Cargo.toml:1] [SOURCE: specs/system-skilled-bots/context/buzz-main/Cargo.toml:1] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:1]

11. Licences for anything reused or quoted: openhuman-tui is `GPL-3.0-only`, tinychannels is `GPL-3.0-only`, orca is MIT, OpenBot is MIT, turnstone is Apache-2.0, rakazo is Apache-2.0, buzz is Apache-2.0, OpenMausBot is Apache-2.0; `OpenGhost-main` and `hermes-muse-main` carry a LICENSE file whose text was not read, so their licence names are UNKNOWN here. A GPL-3.0-only source cannot be copied into this MIT crate. [SOURCE: specs/system-skilled-bots/context/openhuman-main/Cargo.toml:4] [SOURCE: specs/system-skilled-bots/context/orca-main/LICENSE:1] [SOURCE: specs/system-skilled-bots/context/turnstone-main/pyproject.toml:1] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/package.json:1]

12. Textual is the only fetched project with a real stylesheet language: TCSS, an external file selected by `CSS_PATH`, a DOM of widgets, type selectors that match Python classes, class selectors, `id` selectors, multiple combined stylesheets, and a documented specificity rule where "the most recently defined sub-class" wins. [SOURCE: https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md] [SOURCE: https://textual.textualize.io/guide/CSS/]

13. Capability, not Ink, was the model built around a component library: Bubbles documents itself as "Some components for Bubble Tea applications" and lists named parts (Spinner, Text Input, Text Area, Table, Progress, Paginator) each with its own example program. Lip Gloss is the styling half: a chained builder (`lipgloss.NewStyle().Bold(true).Foreground(...).Padding(2).Margin(2, 4)`) applied to a string, with no stylesheet. Ink brings browser familiarity instead: React components (`<Text>`, `<Box>`) laid out by Yoga, so "most CSS-like properties are available". [SOURCE: https://raw.githubusercontent.com/charmbracelet/bubbles/master/README.md] [SOURCE: https://raw.githubusercontent.com/charmbracelet/lipgloss/master/README.md] [SOURCE: https://raw.githubusercontent.com/vadimdemedes/ink/master/readme.md]

14. The mature terminal editors all chose a typed theme file outside the code with named keys, which is the pattern a terminal "CSS" reduces to: Helix reads `theme = "<name>"` from `config.toml`, supports `[theme] dark/light/fallback`, and each theme key is a table `{ fg, bg, underline, modifiers }` in a TOML file under `themes/` with a `palette` section; gitui reads an override-only `theme.ron` that lists just the keys that differ, selected with `-t name`, with valid colours being ratatui's `Color`; lazygit writes per-element lists under `gui.theme` (`activeBorderColor`, `inactiveBorderColor`, `optionsTextColor`, `selectedLineFgColor`, `selectedLineBgColor`) and uses `colorScheme: auto` to ask the terminal. [SOURCE: https://raw.githubusercontent.com/helix-editor/helix/master/book/src/themes.md] [SOURCE: https://raw.githubusercontent.com/gitui-org/gitui/master/THEMES.md] [SOURCE: https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/Config.md]

15. Claude Code's public interface offers a theme picker rather than a stylesheet: `/theme` or the picker in `/config` chooses a theme matching the terminal, "the auto option detects your terminal's light or dark background", and a custom-theme path exists; the documentation page also documents matching the colour theme, fullscreen rendering and cap-response width. [SOURCE: https://code.claude.com/docs/en/terminal-config] [SOURCE: https://docs.claude.com/en/docs/claude-code/terminal-config]

16. The supporting tooling the topic names exists and is usable from a crate test suite: insta is a snapshot-testing library ("assert values against a reference value ... comprehensive tools to review changes") with inline snapshots, VHS is a scripted terminal recorder, tui-scrollview is archived and folded into tui-widgets, and the official ratatui templates repository ships a `Component` template beside `Hello World`, `Simple` and `Event Driven`, installed with `cargo generate ratatui/templates`. bottom takes `--theme gruvbox` and documents built-in and custom colour themes in its config file; yazi advertises a theme system and a package manager that installs themes. [SOURCE: https://raw.githubusercontent.com/mitsuhiko/insta/master/README.md] [SOURCE: https://raw.githubusercontent.com/charmbracelet/vhs/main/README.md] [SOURCE: https://raw.githubusercontent.com/ratatui/templates/main/README.md] [SOURCE: https://raw.githubusercontent.com/ClementTsang/bottom/main/README.md] [SOURCE: https://raw.githubusercontent.com/sxyazi/yazi/main/README.md]

## Ruled Out

- Hunting for a terminal part in `OpenBot-main`, `OpenGhost-main`, `turnstone-main`, `hermes-muse-main`, `rakazo-main`, `buzz-main`, `OpenMausBot-main` and `tinychannels-main` beyond the manifest and directory greps: none declares `ratatui` or `ink`, and the topic only asks which of them has a terminal part and where, so a deeper read would cost budget with no answer to change.
- Treating GitHub HTML pages as the evidence source: the rendered HTML is mostly navigation; raw `README`/book files carried the mechanism in a few kilobytes, so each claim cites the raw document where one existed.

## Dead Ends

- `openhuman-tui/src/views/` could not be listed: `render.rs` declares `mod views;` but no `src/views` directory appeared under a shallow listing, so the split inside `views` is UNKNOWN. What is confirmed is the declaration and the two region functions in `render.rs`.
- The theme mechanism for zellij, atuin and television could not be confirmed from the pages fetched: zellij's README only links a configuration page, atuin's README does not mention themes, and television's README shows per-channel `cable/*.toml` config. Those three are UNKNOWN here rather than inferred.

## Edge Cases

- Ambiguous input: "how others organise styling" could mean a mechanism survey or a file-tree survey. The selected interpretation is both, with the mechanism named per project and the folder evidence cited only where it was actually read.
- Contradictory evidence: none. The two sources per mechanism (raw document plus site page, where fetched) agree.
- Missing dependencies: the yazi `yazi-config/preset/theme.toml`, the atuin theme guide and the television theme guide returned 404, so their theme mechanisms are recorded as UNKNOWN.
- Partial success: 16 of 19 pages fetched cleanly; the three 404s are named in Dead Ends and do not change the ranked options later.

## Sources Consulted

- `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs`
- `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs`
- `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md`
- `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml`
- `specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md`
- `specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md`
- `specs/system-skilled-bots/context/orca-main/components.json`
- `specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-registry.ts`
- `specs/system-skilled-bots/context/orca-main/config/scripts/component-fixtures/fixtures-shot.mjs`
- `specs/system-skilled-bots/context/orca-main/package.json`
- `https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md`
- `https://textual.textualize.io/guide/CSS/`
- `https://raw.githubusercontent.com/charmbracelet/bubbles/master/README.md`
- `https://raw.githubusercontent.com/charmbracelet/lipgloss/master/README.md`
- `https://raw.githubusercontent.com/vadimdemedes/ink/master/readme.md`
- `https://raw.githubusercontent.com/helix-editor/helix/master/book/src/themes.md`
- `https://raw.githubusercontent.com/gitui-org/gitui/master/THEMES.md`
- `https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/Config.md`
- `https://code.claude.com/docs/en/terminal-config`
- `https://docs.claude.com/en/docs/claude-code/terminal-config`
- `https://raw.githubusercontent.com/mitsuhiko/insta/master/README.md`
- `https://raw.githubusercontent.com/charmbracelet/vhs/main/README.md`
- `https://raw.githubusercontent.com/ratatui/templates/main/README.md`
- `https://raw.githubusercontent.com/ClementTsang/bottom/main/README.md`
- `https://raw.githubusercontent.com/sxyazi/yazi/main/README.md`
- `https://raw.githubusercontent.com/zellij-org/zellij/main/README.md`
- `https://raw.githubusercontent.com/atuinsh/atuin/main/README.md`
- `https://raw.githubusercontent.com/alexpasmantier/television/main/README.md`
- `https://raw.githubusercontent.com/joshka/tui-scrollview/main/README.md`

## Assessment

- New information ratio: 0.95
- Questions addressed: RQ2 how others organise styling, components, galleries and folders
- Questions answered: RQ2 how others organise styling, components, galleries and folders: context repos with a terminal part and outside projects such as Textual TCSS, Lip Gloss, Bubbles, ratatui templates, helix, gitui, yazi, zellij, lazygit

## Reflection

- What worked and why: manifest-first detection answered "which has a terminal part" in one grep per repository, before any file reading, which is why the eight non-terminal repositories cost almost nothing.
- What did not work and why: fetching rendered GitHub pages produced navigation soup; raw README and book files carried the real mechanism, so the evidence that survived is the raw set plus two documentation sites whose text is in the HTML.
- What I would do differently: for a mechanism claim, fetch the raw document first and use the site page only as a second source, rather than the reverse.

## Questions Answered

- RQ2 how others organise styling, components, galleries and folders: context repos with a terminal part and outside projects such as Textual TCSS, Lip Gloss, Bubbles, ratatui templates, helix, gitui, yazi, zellij, lazygit

## Questions Remaining

- RQ3 what ratatui 0.30 and the existing dependencies give without a new dependency
- RQ4 ranked styling options
- RQ5 ranked component library and gallery options
- RQ6 ranked layout and module-graph options

## Recommended Next Focus

RQ3: read the vendored ratatui 0.30.2 source under `~/.cargo/registry/src` for `Style`, `Stylize`, `Modifier`, `Block`, `symbols`, `Widget`/`StatefulWidget`, `TestBackend` and `Buffer`, and check which of the crate's six dependencies already parse a text format (serde, serde_json, and nothing else) so a style file can be read without a new parser.
