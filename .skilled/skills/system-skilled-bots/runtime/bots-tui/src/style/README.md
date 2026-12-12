---
title: "bots-tui src/style: the style sheet and its resolver"
description: "How bots-ui looks: the sheet that decides every colour, weight, glyph, border, column width and surface pair, the resolver that turns a role or a plane into a style, the start's OSC 11 background query, the sizes the keys read and the steps to change a look."
trigger_phrases:
  - "bots-ui style sheet"
  - "change a colour a weight or a glyph"
  - "terminal style inks and roles"
version: 1.0.0.2
---

# bots-tui src/style: the style sheet and its resolver

---

## 1. OVERVIEW

`style/` decides how bots-ui looks. `sheet.rs` holds every value the screen draws with, one line per entry, and `look.rs` holds the types behind those entries and the resolver that turns a role into a ratatui `Style`. A component takes a `Look` and names a role or a key, so the value is decided here and nowhere else.

The sheet has seven parts: 21 inks, 60 roles, 31 glyphs, the working mark's ten spinner frames and their four ASCII stand-ins, one border, two column widths and the two sets of surface pairs. An ink is a colour of three tiers. A role is an ink, an optional background and the weights it adds, with a second weight set for the 16-colour tier. A glyph is the character and the ASCII stand-in for it, and two glyphs, `bot` and `branch`, are Nerd Font icons alone. A surface pair is a fill and the inks chosen against it, and one set serves a dark page and the other a light one. The parts are closed lists, so a role, a glyph or a width the sheet does not name does not compile.

There are three sheets. `SHEET` is the sheet as written, chosen for a dark page, in Claude Code's dark theme: its inactive grey (246) for the quiet inks, its suggestion blue-violet (147) for the accent and the working mark, Claude orange (173) for what waits on you, its error pink (204) for a failure, its warning yellow (214) for a stale reading and a grey chip (239) behind the active tab and the picked bot's tile. `DARK` is `SHEET` unchanged. `LIGHT` starts from `SHEET` and takes Claude's warm day palette for the inks a light page needs darker: near-black ink for the accent, a warm mid grey for the quiet inks and the working mark, deepened clay for what waits on you, a warm red for a failure, ochre for a stale reading and a light warm chip with near-black ink on it. Every role, glyph, width and surface pair is shared. `sheet_for` in `sheet.rs` picks the sheet a `ThemeName` from `look.rs` draws with. The system theme follows the page the terminal reported, `LIGHT` on a light page and `SHEET` on a dark one or on silence, and Mono draws `SHEET` with every colour dropped.

The sheet is a `const`, so no file is read at run time. There is no parse of a value and no start-up error, and a bad value fails the build at the line that holds it. `Theme::look()` returns the one look a frame draws with. The tier it draws at is read once at start: `COLORTERM` naming `truecolor` or `24bit` gives the 24-bit values, a `TERM` holding `256color` gives the indexed ones and every other terminal gets the 16 words. The start also asks the terminal for its background with an OSC 11 query, so the look can take the light pairs or the dark ones (section 3.3).

---

## 2. CHANGE A LOOK

Every change starts in `sheet.rs`, which holds one line per entry. Change the value, look at it in the gallery, then rewrite what the change moved. Each case below is one line.

### 2.1 A colour

1. Find the ink under `colors` in `src/style/sheet.rs`. The line `dim: tiers(DEFAULT, idx(246), hex("#999999")),` becomes `dim: tiers(DEFAULT, idx(246), hex("#a8a8a8")),`.
2. Every role drawn in `Dim` follows, because a role names an ink and never a value. `tab`, `pane_rule`, `divider`, `row_closed`, `row_meta`, `tile`, `composer_rule`, `hint`, `footer`, `panel_sending`, `md_bullet` and `code_comment` read `Dim` today.

See the result in every component:

```bash
cargo test -q --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery -- --nocapture
```

