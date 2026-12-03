---
title: "UI architecture research: styling, named components and layout for the bots-ui terminal app"
description: "Synthesis of five research iterations: the drawn component inventory, the current module imports, how other projects organise styling and galleries, what ratatui 0.30 gives without a dependency, ranked styling, component-library and layout options, a state.rs split plan, the test strategy and the rejected patterns."
---

## Component inventory

Every visual part the `bots-ui` crate draws today, with the function and file where it is drawn, its inputs, its states, and where each style decision sits. Parts the crate does not draw are listed as absent after the table.

| Component | Drawn at | Inputs | States | Style decisions and where they sit |
|---|---|---|---|---|
| Frame bands | view/mod.rs:81 bands, view/mod.rs:234 draw_shell | terminal Rect | normal, too small, no size | header 1 row, tabs 1, rule 1, body h-7, banner 1, status 1, footer 2 at view/mod.rs:84 to 110. MIN_COLS 24 and MIN_ROWS 8 at view/mod.rs:34 and 37. Too-small line at view/mod.rs:222. |
| Clear and ASCII pass | view/mod.rs:216, view/mod.rs:343 | frame buffer, theme.ascii | colour frame, ascii frame | Clear over the whole area at view/mod.rs:216. Non-ASCII cells replaced through theme::ascii_symbol at view/mod.rs:351 and theme.rs:295. |
| Header title | view/header.rs:121 draw, view/header.rs:64 title | status rows, updated_at or built_at, now | count 0, 1, n, age never, age unknown | text colour from theme.colors().text at view/header.rs:124. Separator glyph middle dot at view/header.rs:83. |
| Header flag | view/header.rs:127 to 139, view/mod.rs:277 to 291 | status.error, stale, listeners, width | none, status failed, stale label, listener down, title dropped | error colour for failed or listener down, stale colour otherwise at view/header.rs:128 and view/mod.rs:281. Right aligned at view/header.rs:136. Title dropped whole when title plus flag exceeds width at view/mod.rs:263. |
| Tab bar | view/tabs.rs:48 draw, view/tabs.rs:28 segments | active_tab | Activity, Inbox, Routines, Chat, shortened from left | brackets on the active label at view/tabs.rs:32. REVERSED on the active segment at view/tabs.rs:57. text colour at view/tabs.rs:49. Left shortening loop at view/mod.rs:298 to 327. |
| Horizontal rule | view/mod.rs:238 | width, theme | unicode, ascii | glyph from theme.rule() at theme.rs:190. dim colour at view/mod.rs:240. |
| Pane title line | view/panes.rs:682, view/panes.rs:892, view/panes.rs:933, view/panes.rs:1216 | pane name, counts, tab filter, stale age | loading, rows, empty, stale, filter miss | clipped to list width through panes::clip at view/panes.rs:172. stale title built at view/panes.rs:460. filter suffix at view/panes.rs:472. |
| Activity group heading | view/panes.rs:655 | group.title | rows present | one span, clip_spans at view/panes.rs:655, no colour of its own. |
| Activity row | view/panes.rs:741 activity_row_line | ActivityRow, selection, theme | 8 run states, selected or not, narrow or wide | state colour from theme::state_color at view/panes.rs:751 and theme.rs:240. REVERSED on mark and text when selected at view/panes.rs:755 and 756. focus mark from theme.focus_mark at view/panes.rs:759. bot column 17, state column 12 at view/panes.rs:765 and 766. clip_spans at view/panes.rs:769. |
| Inbox row | view/panes.rs:940 inbox_row_line | InboxItem, answered marks, selection | open, expired, answered, selected | needs_you colour on the gutter at view/panes.rs:953. dim plus DIM on a non-open row at view/panes.rs:947. REVERSED when selected at view/panes.rs:950 and 958. bot 17, state 9, time 9 at view/panes.rs:964 to 966. |
| Routine block | view/panes.rs:1064 routine_line | Routine, selection, width | selected or not, 4 display lines | REVERSED on the first line when selected at view/panes.rs:1077. focus mark at view/panes.rs:1079. four-line rhythm at view/panes.rs:48 ROUTINE_LINES. |
| Chat human label | view/panes.rs:1421 chat_label | message, chat_unanswered | answered, no reply yet | text style, no reply yet suffix at view/panes.rs:1435. |
| Chat bot label | view/panes.rs:1439 to 1462 | message text prefix, theme | needs you, failed, done | marker glyph at view/panes.rs:1451. state colour from theme::state_color at view/panes.rs:1452. |
| Chat unknown label | view/panes.rs:1463 | Role::Unknown | one | question mark prefix, clip at view/panes.rs:1463. |
| Chat working line | view/panes.rs:1497 | chosen bot, sending elapsed | sending | working marker plus state colour at view/panes.rs:1513 and 1514. |
| Chat earlier marker | view/panes.rs:1486 | hidden count | one | up arrow glyph and PgUp at view/panes.rs:1488. |
| Chat newer marker | view/panes.rs:1538 newer_marker | hidden count, width | full, short, minimal | three forms chosen by width at view/panes.rs:1539 to 1550. |
| Chat stale note | view/panes.rs:1529 | none | stale read | fixed sentence at view/panes.rs:73. |
| Framed composer | view/panes.rs:1725 chat_composer_block | draft, ChatMode, width, draft rows | typing, idle, rows hidden above and below | accent while typing, dim otherwise at view/panes.rs:1733. titled top rule and bottom rule at view/panes.rs:1754 and 1765. hidden counts in the rule tail at view/panes.rs:1688. |
| Bare composer | view/panes.rs:1641 chat_bare_composer | draft, caret, width | typing, idle, wrapped draft | bot prefix at view/panes.rs:1584. plus-n hidden field in the last four columns at view/panes.rs:1671 to 1682. |
| Composer hint | view/panes.rs:1555 chat_hint | empty draft, sending | shown, hidden | dim colour at view/panes.rs:1561. |
| Terminal caret | view/panes.rs:414, view/overlay.rs:405 | typing mode, no panel | shown, hidden | cursor set through frame.set_cursor_position, no colour of its own. |
| Detail block | view/panes.rs:781, view/panes.rs:981, view/panes.rs:1096, view/panes.rs:1777 | selected row per tab | selection present, absent | Detail heading, blank line, field lines at view/panes.rs:794. key column 9 at view/panes.rs:270. width 47 at view/panes.rs:42. |
| Detail grant line | view/panes.rs:1004 | item.grants | present, absent | grant field with kind and rung at view/panes.rs:1006. |
| Detail hint line | view/panes.rs:1010 | item open | open, no longer open | Enter hint text at view/panes.rs:1012 and 1014. |
| Picker bot row | view/panes.rs:1321 chat_picker_row | bots, highlighted | marked, unmarked | focus mark plus REVERSED at view/panes.rs:1327 and 1328. |
| Picker conversation row | view/panes.rs:1339 | conversation, highlighted | marked, unmarked | focus mark plus REVERSED, deeper indent at view/panes.rs:1350 and 1357. |
| Picker note | view/panes.rs:1413 | list height | shown when 3 or more rows | fixed sentence at view/panes.rs:70. |
| Banner | view/banner.rs:74 draw | inbox rows, answered marks, panel open | count 0, 1, n, palette or overlay open | needs_you colour at view/banner.rs:79. key label read from the key table at view/banner.rs:37. |
| Status row | view/footer.rs:202 draw_status | last_error, exit hint, activity | empty, working count, failure, notice, exit hint, rerun fits | error colour for a failure, text otherwise at view/footer.rs:164 to 172. first stderr line only at view/footer.rs:114. rerun only when the whole line fits at view/footer.rs:152. |
| Footer key line | view/footer.rs:186 draw | key table, context stack, width | line one, line two, narrowing widths | labels joined by SEPARATOR at view/footer.rs:27. priority 1 to 4 at view/footer.rs:79. labels dropped whole at view/footer.rs:86. |
| Command palette panel | view/mod.rs:368 draw_palette | palette entries, filter, selected, confirm | empty, matches, armed row, confirm panel or compact | bordered Block, horizontal padding 1, width cap 100 at view/mod.rs:386 and 123. title Commands and right-aligned position at view/mod.rs:387 and 388. armed row focus mark plus REVERSED at view/mod.rs:424 and 428. command name column 9 at view/mod.rs:423. |
| Palette confirm line | view/mod.rs:455 draw_confirm_line | confirm text, fit result | panel, compact, hidden | Clear over the confirm view at view/mod.rs:457. fit decided at view/mod.rs:179 to 198. |
| Help panel | view/mod.rs:468 draw_help | help lines, scroll, visible | more above, more below | bordered Block with padding 1 and width cap 100 at view/mod.rs:479 and 122. up and down counts on the border at view/mod.rs:485 and 488. |
| Overlay panel | view/overlay.rs:320 draw | item, phase, options, rerun | Idle, Typing, Sending, Refused, Gone, decision or choice | bordered Block 100 by 17 at view/overlay.rs:59 to 61. title Approval or Question at view/overlay.rs:344. padding 1 at view/overlay.rs:351. sending dims the base at view/overlay.rs:328. refusal status in error colour at view/overlay.rs:385. |
| Overlay option row | view/overlay.rs:227 to 238 | options, cursor | selected, unselected, wrapped | numbered rows with two-space indent at view/overlay.rs:232. cursor mark at view/overlay.rs:31 and 293. |
| Overlay answer line | view/overlay.rs:107 answer_value | buffer, caret, width | fits, long with caret at end, long with caret inside | label width 9 at view/overlay.rs:28. head and tail trimming at view/overlay.rs:131 and 146. |
| Overlay grant confirm line | view/overlay.rs:85 grant_confirm_text | item.grant, overlay phase | shown, hidden | confirm field text and waiting status at view/overlay.rs:93 and 381. |

