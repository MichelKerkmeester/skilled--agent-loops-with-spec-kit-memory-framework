# Research: Phase 10: ui-architecture

Deep-research synthesis for the `bots-ui` terminal app (the Rust ratatui 0.30 crate at `.skilled/crates/bots-tui`). Five iterations answered six research questions. Every claim about our crate carries a `[SOURCE: path:line]` under `.skilled`, every claim about a context repo carries a `[SOURCE: path:line]` under `specs/system-skilled-bots/context`, and every claim about an outside project carries a fetched `https://` URL. Where a source could not be read the text says UNKNOWN.

**Run identity**: `fanout-vibe-1796250711087-ks73d0`, lineage `vibe`, generation 1, five iterations, stop reason `maxIterationsReached`.

---

## Component inventory

Every visual part the app draws today, with the function and line that draws it, its inputs, its states, and where its style decisions sit. A part the app does not draw today is absent from this table. The frame is split into seven bands by `bands(area)` at `[SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:81]`, and the draw order is fixed positionally in `draw_shell` at `[SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:234]`.

| Component | Drawn at | Inputs | States | Style decisions and where they sit |
| --- | --- | --- | --- | --- |
| Header row | `header::draw` at src/view/header.rs:121 | `&State`, `&Theme` | normal, stale, status failed, listener down | `Style::default().fg(colors.text)` at src/view/header.rs:124; flag colour chosen at src/view/header.rs:135 |
| Header flag | src/view/mod.rs:288 | `header::flag(state)` | stale, status failed | `colors.error` or `colors.stale` at src/view/mod.rs:283; `Alignment::Right` at src/view/mod.rs:289 |
| Tab bar | `tabs::draw` at src/view/tabs.rs:48 | `&State`, `&Theme` | four tabs, active one reversed | `Style::default().fg(theme.colors().text)` at src/view/tabs.rs:49; `Modifier::REVERSED` at src/view/tabs.rs:57 |
| Tab bar, shortened | src/view/mod.rs:298 | `tabs::segments`, `shortened_width` | active tab kept, earlier segments dropped | `Modifier::REVERSED` at src/view/mod.rs:321; leading space span at src/view/mod.rs:315 |
| Horizontal rule | src/view/mod.rs:239 | `theme.rule()` repeated to width | unicode or ascii | `Style::default().fg(theme.colors().dim)` at src/view/mod.rs:240 |
| Too-small line | src/view/mod.rs:223 | `TOO_SMALL` const | width below 24 or height below 8 | no style; `MIN_COLS` at src/view/mod.rs:34 and `MIN_ROWS` at src/view/mod.rs:37 |
| Pane title | src/view/panes.rs:365 | `Body.title` spans, `Geometry.width` | full, clipped, hidden when a one-row body holds a composer | `clip_spans` at src/view/panes.rs:200; ellipsis chosen from `theme.ascii` at src/view/panes.rs:365 |
| Pane list body | src/view/panes.rs:369 | `Body.lines` | any row count | no style of its own; the row components carry it |
| Wide-mode column rule | src/view/panes.rs:371 | `Geometry.rule`, `theme.ascii` | wide at 120 cols or more, absent below | glyph `|` or U+2502 at src/view/panes.rs:372; `Style::default().fg(colors.dim)` at src/view/panes.rs:380 |
| Detail column | src/view/panes.rs:381 | `Body.detail` lines | wide only | no style of its own; the detail blocks carry it |
| Composer frame and caret | src/view/panes.rs:384 | `Composer` top, lines, caret, bottom | framed, bare, caret hidden | `frame.set_cursor_position` at src/view/panes.rs:419; caret suppressed when an overlay or palette is open at src/view/panes.rs:517 |
| Activity row | `activity_row_line` at src/view/panes.rs:741 | `&State`, `&Theme`, `ActivityGroup`, `ActivityRow`, selection | selected, unselected, eight run states | `state_color` at src/view/panes.rs:751; `Modifier::REVERSED` at src/view/panes.rs:755 and :756; focus mark at src/view/panes.rs:759; column pads 17 and 12 at src/view/panes.rs:765 |
| Activity detail block | `activity_detail` at src/view/panes.rs:781 | `ActivityRow`, width, ascii | six fields, each `-` when absent | `clip` at src/view/panes.rs:172; heading literal `Detail` at src/view/panes.rs:796 |
| Inbox row | `inbox_row_line` at src/view/panes.rs:940 | `&State`, `&Theme`, `InboxItem`, width | open, expired, answered, selected | `Modifier::DIM` at src/view/panes.rs:947; `Modifier::REVERSED` at src/view/panes.rs:950 and :958; `colors.needs_you` at src/view/panes.rs:953 |
| Inbox detail block | `inbox_detail` at src/view/panes.rs:981 | `InboxItem`, width, ascii | open, expired, answered | `clip` at src/view/panes.rs:172; `EXPIRED_NOTE` at src/view/panes.rs:45 |
| Routine row | `routine_line` at src/view/panes.rs:1064 | `Routine`, width, ascii, selection | selected, unselected | `Modifier::REVERSED` at src/view/panes.rs:1077; `ROUTINE_LINES` at src/view/panes.rs:48 |
| Routines detail block | `routines_detail` at src/view/panes.rs:1096 | `Routine`, width, ascii | scheduled, paused | `clip` at src/view/panes.rs:172 |
| Chat picker row | `chat_picker_row` at src/view/panes.rs:1321 | `&Theme`, `BotId`, marked, width | marked, unmarked | `Modifier::REVERSED` at src/view/panes.rs:1328 |
| Chat picker conversation row | src/view/panes.rs:1339 | `&Theme`, row, marked, width | marked, unmarked | `Modifier::REVERSED` at src/view/panes.rs:1351 |
| Chat turn | `chat_line` at src/view/panes.rs:1476 | `ChatLine`, `&Theme`, width | you, bot, working, failed, parked, unanswered | `state_color` at src/view/panes.rs:1452; `RunState::Working` colour at src/view/panes.rs:1514 |
| Chat label | `chat_label` at src/view/panes.rs:1421 | `&State`, `&Theme`, index, width | first, repeated | `Style::default()` at src/view/panes.rs:1456 |
| Newer marker | `newer_marker` at src/view/panes.rs:1538 | count, width | hidden at zero | ellipsis from `theme.ascii` at src/view/panes.rs:1540 |
| Chat hint | `chat_hint` at src/view/panes.rs:1555 | `&State`, `&Theme` | present, absent | `Style::default().fg(theme.colors().dim)` at src/view/panes.rs:1561 |
| Chat composer | `chat_composer` at src/view/panes.rs:1571 | `&State`, `&Theme`, width | typing, sending, working | `draft_start` at src/view/panes.rs:1625 |
| Bare composer | `chat_bare_composer` at src/view/panes.rs:1641 | `&State`, `&Theme`, width | one row, no frame | no border; caret row computed at src/view/panes.rs:1641 |
| Chat rule | `chat_rule` at src/view/panes.rs:1688 | width, ascii | unicode or ascii | glyph chosen from `theme.ascii` at src/view/panes.rs:1688 |
| Composer block | `chat_composer_block` at src/view/panes.rs:1725 | `&Theme`, width | framed | `Style::default().fg(color)` at src/view/panes.rs:1720 |
| Chat detail | `chat_detail` at src/view/panes.rs:1777 | `&State`, width, ascii | six fields | `clip` at src/view/panes.rs:172 |
| Empty state | `activity_empty_body` at src/view/panes.rs:570, `inbox_empty_body` at :885, `routines_empty_body` at :1223 | `&Theme`, area, title | one per pane | `ACTIVITY_EMPTY_LINES` at src/view/panes.rs:94; `INBOX_EMPTY_LINES` at :100; `ROUTINE_EMPTY_LINES` at :51 |
| First-run body | `first_run_body` at src/view/panes.rs:590 | `&State`, `&Theme`, area | no bot in the repository | `FIRST_RUN_TITLE` at src/view/panes.rs:106 |
| Loading body | `loading_body` at src/view/panes.rs:428 | `&Theme`, area, pane | before the first read lands | ellipsis from `theme.ascii` at src/view/panes.rs:429 |
| Error body | `error_body` at src/view/panes.rs:441 | `&Theme`, area, pane, error text | read failed | `ERROR_NOTE` at src/view/panes.rs:109 |
| Filter-miss body | `filter_miss_body` at src/view/panes.rs:481 | `&Theme`, area, title, filter | filter matches nothing | `filtered_title` at src/view/panes.rs:472 |
| Banner | `banner::draw` at src/view/banner.rs:74 | `&State`, `&Theme` | open items, none | `Style::default().fg(theme.colors().needs_you)` at src/view/banner.rs:79 |
| Status row | `footer::draw_status` at src/view/footer.rs:202 | `&State`, `&Theme` | working, failure, rerun, notice, exit hint | `status_color` at src/view/footer.rs:164; `Style::default().fg(...)` at src/view/footer.rs:205 |
| Key-line footer | `footer::draw` at src/view/footer.rs:186 | `&State`, `&Theme` | one line per context | `Style::default().fg(theme.colors().text)` at src/view/footer.rs:187; `SEPARATOR` at src/view/footer.rs:27 |
| Overlay panel | `overlay::draw` at src/view/overlay.rs:320 | `&State`, `&Theme`, body | approval, question, typing, sending, refused, gone, grant row | `Style::default().fg(base)` at src/view/overlay.rs:333; `Block::bordered()` at src/view/overlay.rs:349; `Padding::horizontal(1)` at src/view/overlay.rs:351; `colors.error` at src/view/overlay.rs:386 |
| Overlay mark line | `mark_line` at src/view/overlay.rs:293 | lines, index | marked, unmarked | `MARK` const at src/view/overlay.rs:31 |
| Overlay head | `head` at src/view/overlay.rs:301 | `&State`, `InboxItem` | one per item kind | `LABEL_WIDTH` at src/view/overlay.rs:28 |
| Overlay status line | src/view/overlay.rs:392 | `status_text(overlay)` | one per phase | `Rect` at src/view/overlay.rs:392 |
| Command menu panel | `draw_palette` at src/view/mod.rs:368 | `&State`, `&Theme`, body | open, filtered, armed, empty | `Block::bordered()` at src/view/mod.rs:386; `Padding::horizontal(1)` at src/view/mod.rs:389; `Modifier::REVERSED` at src/view/mod.rs:428; `{:<9}` at src/view/mod.rs:424 |
| Palette confirm line | `draw_confirm_line` at src/view/mod.rs:455 | body, confirm pair, style | panel, compact, hidden | `ConfirmFit` at src/view/mod.rs:68; `confirm_view` at src/view/mod.rs:170 |
| Help panel | `draw_help` at src/view/mod.rs:468 | `&State`, `&Theme`, body | scrolled, above and below counts | `Block::bordered()` at src/view/mod.rs:479; `Padding::horizontal(1)` at src/view/mod.rs:481; `Style::default().fg(theme.colors().text)` at src/view/mod.rs:482 |

