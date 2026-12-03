---
title: "Research: one place to style the bots-ui app, a component library and a clear module layout"
description: "The synthesis of two deep-research lineages on styling, components and layout of the bots-ui terminal app, with the component inventory checked against the crate."
trigger_phrases:
  - "ui architecture research"
  - "bots-ui component inventory"
  - "bots-ui style sheet options"
importance_tier: "normal"
contextType: "research"
---
# Research: one place to style the bots-ui app, a component library and a clear module layout

Crate lines are read at `b4ee6a8b259`. `V` stands for `.skilled/crates/bots-tui/src/view` and `S` for `.skilled/crates/bots-tui/src`, and every path `V/x` or `S/x` is under them. `R` stands for the crate sources in `~/.cargo/registry/src/*/`. A cell marked (j) is the synthesis's judgment. A cell marked UNVERIFIED was not opened.

---

## 1. Executive summary

| Part | Answer | Top ranked option |
|------|--------|-------------------|
| Styling | Terminal cells hold a glyph, two colours and a few weights, so HTML and CSS do not apply. Named roles do | One Rust role sheet in `S/style/`. A component names a role and nothing else, and a test fails on a colour, modifier or glyph literal outside the folder |
| Component library | The app draws its parts in functions of `V/panes.rs`, `V/overlay.rs` and others, and no part has its own file | One file per part under `S/components/`, plain functions, a gallery test that draws every part in every state, PNG from 008's renderer, one reference document |
| Names, folders, logic | `state` and `view` import each other, and measurement code lives in `S/state.rs` | `style`, `components`, `screens`, `state` and `keys` folders, one import direction, and a test that reads the sources and fails on an import against it |

Two facts shape the build more than any library:

- **The frame tests see glyphs and few colours.** A frame test compares cell symbols (`.skilled/crates/bots-tui/tests/panes/snapshot.rs:11`, `.skilled/crates/bots-tui/tests/panes/support.rs:323`). Few tests read a cell's colour: `.skilled/crates/bots-tui/tests/chat.rs:73`, `.skilled/crates/bots-tui/tests/render_keys.rs:615`, `741` and `750`, `.skilled/crates/bots-tui/tests/cli_client.rs:273` and the dim check of `.skilled/crates/bots-tui/tests/panes/inbox.rs:58`. So a restructure that moves every style needs a whole-cell golden (symbol, foreground, background, modifier) taken before the first move. Without it "no drawn byte changed" is not proved.
- **`state.rs` and `view` depend on each other.** `S/state.rs` names `crate::view` or `crate::theme` on 16 production lines (section 5), so a folder move alone leaves the knot in place.

---

## 2. Topic and question

The operator asked for the app to be easy to style as HTML and CSS are, for a proper library of visual components and for clear file names, folders and component and logic architecture. The six questions RQ1 to RQ6 are in `spec.md` section 3. Every question has an answer below.

---

## 3. Scope and method

Two lineages ran at concurrency 2 with five iterations each and the stop policy max-iterations: `vibe` (cli-mistral-vibe, `deepseek-flash`) and `pi` (cli-pi, `llmgateway/deepseek-v4.1-flash-1017`, max). Section 16 holds the counts. The merge gave 155 key findings and 48 ruled-out directions (`research/findings-registry.json`).

The synthesis read the production source of every file the inventory names, opened the crate citations it keeps and fetched the web pages it cites. Section 14 records what was dropped or corrected. A line number the lineages gave was replaced when the source said otherwise.

---

## 4. Component inventory

Every row was read in the source. "Roles used" names the slot of `theme.rs`, which today is a colour slot (`S/theme.rs:113`) plus a modifier picked at the drawing site.