Absent parts, stated as absent: no sidebar or tree, no ratatui Table, List, Scrollbar, Gauge, Sparkline, Chart, BarChart or Calendar widget, no toast or transient notification, no modal with focusable buttons or form fields, no checkbox or radio, no animated spinner (the working marker is a static glyph), no hyperlink rendering, no image protocol, no stateful ratatui widget and no mouse state. Evidence: only Paragraph, Block, Clear, Padding, Line, Span, Style, Modifier, Color and Rect are imported in the drawing modules, at view/mod.rs:18 to 22, view/overlay.rs:11 to 15 and view/panes.rs:12 to 16, and the widget catalogue sitting unused is at ratatui-widgets-0.3.2/src.

## Module imports today

The import graph is small and has exactly one forbidden edge.

- `state.rs` imports `keys` and `model`, and imports `view::overlay::ListLayout` at src/state.rs:18 because the reducer uses the prompt layout to tell whether a picked row is in full view and to page the list.
- `keys.rs` imports `state::Tab` at src/keys.rs:11, so `state` and `keys` import each other through one type.
- `view/panes.rs` imports `state` types and `view::{banner, header, window_start}` at view/panes.rs:22 to 29.
- `view/overlay.rs` imports `state::wrap, Overlay, Phase, State` and `view::{header, panes}` at view/overlay.rs:19 to 21.
- `view/footer.rs` imports `keys::{FooterLine, Row}` and `state` at view/footer.rs:17 to 20; `view/banner.rs` imports `keys` and `state` at view/banner.rs:16 to 19; `view/mod.rs`, `view/tabs.rs` and `theme.rs` import `state`, `Theme` and `Options`.
- `app.rs` imports `cli`, `data`, `event`, `state` and `Options`, and calls `view::draw` by path; `cli.rs` and `data.rs` import each other in one direction only through `cli::Program`.
- The drawing modules import `theme::Theme` and nothing from `app`, `cli`, `data` or `event`.