**Where a style or layout number is decided outside `theme.rs`**: 46 sites across seven files. `src/view/panes.rs` 20, `src/view/mod.rs` 12, `src/view/overlay.rs` 4, `src/view/tabs.rs` 4, `src/view/header.rs` 3, `src/view/footer.rs` 2, `src/view/banner.rs` 1. `theme.rs` itself holds only 26 colour constants (13 in `SYSTEM` at `[SOURCE: .skilled/crates/bots-tui/src/theme.rs:21]` and 13 in `MONO` at `[SOURCE: .skilled/crates/bots-tui/src/theme.rs:38]`), 8 glyph pairs in `GLYPHS` at `[SOURCE: .skilled/crates/bots-tui/src/theme.rs:55]`, and three symbol accessors at `[SOURCE: .skilled/crates/bots-tui/src/theme.rs:176]`. It holds no border, padding, width, alignment, weight or truncation decision.

**The 13 named layout constants are scattered over five modules**: `MIN_COLS` and `MIN_ROWS` at `[SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:34]`, `TOO_SMALL` at `[SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:40]`, `LABEL_WIDTH` and `MARK` at `[SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:28]`, `WIDE`, `DETAIL_BAND`, `DETAIL_WIDTH` and `ROUTINE_LINES` at `[SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36]`, `SEPARATOR` at `[SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:27]`, `SHELL_SPLIT` at `[SOURCE: .skilled/crates/bots-tui/src/keys.rs:950]`, `GRANT_HOURS` at `[SOURCE: .skilled/crates/bots-tui/src/state.rs:30]` and `CONTRACT` at `[SOURCE: .skilled/crates/bots-tui/src/lib.rs:43]`.