| Component | Drawn at | Inputs | States | Style decisions and where they sit |
|-----------|----------|--------|--------|-------------------------------------|
| Shell bands | `V/mod.rs:81` bands, `V/mod.rs:214` draw, `V/mod.rs:234` draw_shell | area, state, options | normal, with a panel, too small | band rows `V/mod.rs:81`, floor 24x8 `V/mod.rs:34` and `37` |
| Too-small line | `V/mod.rs:222` | area | shown below the floor | no style, text `V/mod.rs:40` |
| ASCII pass | `V/mod.rs:343` | the drawn buffer | on or off | replaces glyphs after drawing by `S/theme.rs:295` |
| Header | `V/header.rs:121`, title `V/header.rs:64`, flag `V/header.rs:88`, listener flag `V/header.rs:102` | state | plain, stale, status failed, listener down | text `V/header.rs:124`, flag error or stale `V/header.rs:128`, right aligned `V/header.rs:136` |
| Header, narrow | `V/mod.rs:263` | state | as above | error only for "status failed" `V/mod.rs:281`. "listener down" draws stale here and error in `V/header.rs:128`, an inconsistency that is named and not fixed |
| Rule under the tabs | `V/mod.rs:237` | width | one | dim, glyph `S/theme.rs:190` |
| Tab bar | `V/tabs.rs:48` | active tab, width | active, idle, shortened `V/mod.rs:298` | brackets `V/tabs.rs:32`, reversed `V/tabs.rs:57`, and once more `V/mod.rs:321` |
| Pane frame (title, list, rule, detail) | `V/panes.rs:324`, geometry `V/panes.rs:283` | body, area | narrow, wide, with a detail band | wide at 120 `V/panes.rs:36`, detail 48 and 47 `V/panes.rs:39`, `42`, rule glyph `V/panes.rs:375` in dim `V/panes.rs:380` |
| Section heading | pane title `V/panes.rs:365`, activity group `V/panes.rs:655` | text, count | plain, stale `V/panes.rs:460`, filtered `V/panes.rs:472` | clipping `V/panes.rs:200` |
| Activity row (list row) | `V/panes.rs:741` | row, focus | idle, selected, focused | state colour `V/panes.rs:751`, reversed `V/panes.rs:755`, focus mark `V/panes.rs:758`, pads 17 and 12 `V/panes.rs:765` |
| Inbox row (list row) | `V/panes.rs:940` | item, focus | open, expired, selected, focused | dim and DIM `V/panes.rs:947`, reversed `V/panes.rs:950` and `958`, "!" gutter `V/panes.rs:961`, pads 17, 9, 9 `V/panes.rs:964` |
| Routine row (list row) | `V/panes.rs:1064` | routine, focus | idle, selected, paused, focused | reversed `V/panes.rs:1077`, focus mark `V/panes.rs:1079`, four lines `V/panes.rs:48` |
| Detail block | activity `V/panes.rs:781`, inbox `V/panes.rs:981`, routine `V/panes.rs:1096`, chat `V/panes.rs:1777` | the selected row | one per pane | label widths in three helpers: `V/panes.rs:269`, `V/panes.rs:1248` and `V/overlay.rs:54` |
| Status mark | `S/theme.rs:221` marker, `S/theme.rs:240` colour | run state, ascii | eight run states | glyphs `S/theme.rs:55`. The inbox "!" `V/panes.rs:961` is a literal outside the table |
| Chat title | `V/panes.rs:1290` | state, bot | picked, none, loading | ellipsis passed in |
| Chat picker rows | `V/panes.rs:1321`, `V/panes.rs:1339`, list `V/panes.rs:1387` | bot, conversation | marked, idle | reversed `V/panes.rs:1328`, `V/panes.rs:1351`, note `V/panes.rs:70` |
| Chat turn label | `V/panes.rs:1421` | message index | human, bot, unknown | human `V/panes.rs:1428`, bot mark and colour `V/panes.rs:1451`, unknown `V/panes.rs:1463` |
| Chat turn lines | `V/panes.rs:1476` | one `ChatLine` | body, earlier, newer, working, stale | working `V/panes.rs:1497`, ellipsis `V/panes.rs:1484`, newer marker `V/panes.rs:1538`, stale note `V/panes.rs:1529` |
| Chat hint | `V/panes.rs:1555` | state | shown or not | dim `V/panes.rs:1561` |
| Composer | `V/panes.rs:1571`, bare `V/panes.rs:1641`, block `V/panes.rs:1725`, rule `V/panes.rs:1688` | draft, caret, width | typing, idle, bare, several rows, unsent | accent typing and dim idle `V/panes.rs:1733`, arrows `V/panes.rs:1705` |
| Loading body | `V/panes.rs:428` | pane | one | ellipsis `V/panes.rs:430` |
| Error body | `V/panes.rs:441` | pane, error | with and without a message | note `V/panes.rs:109` |
| Empty state | activity `V/panes.rs:570`, inbox `V/panes.rs:885`, routines `V/panes.rs:1223`, filter miss `V/panes.rs:481` | title | one each | plain text |
| First run | `V/panes.rs:590` | state | one | title `V/panes.rs:106`, marks `V/panes.rs:592` |
| Banner | `V/banner.rs:74` | open count, key | shown or not | needs_you `V/banner.rs:79`, text `V/banner.rs:53` |
| Footer key lines | `V/footer.rs:186`, builder `V/footer.rs:76` | rows of the key table | one or two lines, shortened | text `V/footer.rs:187`, separator `V/footer.rs:27` |
| Status row (the toast of today) | `V/footer.rs:202`, text `V/footer.rs:112`, row `V/footer.rs:143` | status line | idle, notice, error | colour `V/footer.rs:164` |
| Approval and question panel | `V/overlay.rs:320`, layout `V/overlay.rs:174` | item, options, caret | asking, sending, refused, confirm grant, scrolled | base dim while sending `V/overlay.rs:328`, block and padding `V/overlay.rs:349`, error when refused `V/overlay.rs:385`, mark `V/overlay.rs:31`, which is not the focus mark of `S/theme.rs:185` |
| Command menu | `V/mod.rs:368` | filter, entries | filtered, empty, selected | block `V/mod.rs:386`, reversed `V/mod.rs:428`, cap 100 `V/mod.rs:122`, name pad 9 `V/mod.rs:423` |
| Command confirm line | `V/mod.rs:455` | verb, bot | fits, does not fit `V/mod.rs:179` | style passed in |
| Help panel | `V/mod.rs:468` | help lines, offset | scrolled, whole | block `V/mod.rs:479`, counts `V/mod.rs:485` |
| Cursor | `V/panes.rs:420`, `V/overlay.rs:406` | caret | composer, panel answer | terminal cursor, no style |