The crate's own README states the same shape: `state.rs` is the shared base, and "`state.rs` and `view/` import each other" because of the prompt layout at src/README.md:47. That single edge is the whole one-direction problem.

## How others do it

| Project | Licence | Styling | Components and gallery | Folders | Evidence |
|---|---|---|---|---|---|
| openhuman-tui | GPL-3.0-only | Four-variant Theme enum plus nine-field Palette, System on Color::Reset and Mono all reset | No gallery module, but a --demo flag runs the production renderer over labelled sample events | src flat with a render.rs that declares mod overlay and mod views, plus per-area tests beside each module | specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:4, src/render.rs:8, README.md:9 |
| Orca | MIT | Role guide over a canonical token file, CSS variables in main.css, new token added to root and dark then exposed in theme inline | component-fixtures folder with fixture tsx files, import.meta.glob registry, fixture explorer and fixtures:shot with theme and scale options | src/renderer with components/ui primitives, component-fixtures and a generated plugin theme token reference | specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:1, src/renderer/src/component-fixtures/component-fixture-registry.ts:1, config/scripts/component-fixtures/fixtures-shot.mjs:1 |
| Textual | MIT | TCSS stylesheet language, CSS_PATH, widget DOM, type and class and id selectors, several stylesheets combined, documented specificity | Widget set plus a dev console, no fixture gallery in the fetched pages | Docs split guide, widgets, reference; app code separate from tcss files | https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md |
| Bubble Tea and Bubbles | MIT | Styling lives in Lip Gloss, Bubbles holds behaviour | Named component library: Spinner, Text Input, Text Area, Table, Progress, Paginator, each with an example program | One Go package per component with its own tests and example | https://raw.githubusercontent.com/charmbracelet/bubbles/master/README.md |
| Lip Gloss | MIT | Chained code builder, no stylesheet and no per-user file | No component set of its own, style objects applied to strings | Package with examples rather than folders per style | https://raw.githubusercontent.com/charmbracelet/lipgloss/master/README.md |
| Ink | MIT | CSS-like properties on React components, Yoga flexbox layout | Components Text and Box plus hooks, no gallery | One package, examples folder | https://raw.githubusercontent.com/vadimdemedes/ink/master/readme.md |
| Helix | MPL-2.0 | theme name in config.toml, optional dark and light selection plus fallback, TOML theme files with fg bg underline and modifiers and a palette section | No component library; themes are whole-editor token sets | runtime/themes holding one TOML per theme plus a submitted-themes README | https://raw.githubusercontent.com/helix-editor/helix/master/book/src/themes.md |
| gitui | MIT | Override-only theme.ron holding just the keys that differ, selected with -t, colours are ratatui Color values | No gallery; all theme keys listed in style.rs impl Default for Theme | One rust file per area, a style.rs holding the default theme | https://raw.githubusercontent.com/gitui-org/gitui/master/THEMES.md |
| lazygit | MIT | gui.theme with per-element lists such as activeBorderColor and selectedLineBgColor, colorScheme auto asks the terminal | No gallery | docs/Config.md as the single config reference | https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/Config.md |
| Claude Code | UNKNOWN | Theme picker through slash theme or config, auto detects a light or dark terminal, custom theme path | No component gallery in public material | Not public | https://code.claude.com/docs/en/terminal-config |
| bottom | MIT | Built-in and custom colour themes through --theme and the config file | No gallery | Docs site split by configuration area | https://raw.githubusercontent.com/ClementTsang/bottom/main/README.md |
| yazi | MIT | Theme system plus a package manager that installs plugins and themes | No gallery | Plugin and theme packages | https://raw.githubusercontent.com/sxyazi/yazi/main/README.md |
| zellij | MIT | Configuration documented separately from the README | No gallery | README links a configuration page | https://raw.githubusercontent.com/zellij-org/zellij/main/README.md |
| ratatui templates | MIT | No styling layer, examples only | A Component template beside Hello World, Simple and Event Driven, installed with cargo generate | One folder per template | https://raw.githubusercontent.com/ratatui/templates/main/README.md |
| insta | Apache-2.0 | Not a styling tool, a snapshot testing library with inline snapshots and a review command | Not a gallery | One crate | https://raw.githubusercontent.com/mitsuhiko/insta/master/README.md |
| VHS | MIT | Not a styling tool, a scripted terminal recorder that produces GIF and PNG from a tape file | Doubles as a capture gallery mechanism | One Go module with examples | https://raw.githubusercontent.com/charmbracelet/vhs/main/README.md |
| tui-scrollview | MIT | Not styling, a scrollable view crate now archived into tui-widgets | Not a gallery | Archived repository | https://raw.githubusercontent.com/joshka/tui-scrollview/main/README.md |
| atuin | UNKNOWN | Theme mechanism not evidenced by the fetched README | No gallery evidence | Not evidenced | https://raw.githubusercontent.com/atuinsh/atuin/main/README.md |
| television | UNKNOWN | Per-channel TOML config shown, theme mechanism not evidenced | No gallery evidence | One file per cable channel | https://raw.githubusercontent.com/alexpasmantier/television/main/README.md |
| OpenBot-main | MIT | No terminal part, web and agent packages only | No | Not applicable | specs/system-skilled-bots/context/OpenBot-main/package.json:1 |
| OpenGhost-main | UNKNOWN | No terminal part, JS UI components such as approval-card.js | No | Not applicable | specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:1 |
| turnstone-main | Apache-2.0 | No terminal part, Python server plus web assets | No | Not applicable | specs/system-skilled-bots/context/turnstone-main/pyproject.toml:1 |
| hermes-muse-main | UNKNOWN | No terminal part, dashboard and desktop | No | Not applicable | specs/system-skilled-bots/context/hermes-muse-main/README.md:1 |
| rakazo-main | Apache-2.0 | No terminal part, apps | No | Not applicable | specs/system-skilled-bots/context/rakazo-main/package.json:1 |
| buzz-main | Apache-2.0 | No terminal part, Rust services | No | Not applicable | specs/system-skilled-bots/context/buzz-main/Cargo.toml:1 |
| OpenMausBot-main | Apache-2.0 | No terminal part, apps and HTML previews | No | Not applicable | specs/system-skilled-bots/context/OpenMausBot-main/package.json:1 |
| tinychannels-main | GPL-3.0-only | No terminal part, Rust crates | No | Not applicable | specs/system-skilled-bots/context/tinychannels-main/Cargo.toml:1 |