**The selection style is duplicated at nine independent sites**: `[SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:321]`, `[SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:428]`, `[SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:57]`, `[SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:755]`, `:950`, `:958`, `:1077`, `:1328` and `:1351`. There is no component type, trait, builder or registry: the only shared vocabulary is `ratatui::text::{Line, Span}` and `ratatui::widgets::{Paragraph, Block, Clear}` at `[SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:324]`.

---

## Module imports today

The crate declares ten modules at `[SOURCE: .skilled/crates/bots-tui/src/lib.rs:9]`: `app`, `cli`, `data`, `event`, `keys`, `model`, `state`, `terminal`, `theme`, `view`. `view` declares six submodules at `[SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:7]`: `banner`, `footer`, `header`, `overlay`, `panes`, `tabs`.

The import edges, each with its line:

- `app` imports `cli::Program`, `data::{ChatWorker, ThreadGuard, Worker}`, `event::EventSource`, `state::{Effect, Msg, Source, State, StatusLine}` and `Options` at `[SOURCE: .skilled/crates/bots-tui/src/app.rs:18]`.
- `event` imports `keys::Key` and `state::{EpochMs, Msg}` at `[SOURCE: .skilled/crates/bots-tui/src/event.rs:16]`.
- `keys` imports `state::Tab` at `[SOURCE: .skilled/crates/bots-tui/src/keys.rs:11]`.
- `state` imports `keys::{self, Action, Cond, Context, ExitKey, FooterLine, Key}` at `[SOURCE: .skilled/crates/bots-tui/src/state.rs:13]`, `model` at `:14`, and `view::overlay::ListLayout` at `[SOURCE: .skilled/crates/bots-tui/src/state.rs:18]`.
- `model` imports `state::{BotId, EpochMs, ItemId}` at `[SOURCE: .skilled/crates/bots-tui/src/model.rs:13]`.
- `data` imports `cli::{self, Program}` and `state` at `[SOURCE: .skilled/crates/bots-tui/src/data.rs:17]`.
- `cli` imports `model` and `state` at `[SOURCE: .skilled/crates/bots-tui/src/cli.rs:18]`.
- `theme` imports `model::RunState` and `Options` at `[SOURCE: .skilled/crates/bots-tui/src/theme.rs:13]`.
- `view` imports `state::{BotId, Size, State, Verb}`, `theme::Theme` and `Options` at `[SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:25]`.
- `view/header` imports `model::parse_utc`, `state::{EpochMs, State}` and `theme::Theme` at `[SOURCE: .skilled/crates/bots-tui/src/view/header.rs:16]`.
- `view/tabs` imports `state::{State, Tab}` and `theme::Theme` at `[SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:13]`.
- `view/banner` imports `keys::{Action, Context, Key, KeyMatch}`, `model::ItemState`, `state::{State, Tab}` and `theme::Theme` at `[SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:16]`.
- `view/footer` imports `keys::{FooterLine, Row}`, `model::RunState`, `state::{Source, State}` and `theme::Theme` at `[SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:17]`.
- `view/panes` imports `model`, `state`, `theme::{marker, printable, state_color, Theme}` and `view::{banner, header, window_start}` at `[SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:29]`.
- `view/overlay` imports `model::{parse_utc, InboxItem, ItemState}`, `state::{wrap, Overlay, Phase, State}`, `theme::{self, Theme}` and `view::{header, panes}` at `[SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:21]`.

Two cycles exist. `state` and `keys` import each other: `state` needs `keys::Action` and `keys` needs `state::Tab`. `state` and `view` import each other: `state` needs `view::overlay::ListLayout` and `view` needs `state::State`. `src/README.md:44` documents the second as deliberate: "The reducer needs the prompt's list layout from `view/overlay.rs` (`ListLayout` and `layout`) to tell whether a picked row is in full view and to page the list, so `state.rs` and `view/` import each other." `[SOURCE: .skilled/crates/bots-tui/src/README.md:44]`

The view submodules also import each other: `view/panes` imports `view::{banner, header, window_start}` and `view/overlay` imports `view::{header, panes}`.

---

## How others do it

Ten context repos were scanned for a terminal part, and eleven outside projects were read by URL. Only `openhuman-main` declares `ratatui` or `crossterm` in a `Cargo.toml`; `OpenBot-main`, `OpenGhost-main`, `turnstone-main`, `hermes-muse-main`, `rakazo-main` and `OpenMausBot-main` declare neither, and `buzz-main`'s `crates/buzz-cli`, `tinychannels-main`'s `crates/tinychannels-client` and `orca-main`'s `native/orca-terminal-host` are CLI or host processes without either dependency. `[SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml:1]`