**Absent today:** sidebar, tile, toast as its own part, spinner animation, scrollbar and mouse. ratatui widgets used in the crate are `Paragraph`, `Block`, `Clear` and `Padding`. No type in the crate implements `Widget` (a search of `S` for `Widget for` finds none).

**Where style sits outside `theme.rs`.** Production lines under `view` that pick a style, modifier, border, padding or alignment, by the grep `Style::default()`, `.fg(`, `add_modifier`, `Block::bordered`, `Padding::`, `Alignment::`, `title_top` or `title_bottom`: panes 20, mod 17, overlay 6, header 3, tabs 2, footer 2, banner 1, 51 lines in all. `Modifier::REVERSED` sits on 10 production lines: panes 7, mod 2, tabs 1. The same ellipsis choice is written at `V/panes.rs:176`, `208`, `430`, `1484` and `1893`. Two label-tail helpers exist, `V/panes.rs:1275` and `V/overlay.rs:146`.

The lineages' totals (46 style sites, 60 drawing functions) do not match this grep and are dropped.

---

## 5. Module imports today

| From | To | Where |
|------|----|-------|
| state | view | `S/state.rs:18` (ListLayout), `1064` (open_count), `2156` (palette_confirm_shown), and `overlay::layout` at `3009`, `3025`, `3039`, `3058`, `3068`, `3079`, `3085`, `3089`, `3136`, `3230` |
| state | theme | `S/state.rs:2531`, `2933`, `2934`, `2938`, `3759` |
| view | state | `V/panes.rs:22`, and every other view file reads `State` |
| state and keys | each other | `S/state.rs:13`, `S/keys.rs:11` (the `Tab` type) |
| state and model | each other | `S/state.rs:14`, `S/model.rs:13` (`BotId`, `EpochMs`, `ItemId`) |
| data to cli, cli to model and state | one way | `S/data.rs:17`, `S/cli.rs:18`, `S/cli.rs:21` |
| theme to lib | one way | `S/theme.rs:14` (`Options`) |
| panes to header and banner, overlay to panes, footer to header | inside view | `V/panes.rs:29`, `V/overlay.rs:21`, `V/footer.rs:121` |

`S/README.md` already says that `state.rs` and `view/` import each other because the reducer needs the prompt's list layout (the paragraph above the README's section rule at line 50).