Three patterns repeat across the projects that do have a terminal: the styling value lives outside the drawing code as named keys (helix TOML, gitui RON, lazygit YAML, Textual TCSS), the built-in default stays complete so a user file is override-only (gitui and lazygit), and a gallery is a fixture set plus a runner, never a second renderer (Orca fixtures and screenshots, openhuman --demo, ratatui Component template). The Claude Code public material shows the theme picker and auto light or dark detection but no file format, so its per-user file is UNKNOWN.

## What ratatui 0.30 gives without a dependency

- `Style` is a five-field value with `patch`, which merges colours by or-ing them and modifiers by an explicit add and subtract pair, at ratatui-core-0.1.2/src/style.rs:239 and 471. Layering base, component and user styles is a supported operation, not a new abstraction.
- `Stylize` is the chained shorthand and is implemented for anything that becomes a `Style`, at ratatui-core-0.1.2/src/style/stylize.rs:233.
- `Color` implements `FromStr` and accepts 16 named colours plus reset, a bare u8 index and hash RRGGBB hex, at ratatui-core-0.1.2/src/style/color.rs:286. A text style file needs no colour parser of its own.
- `Modifier` has exactly nine flags: bold, dim, italic, underlined, slow blink, rapid blink, reversed, hidden, crossed out, at ratatui-core-0.1.2/src/style.rs:105.
- `Block` carries title, title_top, title_bottom, title_style, borders and padding at ratatui-widgets-0.3.2/src/block.rs:366, and named border sets PLAIN, ROUNDED and THICK exist at ratatui-core-0.1.2/src/symbols/border.rs:43.
- The unused widget catalogue is already compiled in: List, Table, Tabs, Gauge, Sparkline, Scrollbar with ScrollbarState, Chart, BarChart, Calendar, Canvas, Clear, Fill, Logo and Mascot, at ratatui-widgets-0.3.2/src and ratatui-widgets-0.3.2/src/scrollbar.rs:83.
- `Widget` is the one drawing contract, a type drawn on a Buffer in a Rect, with `StatefulWidget` for state between draws, at ratatui-core-0.1.2/src/widgets/widget.rs:6. The current `Body` plus `paint` composition is a legal alternative and can stay.
- `TestBackend` asserts whole buffers through assert_buffer and assert_buffer_lines and supports resize, at ratatui-core-0.1.2/src/backend/test.rs:32, 155 and 199, and `Buffer` exposes cell, cell_mut, set_string, content and diff at ratatui-core-0.1.2/src/buffer/buffer.rs:179, 324 and 471. A component test can assert a cell's symbol and its style.
- Layout is already typed through Constraint, Layout, Flex, Rect and Margin at ratatui-core-0.1.2/src/layout/constraint.rs:72, layout/layout.rs:202 and layout/flex.rs:26.
- Of the crate's six dependencies only serde and serde_json parse a file format, at .skilled/crates/bots-tui/Cargo.toml:14. JSON is the only style-file format available without a new crate; a hand-parsed key and value file is the second option and matches the crate's hand-parsed argv at src/lib.rs:124.
- `ratatui`'s own serde feature is off in this crate and enabling it is a feature line change, not a new crate, because serde is already a direct dependency, at ratatui-core-0.1.2/Cargo.toml:70 and .skilled/crates/bots-tui/Cargo.toml:15.
- Environment handling is one rule: `env_mono` is true when NO_COLOR is set non-empty or TERM is dumb, and `--mono` and `--ascii` are argv flags, at src/lib.rs:101 and 91. No 16, 256 or truecolor capability detection exists and `Color::Rgb` is never constructed, so a tier system has no user today.