| Project | Licence | Styling | Components and gallery | Folders | Evidence |
| --- | --- | --- | --- | --- | --- |
| openhuman-tui (context) | GPL-3.0-only | Four-variant `Theme` enum System Dark Light Mono with a nine-slot `Palette` of background surface text muted border accent success warning error | No component registry; `draw` rebuilds cell-based `Hit` targets per frame | 44 flat `.rs` files in `src/`, a `src/render/` with `overlay.rs` and `views.rs`, a `src/app/` directory, and a `_tests.rs` sibling per module | `[SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:5]` and `[SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:22]` |
| orca-main (context) | MIT | Styleguide as a folder of focused docs plus a generated token table with a documented fallback per token | `components.json` is a shadcn web config, not a terminal registry; `src/renderer/` holds one HTML fixture page per surface | `docs/styleguide/` with color components native-chat ux-review-rubric ux-rules; `docs/STYLEGUIDE.md` as the index | `[SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:21]` and `[SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:1]` |
| OpenBot-main (context) | MIT | No terminal part | No terminal part | No terminal part | `[SOURCE: specs/system-skilled-bots/context/OpenBot-main/LICENSE:1]` |
| OpenGhost-main (context) | MIT | No terminal part | No terminal part | No terminal part | `[SOURCE: specs/system-skilled-bots/context/OpenGhost-main/LICENSE:1]` |
| turnstone-main (context) | Apache-2.0 | No terminal part | No terminal part | No terminal part | `[SOURCE: specs/system-skilled-bots/context/turnstone-main/LICENSE:1]` |
| hermes-muse-main (context) | MIT | No terminal part | No terminal part | No terminal part | `[SOURCE: specs/system-skilled-bots/context/hermes-muse-main/LICENSE:1]` |
| rakazo-main (context) | Apache-2.0 | No terminal part | No terminal part | No terminal part | `[SOURCE: specs/system-skilled-bots/context/rakazo-main/LICENSE:1]` |
| buzz-main (context) | Apache-2.0 | No terminal part; `crates/buzz-cli` declares neither ratatui nor crossterm | No terminal part | `crates/buzz-cli` is a CLI crate | `[SOURCE: specs/system-skilled-bots/context/buzz-main/Cargo.toml:1]` |
| OpenMausBot-main (context) | Apache-2.0 | No terminal part | No terminal part | No terminal part | `[SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/LICENSE:1]` |
| tinychannels-main (context) | GPL-3.0-only | No terminal part; `crates/tinychannels-client` declares neither ratatui nor crossterm | No terminal part | `crates/tinychannels-client` is a client crate | `[SOURCE: specs/system-skilled-bots/context/tinychannels-main/Cargo.toml:1]` |
| Textual | MIT | TCSS is a real CSS dialect: stylesheets, CSS files, type selector, ID selector, CSS variables | Widget library plus a dev console | Stylesheet files beside the app | https://textual.textualize.io/guide/CSS/ |
| Lip Gloss | MIT | Declarative style builder; README says users familiar with CSS will feel at home | Style values, not components | Single package | https://github.com/charmbracelet/lipgloss |
| Ink | MIT | Style is a prop on a named component | `Text` takes color backgroundColor bold italic underline strikethrough inverse; `Box` carries Flexbox | Single package | https://github.com/vadimdemedes/ink |
| ratatui | MIT | `Style` const builder with `patch` layering; `Stylize` shorthand | Publishes a Component Architecture concept page and a Component Template cargo-generate template | Template repositories | https://ratatui.rs/concepts/application-patterns/component-architecture/ |
| helix | MPL-2.0 | TOML theme mapping semantic scope names to palette names | No component gallery | `runtime/themes/` | https://github.com/helix-editor/helix/blob/master/runtime/themes/dark_plus.toml |
| yazi | MIT | TOML theme with a `[flavor]` dark and light section and an `[app]` section, plus a published JSON schema | No component gallery | `yazi-config/preset/` | https://github.com/sxyazi/yazi/blob/main/yazi-config/preset/theme-dark.toml |
| lazygit | MIT | Theme is a subtree of the main YAML config under `gui.theme` | No component gallery | Single config file | https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md |
| insta | Apache-2.0 | Not a styling tool | Snapshot testing with inline snapshots and `cargo insta review` | Single crate | https://github.com/mitsuhiko/insta |
| VHS | MIT | Not a styling tool | Renders a `.tape` script to a GIF or PNG | Single binary | https://github.com/charmbracelet/vhs |
| Claude Code | UNKNOWN | UNKNOWN: the settings page returned no theme or outputStyle text to a plain fetch | UNKNOWN | UNKNOWN | https://docs.claude.com/en/docs/claude-code/settings |

Two patterns carry over and one does not. The four-palette enum with a nine-slot semantic palette carries over because `openhuman-tui` already builds exactly the shape PD-5 describes. The "theme names a role, the palette resolves it" split carries over from helix and yazi. The web component registry does not carry over, because `orca-main`'s `components.json` is a shadcn and Tailwind config with React aliases and says nothing about terminal components.

---

## What ratatui 0.30 gives without a dependency

ratatui 0.30.2 is a facade crate. `src/` holds only `init.rs`, `lib.rs`, `prelude.rs`, `widgets.rs` and `widgets/`, and `src/lib.rs:517` re-exports `pub use ratatui_core::{style, symbols, text}` while `:518` declares `pub mod widgets` and `:519` re-exports `pub use ratatui_widgets::border`. The resolved split crates are `ratatui-core-0.1.2`, `ratatui-widgets-0.3.2`, `ratatui-crossterm-0.1.2` and `ratatui-macros-0.7.2`. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/src/lib.rs:517]`

**Style patching.** `Style` is a `const fn` builder: `new` at `ratatui-core-0.1.2/src/style.rs:300`, `reset` at `:312`, `fg` at `:335`, `bg` at `:352`, `underline_color` at `:387`, `add_modifier` at `:408`, `remove_modifier` at `:430`, `has_modifier` at `:448` and `patch` at `:471`. `patch` is the layering primitive: its body is `self.fg = other.fg.or(self.fg)` and `self.bg = other.bg.or(self.bg)` plus a merge of the add and sub modifier bit sets, so "other wins where it is set, base survives where it is not" is already the defined semantics, and the doc example asserts `Style::default().patch(style_1).patch(style_2) == Style::default().patch(combined)`. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:471]`

**Style conversions.** `Style` converts from the pieces a token file would hold: `From<Color>` at `:565`, `From<(Color, Color)>` at `:582`, `From<Modifier>` at `:600`, `From<(Modifier, Modifier)>` at `:620`, `From<(Color, Modifier)>` at `:638`, `From<(Color, Color, Modifier)>` at `:656` and `From<(Color, Color, Modifier, Modifier)>` at `:674`. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:565]`

**Modifier.** A nine-bit set with `BOLD`, `DIM`, `ITALIC`, `UNDERLINED`, `SLOW_BLINK`, `RAPID_BLINK`, `REVERSED`, `HIDDEN` and `CROSSED_OUT` at `ratatui-core-0.1.2/src/style.rs:105-113`. Our crate uses only `REVERSED` and `DIM`. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:105]`