The run prints all 36 components in all 161 states with colour, and writes the same frames under the target folder so two runs can be compared.

### 2.2 A weight

`tab_active: role(Text).bold(),` becomes `role(Text).dim16(),`. The weight methods are `bold`, `dim`, `italic`, `underlined` and `reversed`, and each has a `16` form such as `bold16`, which adds the weight at the 16-colour tier only.

### 2.3 A column width

`chat_detail_label: 13,` becomes `16,`, then run the gallery. Only a width that the drawing code reads by itself belongs in `spacing`. A size the key logic also reads stays in `metrics.rs` (section 4).

### 2.4 A glyph

`focus_mark: glyph("❯", ">"),` becomes `glyph("›", ">"),`. The first argument is the glyph a Unicode terminal draws and the second is its ASCII stand-in.

### 2.5 A slip

A bad hex, a missing or unknown field, an unknown ink and an unknown weight are a compile error at the line that holds them. A bad hex fails while the constant is evaluated, with `a colour is #RRGGBB, with hex digits only` reported at the `hex(...)` call.

A glyph wider than one cell or a stand-in with a non-ASCII byte compiles, and the sheet's own tests name the key:

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib sheet_
```

- `sheet_glyphs_are_one_cell` names a glyph that draws wider or narrower than one cell.
- `sheet_stand_ins_are_ascii` names a stand-in that holds a byte at or above 0x80, or the wrong number of characters.

The same filter runs two tests of the Mono rule, `sheet_mono_holds_no_colour` and `sheet_mono_keeps_the_16_colour_weights`, which hold that Mono drops every colour and background and keeps every weight. It also runs `colors_match_the_sheet_inks`, which proves `Theme::colors()` reads the inks at the 16-colour tier and resets all thirteen under Mono.

A key that nothing draws fails in the gallery. `every_key_reaches_a_cell` changes one key of a copy of the sheet at a time and fails with the name of every key that moves no cell of any state.

### 2.6 Keep the change

A colour or a weight changes the cells of a frame, so the golden is rewritten on purpose:

```bash
BOTS_GOLDEN_WRITE=1 cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test golden
git diff
```

The golden records each frame's rows and then the styled run of every row, so a colour or a weight that moved fails it even where the symbols stay the same. Read `git diff` of `tests/golden/` for the cells and the runs that changed, and keep the rewrite in a diff of its own.

A glyph or a column width also moves the frame documents under `design/`:

```bash
bash .skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh
```

The script turns the frame comparisons into writes, copies each document over the source document it mirrors, then runs those tests plain and prints `still failing: <name>` for each one that is red. It never runs in CI, because a writer in a check would make a design regression pass as a rewrite.

The script does not own a test that spells a glyph or a width in its own assertion. Those tests are the lines it names at the end of its run, and each one is yours to change. Rewrite the golden afterwards, in its own diff.

### 2.7 See it in the app

```bash
cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
node .skilled/bin/bots.cjs ui
```

The `bots ui` verb runs the built binary, and it refuses with `ui-not-built` while `target/release/bots-ui` is missing.

---

## 3. THE MODEL

### 3.1 Inks

An ink is a `Colour`, which holds a `Color` for each of the three tiers: `c16` for the 16 terminal words, `c256` for the 256-colour table and `rgb` for 24-bit colour. One name can then draw on a plain terminal and a rich one.

A value is a terminal word such as `CYAN`, `DEFAULT` for the reader's own foreground, `idx(n)` for the 256 table or `hex("#rrggbb")`. The builders are `const fn`, so a value is checked while the crate builds.

`word` and `idx` set all three tiers to the same value, and `hex` sets all three to a 24-bit value, so a tier that cannot take truecolor receives that value and the terminal decides what to draw. `tiers(c16, c256, rgb)` is the builder for a colour that must differ per tier.

There are 21 inks. Thirteen carry a meaning: `text`, `dim`, `accent`, `stale`, `error`, the seven run states and `unknown`. Two carry a bot's initial tile: `tile_ink` and `tile_band`. Four colour a fenced code block: `code`, `keyword`, `literal` and `added`. Two carry the active tab's chip: `tab_ink` and `tab_fill`, and the 16-colour tier leaves both to the terminal, so the tab draws in reverse there. The operator's turn carries no ink of its own, because `turn_text` is `role(Text)` on the page.

### 3.2 Roles

A `Role` is four things: the ink it draws in, the ink behind it, the weights it adds at every tier and the weights it adds at the 16-colour tier only.

- `role(ink)` is one ink with no background and no weights.
- `bold`, `dim`, `italic`, `underlined` and `reversed` add a weight at every tier. The same five with `16` add it at the 16-colour tier only.
- `on(ink)` draws the part on a background ink.
- `on_top()` takes no ink, so the role patches the colours of what it lies on. `row_selected` is `on_top().bold()`, which is how a selected row keeps the ink of the row beneath it and gains only the weight. `selection` is `on_top().reversed()`, so the cells an in-app selection covers swap their own ink and background, which reads in every theme and in Mono.

The 16-colour weights exist because a colour alone cannot carry a meaning at that tier. A role that has to stay apart from its neighbour adds bold or reverse video there as well, and Mono keeps both weight sets so the same meaning survives with no colour at all.

### 3.3 Surfaces

A surface is a plane a part draws on. There are four: the frame's chrome, a raised docked panel, a row or run of cells the operator picked out and an open ask. No part paints the chrome fill any more. The tab strip and the status bar draw on the page, and the active tab's chip is their only fill. Every list pane stands on the page inside its rule, and the chat pane stands open on the page with no rule. The sheet holds a surface pair for chrome, raised and selection, a fill and the inks chosen against it, because a fill changes what every ink over it can hold. The ask draws through the chrome pair, so a question keeps the frame's own colours rather than inventing a fourth fill.

A part names the plane and never a colour. `Look::on(surface)` returns the look scoped to that plane, and a role drawn under it takes the pair's fill behind it and the pair's ink for every ink that carries a meaning, so a state keeps its contrast on any fill. The inks that are the sheet's own art, such as a tile's letter or a code span, keep their sheet ink, and a role that names its own background keeps it. A later `on` replaces an earlier one, so the innermost plane a part is drawn on decides the fill under it.

A surface draws only where the terminal can hold a background: at 256 colours and at truecolor, never at the 16-colour tier, under Mono or in an `--ascii` frame. Where it does not draw, the frame keeps the style it had.

A terminal can report either background at start, so both pair sets ship with the sheet, one for each polarity. The start asks for it with an OSC 11 query and waits up to 200 ms for the answer before the first frame. A reply whose luminance is 0.18 or above picks the light pairs, a page below that picks the dark ones and silence picks dark. A reply that misses the window is swallowed rather than typed into the screen. Under the same conditions the screen turns on the terminal's mode-2031 colour-scheme reports, and each report redraws the frame for the polarity it names, keeping the start-up page where it lies on that side. `BOTS_NO_BG_QUERY=1` skips the query, and `--theme dark` or `--theme light` overrides what the terminal reported.

### 3.4 Tiers, backgrounds and Mono

`Look::role(|roles| roles.tab_active)` takes the tier's value out of the ink, then adds `weights` at every tier and `weights16` at the 16-colour tier. `Tier` has three values: `C16`, `C256` and `Rgb`.

A part that needs a background asks the look for it rather than testing the tier. `Look::filled(role)` is true while the background a role names draws at this tier and `Look::banded(role)` while that background survives an ASCII frame, so a bot's initial keeps its grey tile and the active tab keeps its chip where the terminal has them. Both are false under Mono. `banded` is false in an ASCII frame as well. The operator's turn names no background, so the accent bar `▎` in front of each of its lines is what names the turn at every tier.

Mono is a rule and not a table. Under `--mono`, which the binary also sets when `NO_COLOR` is set to a value that is not empty or when `TERM` is `dumb`, the style is built again with both weight sets and no colour and no background. This happens after the sheet is resolved, so no value in the sheet can put a colour back.

### 3.5 ASCII and the stand-ins

`look.glyph(|glyphs| glyphs.focus_mark)` returns the glyph, or its `stand_in` under `--ascii`.

A glyph is exactly one cell. A Nerd Font icon draws only under `--nerd-font`, and without the flag or in an `--ascii` frame it draws nothing. A stand-in is one ASCII character, and `ellipsis` is the one stand-in of three characters, because `clip` measures the ellipsis to decide where it cuts. That measurement is why the three dots stay three.

The per-site choices are not the last word. `ascii::ascii_symbol` is the last pass of an ASCII frame and maps every symbol still at or above 0x80, so a payload or a border cannot put one on the screen. Each fallback is itself ASCII, so one pass is enough.

### 3.6 A web link

`Look::linked(true)` records what the environment learned about the terminal, and `Look::links()` answers whether a web link may carry an OSC 8 pair. The bit records the environment alone, so the pair is written when `TERM_PROGRAM` is `Orca`, `iTerm.app`, `WezTerm` or `ghostty` and the frame is neither Mono nor an `--ascii` frame.

A chat reply, a detail page and the detail column wrap an `http` or an `https` address in one pair, so a click opens its target. Any other scheme is never wrapped.

### 3.7 The closed lists

`Inks`, `Roles`, `Glyphs`, `Borders` and `Spacing` are closed lists, and a missing or unknown entry does not compile. The resolver names the field, `|roles| roles.tab_active`, so there is no lookup by string and no enum of roles. Adding a role is its field in `Roles` and its line in `sheet.rs`.

A new `BorderKind` also needs its arm in `Look::panel_box`, which names every kind the sheet holds, so a new border cannot reach a panel without a shape of its own.

### 3.8 Words are not style

A sentence, a label and a key label stay in the file that holds them. A glyph inside a sentence that `state`, `layout` or `keys` builds stays in that sentence, so the ASCII pass draws the same cells it drew before. The sheet decides a look, and a word is not a look.

---

## 4. SIZES THE KEYS READ

`metrics.rs` holds the sizes that stay in Rust rather than in the sheet, because the key logic reads them as well as the drawing code. A width the keys measure with has to move with the key that reads it.

| Constant | Value | What it measures |
|---|---|---|
| `MIN_COLS` | 24 | The narrowest frame the shell draws. |
| `MIN_ROWS` | 8 | The shortest frame the shell draws. |
| `CHROME_ROWS` | 2 | The rows the two bands around the body take, the tab strip and the status bar. |
| `BODY_MARGIN` | 1 | The page columns at each side of the body, so a pane's rule never sits on the terminal's edge. |
| `SIDEBAR_FROM` | 132 | The width from which the frame draws the bots sidebar beside the pane. |
| `COMPACT_COLUMN_FROM` | 107 | The width from which the frame draws the compact one-line bots column, below `SIDEBAR_FROM`. |
| `COMPACT_COLUMN_WIDTH` | 6 | The compact column's columns, its rule included. |
| `SIDEBAR_WIDTH` | 30 | The columns the bots pane takes at the body's left edge, its rule included. |
| `SIDEBAR_LIST` | 48 | The columns a list keeps beside the sidebar. |
| `DETAIL_FROM` | 98 | The main region's width from which a list tab draws its detail in a pane beside the list, a 100-column terminal less the body's margins. |
| `WIDE` | 120 | The width from which the detail column shows. |
| `DETAIL_BAND` | 48 | The columns the detail column and its rule took, which `DETAIL_WIDTH` counts from. |
| `DETAIL_WIDTH` | 47 | The columns a detail line is cut to. |
| `DOCK_FROM_ROWS` | 28 | The text rows inside a pane's rules from which a narrow list tab docks four detail lines at the pane's foot. |
| `DOCK_ROWS` | 6 | The rows a dock takes, its rule, four lines and the blank row under them. |
| `DOCK_LINES` | 4 | The detail lines a dock holds. |
| `PANEL_MAX_COLS` | 100 | A panel's widest width. |
| `PANEL_MARGIN` | 2 | The columns a panel gives up to the body. |
| `PANEL_PADDING` | 1 | The columns of padding inside a panel border. |
| `PROMPT_MAX_ROWS` | 17 | The rows a prompt covered at its tallest. |
| `PROMPT_LABEL` | 9 | The columns a prompt field's key took. |
| `ROUTINE_LINES` | 4 | The display lines one routine takes. |
| `COMPOSER_FRAMED_ROWS` | 9 | The pane's text rows from which the composer draws its rounded frame and the status line under it. |
| `CHAT_ASK_ROWS` | 28 | The body rows from which the chat pane folds its bot's open ask above the composer. |
| `COMPOSER_MAX_ROWS` | 6 | The rows the composer grows to at most. |
| `HELP_CELL` | 24 | The columns one help label holds. |
| `HELP_DESCRIPTION_MIN` | 16 | The fewest columns a key's description keeps beside its cell before it moves under the key. |

These sizes stay out of the sheet because the key logic reads them. A size the keys measure with has to move with the key that measures it. A wrong value here changes what a key does and not only what a frame shows, so such a change needs its own test. Seventeen of the twenty-seven are named in `state/` beside the key logic. The rest are read by `layout/` and by the drawing code that calls it, except `ROUTINE_LINES`, which only the gallery reads, so a key pages through the same value the frame draws. Three of them are read by no code today: `DETAIL_BAND`, `PROMPT_MAX_ROWS` and `PROMPT_LABEL` outlived the frame that measured with them, so a change to one of those three moves nothing on the screen. `PANEL_PADDING` is also read by `Look::panel_box`, so a border's padding and the arithmetic that stands in for it cannot drift apart. The `state/` module names `style::metrics` and `style::look::ThemeName` and nothing else of `style`, so no ink, role or glyph reaches the state.

The indent is not a key. `components/activity_row.rs` writes a four-space indent into the rows under a run's name and `components/composer.rs` writes a two-space one into every draft row after the first. The transcript's text column takes two cells for the turn's mark and the viewer takes a two-column body margin, both in `layout/chat.rs`. `layout::chat::chat_text_lines` wraps a turn to that column, which decides how many lines the turn takes and so how far a key scrolls. A key in the sheet would change some of those places and not others, and no test would see the half it missed. Changing the indent is a code change with its tests.

---

## 5. DIRECTORY TREE

```text
style/
├── ascii.rs      # the last ASCII pass's symbol table
├── look.rs       # the sheet's types, their const builders and the resolver
├── metrics.rs    # the sizes the drawing code and the key logic both read
├── mod.rs        # the theme, the palette and the Mono rule
├── sheet.rs      # the values: inks, roles, glyphs, spinner frames, borders, column widths and surface pairs
└── README.md
```

The folder is flat and holds no subfolder.

---

## 6. KEY FILES

| File | Responsibility |
|---|---|
| `sheet.rs` | `SHEET`, the system sheet: its `colors`, `roles`, `glyphs`, `spinner`, `borders`, `spacing` and `surfaces` blocks. `DARK` and `LIGHT`, the two theme sheets built from it, and `sheet_for`, which picks a theme's sheet. Its tests sweep every glyph and every role. |
| `look.rs` | The types: `Colour`, `Ink`, `Inks`, `Role`, `Roles`, `Glyph`, `Glyphs`, `Frames`, `BorderKind`, `Borders`, `Spacing`, `Sheet`, `ThemeName`, `Tier`, `Polarity`, `Surface`, `Pair`, `PairSet`, `Surfaces`, `Ground` and `Look`. The 17 colour constants and `PLAIN`. The builders `idx`, `hex`, `tiers`, `role`, `on_top` and `glyph`, plus the weight and background methods on `Role`. The resolver `Look::new`, `grounded`, `on`, `asking`, `held`, `stilled`, `linked`, `links`, `surfaces`, `fill`, `stands_on`, `surface_style`, `role`, `filled`, `banded`, `glyph`, `spinner`, `spacing` and `panel_box`. |
| `metrics.rs` | The 27 frame sizes the key logic reads beside the drawing code (section 4). |
| `mod.rs` | `Theme` with its `mono`, `ascii`, `tier`, `name`, `ground`, `links` and `still` fields. The methods `Theme::new`, `Theme::with_name`, `Theme::draws_mono`, `Theme::look` and `Theme::colors`. `Colors`, the 13-colour palette with `Colors::all`. `NO_COLOUR`, the palette a Mono screen draws. |
| `ascii.rs` | `ascii_symbol`, the last ASCII pass of a frame, with its fallback table. |

---

## 7. BOUNDARIES

| Boundary | Rule |
|---|---|
| Values | Only `sheet.rs` holds a value. A file that draws may not spell a colour, a weight, a border or a glyph, and `components_hold_no_look` fails on the first one that does. |
| Surfaces | A part names the plane it draws on and never a fill. `Look::on(surface)` supplies the pair's fill and its inks, and a part that paints a whole rectangle asks `surface_style`. |
| Imports | `style/` names only `crate::Options` from the crate, through the `lib` row of the import table. The `state/` module names `style::metrics` and `style::look::ThemeName` alone. |
| Exports | `SHEET`, `Look`, `Theme`, `Colors` and the metric constants. A screen asks the theme for a look and passes `&Look` to the components under it. |
| Run time | The sheet is a `const`. No path is opened, no value is parsed and no start-up error exists. |
| Words | A sentence, a label and a key label stay in the file that holds them, so the sheet holds no word of the app. |

`Look` borrows the sheet as `&'static Sheet` and copies the tier, the flags and the plane it is scoped to, so a frame can hand the same look to every component without a clone and without a lookup.