## Styling options

| Rank | Option | Cost | Risk | Evidence |
|---|---|---|---|---|
| 1 | Rust per-component style blocks that reference palette roles, plus one optional JSON style file at a path named by an explicit flag, read once at startup, patched over the blocks with Style::patch, closed against unknown keys, ignored while Mono is forced | M | Low to medium: one new file the app reads is a contract change, a malformed file needs a stated fallback, and absolute colours must be refused while Mono is forced | Style::patch at ratatui-core-0.1.2/src/style.rs:471; JSON only dependency at .skilled/crates/bots-tui/Cargo.toml:14; closed token vocabulary pattern at specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:5 |
| 2 | Rust per-component style blocks alone, palette roles only | S | Low: compile-time checked, but restyling still means editing Rust | palette roles at .skilled/crates/bots-tui/src/theme.rs:113; scattered literals listed in iteration 1 finding 15 |
| 3 | A small JSON style file alone, tokens still inline in the view | M | Medium: the file becomes the only source, so every drawn part must be expressible and every default must be duplicated | serde_json at .skilled/crates/bots-tui/Cargo.toml:14; Color::from_str at ratatui-core-0.1.2/src/style/color.rs:286 |
| 4 | A per-user override file at a fixed home path, with no app-named flag | M to L | Medium to high: outside the repository, needs a home seam for tests, two sources make a colour hard to explain | gitui override-only theme.ron; lazygit gui.theme; helix themes directory |
| 5 | Per-component style blocks duplicated per palette | M | High: drift between four copies of every component style | PD-5 four palettes at specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:110 |
| 6 | Live reload through a watcher thread or a notify-style dependency | L | High: half-written file read mid-save, a new watcher with its own tests, and no dependency available | event loop only at .skilled/crates/bots-tui/src/event.rs:95; no watcher in Cargo.toml |

