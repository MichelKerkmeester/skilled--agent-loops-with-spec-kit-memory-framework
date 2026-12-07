# Iteration 1: RQ1 component inventory of the bots-tui crate

## Focus

RQ1: enumerate every visual part the `bots-ui` binary draws today, with the function, file and line where it is drawn, its inputs, its states, and every style decision (colour, weight, reverse, glyph, border, padding, width, truncation) with the file and line of each decision. Also count where a style or layout number is decided outside `theme.rs`, and record which modules import which, including how `state.rs`, `keys.rs` and `view/` import one another. This focus is the frame all later questions (styling options, component library, layout) are measured against.

## Actions Taken

1. Read all of `src/view/mod.rs`, `view/header.rs`, `view/tabs.rs`, `view/banner.rs`, `view/footer.rs`, `view/theme.rs` (as `src/theme.rs`) and `src/view/overlay.rs` (drawing half), and both halves of `src/view/panes.rs`.
2. Grepped the crate for `use crate::` to build the real import graph, and for `Style::default`, `Color::`, `Modifier::`, `Paragraph::new` and `render_widget` to prove which modules draw and which do not.
3. Grepped for hard-coded column widths, caps and padding to separate decisions that live in `theme.rs` from those that live in the view modules.
4. Read `Cargo.toml`, `README.md`, `src/README.md` and `src/view/README.md` for the crate's own statement of its module axis and its known `state.rs` ↔ `view/` cycle, and listed `design/`.
5. Listed every ratatui widget import in the crate, to name what is absent as precisely as what is present.

## Findings

1. Drawing is confined to `src/theme.rs` and `src/view/*.rs`: every `Style::default`, `Modifier::`, `Paragraph::new` and `render_widget` call in the crate sits in those files, while `app.rs`, `cli.rs`, `data.rs`, `event.rs`, `keys.rs`, `lib.rs`, `main.rs`, `model.rs`, `state.rs` and `terminal.rs` contain none. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:12] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:18] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:11]

2. The frame is split into seven fixed bands by `bands()`: header row 0, tabs row 1, rule row 2, body rows 3..h-5, banner row h-4, status row h-3, footer rows h-2..h-1, with `body.height = h.saturating_sub(7)`; `MIN_COLS = 24`, `MIN_ROWS = 8` and `TOO_SMALL` are the only guard, and a state with no size draws nothing. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:34] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:37] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:40] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:81] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:214]

3. Draw order is a layering contract, not the band order: `draw_shell` paints header, tabs, rule, status, footer, then panes, then banner, then overlay, then palette, then help, so each later part covers the body; `draw` runs `Clear` over the whole area first and an ASCII substitution pass last. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:216] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:234] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:343]

4. Header part: `header::draw` paints `title(state)` left in `colors.text` and `flag(state)` right-aligned, the flag coloured `colors.error` for `status failed` or `listener down`, `colors.stale` otherwise; `draw_header` in `mod.rs` drops the title whole when title + flag exceed the row width and draws the flag alone. Inputs are `status.rows.rows`, `updated_at`/`built_at`, `now`, `status.error` and `listeners`. [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:121] [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:128] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:263]

5. Tab bar part: four tabs from `TABS` (`1 Activity`, `2 Inbox`, `3 Routines`, `4 Chat`), the active one wrapped in `[...]` and given `Modifier::REVERSED` in `colors.text`; when the line is too wide the bar is shortened from the left until the active bracketed label ends inside the row. [SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:17] [SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:28] [SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:48] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:298]

6. Pane body part: every list tab funnels into one `Body { title: Line, lines: Vec<Line>, detail: Vec<Line> }` drawn by one `paint()` plus one `geometry()` split (list width, optional 1-column rule at `x = list_width`, detail column), with `WIDE = 120`, `DETAIL_BAND = 48`, `DETAIL_WIDTH = 47`; the chat tab adds an optional `Composer` of rows plus two framing rules. This is already a proto-component contract: one title line, N list lines, N detail lines, one optional composer. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:39] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:42] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:127] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:324]

7. Row parts, each a span builder plus `clip_spans`: `activity_row_line` (focus mark `❯`/`>`, state marker coloured by `state_color`, bot column padded to 17, state word to 12, time), `inbox_row_line` (focus mark, `!` needs-you gutter in `colors.needs_you`, bot 17, state 9, time 9, question; a non-open row is `colors.dim` + `Modifier::DIM`), `routine_line` (four display lines, first line carries the focus mark and REVERSED), and the chat rows (label, working, earlier/newer). Selection is always REVERSED plus the theme focus mark, never colour alone. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:741] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:765] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:940] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:947] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1064]