**Drawing logic inside `state.rs`** (the measured parts that the view repeats): `body_rows` `S/state.rs:858`, which takes 7 from the rows and so repeats the band rows of `V/mod.rs:81`, `chat_width` `S/state.rs:3532`, `chat_composer_framed` `3541`, `chat_window_rows` `3553`, `chat_draft_width` and the draft rows from `3566`, `wrap_draft` `3588`, `draft_caret` `3662`, `wrap` `3767`, `elapsed_label` `3800`, `chat_lines` `3810`, `chat_window` `3860`, `help_lines` `1567`, `help_visible` `1593`, `palette_visible` `1430`, `exit_hint_text` `1229` and `row_label` `2922`.

**Sections of the large files.** `S/state.rs`: types 21 to 737, core 738 to 3973, tests 3974 to 6400 (2427 lines). `S/keys.rs`: the tables `SHELL_ROWS` 18, `LIST_ROWS` 438, `OVERLAY_ROWS` 506 and `CHAT_ROWS` 730, types from 953, logic from 1218, tests from 1382. `S/cli.rs`: types from 37, `command()` 250, `parse_payload` 829. The whole crate has 18706 lines under `src` and 10873 under `tests`.

---

## 6. How others do it

| Project | Licence | Styling | Components and gallery | Folders | Evidence |
|---------|---------|---------|------------------------|---------|----------|
| openhuman-tui (context repo, ratatui) | GPL-3.0-only, pattern only | `Theme` enum plus a nine-slot palette | `--demo` draws the app without a backend | `theme.rs`, `render.rs` with `render/views.rs` | `src/theme.rs:5` and `14`, `src/render.rs:8`, `README.md:14` under `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui`, licence `specs/system-skilled-bots/context/openhuman-main/Cargo.toml:35` |
| Orca (context repo) | MIT | tokens, closed plugin token list with a fallback each | fixtures registry plus a script that shoots each fixture | `docs/STYLEGUIDE.md` and `docs/styleguide/` | `docs/STYLEGUIDE.md:3`, `docs/STYLEGUIDE.md:60`, `docs/reference/plugin-theme-tokens.md:5`, `src/renderer/src/component-fixtures/component-fixture-registry.ts:8`, `config/scripts/component-fixtures/fixtures-shot.mjs:2` |
| turnstone (context repo) | Apache-2.0 | one colours module that honours NO_COLOR | none | `turnstone/ui/` beside `turnstone/cli.py` | `turnstone/cli.py:1`, `turnstone/ui/colors.py` |
| OpenBot, OpenGhost, hermes-muse, rakazo, buzz, OpenMausBot, tinychannels | MIT, MIT, MIT, Apache-2.0, Apache-2.0, Apache-2.0, GPL-3.0 | no terminal interface found | none | not used | the LICENSE file of each copy. A search for ratatui, crossterm, curses, bubbletea, Ink, blessed, prompt_toolkit and textual found no terminal library in use |
| Claude Code | product docs | theme file: `name`, `base`, `overrides`, unknown tokens and invalid values ignored, folder watched | none public | not public | https://code.claude.com/docs/en/terminal-config.md |
| Textual | MIT | TCSS file with selectors, specificity and pseudo classes | widget catalogue, `--dev` live editing of CSS | `CSS_PATH` beside the app | https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/devtools.md |
| Bubbles and Lip Gloss | MIT | `Styles` struct with `DefaultStyles(isDark)` per component | one package per component | `list/`, `help/`, `key/` and others | https://raw.githubusercontent.com/charmbracelet/bubbles/master/list/style.go |
| Ink | MIT | flexbox props | React components | not checked | https://github.com/vadimdemedes/ink, licence read by the GitHub API |
| helix | MPL-2.0 | TOML theme, named scopes, palette section | components are files | `helix-term/src/ui/` one file per part (`menu.rs`, `picker.rs`, `popup.rs`, `statusline.rs`, `spinner.rs`) | https://api.github.com/repos/helix-editor/helix/contents/helix-term/src/ui, https://raw.githubusercontent.com/helix-editor/helix/master/runtime/themes/dark_plus.toml |
| gitui | MIT | a `Theme` struct with role methods (`text`, `block`, `title`, `tab`), patched from a RON file | `components/` with one file per part | `src/components`, `src/popups`, `src/tabs`, `src/ui`, `src/strings.rs` | https://raw.githubusercontent.com/gitui-org/gitui/master/src/ui/style.rs (methods from line 42, patch load 280 to 319), https://api.github.com/repos/gitui-org/gitui/contents/src |
| yazi | MIT | TOML theme, flavors, dark and light | many crates | crate per concern (`yazi-fm`, `yazi-core`, `yazi-config`) | https://raw.githubusercontent.com/sxyazi/yazi/main/yazi-config/preset/theme-dark.toml |
| bottom | MIT | built-in themes or component-level styles, dark and light detection, `custom` | none | `docs/content/configuration` | https://raw.githubusercontent.com/ClementTsang/bottom/main/docs/content/configuration/config-file/styling.md |
| atuin | MIT | a closed `Meaning` enum with fallbacks, theme file with a parent | none | `crates/atuin-client/src/theme.rs` | https://raw.githubusercontent.com/atuinsh/atuin/main/crates/atuin-client/src/theme.rs |
| zellij, television | MIT | KDL themes and TOML themes in a folder | none | `zellij-utils/assets/themes`, `themes/` | https://api.github.com/repos/zellij-org/zellij/contents/zellij-utils/assets/themes, https://api.github.com/repos/alexpasmantier/television/contents/themes |
| ratatui templates and docs | MIT | none | the `Component` trait holds state, events and drawing | `components/home.rs`, `components/fps.rs` | https://ratatui.rs/concepts/application-patterns/component-architecture/, https://raw.githubusercontent.com/ratatui/templates/main/component/README.md |