Rank 1 wins because it is the only option that gives the operator the CSS-like ease (a file they can edit without touching Rust) while keeping every guarantee the build already fixes: the file can only re-point a component at a palette role or add a modifier, so child 020.005's `--theme` and the four PD-5 palettes stay the only colour source; it is read after the palette is chosen, so PD-18's Mono-first order is untouched; it costs one flag and one file, adds no dependency because serde_json and `Color::from_str` already exist, and its failure modes are all at startup where a clear message can be printed. Rank 2 is the fallback if the plan does not want a file at all, and rank 3 is the tempting shortcut that would duplicate every default.

## Component library options

| Rank | Option | Cost | Risk | Evidence |
|---|---|---|---|---|
| 1 | One components module with a named element per drawn part, each a pure function from state data, theme and width to Body or Lines, plus a gallery mode or example that draws every element in every state from the existing fixture payloads, reuse of child 008 captures for PNG, and one short component reference document | M | Low: the drawing code moves without changing bytes if the shared clip, pad and field helpers move with it, and every state comes from enums that exist today | Body, Geometry and Composer at .skilled/crates/bots-tui/src/view/panes.rs:127, 137 and 151; fixtures at .skilled/crates/bots-tui/tests/fixtures/payloads/README.md:1; 008 harness at specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:99 |
| 2 | Components as Widget implementations | M to L | Medium: a second drawing style beside Body, and StatefulWidget needed for composer and list windows | Widget contract at ratatui-core-0.1.2/src/widgets/widget.rs:6 |
| 3 | A gallery binary with no components module | S to M | Medium: pictures without names, so the reference document has nothing stable to point at | 008 capture harness; Orca fixture registry as the named alternative |
| 4 | Buffer golden tests only, no gallery and no reference | S | Low but incomplete: proves bytes, gives the operator no gallery | TestBackend at ratatui-core-0.1.2/src/backend/test.rs:155 |