**Stylize.** A trait with `bg`, `fg`, `reset`, `add_modifier` and `remove_modifier` at `ratatui-core-0.1.2/src/style/stylize.rs:233-243`, implemented for `&str`, `String`, `Span`, `Line` and `Style`. It produces the same `Style`, so it is a shorthand and not a second styling system. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/stylize.rs:233]`

**Colour tiers.** `Color` is a 16-named-variant enum plus `Rgb(u8, u8, u8)` at `ratatui-core-0.1.2/src/style/color.rs:122` and `Indexed(u8)` at `:126`, with `Reset` at `:72` and the sixteen ANSI names at `:74-109`. The 16, 256 and truecolor tiers are three constructors of one type, and `Reset` is the mono tier. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:122]`

**Colour parsing.** `Color` implements `FromStr` with `type Err = ParseColorError` at `ratatui-core-0.1.2/src/style/color.rs:286`, and `ParseColorError` is a unit struct at `:249`. A style file can name a colour as a string and let ratatui parse it. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:286]`

**What is not there.** `Style` and `Modifier` have no `FromStr`, so a style file can parse its colours through ratatui but must parse its modifier names and its structure itself. `Color`'s serde impls sit behind a non-default feature: `#[cfg(feature = "serde")] impl serde::Serialize for Color` at `:141` and `Deserialize` at `:154`, while `ratatui-0.30.2/Cargo.toml:74` lists the default feature set as `all-widgets`, `crossterm`, `layout-cache`, `macros`, `underline-color` and `ratatui-core-0.1.2/Cargo.toml:65` lists `default = []`. So `Color: Deserialize` is not available to this crate as declared. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:141]`

**Block.** A full const builder: `new` at `ratatui-widgets-0.3.2/src/block.rs:270`, `bordered` at `:293`, `title` at `:366`, `title_top` at `:397`, `title_bottom` at `:426`, `title_style` at `:445`, `title_alignment` at `:471`, `title_position` at `:494`, `border_style` at `:520`, `style` at `:562`, `borders` at `:581`, `border_type` at `:606`, `border_set` at `:626`, `padding` at `:660`, `merge_borders` at `:707`, `shadow` at `:731` and `inner` at `:762`. Our crate uses only `bordered`, `title`, `title_top`, `title_bottom`, `padding` and `inner`. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/block.rs:270]`

**Symbol sets.** `symbols::border` ships ten named sets: `PLAIN` at `ratatui-core-0.1.2/src/symbols/border.rs:43`, `ROUNDED` at `:62`, `DOUBLE` at `:81`, `THICK` at `:100`, `LIGHT_DOUBLE_DASHED` at `:119`, `HEAVY_DOUBLE_DASHED` at `:129`, `LIGHT_TRIPLE_DASHED` at `:139`, `HEAVY_TRIPLE_DASHED` at `:149`, `LIGHT_QUADRUPLE_DASHED` at `:159` and `HEAVY_QUADRUPLE_DASHED` at `:169`. `symbols::block` ships `THREE_LEVELS` at `src/symbols/block.rs:29` and `NINE_LEVELS` at `:41`, and `symbols` also carries `bar`, `braille`, `half_block`, `line`, `marker`, `merge`, `pixel`, `scrollbar` and `shade` at `src/symbols.rs:5-15`. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/symbols/border.rs:43]`