**What recurs.** Every project that is easy to style has a closed list of names (atuin's `Meaning`, gitui's methods, Orca's tokens, Claude Code's tokens) with a built-in value, and an override that names only the entries it changes. Textual is the only one with selectors, and it ships a layout engine to resolve them. Storybook-like galleries in this set are Orca's fixture registry with its shooter and openhuman's `--demo`. The ratatui template's component owns its state, which conflicts with this crate's one reducer.

---

## 7. What ratatui 0.30 gives without a dependency

- `Style::patch` merges one style over another (`R/ratatui-core-0.1.2/src/style.rs:471`). That is enough for "base role plus state role".
- `Modifier` flags for weight, dim, reverse and others (`R/ratatui-core-0.1.2/src/style.rs:105`).
- `Color::from_str` parses names, an index and `#RRGGBB` (`R/ratatui-core-0.1.2/src/style/color.rs:286`). Quirk: "lightgray" maps to `White`.
- `serde_json` and `serde` are dependencies already, so a JSON style file needs no new parser. `Color` and `Style` derive serde only behind the non-default `serde` feature of ratatui (`R/ratatui-core-0.1.2/src/style.rs:238`). Feature flags change a dependency's build, so a file is read through a plain struct of strings and `Color::from_str`.
- `TestBackend::assert_buffer` and `assert_buffer_lines` (`R/ratatui-core-0.1.2/src/backend/test.rs:155` and `199`), and `Buffer` cells that hold symbol, fg, bg and modifier, which the whole-cell golden needs.
- Border sets (`R/ratatui-core-0.1.2/src/symbols/border.rs:43`).

The crate today reads no colour tier. A search of `S` for `COLORTERM`, `Color::Rgb` and `Color::Indexed` finds none. `env_mono` reads `NO_COLOR` and `TERM=dumb` (`S/lib.rs` `env_mono`), and 009's design, approved separately, has roles with a value per tier (16, 256, truecolor, mono) and a tier rule. The style shape must hold one value per role and tier.

---

## 8. Ranked options: styling

| Rank | Option | Cost | Risk | Evidence |
|------|--------|------|------|----------|
| 1 | One Rust role sheet. `S/style/` holds the role list, a `Style` per role, state patches, glyphs, borders and spacing numbers, one table per palette and tier. Components name roles. A test fails on `Color::`, `Modifier::` or a glyph literal outside the folder | Medium. 51 drawing lines of `view` and the glyph and number literals move (section 4) | Low. A whole-cell golden proves the values | Role lists: gitui style.rs, atuin theme.rs, both in section 6. `Style::patch` in section 7 |
| 2 | Rank 1 plus a small JSON file with `base` and `overrides`, named by an explicit flag, read once at start. Values by `Color::from_str`, unknown names ignored, colours ignored under Mono | Small on top of rank 1 (j) | Medium. A user-facing format becomes a contract. Nobody asked for it in the request's own words beyond ease of styling, so it needs the operator's word (j) | Claude Code and gitui shapes, section 6 |
| 3 | Per-component style blocks in Rust (a `Styles` struct beside each component, as Bubbles has) instead of one sheet | Medium | High. The "one place" the operator asked for splits into many files. 005's palettes would have to reach each | Bubbles, section 6 |
| 4 | Per-user override under the state root | Medium | High. Owner-only rule D4 (`specs/system-skilled-bots/003-openbot-parity-build/goal.md:50`) and the state root is the unit of backup (`specs/system-skilled-bots/003-openbot-parity-build/spec.md:133`). No present user | section 6, no user |
| 5 | Live reload | Medium to large | High. Needs a watcher thread or polling in the draw loop. No dependency allowed, and a rebuild plus gallery gives the same view | Textual `--dev`, Claude Code's folder watch |
| 6 | A selector engine with specificity, as TCSS | Large | High. A layer with no user | Textual |