Rank 1 wins because most of the gallery already exists as child 008's 87 state slugs, its four sizes and its settle rule, so the new work is naming the elements and reusing the fixtures. It also gives the component reference document a stable subject: one row per named element with its states, which is the only way the document can stay true as the crate changes. Rank 2 is a later step if a component ever needs to scroll itself, not a first step.

**Open contradiction on the PNG destination.** The research topic asks for captures in `.skilled/skills/system-skilled-bots/assets/screenshots/components/`, while child 008 decision D2 says the harness writes no file under `.skilled/` because it is spec-folder tooling under `$H`, and its out-of-scope list repeats that. Both statements cannot hold for one harness. The plan has to resolve it by naming a skill-owned asset step with its own owner, or by amending 008 D2, at specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:103.

## Layout options

| Rank | Option | Cost | Risk | Evidence |
|---|---|---|---|---|
| 1 | src/screens one module per tab, src/components for the named elements, src/style for the style table, src/state split by reducer domain, root modules kept, plus a source-reading architecture test that asserts a per-folder allow-list of use crate targets | M to L | Medium: the one forced move is the list layout out of view/overlay.rs so state stops importing view, and the keys.rs table order must not change | forbidden edge at .skilled/crates/bots-tui/src/state.rs:18; allowed direction stated at .skilled/crates/bots-tui/src/README.md:47; test targets at .skilled/crates/bots-tui/tests |
| 2 | The same split kept inside view: view/screens, view/components, view/style | M | Medium: cheaper, but state still imports a view path unless the layout value moves anyway | same forbidden edge; view README at .skilled/crates/bots-tui/src/view/README.md:1 |
| 3 | Keep the flat tree and add only the guard test | S | Low now, high later: the four large files keep growing and the guard fails on an existing edge | file sizes in iteration 1 |
| 4 | Split the crate into workspace crates such as bots-tui-core and bots-tui-view | L | High: a manifest and build change for a rule a test can enforce for free | Cargo.toml at .skilled/crates/bots-tui/Cargo.toml:1 |

Rank 1 wins because it is the smallest tree that makes "one direction of dependency between state, logic and drawing" a fact rather than a convention: state imports no UI, style imports only theme, components import style and state data types, screens import components and state, and app and view import screens. It also puts the new style table and the named components where a reader expects them, next to the screens that use them, and the one code move it forces, the prompt layout, is the same move that removes the only forbidden edge. Rank 2 avoids moving files but leaves the cycle in place.

## Splitting state.rs

`src/state.rs` is 6400 lines and holds six things at once: the `State` type, the `Msg` and `Effect` types, the reducer, the prompt and list window maths, the wrap and printable helpers, and the key facts (`cond`, `context_stack`). The split that follows the existing seams:

- `state/mod.rs`: `State`, `Msg`, `Effect`, `Size`, `Tab`, `Source`, `StatusLine` and the public re-exports. No drawing and no ratatui types.
- `state/reduce/status.rs`, `activity.rs`, `inbox.rs`, `routines.rs`, `chat.rs`, `palette.rs`, `overlay.rs`, `help.rs`: one file per `Msg` family, each a `pub(super) fn` taking the state and the message and returning the effects.
- `state/prompt.rs`: the prompt and list layout maths (`layout`, `list_rows`, `row_label`, `wrap`, `palette_listed`) that `view/overlay.rs` currently supplies through `ListLayout`, so `state` owns the small layout value and `view` reads it rather than the other way round.
- `state/keys_facts.rs`: `cond`, `context_stack`, `exit_hint_text` and the label priority helpers that read the key table.