**Widget and StatefulWidget.** `Widget` at `ratatui-core-0.1.2/src/widgets/widget.rs:70` and `StatefulWidget` at `src/widgets/stateful_widget.rs:124`. Both are one-method traits over `render(self, area, buf)`. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/widget.rs:70]`

**TestBackend and buffer assertions.** `TestBackend` carries the whole gallery assertion surface: `new` at `ratatui-core-0.1.2/src/backend/test.rs:71`, `with_lines` at `:84`, `resize` at `:138`, `assert_buffer` at `:155`, `assert_scrollback` at `:169`, `assert_scrollback_empty` at `:179`, `assert_buffer_lines` at `:199`, `assert_scrollback_lines` at `:216` and `assert_cursor_position` at `:233`. `Buffer::diff` at `src/buffer/buffer.rs:471`, `diff_iter` at `:506` and `content` at `:108` give the cell-level comparison. `[SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs:155]`

**Which existing dependency already parses something.** `serde_json` is already a dependency and already parses at 20 call sites (`src/model.rs` 13, `src/cli.rs` 7), and `serde::Deserialize` is already derived at `[SOURCE: .skilled/crates/bots-tui/src/state.rs:33]` and `[SOURCE: .skilled/crates/bots-tui/src/model.rs:20]`. A JSON style file therefore needs no new dependency and no new parser, only a new `Deserialize` struct. `unicode-width` already measures display width, which is what `clip` and `clip_spans` use. `libc` and `crossterm` parse nothing.

---

## Styling options

| Rank | Option | Cost | Risk | Evidence |
| --- | --- | --- | --- | --- |
| 1 | A `Style` token table in Rust: one `const` per named component role, layered with `Style::patch` over the palette the theme selects | S | Low | `Style` is a `const fn` builder at ratatui-core-0.1.2/src/style.rs:300 and `patch` at :471; `Colors` already carries 13 semantic slots at src/theme.rs:113; PD-5's four palettes are already patches over SYSTEM at 020 spec.md:110 |
| 2 | The same token table plus a small JSON style file the app reads from the state root, owner only, parsed with `serde_json` | M | Medium | `serde_json` already parses at 20 sites at src/model.rs:20; `Color::from_str` at ratatui-core-0.1.2/src/style/color.rs:286; `Style` and `Modifier` have no `FromStr` at ratatui-core-0.1.2/src/style.rs:239 |
| 3 | Per-component style blocks in that same file, keyed by component name | M to L | High | Needs the component-name registry from the library option first; multiplies the breakable surface from 13 colour roles to one block per component |
| 4 | A per-user override file beside the app's own | M | High | The state root is owner-only at 010 spec.md:127, so per-user and owner are the same person and the second file has no distinct user, failing B8 at 010 spec.md:130 |
| 5 | Live reload | L | High | No new dependency means a poll loop plus a reload path through `State`; no present user asked to edit styles while the app runs, failing B8 at 010 spec.md:130 |

Rank 1 wins because it is the only option that satisfies B1, B3, B4, B5 and B8 at once, and because it is the prerequisite for every other option: a token table is exactly what a file would deserialize into, so rank 2 is rank 1 plus a reader rather than a different design. It also keeps PD-5's four palettes as the single source of colour truth, because a token names a role and the palette resolves it, which is the same split helix and yazi use. And it is the only option that needs nothing from the crate beyond what already exists: `Style` is `const`, `patch` already defines the layering, and `Colors` already has the 13 slots.

---

## Component library options

| Rank | Option | Cost | Risk | Evidence |
| --- | --- | --- | --- | --- |
| 1 | A `src/components/` module of plain functions returning `Line` or `Text`, one per named component, plus a gallery test that draws every component in every state from fixtures through `TestBackend` and asserts with `assert_buffer_lines` | M | Low to medium | `assert_buffer_lines` at ratatui-core-0.1.2/src/backend/test.rs:199; `Buffer::diff` at src/buffer/buffer.rs:471; child 008's 87-row inventory already names every state at 008 inventory.md:20 |
| 2 | The same module with a `Widget` impl per component | M | Medium | `Widget` is a one-method trait at ratatui-core-0.1.2/src/widgets/widget.rs:70, but our components are pure functions of `&State` and `&Theme`, so an impl carries a borrowed state and adds a lifetime for no present user, failing B8 |
| 3 | A `Component` trait with `init`, `handle_events` and `draw` as ratatui's Component Architecture page describes | L | High | It moves key handling into components, which is 020.001's surface and breaks B2 at 010 spec.md:124; it needs an `Action` type and a registry with no present user |
| 4 | A gallery binary at `src/bin/gallery.rs` | M | Medium | Adds a second `[[bin]]` entry and a second thing to keep compiling; the same output is reachable from rank 1's test |
| 5 | A `--gallery` runtime flag on `bots-ui` | S to M | Medium | Adds product surface no operator asked for and must be proven not to change any drawn byte of the normal path; the same output is reachable from rank 1's test |

Rank 1 wins because its gallery is a test, so it runs in the existing suite with no new binary, no new flag and no new trait, and it reuses two things that already exist: child 008's 87-row inventory as the fixture list and `TestBackend::assert_buffer_lines` as the comparator. It also keeps the components as plain functions, which is what they already are, so the library is a move and a rename rather than a rewrite. The PNG half of the gallery joins child 008's `captures/` tree, because 008's D2 says the harness writes no file under `.skilled/`; the skill-folder path in the research topic needs an amendment to that decision before any build writes there.

---

## Layout options

| Rank | Option | Cost | Risk | Evidence |
| --- | --- | --- | --- | --- |
| 1 | Five folders plus the eight flat modules that stay: `src/style/`, `src/components/`, `src/screens/`, `src/state/`, `src/keys/`, with `app.rs`, `cli/`, `data.rs`, `event.rs`, `lib.rs`, `main.rs`, `model.rs` and `terminal.rs` at the top | M | Medium | The three large files already carry five-section banners at src/state.rs:738, src/keys.rs:953 and src/cli.rs:66; the two cycles each have one cause at src/state.rs:18 and src/keys.rs:11 |
| 2 | The same folders without `src/keys/`, leaving `keys.rs` flat | S | Medium | `keys.rs` is 2264 lines with 938 lines of key tables and 887 lines of tests, so leaving it flat keeps the second-largest file whole |
| 3 | `src/components/` and `src/style/` only, leaving `state.rs`, `keys.rs` and `panes.rs` whole | S | Low | Solves the styling and component questions but leaves the two cycles and the 6400-line file in place |
| 4 | A `src/domain/`, `src/app/`, `src/ui/` three-layer split | L | High | Needs a new vocabulary for layers the crate does not have, and every module would move at once, so no single step is provable against the frame tests |
| 5 | Keep the flat layout and add only the allow-list test | XS | Low | Proves the rule but gives the 46 style sites and 43 components no home, so the rule has nothing to enforce |

Rank 1 wins because it makes the dependency direction checkable by a single allow-list test and because it is the only option that removes both cycles with a one-definition move each: `ListLayout` and `layout` move from `view/overlay.rs` to `state`, and `Tab` moves to a leaf `screens/tab.rs` that imports nothing. It also matches the four things the crate actually has, a palette, 43 drawn parts, a seven-band shell and a reducer, so no folder is speculative. `src/keys/` is added as a fifth because `keys.rs` is the second-largest file and has no home in the other four.

---

## Splitting state.rs

`src/state.rs` is 6400 lines and splits on its own banners into three unequal parts: types from `:20` to `:736` (717 lines, 40 top-level items from `EpochId`'s `EpochMs` at `:25` to `ChatLine` at `:712`), core logic from `:737` to `:3972` (3236 lines, 60 functions from `update` at `:873` to `filtered_view` at `:2649`), and tests from `:3973` to `:6400` (2428 lines, eight `mod` blocks). 38 percent of the file is tests. `[SOURCE: .skilled/crates/bots-tui/src/state.rs:3973]`

The 3236 core-logic lines fall into five named clusters by function name, so the split follows the names rather than a line count:

| Target file | Holds | Lines today |
| --- | --- | --- |
| `src/state/types.rs` | The 40 top-level types from `EpochMs` at :25 to `ChatLine` at :712 | 717 |
| `src/state/update.rs` | `update` :873, `on_tick` :937, `refresh` :961, `on_resize` :1000, `on_fetched` :1006, `apply` :1598 | about 700 |
| `src/state/actions.rs` | `on_shell_action` :1996, `on_list_action` :2179, `on_drill_action` :2255, `on_chat_action` :2367 | about 640 |
| `src/state/palette.rs` | `palette_listed` :1349, `palette_armed` :1412, `palette_visible` :1430, `palette_needle` :1435, `arm_first_row` :1464 | about 130 |
| `src/state/help.rs` | `help_labels` :1475, `help_groups` :1495, `help_title` :1556, `help_lines` :1567, `help_visible` :1593, `scroll_help` :1983 | about 130 |
| `src/state/chat.rs` | `chat_bots` :1866, `picker_rows` :1885, `picker_highlighted_row` :1909, `picker_position` :1941, `picker_select` :1947, `reconcile_picker` :1965, `clear_transcript` :2342, `choose_chat_bot` :2352 | about 200 |
| `src/state/overlay_layout.rs` | `ListLayout` and `layout`, moved in from `view/overlay.rs` | new home |
| `src/state/tests/` | The eight `mod` blocks at :3978, :4679, :4802, :5780, :6107, :6194, :6312 | 2428 |

The other three files split the same way. `src/keys.rs` becomes `src/keys/table.rs` (the four `Row` tables, 938 lines), `src/keys/types.rs` (the nine types, 265 lines), `src/keys/resolve.rs` (the resolver, 161 lines) and `src/keys/tests/` (887 lines). `src/view/panes.rs` becomes `src/components/` (one module per row, turn, composer, detail block, empty state, loading, error and filter-miss component) plus `src/screens/panes.rs` holding `geometry` at `:283` and `paint` at `:324`, because `paint` is the only function that writes the frame buffer directly at `:371-380`. `src/cli.rs` becomes `src/cli/program.rs` (`Program` at `:42` and `verb` at `:195`), `src/cli/read.rs` (`read` at `:399`, `chat_transcript` at `:425`, `chat_list` at `:470`), `src/cli/write.rs` (`answer` at `:591`, `send_verb` at `:615`, `answer_detached` at `:660`, `send_verb_detached` at `:685`, `chat_send` at `:732`), `src/cli/parse.rs` (`parse_payload` at `:829`, `parse_transcript` at `:869`, `parse_conversations` at `:900`, `first_line` at `:942`, `refusal_name` at `:951`) and `src/cli/tests/` (523 lines). `[SOURCE: .skilled/crates/bots-tui/src/cli.rs:66]`

The risks, in order. First, the public surface: `src/lib.rs:9-27` declares exactly ten `pub mod` lines and `tests/render_keys.rs:16` imports 22 names from `bots_tui::state` in one `use` block, so a folder split must keep `pub use` re-exports in each `mod.rs` or those 22 names break. `[SOURCE: .skilled/crates/bots-tui/src/lib.rs:9]` Second, the two cycle fixes are behaviour-neutral only if `ListLayout` and `layout` are pure: they take `&State` and `&Overlay` and return a layout, so moving them changes no drawn byte, but the move must land in the same change as the import rewrite or the crate does not compile. Third, `Tab` moving to a leaf module changes the path of a public type, so `state` must re-export it to keep `tests/render_keys.rs`'s `use` block valid. Fourth, `paint` must stay in `screens` because it is the only buffer writer, so the component split stops at the `Body` value and does not reach into the frame.

---

## Test strategy

The crate already has four oracles, so the restructure needs one new test and no new test type.

**The frame oracle, per row.** `tests/panes/snapshot.rs:10` `assert_frame` draws a whole frame and compares every row against the frame the design fixes, `tests/common/frames.rs:14` `load_frame` reads that frame from `design/mockups.md`, and `design/README.md:32` says "A frame changes in its source design file first and here in the same change, because CI diffs each fixture against its source and fails on any difference." A restructure that changes a drawn byte fails there with the heading, the size and the row number. `[SOURCE: .skilled/crates/bots-tui/tests/panes/snapshot.rs:10]`

**The key oracle.** `tests/render_keys.rs:5` states "Proves the shell draws every bound key and holds its bands at both sizes. The body rows are skipped, because the panes own them." A restructure that changes a key or a footer label fails there. `[SOURCE: .skilled/crates/bots-tui/tests/render_keys.rs:5]`

**The end-to-end oracle.** `tests/pty_smoke.rs:5` runs the built `bots-ui` binary in a pseudo-terminal against the crate's fake bots CLI, presses the keys that approve one inbox item, and proves the answer was written and the terminal title was set and restored. `[SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:5]`

**The captured-frame oracle.** Child 008's before set holds 87 emulated PNGs under `captures/before/emulated`, one per inventory row, plus `index.md`, `contact-sheet.html` and `run.tsv`. A restructure can be diffed against those frames without re-deriving the state list. `[SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md:1]`

**The one new test.** A module-boundary test that reads every `src/**/*.rs`, extracts each `use crate::…` line, and asserts it against the five-line allow-list: `style` may import `model` and `ratatui` only; `components` may import `style`, `model`, `state` types and `ratatui`; `screens` may import `components`, `style`, `state`, `keys` and `ratatui`; `state` may import `model`, `keys`, `style` and `screens::tab` only; `keys` may import `model` and `screens::tab` only; nothing may import `screens` except `app` and `lib`. It costs S, needs no new dependency, and follows an established pattern because `tests/common/frames.rs:14` already reads a checked-in document through `include_str!`. `[SOURCE: .skilled/crates/bots-tui/tests/common/frames.rs:14]`

**The suite is already larger than the source it guards**: 10,873 test lines across `tests/*.rs` and `tests/*/*.rs` against 18,706 source lines, with `tests/panes/support.rs` at 493 lines as the pane harness and `tests/panes/snapshot.rs` at 85 lines as the frame comparator. `[SOURCE: .skilled/crates/bots-tui/tests/panes/support.rs:305]`

**The order the restructure should land in**, so every step is provable: first the allow-list test against today's graph, so the two cycles are recorded as known violations rather than silently allowed; then the `ListLayout` move and the `Tab` move, which remove both cycles and change no drawn byte; then `src/style/` and the token table, which is rank 1 of the styling options; then `src/components/` and the gallery test, which is rank 1 of the library options; then the `state.rs`, `keys.rs`, `panes.rs` and `cli.rs` splits, each as a pure file move with the tests moving beside their module.

---

## Rejected

| Pattern | Source | Why rejected |
| --- | --- | --- |
| A per-user override file beside the app's own | 010 spec.md:127 and 010 spec.md:130 | The state root is owner-only, so per-user and owner are the same person and the second file has no distinct user, failing B8 |
| Live reload of a style file | 010 spec.md:130 | No present user asked to edit styles while the app runs, and with no new dependency it needs a poll loop plus a reload path through `State` |
| A `Component` trait with `init`, `handle_events` and `draw` | https://ratatui.rs/concepts/application-patterns/component-architecture/ and 010 spec.md:124 | It moves key handling into components, which is 020.001's surface and breaks B2's no-key-changes rule, and it needs an `Action` type and a registry with no present user |
| A gallery binary at `src/bin/gallery.rs` | 010 spec.md:130 | It adds a second `[[bin]]` entry and a second thing to keep compiling, and the same output is reachable from a test |
| A `--gallery` runtime flag on `bots-ui` | 010 spec.md:130 | It adds product surface no operator asked for and must be proven not to change any drawn byte of the normal path |
| A CSS-like text format parsed by ratatui | ratatui-core-0.1.2/src/style.rs:239 | `Style` and `Modifier` have no `FromStr`, so ratatui cannot parse it and the crate would need its own parser |
| Relying on `Color`'s serde impls for a JSON style file | ratatui-core-0.1.2/src/style/color.rs:141 and ratatui-0.30.2/Cargo.toml:74 | They sit behind a non-default `serde` feature, so using them would change the crate's feature set, which the hard limits forbid |
| Reading `orca-main`'s `components.json` as a terminal component registry | specs/system-skilled-bots/context/orca-main/components.json:1 | It is a shadcn web config with Tailwind CSS variables and React aliases, so it says nothing about terminal components |
| Treating the six context repos without ratatui or crossterm as terminal references | specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml:1 | They declare neither dependency in any `Cargo.toml`, so they cannot show a terminal styling pattern |
| Splitting `src/state.rs` by line count alone | .skilled/crates/bots-tui/src/state.rs:738 | The file's own five-section banners already mark the seams, and a line-count cut would split a function |
| Moving `Tab` into `keys` | .skilled/crates/bots-tui/src/keys.rs:11 | `Tab` is a screen concept and `keys` only needs it because `Action::SelectTab` carries it, so moving it into `keys` would make `state` import `keys` for a screen type |
| Keeping `ListLayout` in `view/overlay.rs` and accepting the cycle | .skilled/crates/bots-tui/src/state.rs:18 | It is seven call sites in `state` against one definition, so moving the definition is the smaller change |
| A new test type for the restructure | .skilled/crates/bots-tui/tests/panes/snapshot.rs:10 | The frame, key, pty and captured-frame oracles already exist, so a new type would be a layer with no present user |
| Copying Anthropic or Orca branding | 010 spec.md:124 and specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:21 | The hard limits forbid it, and `orca-main`'s styleguide is a web token system whose names do not describe a terminal |

---

## Open questions

- The PNG destination for the component gallery is unresolved: the research topic names `.skilled/skills/system-skilled-bots/assets/screenshots/components/`, while child 008's D2 says the harness writes no file under `.skilled/`. The admissible reading is that the gallery PNGs join 008's `captures/` tree, and the skill-folder path needs an amendment to 008's D2 before any build writes there.
- Claude Code's public theme and output-style settings are UNKNOWN: `https://docs.claude.com/en/docs/claude-code/settings` returned no `theme`, `outputStyle` or `statusLine` text to a plain fetch.
- gitui's theme file path and zellij's theme asset path are UNKNOWN: three guessed raw paths for gitui and one for zellij all returned 404.
- The exact line counts of the five `state.rs` core-logic clusters are approximate, because the clusters are named by function and a function's body length was not measured line by line. The three banner boundaries are exact.