Rank 1 wins because it is the only option that answers "one place" and "no new dependency" with one owner. 005 fills its values: the shape is a palette per theme row (`system`, `dark`, `light`, `mono`, PD-5) and tier, and the role to value mapping is what 005 and 009 each edit. Mono first stays PD-18: the sheet returns a style without colour when Mono is forced. `--ascii` selects the glyph column of the same sheet. Both lineages agree that Rust roles come first. They split on the file: `pi` ranked the JSON file into rank 1, `vibe` ranked it second. The order here is the synthesis's judgment, and the operator can move rank 2 up in one step because rank 1 is its base.

### Distance from a stylesheet

| CSS idea | In this app |
|----------|-------------|
| Custom property | role in the sheet |
| Class on an element | a component names its role |
| State such as `:hover` or `:focus` | a state patch (`selected`, `focused`, `dim`, `error`) over the role |
| Media query | tier, ascii and mono columns |
| Box model | pad, gap and rule numbers in the same sheet |
| Cascade and selectors | not carried over |
| Reload without a build | not carried over |

---

## 9. Ranked options: component library and gallery

| Rank | Option | Cost | Risk | Evidence |
|------|--------|------|------|----------|
| 1 | `S/components/`, one file per part, plain `fn draw_x(frame, area, &Input, &Sheet)` or `fn x_lines(&Input, &Sheet) -> Vec<Line>`. A gallery test draws every part in every state from fixtures on `TestBackend`, one table entry per state, and a second test fails when a component file has no entry. A run that names an output folder writes `.ans` and `.txt` pairs for 008's `render.py`, and the PNG files are committed | Medium to large. About 33 parts (section 4) | Medium. PNG fonts differ by machine, so a PNG is a picture and the golden is the cell dump | helix `helix-term/src/ui`, Orca fixture registry, 008 `scratch/capture/render.py:677` |
| 2 | Same files, with a ratatui `Widget` impl per part | Medium | Medium. A struct and a trait impl per part where a function does. No present user of the trait | ratatui docs, section 6 |
| 3 | Component trait with own state and events | Large | High. Splits the one reducer and breaks the keys owner | ratatui template |
| 4 | Gallery as a screen in the app or a `--demo` flag | Medium | High. A product surface and a key with no user | openhuman-tui `README.md:14` |
| 5 | insta snapshots and VHS recordings | Small | High. New dependency and new tools | PD-3, section 6 |

Rank 1 wins because it changes nothing the operator can see in the app, needs no dependency and reuses the harness of 008. The reference document is one table per component: file, inputs, states, roles and its picture. The document sits beside the pictures in the skill folder.

PNG destination: the operator's rule puts app screenshots in the skill folder. 009's worktree has committed `assets/screenshots/terminal-screen` (its commit `a536dd0a499`), which supports it. 008's spec says its own harness writes no file under `.skilled/` (D2, `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:106`). That binds 008's harness, not a step of this child. Stage 2 words the step as this child's own.

---

## 10. Ranked options: names, folders and module graph

| Rank | Option | Cost | Risk | Evidence |
|------|--------|------|------|----------|
| 1 | Folders `style`, `components`, `screens`, `state`, `keys`, with one import direction and a test that reads every source file and compares its `use crate::` lines with an allow list. Break the cycles first (id types and `Tab` to a leaf, `ListLayout` and geometry to a module below both) and then move | Medium to large, in small steps | Medium. Public names move, so re-exports keep the tests compiling (`tests/render_keys.rs:14` imports many from `bots_tui::state`) | Section 5, gitui `src/components`, `src/tabs` and `src/popups` |
| 2 | Folders only, no import test | Small | High. Nothing stops the next back edge | Section 5 shows how the edges grew |
| 3 | Split only the four large files in place, keep `view` | Small | Medium. A newcomer still finds no component folder | the four sizes in section 5 |
| 4 | A workspace of several crates, so the compiler enforces direction | Large | High. New manifests and public surface. PD-3 and the launcher build path are in the way (j) | yazi crates, section 6 |