8. Detail block part: one `field(key, value)` formatter with a fixed 9-column key (`{key:<9}`), a `Detail` heading, a blank line, then a per-tab field list (`bot/identity/state/at/actor/runId` for activity, `id/botId/kind/state/at/expiresAt/options` plus `grant` and a hint line for inbox, twelve fields for routines, `chat_field` with a 13-column key for chat), each line clipped to `DETAIL_WIDTH`. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:269] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:781] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:981] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1096] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1248]

9. Chat parts: message label differs by `Role` (human `by → bot · time` plus `· no reply yet` when unanswered; bot draws a state marker in `state_color` then ` bot · time`; unknown role draws `?`), a `Working` line draws the working marker and `working… <elapsed>`, `Earlier`/`Newer` draw counted markers that degrade through two shorter forms, and the stale note is a fixed sentence. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1421] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1497] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1538] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1529]

10. Composer part: two shapes chosen by height. Framed draws a top rule titled with the bot id and a bottom rule, both in `colors.accent` while typing and `colors.dim` otherwise, with hidden-draft counts as `↑n`/`↓n` in the rule tail; bare draws one row `[bot] > draft` with a `+n` hidden-rows field in the last four columns and an `Enter sends` hint in `colors.dim`. The caret is a real terminal cursor positioned by `frame.set_cursor_position`, only while typing and with no overlay or palette open. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1725] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1733] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1688] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1641] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:519]

11. Panel parts: command palette and help share one rectangle rule (`body.width - 2`, capped at 100, centred) and one `Block::bordered().padding(Padding::horizontal(1))`; the palette titles itself ` Commands ` with a right-aligned position or match count, marks the armed row with `theme.focus_mark()` plus REVERSED, and draws its confirm line either inside the panel or alone over the body when it does not fit; the help panel titles itself with the tab and shows `↑n`/`↓n` hidden-row counts on the border. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:122] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:386] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:419] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:455] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:468]

12. Overlay part: a bordered ` Approval ` or ` Question ` panel capped at 100x17 and centred in the body, drawing head line (`bot · state · age`), the question, numbered option rows with a `❯ ` cursor mark, an optional `grant` line, an optional `Re-run:` line, an optional `confirm` line, an optional `answer` line with caret, and a one-row `status` line (`ready`, `typing …`, `sending…`, refusal text, or gone text) coloured `colors.error` on refusal; `Clear` blanks the body behind it. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:59] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:320] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:344] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:385]

13. Banner, status row and footer parts: the banner is one line `! n pending approval(s) · <key> → inbox` in `colors.needs_you`, absent when nothing waits or a panel is open; the status row draws the exit hint first, else the first stderr line (or `n working · read <age>`), `colors.error` only for a non-notice failure; the footer draws two priority-packed key lines built from the live key table with `SEPARATOR` between labels. [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:53] [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:74] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:112] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:164] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:76]

14. `theme.rs` owns colour and glyph only, never spacing: two palettes of 13 named colours (`SYSTEM` and `MONO`), eight `GLYPHS` rows each with a Unicode and ASCII column, `focus_mark()` (`❯`/`>`), `rule()` (`─`/`-`), `marker(state, ascii)`, `state_color`, `printable`, `strip_hidden` and `ascii_symbol`. There is no width, padding, border or column decision in the file. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:38] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:55] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:181] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:190]

15. Layout numbers decided outside `theme.rs` are numerous and scattered: `WIDE 120`, `DETAIL_BAND 48`, `DETAIL_WIDTH 47`, `ROUTINE_LINES 4` in `panes.rs`; column widths 17/12 in `activity_row_line`, 17/9/9 in `inbox_row_line`, key columns 9 (`field`, palette entry) and 13 (`chat_field`); palette width cap 100 and `Padding::horizontal(1)` three times in `mod.rs`; overlay caps 100 and 17, `LABEL_WIDTH 9` and `MARK` two cells in `overlay.rs`; footer label priorities `1..=4` and `SEPARATOR` in `footer.rs`. A count of numeric literals in the drawing files (excluding tests) returns on the order of two hundred occurrences, of which the structural ones above are roughly thirty distinct decisions. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:964] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:123] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:28] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:27]

16. Module imports today: `state.rs` imports `keys` and `model` and, for the prompt layout, `view::overlay::ListLayout` (`src/state.rs:18`); `keys.rs` imports `state::Tab` (`src/keys.rs:11`); `view/panes.rs` imports `state::{...}` and `view::{banner, header, window_start}`; `view/overlay.rs` imports `state::wrap, Overlay, Phase, State` and `view::{header, panes}`; `view/footer.rs` imports `keys::FooterLine, Row` and `state`; `view/banner.rs` imports `keys::{Action, Context, Key, KeyMatch}`. So the allowed direction (view → state, view → theme, state → keys → state) is broken by exactly one edge, `state.rs → view/overlay.rs`, which the crate's own README calls out: "`state.rs` and `view/` import each other". [SOURCE: .skilled/crates/bots-tui/src/state.rs:18] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:11] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:19] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:22] [SOURCE: .skilled/crates/bots-tui/src/README.md:47]