Risks: the reducer functions call each other across families (a status landing changes what the inbox and chat tabs draw), so the first move must keep the same call order and only relocate; `wrap` and `palette_listed` are used by `view/overlay.rs` and `view/mod.rs`, so their visibility has to become `pub(crate)` before the move; and the prompt layout move changes which module owns the paging rule, so the palette paging tests must move with it. `keys.rs` (2264) splits by context into `keys/table_main.rs`, `list.rs`, `palette.rs`, `overlay.rs` and `exit.rs`, with `keys/mod.rs` keeping `rows()` and its order, because footer labels and the `every_bound_label_is_drawn` test depend on that order. `view/panes.rs` (2051) splits into `screens/activity.rs`, `screens/inbox.rs`, `screens/routines.rs`, `screens/chat.rs` and `components/text.rs` for the shared clip, pad and field helpers. `cli.rs` (1497) splits into `cli/read.rs`, `cli/answer.rs`, `cli/chat.rs` and `cli/parse.rs` over the one `Program` spawn seam at src/cli.rs:829.

## Test strategy

The proof that a restructure changed no drawn byte and no key has four layers, three of which already exist:

1. Design-frame tests: `tests/common/frames.rs:14` loads a frame by heading and size from `design/mockups.md` and pads it to width, so a test compares drawn rows against the design text. Run unchanged before and after every move.
2. Buffer tests: per component, draw with `TestBackend` and assert the cell symbols and styles for each state, using the same payload fixtures the crate already carries. This is the layer that proves a component's style block did not drift.
3. Key tests: `tests/render_keys.rs:195` `every_bound_label_is_drawn` plus a snapshot of `keys::rows()` order before and after, so no key moves and no footer label disappears.
4. Terminal tests: `tests/pty_smoke.rs:685` answers one item in a pseudo-terminal and covers hangup and SIGTERM, so the key and answer behaviour is unchanged end to end.

For the gallery, the same three-layer idea applies: per-element buffer tests as the assertion, whole-screen design frames as the second assertion, and the child 008 captured `.ans` and `.txt` frames as the pixel record. A PNG is never the assertion. The new architecture test reads the crate's own sources and fails on a forbidden import, which is the one guard the current suite lacks.

## Rejected

| Pattern | Source | Why rejected |
|---|---|---|
| A CSS selector engine with specificity and a cascade | https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md | TCSS selects into a widget DOM with classes and ids; this crate has no widget tree to select into, so the nearest honest equivalent is a component id keyed style table |
| Absolute RGB colours in the style file as the first version | specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:123 | PD-18 forces Mono first under NO_COLOR, TERM=dumb or a non-tty, and absolute colours would break that rule; no colour-tier detection exists today |
| Live reload through a watcher | .skilled/crates/bots-tui/src/event.rs:95 | No watcher dependency exists, a restart already re-reads argv, and a half-written file read mid-save is a new failure mode |
| A storybook-style web gallery | specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-explorer.tsx:1 | It needs a browser, a server and a templating layer; the terminal equivalent is a binary drawing into a terminal or a buffer |
| insta as the snapshot library | https://raw.githubusercontent.com/mitsuhiko/insta/master/README.md | It is a new dev-dependency, and the crate already has design-frame goldens and a fixture loader that do the same job |
| A workspace split into bots-tui-core and bots-tui-view | .skilled/crates/bots-tui/Cargo.toml:1 | It changes the manifest and the build for a layering rule a source-reading test enforces for free |
| A component reference generated from code | .skilled/crates/bots-tui/src/view/panes.rs:168 | The drawn parts carry no doc comments today, so generation would invent structure before the components exist |
| A per-user override file with no app-owned default | https://raw.githubusercontent.com/gitui-org/gitui/master/THEMES.md | gitui and lazygit both keep a complete built-in default and treat the user file as override-only; a user file alone cannot be tested without a home seam and hides the defaults |
| Palette selection inside the style file | specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:120 | TX-17 D9 already owns --theme and the four palettes, so a second colour source would collide with it |
| A public component API for third parties | specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/research/fanout-research-topic.txt:1 | The hard limit bars any option, trait or layer without a user that exists today, and no consumer outside this binary exists |
| Copying openhuman-tui code into the crate | specs/system-skilled-bots/context/openhuman-main/Cargo.toml:4 | The crate is GPL-3.0-only and this crate is MIT, so no code may be copied; only the four-palette idea is cited as prior art |
| Copying Orca branding or tokens | specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/research/fanout-research-topic.txt:1 | The hard limit bars Anthropic and Orca branding, so Orca is cited for mechanism only and no token name or visual identity is reused |