Rank 1 wins because the direction is checked by a test that needs no dependency and reads the sources, and because the move can be done one folder at a time. Direction, from the leaf up: `ids` and `style` (leaves), `model`, then `layout` (pure geometry and wrapping), then `state` (reducer), then `components` (drawing parts, reading a `State` view model or plain inputs), then `screens` (the bands, panes and panels) and then `app`. `keys` sits beside `state`, and `cli` and `data` stay below `app`. The exact allow list is stage 2's, after it resolves each edge of section 5.

### Rejected alternatives inside part 3

Feature folders (one folder per tab with its state, keys and drawing) would cut across the one reducer and the one key table (`S/keys.rs:18`), and 020.001 owns the key table.

---

## 11. Splitting the large files and test strategy

| File | Split (j) | Risk |
|------|-----------|------|
| `S/state.rs` | types, one file per reducer area (palette, help, overlay, chat, lists), tests beside each, and the measurement code of section 5 to `layout` | Fields are private to the module today, so a child module sees them but a sibling does not. `State` is one struct, so `impl State` blocks can live in child files without a visibility change. The 24 of 28 TX rows that name `state.rs` (`spec.md` section 6) need a re-anchor |
| `S/keys.rs` | one file per table (shell, list, overlay, chat), types and the resolver | Order of rows decides precedence and footer priority (`S/keys.rs:1289`), so a moved row must keep its place |
| `V/panes.rs` | pane files and the row components | The clip and pad helpers are shared (`V/panes.rs:172`, `V/panes.rs:242`) |
| `S/cli.rs` | argument building, command spawn, parsing | `parse_payload` (`S/cli.rs:829`) and `command()` (`S/cli.rs:250`) have tests that must move with them |

Tests that prove "no drawn byte, no key":

1. A whole-cell golden of every state the 008 inventory names, drawn on `TestBackend` with fixed time, at 80x24, 120x40 and 24x8, in colour, `--mono` and `--ascii`. Written before the first move. 008's `.ans` pictures carry colour, but their ages are relative to the run, so they compare as pictures and not as bytes (UNVERIFIED: whether a frozen clock is possible in that harness).
2. The frame fixtures (`tests/panes/snapshot.rs:11`) and the design sources they load (`.skilled/crates/bots-tui/design/README.md:28`), unchanged.
3. The label test (`tests/render_keys.rs:195`), and a key table dump compared before and after.
4. The pseudo-terminal tests (`tests/pty_smoke.rs:685`).
5. The import test and the literal test, both first run with the known breaches as a listed debt that only shrinks.
6. `cargo fmt`, `clippy` and `test` as `.github/workflows/bots-runtime.yml:167`, `170` and `173` run them. A full crate suite goes through `suite-lock.sh`.

A `#[test]` count of 414 (grep over `src` and `tests`) is the base for the delta.

---

## 12. Dependencies and boundaries

- 005 (TX-17) owns `--theme` and the four palettes. This child owns the sheet they fill.
- 004 and 005 plan new files `view/markdown.rs` and `view/highlight.rs` (PD-3 of `020-terminal-ux-build/spec.md:108`). Rank 1 of section 10 moves where they land, so the re-anchor table must name them.
- 009 owns the look. It edits role values and adds tiers.
- Nothing in any option lets a bot start, queue, schedule or answer another bot.
- The build order is AD-2 and waits for the operator.

---

## 13. Eliminated Alternatives

| Pattern | Source | Why rejected |
|---------|--------|--------------|
| CSS engine with selectors and specificity | Textual | A layer with no present user, and no dependency is allowed |
| Component trait with own state and events | ratatui template | Splits the one reducer and the key table |
| `Widget` impl for every part | ratatui | A struct and an impl where a function does |
| Live reload | Textual, Claude Code | Needs a watcher or polling, no user |
| Per-user style under the state root | this child's question 4 | Owner-only rule D4, and no user |
| TOML, RON, KDL style file | helix, gitui, zellij | Needs a parser dependency. JSON does not |
| ratatui `serde` feature | ratatui | Changes a dependency's features for a string parse that `from_str` does |
| Gallery flag or gallery screen | openhuman-tui | Product surface and a key with no user |
| insta and VHS | their projects | New dependency and tools |
| Workspace of crates | yazi | Large for one app |
| Feature folders per tab | common layout | Cuts across the reducer and the keys |
| Copied openhuman or tinychannels code | context repos | GPL-3.0, pattern only |