---

## 8. VALIDATION

Run from the repository root.

```bash
cargo fmt --check --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib sheet_
cargo test -q --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery -- --nocapture
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test golden
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test architecture
```

| Check | What it proves |
|---|---|
| `--lib sheet_` | Every glyph draws one cell. Every stand-in is ASCII and the right length. Mono holds no colour and keeps the 16-colour weights. `Theme::colors()` reads the sheet. |
| `--test gallery` | Every component draws every state. Every drawn state stays inside its area. Every key of the sheet moves a cell of some state. |
| `--test golden` | Every cell and every styled run of the recorded frames, so a colour, a weight, a glyph or a width cannot move unnoticed. |
| `--test architecture` | The import table holds. No drawing file spells a look of its own. |

The library's own tests beside the resolver hold the surfaces and the link bit. Every ink on every surface at 256 colours and at truecolor draws the pair's fill and none falls back to the terminal's own foreground. A 16-colour, Mono or ASCII look draws no fill and leaves every role where it was. One pair under its contrast takes the whole set down. A page lands on the light side from a luminance of 0.18. A link needs the terminal's bit and a frame that can carry it.

Expected result: each command exits 0, and the gallery's `-- --nocapture` run prints the component names above their frames.

---

## 9. RELATED

- [`../README.md`](../README.md) the modules of the bots-ui binary
- [`../../README.md`](../../README.md) the crate: build, run, keys and exit codes
- [`../screens/README.md`](../screens/README.md) the screens that build a look and hand it to the components
- [`../../design/README.md`](../../design/README.md) the frame fixtures the frame tests read, with `write-frames.sh` beside them
- [`ui-architecture.md`](../../../../../../../specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md) the style model this folder builds