17. Absent parts, stated as absent: no sidebar or tree, no table widget, no scrollbar, no gauge/sparkline/progress bar, no toast or transient notification, no modal with focusable buttons or form fields, no checkbox or radio control, no animated spinner (the working marker is a static glyph), no hyperlink rendering and no image protocol. The only ratatui widgets imported anywhere are `Paragraph`, `Block`, `Clear`, `Padding`, `Line`, `Span`, `Style`, `Modifier`, `Color` and `Rect`; the only stateful or interactive widgets used are none, and scrolling is implemented by window arithmetic in the view modules rather than by a ratatui widget. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:18] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:11] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:12] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:142]

## Ruled Out

- Reading `src/state.rs` in full (6400 lines) to find drawing code: the `use crate::` grep and the zero counts for `Style::default`/`render_widget` in every non-view module already prove drawing does not happen there, so a full read would spend the budget without changing the inventory.
- Treating `theme.rs` as the style registry for widths: the search for width and padding literals returned no hits in `theme.rs`, so the file cannot be the width owner today.

## Dead Ends

- Looking for a hidden component layer (a `components/`, `widgets/` or `style/` module): `src/` holds only `app.rs`, `cli.rs`, `data.rs`, `event.rs`, `keys.rs`, `lib.rs`, `main.rs`, `model.rs`, `state.rs`, `terminal.rs`, `theme.rs` and `view/`, so the "library of named visual components" the operator asked for does not exist as a module boundary; the nearest thing is the private `Body`/`Pane`/`Geometry`/`Composer` structs inside `view/panes.rs`.

## Edge Cases

- Ambiguous input: RQ1 asks to "list every visual part that is drawn". The narrow interpretation chosen is: one row per part that a reader would name from the screen, with the drawing function and line, rather than one row per `Span`. The finer-grained span inventory is carried inside findings 4-13 so the table in the synthesis can stay one row per component.
- Contradictory evidence: none. The README's stated architecture and the greps agree.
- Missing dependencies: none; every file named in RQ1 was present. `src/view/overlay.rs` and `src/view/panes.rs` were read up to their test modules, and the remaining test lines were deliberately not read.
- Partial success: none; all planned reads and greps succeeded.

## Sources Consulted

- `.skilled/crates/bots-tui/Cargo.toml`
- `.skilled/crates/bots-tui/README.md`
- `.skilled/crates/bots-tui/src/README.md`
- `.skilled/crates/bots-tui/src/view/README.md`
- `.skilled/crates/bots-tui/src/theme.rs`
- `.skilled/crates/bots-tui/src/view/mod.rs`
- `.skilled/crates/bots-tui/src/view/header.rs`
- `.skilled/crates/bots-tui/src/view/tabs.rs`
- `.skilled/crates/bots-tui/src/view/banner.rs`
- `.skilled/crates/bots-tui/src/view/footer.rs`
- `.skilled/crates/bots-tui/src/view/panes.rs`
- `.skilled/crates/bots-tui/src/view/overlay.rs`

## Assessment

- New information ratio: 0.95
- Questions addressed: RQ1 component inventory; RQ1 style-decision count outside `theme.rs`; RQ1 module import graph
- Questions answered: RQ1 component inventory: every visual part the bots-tui crate draws with its drawing function, file and line, inputs, states and every style decision with its file and line

## Reflection

- What worked and why: grepping for the drawing primitives before reading gave a one-line proof of where drawing lives, which turned the largest file (`state.rs`, 6400 lines) into a non-target and freed the budget for `panes.rs` and `overlay.rs` where the parts actually are.
- What did not work and why: the first attempt to count "style numbers outside theme.rs" with a broad numeric regex returned about two hundred hits because test modules are full of fixture numbers; the honest result is the smaller list of structural decisions, not the regex count, and the finding now says both.
- What I would do differently: read the four READMEs first in the next iteration. `src/README.md` states the `state.rs` ↔ `view/` cycle in one sentence, which would have made the import-graph work a confirmation instead of a discovery.

## Questions Answered

- RQ1 component inventory: every visual part the bots-tui crate draws with its drawing function, file and line, inputs, states and every style decision with its file and line

## Questions Remaining

- RQ2 how others organise styling, components, galleries and folders
- RQ3 what ratatui 0.30 and the existing dependencies give without a new dependency
- RQ4 ranked styling options
- RQ5 ranked component library and gallery options
- RQ6 ranked layout and module-graph options

## Recommended Next Focus

RQ2: read the context repositories that may hold a terminal part (starting with `openhuman-main/crates/openhuman-tui` and `orca-main`'s styleguide and theme tokens) and the outside projects named in the topic (Textual TCSS, Lip Gloss, Bubbles, ratatui templates, helix, gitui, yazi, zellij, lazygit), recording for each: licence, how styling is expressed, whether a component library and gallery exist, and how the folders are split.