---

## Divergence Map

| Item | State |
|------|-------|
| Saturated directions | The component inventory and the import graph. Both lineages read the crate and the last iterations added little new |
| Pivots | None recorded. Stop policy was max-iterations, so no pivot or council ran |
| Pivot failures and overrides | None |
| Split between lineages | `pi` put a JSON style file in rank 1 of styling, `vibe` put it second. Resolved by judgment in section 8 |
| Remaining frontier | The whole-cell golden's fixed clock, the exact import allow list, the role list with today's values |

The two lineages did not converge by measure (the last new-information ratios were 0.8 and 0.9). The run stopped at its iteration cap. Convergence is not claimed.

---

## 14. Citations checked, corrected and dropped

| Measure | Count |
|---------|-------|
| Distinct file and line citations in the two lineage reports | pi 196, vibe 213 |
| Of these, the file exists and has the line | pi 194, vibe 211 |
| Did not resolve by path | pi 2 (`layout/flex.rs:26`, `layout/layout.rs:202`), vibe 2 (`inventory.md:20`, a relative name, and `src/lib.rs:517`) |
| Distinct URLs in the lineage reports | pi 17, vibe 11 |

A resolving path does not prove a claim. The kept claims about the crate were each read, and these were dropped or corrected:

- pi, "exactly one forbidden edge": false. Section 5 lists four cycles.
- vibe, two cycles: incomplete for the same reason.
- pi and vibe, "turnstone has no terminal part": false (`turnstone/cli.py:1`).
- Both, Claude Code themes UNKNOWN: false. The public page documents them.
- pi, openhuman licence at line 4: it is line 35 of the `Cargo.toml` in `specs/system-skilled-bots/context/openhuman-main`. pi's UNKNOWN licences of OpenGhost and hermes-muse are MIT.
- pi, "drawn parts carry no doc comments": false.
- pi, `S/cli.rs:829` as the spawn seam: it is `parse_payload`. `command()` is `S/cli.rs:250`.
- pi, key tables split by main, list, palette, overlay and exit: the tables are shell, list, overlay and chat.
- vibe, the newer marker chooses an ellipsis from `theme.ascii`: no such branch in `V/panes.rs:1538`.
- vibe, off-by-few lines: the pane rule glyph is `V/panes.rs:375`, loading `430`, chat caret rule `519`, arrows `1705` (line 1720 is `chat_rule`'s colour).
- "46 style sites" and "60 functions": dropped, they do not match the recount.

---

## 15. Open Questions

- Does the operator want rank 2 of styling (a style file) as a second step?
- Does the operator accept the build order AD-2?
- UNVERIFIED: can 008's harness freeze time, and what the golden costs in test seconds.
- UNVERIFIED: how `render.py` finds its fonts on another machine.
- UNVERIFIED: zellij, television and Ink beyond their licence and theme folder listing. They are named for the pattern only.
- Not opened: the licence of Claude Code's public documentation. Only its shape is described, nothing is copied.

---

## 16. Convergence Report

- Stop reason: maxIterationsReached
- Total iterations: 10 (vibe 5, pi 5)
- Questions answered: 6 / 6
- Remaining questions: none of RQ1 to RQ6, the open items are in section 15
- Last iterations, new-information ratio: vibe 1.0, 1.0, 1.0, 0.85, 0.9 with 16, 18, 16, 16, 16 findings. pi 0.95, 0.95, 0.95, 0.85, 0.8 with 17, 16, 14, 12, 14 findings
- Convergence threshold: 0.05, not reached
- Divergence summary: section Divergence Map

---

## 17. References

- `research/lineages/vibe/research.md`, `research/lineages/pi/research.md`, `research/findings-registry.json`, `research/resource-map.md`
- Web pages are named in sections 6 and 7 with their full address. Licences by the GitHub API: helix MPL-2.0, and MIT for the others named MIT there. No code was copied.