---

## References

- `.skilled/crates/bots-tui/Cargo.toml`, `src/`, `src/view/`, `tests/`, `design/`, `README.md`, `src/README.md`, `src/view/README.md`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md` rows PD-4, PD-5 and PD-18
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md` row TX-17
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md`, `inventory.md`, `tasks.md` and `captures/before/`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/spec.md` boundaries B1 to B8 and requirements REQ-001 to REQ-005
- `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/` and `specs/system-skilled-bots/context/orca-main/`
- The vendored `ratatui-0.30.2`, `ratatui-core-0.1.2` and `ratatui-widgets-0.3.2` source under `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`
- `https://textual.textualize.io/guide/CSS/`, `https://github.com/charmbracelet/lipgloss`, `https://github.com/vadimdemedes/ink`, `https://ratatui.rs/concepts/application-patterns/component-architecture/`, `https://ratatui.rs/templates/`, `https://github.com/helix-editor/helix/blob/master/runtime/themes/dark_plus.toml`, `https://github.com/sxyazi/yazi/blob/main/yazi-config/preset/theme-dark.toml`, `https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md`, `https://github.com/mitsuhiko/insta`, `https://github.com/charmbracelet/vhs`

---

## Convergence Report

- Stop reason: maxIterationsReached
- Total iterations: 5
- Questions answered: 6 / 6
- Remaining questions: 0 of the six research questions; four open items are recorded above and none blocks the design stage
- Last 3 iteration summaries: iteration 3 read the vendored ratatui 0.30.2, ratatui-core 0.1.2 and ratatui-widgets 0.3.2 source and found `Style::patch`, `Color::from_str`, the ten border sets and the `TestBackend` assertion surface; iteration 4 ranked five styling options and five component-library options against PD-4, PD-5, PD-18, the state-root rule and the 008 harness; iteration 5 ranked five layout options, planned the four file splits and named the four existing oracles plus the one new allow-list test
- Convergence threshold: 0.05
- Divergence summary: no pivot was taken and no direction was saturated; the five iterations covered the six questions in order, with newInfoRatio 1.0, 1.0, 1.0, 0.85 and 0.9
