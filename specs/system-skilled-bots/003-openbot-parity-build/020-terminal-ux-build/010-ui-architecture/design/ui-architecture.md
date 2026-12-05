---
title: "Design: the style sheet, the component library and the module layout of bots-ui"
description: "One readable Rust style sheet with named roles, a library of 29 named components with a gallery and a folder layout with one import direction for the bots-ui terminal app, built in two cuts, with the move map, the golden that proves nothing changed and the migration steps."
trigger_phrases:
  - "bots ui architecture design"
  - "bots ui style sheet"
  - "bots ui component library design"
importance_tier: "important"
contextType: "implementation"
version: 3.0.0.0
---

# The style sheet, the component library and the module layout of bots-ui

The operator asked on 2026-12-02: "Ps we need it easy to style the html / css of our terminal app, and also have proper component library of visual components used in terminal app". There is no HTML or CSS, so this design gives the same ease: one file that reads like a stylesheet and decides how things look, one named component per visual part with a gallery, and a layout of files a newcomer reads without a guide. No drawn cell and no key changes. It is built in two cuts. Cut 1 delivers the style sheet, the components, the screens and the gallery before 020.009 restyles the app. Cut 2 splits `state.rs`, `keys.rs` and `cli.rs` later. Nothing is built until the last line reads Met.

This is the third version. It answers the two reviews of 2026-12-03 and the coordinator's rulings on them, section 20.

---

## 1. INPUTS AND BASE

- Crate (CR): `.skilled/crates/bots-tui`. `S` is `CR/src` and `T` is `CR/tests`. Line numbers are read at `89f7aad26d9`, where no product file differs from `b4ee6a8b259`, and rechecked at `ed305736dc5` for this version.
- Research: `research/research.md`.
- Surveys of stage 2, the inputs of the build briefs: `scratch/survey/state.md` (every item and test of `S/state.rs` with its range and callers), `scratch/survey/style.md` (389 style decisions, one per line), `scratch/survey/tests.md` (every test's imports, the drawn states and every source of time) and `scratch/survey/rows-a.md` with `rows-b.md` (what each 020 row names). Checked by script on 2026-12-03: 389 of 389 quoted values stand on their line, and all 167 top-level items of `S/state.rs` found by a second parser have the same range in `state.md`.
- Redesign this must carry: 020.009's `design/visual-spec.md` at `1abef0280c0` in WT 639, read only. It may still change.
- 019.003 edits this crate first (its `plan.md` lines 164 to 175 in WT 642): PF-01 (`terminal.rs`, `app.rs`, `event.rs`, `tests/pty_smoke.rs`), PF-06 (`state.rs`, `data.rs`, `cli.rs`, `app.rs`, `tests/fixtures/bots`), PF-12 (`event.rs`), PF-13 (`cli.rs`), PF-15 (`tests/fixtures/bots`, `tests/answer_flow/quit.rs`). Section 11 says how the map survives.

Measured on this machine on 2026-12-03 in scratch copies of the crate, load 3.7 to 6.3, one run each unless a second is named. The three prototype rows were taken in throwaway copies in the session scratch folder of stage 2, which were not kept, so they are estimates until the build measures them again: the golden at C1-03, the hex error at C1-22 and the frame writer at C1-28:

| What | Result |
|------|--------|
| Release build of every crate, registry warm | 6.2 s |
| Release build after one changed colour in `theme.rs` | 2.2 s |
| Debug build after the same change | 0.5 s |
| `cargo test --test panes`, changed colour, build and 70 tests | 0.9 s, of which 0.15 s are the tests |
| Prototype golden: 16 frame states at 3 sizes in 3 modes, 144 frames | 0.13 s and 0.15 s in two runs, 245,627 bytes, 7,369 bytes compressed |
| A `const fn hex` given `"#80808g"` in a `const` item, rustc 1.92 | compile error `evaluation panicked: a colour is #RRGGBB, with hex digits only`, pointing at the line |
| Prototype frame writer, scheduled glyph `○` changed to `◌` in `theme.rs` (section 8.2) | the writer wrote 3 frame rows. After it, 4 test lines in `tests/` and 2 in the unit tests of `theme.rs` still spelled `○`. With those 4 changed, `panes`, `chat`, `answer_flow` and `end_to_end` passed |

---

## 2. DECISIONS

| ID | Decision | Why |
|----|----------|-----|
| DA-1 | The look lives in one Rust file, `S/style/sheet.rs`, written to read like a stylesheet: one line per role, colours as words, `idx(n)` or `hex("#rrggbb")`, glyphs typed as themselves, comments allowed. Components name roles and nothing else. A plain JSON file stays the operator's alternative (5.2) | The operator rebuilds either way, a Rust sheet fails at compile time and cannot ship broken, and the JSON file can be added in one step later because components only see the resolved look (coordinator ruling 2) |
| DA-2 | Nothing is read from a path at run time and there is no new flag | A rebuild after a change takes 2.2 s |
| DA-3 | Sizes the key logic also reads stay in Rust, in `S/style/metrics.rs` beside the sheet. That includes the panel padding | 15 numbers decide scrolling, what a prompt hides and which keys act, so they are behaviour with tests and not only look |
| DA-4 | Whole-cell golden before the first move, unchanged by every step of a cut | The frame tests compare glyphs, and few tests read a colour or a weight (`scratch/survey/tests.md` section 2) |
| DA-5 | Plain functions, one file per component, no trait, no struct with an impl and no macro | The crate has one reducer and one key table. A second owner of state or keys breaks both |
| DA-6 | Folders `text`, `style`, `layout`, `components` and `screens` in cut 1, then `ids`, `keys`, `state`, `update` and `cli` in cut 2, one direction of import, a test that fails on a breach | The four cycles of `research.md` section 5 grew because nothing stopped them |
| DA-7 | Data (`state`), measurement (`layout`) and reducer (`update`) are three folders | The reducer needs measured rows and the measurement needs the data, so one folder for all three keeps the cycle inside |
| DA-8 | Move first, restyle second, in separate steps | Each step then has one way to fail |
| DA-9 | `app.rs`, `event.rs`, `terminal.rs`, `data.rs` and `main.rs` stay where they are. `lib.rs` changes only its module list and the temporary re-exports | 019.003 writes them first, and nothing in the request asks to move them |
| DA-10 | The gallery is a test target, not a screen, a flag or a key | No drawn byte and no key changes |
| DA-11 | Two cuts. Cut 1 (32 steps) is the golden, `text/`, `style/`, `layout/`, `components/`, `screens/`, the gallery, the frame writer and the import check for those folders, built after 019.003 and before 020.009. Cut 2 (31 steps) is the split of `state.rs`, `keys.rs` and `cli.rs`, built after 020.007, and the component pictures | Coordinator ruling 4. Section 12 gives the order and its reasons |
| DA-12 | The two frame documents get a writer, `CR/design/write-frames.sh`, that rewrites the rows the frame tests compare | A glyph or spacing change is then one edit plus one command, not hand edits in four files (coordinator ruling 3, section 8.2) |
| DA-13 | One word per concept in file names, the word the code's type uses: `overlay` for the answer panel (`Overlay`), `palette` for the command menu (`Palette`), `help`, and `rows` only for list rows | The review found `prompt`, `approval`, `overlay`, `menu` and `palette` naming two things, and `rows` naming key bindings and list rows |

---

## 3. TARGET TREE

One line per file. A file is new unless it says otherwise. `(r)` marks a file that replaces the old one named. `[1]` and `[2]` mark the cut that writes it.

```text
src/
├── main.rs                    unchanged: passes argv in and the exit code out
├── lib.rs                     its module list changes, the temporary re-exports come and go
├── app.rs                     unchanged: the loop
├── event.rs                   unchanged: terminal events and the clock
├── terminal.rs                unchanged: the terminal guard and the signals
├── data.rs                    unchanged: the read worker and the chat worker
├── model.rs                   unchanged but one import [2]: the payload shapes
├── ids.rs                 [2] BotId, ItemId, EpochMs, Tab and Surface, the names everything shares
├── text/                  [1] pure functions over strings, no style and no state
│   ├── mod.rs             [1] printable, strip_hidden, clip, pad, count, head and tail within a width. wrap [2]
│   ├── age.rs             [1] age, stale, instant and clock labels. elapsed [2]
│   └── draft.rs           [2] the draft's rows, caret and line edges
├── style/                 [1] (r) theme.rs, the one place that decides how things look
│   ├── mod.rs             [1] Theme, colors() and look(), the only style entry
│   ├── sheet.rs           [1] the style sheet: inks, roles, glyphs, borders, spacing
│   ├── look.rs            [1] the sheet's types, their const builders and the resolver
│   ├── metrics.rs         [1] sizes the key logic reads too
│   └── ascii.rs           [1] the last ASCII pass's symbol table
├── layout/                [1] where things go: rectangles, windows, measured rows
│   ├── mod.rs             [1]
│   ├── frame.rs           [1] the bands and the body
│   ├── pane.rs            [1] list and detail geometry, the list window
│   ├── overlay.rs         [1] the answer panel's lines, rows, mark and view
│   ├── palette.rs         [1] the palette's rectangle, shared by help, its window and the confirm fit
│   └── chat.rs            [2] transcript lines, window and composer rows
├── components/            [1] (r) most of view/, one visual part per file, section 7
│   ├── mod.rs             [1] the list of components and clip_spans
│   └── 29 files           [1] section 7
├── screens/               [1] (r) the rest of view/, what stands where
│   ├── mod.rs             [1] draw, the shell's draw order and the ASCII pass
│   ├── body.rs            [1] draw: the body of the active tab
│   ├── activity.rs        [1] the Activity pane from its components
│   ├── inbox.rs           [1] the Inbox pane
│   ├── routines.rs        [1] the Routines pane
│   └── chat.rs            [1] the Chat pane
├── state/                 [2] (r) state.rs, what the app knows: data and questions about it
│   ├── mod.rs             [2] State, Remote, PaneState, PaneView, Size
│   ├── messages.rs        [2] Msg, Effect, replies, Verb, Scope
│   ├── rows.rs            [2] list keys, filters and selection lookups
│   ├── status.rs          [2] status line, outcome marks, counts, first run
│   ├── overlay.rs         [2] the answer panel's data and list rows
│   ├── chat.rs            [2] the chat's data and picker rows
│   ├── palette.rs         [2] the palette's data and entries
│   ├── help.rs            [2] the help panel's groups and lines
│   └── context.rs         [2] key contexts, conditions, the exit hint
├── update/                [2] how it changes: the reducer
│   ├── mod.rs             [2] update, on_tick, on_resize, on_key, apply
│   ├── reads.rs           [2] refresh, replies, generations, identity
│   ├── answers.rs         [2] answers and operator verbs
│   ├── shell.rs           [2] tabs, palette and help actions
│   ├── lists.rs           [2] list and drill actions, selection, scroll
│   ├── overlay.rs         [2] the answer panel's actions
│   ├── chat.rs            [2] the chat's actions and replies
│   └── test_support.rs    [2] fixtures the reducer tests share, test builds only
├── keys/                  [2] (r) keys.rs
│   ├── mod.rs             [2] contexts, keys, conditions, the resolver
│   ├── shell.rs           [2] the bindings of tabs, palette, help and quit
│   ├── lists.rs           [2] the bindings of the list panes
│   ├── overlay.rs         [2] the bindings of the answer panel
│   ├── chat.rs            [2] the bindings of the chat
│   └── tests.rs           [2] the key table's tests
└── cli/                   [2] (r) cli.rs
    ├── mod.rs             [2] the public calls, re-exported, and the test helpers
    ├── argv.rs            [2] Program and the argv of every verb
    ├── child.rs           [2] starts, waits for and kills a child
    ├── read.rs            [2] the read calls
    ├── write.rs           [2] the write calls and the chat send
    └── parse.rs           [2] turns stdout and stderr into payloads and lines
tests/
├── golden.rs              [1] the whole-cell golden. The key table dump [2]
├── golden/                [1] the golden files
├── architecture.rs        [1] the import check and the literal check
├── gallery.rs             [1] the gallery and its coverage check
├── gallery/               [1] the fixtures of each component's states
├── common/frames.rs           gains write_rows [1]
└── every file of today        unchanged but its use lines
design/write-frames.sh     [1] rewrites the compared frame rows and the packet copies
```

`S/view/` and `S/theme.rs` are gone at the end of cut 1, `S/state.rs`, `S/keys.rs` and `S/cli.rs` at the end of cut 2. Every new folder carries a code `README.md` (`sk-doc`), and `S/style/README.md` is the styling guide.

---

## 4. MODULE GRAPH AND IMPORT RULES

```text
           text ◄──────────────┐
            ▲                  │
   style ───┘   layout ──► state, text, style::metrics
     ▲            ▲
     │       components ──► layout, state, keys, text, style
     │            ▲
     └──────── screens ──► components
                  ▲
            app, lib (cut 1: state.rs, keys.rs and cli.rs unchecked)
```

Cut 1 rows. The modules cut 1 does not move are not checked until cut 2, so C1-05 and C1-10 check `state.rs` with `rg` for `crate::theme` and `crate::view`.

| Module | May import from the crate | Ratatui |
|--------|---------------------------|---------|
| `text` | `model` (for `parse_utc`), `state` for `EpochMs` alone until cut 2 moves it to `ids` | no |
| `style` | `Options` of `lib` | yes |
| `layout` | `model`, `state`, `text`, `style::metrics` | `ratatui::layout` only |
| `components` | `model`, `keys`, `state`, `layout`, `text`, `style`, other components | yes |
| `screens` | all of the row above, `components`, `Options` of `lib` | yes |

Cut 2 adds the rows of the moved modules and replaces `state` with `ids` where only a name was needed:

| Module | May import from the crate | Ratatui |
|--------|---------------------------|---------|
| `ids` | nothing | no |
| `model` | `ids` | no |
| `keys` | `ids` | no |
| `text` | `ids`, `model` | no |
| `state` | `ids`, `model`, `keys`, `text`, `style::metrics` | no |
| `layout` | `ids`, `model`, `state`, `text`, `style::metrics` | `ratatui::layout` only |
| `update` | `ids`, `model`, `keys`, `state`, `layout`, `text` | no |
| `cli` | `ids`, `model`, `state`, `crate::CONTRACT` | no |
| `data` | `ids`, `state`, `cli` | no |
| `event` | `ids`, `keys`, `state`, `terminal` | no |
| `terminal` | nothing | no |
| `app`, `lib`, `main` | any | yes |

A component never calls a screen, a screen never calls another screen and, from cut 2, no drawing module calls `update`. The table binds shipped code. Unit tests in `#[cfg(test)]` modules may import any module, as today's tests of the answer panel draw a whole frame.

**The check** is `T/architecture.rs`, two tests and one scanner test each. It reads the sources through `CARGO_MANIFEST_DIR`, drops comments, cuts each file at its first `#[cfg(test)]` (in each of the 17 files that hold one, that line opens the test part today, read on 2026-12-03) and then:

- `imports_follow_the_table`: each `crate::<module>` word in a file must be in its row. A grouped `use crate::{` fails by itself, so one line names one module. `super::` may not stand in a `mod.rs`, because there it leaves the folder.
- `components_hold_no_look`: under `components/` and `screens/` no `Color::`, `Modifier::`, `.fg(`, `.bg(`, `add_modifier`, `Style::default(`, `Style::new(`, a ratatui shorthand (`.bold()`, `.dim()`, `.italic()`, `.underlined()`, `.reversed()` and a colour name such as `.red()` or `.on_blue()`), `BorderType::`, `Borders::`, `Block::bordered(`, `Padding::`, no character at or above U+0080 and no `\u{` escape.

Both begin with the known breaches as a list in the test, one line per file and word. In cut 1 the literal check also reads `S/view/` until it is gone, so a move step renames the path of the lines it carries and a restyle step removes them. A step may only remove lines, rename their path, or name in its brief the temporary line it adds. The lists are empty at the end of each cut. Each scanner test feeds a small bad source and asserts that the scanner names it, so a broken scanner cannot pass.

Known limit: a production item written after a test helper in a file would escape the scan. No file does that today, and the build review reads for it.

---

## 5. THE STYLE CHOICE

The question put to both forms: what does the operator do, step by step, to change a colour, a weight, a spacing or a glyph and see it in every component?

### 5.1 A readable Rust sheet (recommended)

1. Open `.skilled/crates/bots-tui/src/style/sheet.rs`. It has five blocks, one line per entry: `colors` (the inks), `roles` (an ink and its weights), `glyphs` (the glyph and its `--ascii` stand-in), `borders` and `spacing`.
2. Change one line.
   - **Colour**: `dim: DARK_GRAY,` becomes `dim: hex("#808080"),`. Every role drawn in `Dim` follows.
   - **Weight**: `tab_active: role(Text).reversed(),` becomes `role(Text).bold(),`.
   - **Spacing**: `bot_column: 17,` becomes `20,`. A size the key logic also reads, such as the panel padding or the wide layout's 120 columns, sits in `metrics.rs` instead and has its tests (6.3).
   - **Glyph**: `focus_mark: glyph("›", ">"),` becomes `glyph("❯", ">"),`.
3. See it in every component, in the real terminal and its real font: `cargo test -q --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test gallery -- --nocapture`. It draws all 29 components in all 122 states in colour. `--test panes` took 0.9 s with its rebuild (section 1), so about a second is expected and is measured when the gallery exists.
4. A slip is a compile error at the line: a bad hex, a missing or unknown role, an unknown ink or weight. Measured on a prototype that was not kept (section 1): `evaluation panicked: a colour is #RRGGBB, with hex digits only`, pointing at the `hex(...)` call. A glyph wider than one cell or a stand-in that is not ASCII compiles, and `cargo test --lib sheet_` names its key.
5. Keep it.
   - Colour and weight: `BOTS_GOLDEN_WRITE=1 cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test golden` rewrites the golden, and `git diff` shows which cells of which frames changed. Four steps in all.
   - Glyph and spacing also move the frame documents. `bash .skilled/crates/bots-tui/design/write-frames.sh` rewrites every row the frame tests compare in both documents and their packet copies, then runs those tests plain (8.2). What it does not own, measured on `○` to `◌` in a prototype that was not kept (section 1): test lines that spell the old glyph (4 in `tests/`, 2 in unit tests, each named by the failing run), and 7 document lines, 3 under a test's corrections and 4 in a frame no test draws. Then the golden rewrite. Five steps plus the named lines.
6. See it in the app: `cargo build --release --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` (about 2 s), then `bots ui`.

Cost: `look.rs` with the types and the const builders, about 200 lines, and the sheet of about 110 lines. No parse, no start-up error and no dependency.

### 5.2 A plain JSON file (the operator's alternative)

1. Open `.skilled/crates/bots-tui/src/style/style.json`. The same five blocks.
2. Change a value.
   - Colour: `"dim": "darkgray"` becomes `"dim": "#808080"`.
   - Weight: `"tab_active": { "ink": "text", "weight": ["reversed"] }` becomes `"weight": ["bold"]`.
   - Spacing: `"bot_column": 17` becomes `20`.
   - Glyph: `"focus_mark": ["›", ">"]` becomes `["❯", ">"]`.
3. The same gallery command.
4. A slip answers in the file's words from `serde_json`: the wrong word, the allowed words, the line and the column. The gallery run names it, and a binary built around the tests prints it and exits 1.
5. The same golden rewrite and frame writer.
6. The same build and `bots ui`.

**The one step that adds it later.** Write `style.json` from `sheet.rs` value by value and `schema.rs` (about 150 lines) that reads it into the same `Sheet` type at first use. Delete the values from `sheet.rs`. Components do not change, because they only see the resolved look. Five refusal tests and one start-up test. The start-up check runs on the run branch of `main_with_env` only, after the `--version` branch (`S/lib.rs:220`), because `bots ui` first runs `--version` with stderr piped and reports any failure as `ui-contract-mismatch`, exit 4 (`.skilled/bin/bots.cjs:3049-3058`). Its test asserts that `--version` with a bad text still returns 0 and prints the version, and that the run branch prints the message and returns 1 before the terminal guard opens. A failed guard also returns 1 (`S/lib.rs:175` and `185`), so the test asserts on the message and not only the code. `CR/README.md` section 10 gains the reason beside code 1.

### 5.3 Compared

| | Rust sheet | JSON file |
|---|---|---|
| Steps to see a change | 4 for a colour or weight, 5 plus the named test lines for a glyph or a column width | the same |
| What the operator types | a colour word, `idx(244)` or `hex("#808080")`, `.bold()`, the glyph itself, a number | a colour word, an index or `#808080`, `["bold"]`, the glyph itself, a number |
| Comments in the file | yes | no |
| A missing or unknown role, ink or weight, a bad hex | compile error at the line | refused at parse by name, line and column, and by a test before it ships |
| A glyph wider than one cell, a stand-in not ASCII | `sheet_` tests name the key | the schema names the key |
| 16, 256 and truecolor tiers, weight per tier, backgrounds | made in cut 1 (5.5) | the same shape, three more schema rules |
| `NO_COLOR`, `TERM=dumb`, `--mono` | Mono drops every colour after the sheet is resolved | the same |
| New failure at run time | none | a bad edit that skipped the tests makes the binary print the error and exit 1 before it opens the terminal |
| Where a role lives | its struct field and its sheet line, both checked by the compiler | its struct field, its sheet line and its schema rule |
| Code | about 310 lines | about 460 lines |

**The Rust sheet is recommended.** Both need a build, so a person who knows CSS reads either. The sheet adds comments, compile errors that name the line and no new way for the binary to refuse to start, and 009 and 005 change the shape next, which is cheaper in one place than in three. The JSON file is one step away if the operator wants it (5.2).

### 5.4 Not chosen for this unit

A path to read the sheet from (DA-2), an override per user under the state root, live reload and per-component blocks (section 15).

### 5.5 What 009 and 005 change, and what cut 1 makes for them

Cut 1 makes the shape 009's VR-01 needs, so VR-01 changes values and adds lines and does not reshape:

- **Tiers.** A colour value is a `Colour` with three tiers, 16, 256 and truecolor. Today's words fill all three alike, so cut 1 draws as today. VR-01 writes `muted: tiers(DEFAULT, idx(244), hex("#808080")),` where it needs three values (`VS:64`).
- **Weight per tier.** A role carries weights for every tier and weights for the 16-colour tier only: `.dim()` and `.dim16()`. VR-01 writes `muted` as `.dim16()`, dim at 16 colours and plain at 256 and truecolor (`VS:64`), and `attention` as `.bold16()`.
- **Backgrounds.** A role may carry a background ink with `.on(Band)`, whose 16-colour tier may be empty. VR-01 adds the tile and the band of the operator's turn this way, both absent at 16 colours (`VS:76-77`).
- **The tier rule.** The resolver takes a tier. Cut 1 passes the 16-colour tier, which draws today's words. VR-01 reads `COLORTERM` and `TERM` once at start in `lib.rs` and passes the result (`VS:75`), its own files.
- **Mono.** Mono takes the 16-colour tier's weights and drops every colour and background. So `muted` keeps its dim in Mono (`VS:64`), which the first version's rule 3 would have lost.
- **New inks and roles.** VR-01's `muted`, `attention`, the tile and the band are new lines in `colors` and `roles`, with new fields in `Inks`, `Colors` and `Roles`.
- **Not 009's:** the spinner. TX-07 of 020.002 adds a `Frames` type beside `Glyph` and one `spinner` line, ten frames and four ASCII frames (002's D9). A list of glyphs is a new kind of value, so it reshapes no line that exists.
- **005 (TX-17) adds themes.** `colors` becomes the `system` block and `dark` and `light` hold only the inks they change (PD-5). Roles name inks, not values, so no role line changes. Mono stays first (PD-18) because it is applied after the theme.
- **005 (TX-04, TX-19) adds roles** for markdown and code, and draws them in two new components.

---

## 6. THE STYLE MODEL

### 6.1 The sheet, whole, with today's values

This is the file step C1-22 writes. Every value is read from the code at the cited line, and the golden proves it.

```rust
//! How bots-ui looks. One line per entry. Change a value, then see every component with
//! `cargo test -q --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test gallery -- --nocapture`.
//! A colour is a terminal word, idx(n) for the 256 table or hex("#rrggbb").

use super::look::*;

pub const SHEET: Sheet = Sheet {
    // Inks: the named colours every role draws in.
    colors: Inks {
        text: DEFAULT,
        dim: DARK_GRAY,
        accent: CYAN,
        stale: YELLOW,
        error: RED,
        needs_you: YELLOW,
        working: CYAN,
        scheduled: BLUE,
        done: GREEN,
        stopped: DARK_GRAY,
        failed: RED,
        recurring: MAGENTA,
        unknown: DEFAULT,
    },

    // Roles: the ink a part is drawn in, then its weights.
    roles: Roles {
        app_title: role(Text),
        flag_failed: role(Error),
        flag_stale: role(Stale),
        tab: role(Text),
        tab_active: role(Text).reversed(),
        rule: role(Dim),
        pane_title: role(Text),
        divider: role(Dim),
        group_heading: role(Text),
        row: role(Text),
        row_closed: role(Dim).dim(),
        row_selected: on_top().reversed(), // no ink: it patches the row it lies on
        detail: role(Text),
        mark_needs_you: role(NeedsYou),
        mark_working: role(Working),
        mark_scheduled: role(Scheduled),
        mark_done: role(Done),
        mark_stopped: role(Stopped),
        mark_failed: role(Failed),
        mark_recurring: role(Recurring),
        mark_unknown: role(Unknown),
        turn_label: role(Text),
        turn_text: role(Text),
        composer: role(Text),
        composer_rule: role(Dim),
        composer_rule_typing: role(Accent),
        hint: role(Dim),
        note: role(Text),
        banner: role(NeedsYou),
        status: role(Text),
        status_failed: role(Error),
        footer: role(Text),
        panel: role(Text),
        panel_sending: role(Dim),
        panel_refused: role(Error),
    },

    // Glyphs: the glyph, then its --ascii stand-in.
    glyphs: Glyphs {
        needs_you: glyph("!", "!"),
        working: glyph("·", "*"),
        scheduled: glyph("○", "o"),
        done: glyph("✓", "+"),
        stopped: glyph("–", "-"),
        failed: glyph("✗", "x"),
        recurring: glyph("↻", "r"),
        unknown: glyph("?", "?"),
        focus_mark: glyph("›", ">"),
        overlay_mark: glyph("❯", ">"),
        composer_prompt: glyph(">", ">"),
        rule: glyph("─", "-"),
        divider: glyph("│", "|"),
        separator: glyph("·", "-"),
        arrow_to: glyph("→", ">"),
        arrow_up: glyph("↑", "^"),
        arrow_down: glyph("↓", "v"),
        ellipsis: glyph("…", "..."),
        tab_open: glyph("[", "["),
        tab_close: glyph("]", "]"),
    },

    borders: Borders { panel: PLAIN },

    // Spacing: column widths, read by drawing only. Sizes the keys read are in metrics.rs.
    spacing: Spacing {
        bot_column: 17,
        activity_state_column: 12,
        inbox_state_column: 9,
        inbox_time_column: 9,
        detail_label: 9,
        chat_detail_label: 13,
        palette_name: 9,
    },
};
```

13 inks, 35 roles, 20 glyphs, one border and seven column widths. `indent` and `panel_padding` of the first version are gone from it (6.3).

| Part | Where the value stands today |
|------|------------------------------|
| `colors` | `S/theme.rs:21` to `35` |
| `app_title`, `flag_failed`, `flag_stale` | `S/view/header.rs:124` to `136`, `S/view/mod.rs:280` to `289` |
| `tab`, `tab_active`, `tab_open`, `tab_close` | `S/view/tabs.rs:32`, `49`, `57`, `S/view/mod.rs:314`, `321` |
| `rule` role, `rule` glyph | `S/view/mod.rs:240`, `S/theme.rs:190` |
| `pane_title`, `group_heading`, `row`, `detail`, `turn_label`, `turn_text`, `composer`, `note` | drawn with no style today: `S/view/panes.rs:365`, `655`, `752`, `784` to `799`, `1428` to `1466`, `1495`, `1583`, `428` to `495` |
| `divider` role and glyph | `S/view/panes.rs:375`, `380` |
| `row_closed` | `S/view/panes.rs:947` |
| `row_selected` | `S/view/panes.rs:755`, `756`, `950`, `958`, `1077`, `1328`, `1351`, `S/view/mod.rs:428` |
| `mark_*` roles and the eight run glyphs | `S/theme.rs:55` to `96`, `221`, `240`, and the Inbox `!` of `S/view/panes.rs:961` |
| `composer_rule`, `composer_rule_typing`, `hint` | `S/view/panes.rs:1733` to `1737`, `1561` |
| `banner` | `S/view/banner.rs:79` |
| `status`, `status_failed` | `S/view/footer.rs:164` to `173` |
| `footer` | `S/view/footer.rs:187` |
| `panel`, `panel_sending`, `panel_refused` | `S/view/mod.rs:376`, `482`, `S/view/overlay.rs:328` to `333`, `386` |
| `focus_mark`, `overlay_mark` | `S/theme.rs:181`, `S/view/overlay.rs:31` |
| `separator`, `arrow_to`, `arrow_up`, `arrow_down`, `ellipsis` | 5, 1, 9 and 7 places, listed under Duplicates in `scratch/survey/style.md` |
| `borders.panel` | `S/view/mod.rs:386`, `479`, `S/view/overlay.rs:349` |
| `spacing` | `S/view/panes.rs:765`, `964` to `966`, `270`, `1249`, `S/view/mod.rs:423` |

### 6.2 Rules of the model

1. An ink is a `Colour` of three tiers. A role is an ink, an optional background ink, weights for every tier and weights for the 16-colour tier. A role made with `on_top()` has no ink and patches what it lies on, which is how `row_selected` works, with `Style::patch` of ratatui.
2. Weights are `.bold()`, `.dim()`, `.italic()`, `.underlined()` and `.reversed()`, and the same five ending in `16`. A colour value is one of the sixteen terminal words, `DEFAULT`, `idx(n)` or `hex("#rrggbb")`. The builders are `const fn`, so a bad hex fails the build at its line.
3. The resolver takes a tier, `mono` and `ascii`. Mono takes the 16-colour tier's weights and drops every colour and background, after the sheet is resolved, so no value can put colour back. `NO_COLOR`, `TERM=dumb` and `--mono` reach it as today.
4. ASCII takes the second glyph. The last ASCII pass of today stays, so a payload or a border still draws no byte at or above 0x80.
5. A glyph is exactly one cell, an empty one included in the refusal. Its stand-in is one ASCII character, and `ellipsis` is the one stand-in of three, because `clip` measures it. The sheet's `ellipsis` is its one owner: from C1-25 `clip` and `clip_spans` take it as an argument, and the loading line, the working line and the chat pane read it from the look, so `text/` holds no ellipsis and imports no style.
6. `Inks`, `Roles`, `Glyphs`, `Borders` and `Spacing` are the closed lists. A missing or unknown entry does not compile.
7. Components take `&Look`, which `theme.look()` returns. `look.role(|r| r.tab_active)` is a ratatui `Style`, `look.glyph(|g| g.focus_mark)` a `&'static str` and `look.spacing().bot_column` a number. There is no lookup by string and no enum of roles. Adding a role is its field in `Roles` and its line in the sheet.
8. `Colors` and `Theme::colors()` stay, filled from the sheet's inks at the theme's tier, because four test lines read them (`T/render_keys.rs:616`, `741`, `750`, `T/chat.rs:341`) and 005's PD-5 and `VS:80` name the type.
9. Words are not style. A sentence, a label and a key label stay where they are, and a glyph inside a sentence that `state`, `layout` or `keys` builds stays in that sentence. Two of those carry an ellipsis that the ASCII pass turns into one dot and not three: `sending…` of the answer panel's status line (`S/view/overlay.rs:74`) and `Type an answer…` (`S/state.rs:2940`). They stay as they are, so ASCII draws the same cells. The status line's `·` and `…` stay because `status_text` (`S/view/overlay.rs:70`) moves to `layout/overlay.rs` at C1-09 with the panel's other sentences and not into component 26, which only draws the line it returns. So `components_hold_no_look` never reads them and needs no exemption.

Tests, each named for what it catches:

| Test | Fails when |
|------|-----------|
| `sheet_glyphs_are_one_cell` | a glyph is not exactly one cell wide |
| `sheet_stand_ins_are_ascii` | a stand-in holds a byte at or above 0x80, or is longer than one character other than `ellipsis` |
| `sheet_mono_holds_no_colour` | any resolved role keeps a colour or a background in Mono |
| `sheet_mono_keeps_the_16_colour_weights` | a role with a 16-colour weight loses it in Mono |
| `sheet_matches_the_consts` | the sheet and `SYSTEM`, `MONO` or `GLYPHS` differ. It exists from C1-22 and goes with the consts at C1-26 |
| `every_key_reaches_a_cell` (`T/gallery.rs`) | changing any one ink, role, glyph, stand-in, border or column width in a copy of the look changes no cell of the gallery. The test destructures each struct without `..`, so a new key does not compile until it has its line |

### 6.3 Sizes that stay in Rust

`S/style/metrics.rs`, each with the two or more places that write it today:

| Name | Value | Today |
|------|-------|-------|
| `MIN_COLS`, `MIN_ROWS` | 24, 8 | `S/view/mod.rs:34`, `37`, `S/state.rs:853` |
| `CHROME_ROWS` | 7 | `S/view/mod.rs:91`, `S/state.rs:858` |
| `WIDE` | 120 | `S/view/panes.rs:36`, `S/state.rs:868` |
| `DETAIL_BAND`, `DETAIL_WIDTH` | 48, 47 | `S/view/panes.rs:39`, `42`, `S/state.rs:3534` |
| `PANEL_MAX_COLS`, `PANEL_MARGIN` | 100, 2 | `S/view/mod.rs:123`, `S/view/overlay.rs:60`, `S/state.rs:1570` |
| `PANEL_PADDING` | 1 | `S/view/mod.rs:130` (`Padding::horizontal(1)`, which `palette_confirm_shown` reads), `S/view/overlay.rs:168` and `S/state.rs:1569-1572` (each a hard-coded 4 of two borders and two padding columns) |
| `PROMPT_MAX_ROWS` | 17 | `S/view/overlay.rs:61` |
| `PROMPT_LABEL` | 9 | `S/view/overlay.rs:28`, `55` |
| `ROUTINE_LINES` | 4 | `S/view/panes.rs:48`, `S/state.rs:2873` |
| `COMPOSER_FRAMED_ROWS`, `COMPOSER_MAX_ROWS` | 6, 5 | `S/state.rs:3542`, `3581` |
| `HELP_CELL` | 24 | `S/state.rs:1574`, `1583` |

The indent is not a key. Its two columns stand at the start of 40 strings in `S/view/panes.rs`, and the chat's four columns are built in `chat_text_lines` (`S/state.rs:3753-3764`), which decides how many lines a turn takes and so how far a key scrolls. A key in the sheet would half-apply and no test would see it. Changing the indent is a code change with its tests, and the styling guide says so.

009's five chrome rows, its 132 and 100 column classes and its 28 body rows land here.

---

## 7. THE COMPONENT LIST

29 components, one file each in `S/components/`, all written in cut 1. Inputs are the arguments besides the area, the `Look` and the width. A component that shows a pane reads `&State`, because the state is already the view model, and a smaller part takes plain values. Every component is a function, `draw_x(frame, area, ...)` or `x_lines(...) -> Vec<Line>`, and its file holds the words it alone writes. A component may call another component. **Extract** marks a part that is not one item today and is cut out of a larger body, proved by the golden.

| # | File | Moves from | Inputs | States drawn in the gallery | Roles and glyphs |
|---|------|------------|--------|------------------------------|------------------|
| 1 | `header.rs` | `view/header.rs` `title`, `flag`, `listener_flag`, `draw` 64-140, `view/mod.rs` `draw_header` 263 | state | plain, stale, status failed, listener down, flag alone (5) | app_title, flag_failed, flag_stale, separator |
| 2 | `tab_bar.rs` | `view/tabs.rs` whole, `view/mod.rs` `draw_tabs` 298, `shortened_width` 331 | active tab, width | first active, last active, shortened (3) | tab, tab_active, tab_open, tab_close |
| 3 | `rule.rs` | **extract**: `view/mod.rs:237-241` inside `draw_shell` | width | one (1) | rule |
| 4 | `too_small.rs` | `view/mod.rs` `TOO_SMALL` 40 and its draw at 222-223 | none | one (1) | note |
| 5 | `pane_frame.rs` | `panes.rs` `Pane` 119, `Body`, `Composer` 127-148, `paint` 324 | body, composer | narrow, wide (2) | divider, detail |
| 6 | `pane_title.rs` | `panes.rs` `stale_title` 460, `filtered_title` 472, `chat_title` 1290 | state, pane | plain, stale, filtered (3) | pane_title, separator |
| 7 | `group_heading.rs` | **extract**: `panes.rs:655` inside the loop of `activity_body` | text | plain, clipped (2) | group_heading |
| 8 | `status_mark.rs` | `theme.rs` `marker` 221, `state_color` 240, which become this file's body | run state | eight (8) | mark_*, the run glyphs |
| 9 | `activity_row.rs` | `panes.rs` `state_word` 719, `activity_time` 729, `activity_row_line` 741 | row, selected | each of eight states, selected (9) | row, row_selected, focus_mark, bot_column, activity_state_column |
| 10 | `inbox_row.rs` | `panes.rs` `answered_word` 802, `is_open` 815, `item_word` 820, `item_time` 828, `inbox_row_line` 940 | item, selected | open, expired, answered, open selected, expired selected (5) | row, row_closed, row_selected, mark_needs_you, needs_you, focus_mark, bot_column, inbox_state_column, inbox_time_column |
| 11 | `routine_row.rs` | `panes.rs` `routine_start` 1021 to `routine_line` 1064 | routine, selected, line | idle, selected (2) | row, row_selected, focus_mark |
| 12 | `picker_row.rs` | `panes.rs` `PICKER_NOTE` 70, `chat_picker_row` 1321 to `chat_picker_lines` 1387 | row, marked | bot, bot marked, conversation, conversation marked (4) | row, row_selected, focus_mark |
| 13 | `detail_block.rs` | `panes.rs` `field` 269, `activity_detail` 781, `inbox_detail` 981, `routines_detail` 1096, `chat_field` 1248 to `redacted_name` 1269, `chat_detail` 1777 | the selected row | activity, inbox, inbox with a grant, routine, chat, none (6) | detail, detail_label, chat_detail_label, separator |
| 14 | `turn.rs` | `panes.rs` `chat_label` 1421, and the `Label` and `Text` arms of `chat_line` (**extract**) | message | human, human unanswered, bot done, bot needs you, bot failed, unknown role (6) | turn_label, turn_text, mark_*, arrow_to |
| 15 | `scroll_marker.rs` | `panes.rs` `newer_marker` 1538, and the `Earlier` arm of `chat_line` 1485-1492 (**extract**) | count | earlier, newer whole, newer short, newer bare (4) | note, arrow_up, arrow_down |
| 16 | `working_line.rs` | **extract**: the `Working` arm of `chat_line` 1496-1527 | bot, elapsed | one (1) | mark_working, ellipsis |
| 17 | `composer.rs` | `panes.rs` `chat_hint` 1555 to `chat_composer_block` 1725 | draft, caret, width | idle, typing empty, typing, several rows, bare, bare wrapped, sending (7) | composer, composer_rule, composer_rule_typing, hint, composer_prompt |
| 18 | `loading.rs` | `panes.rs` `loading_body` 428 | pane | one (1) | note, ellipsis |
| 19 | `error_body.rs` | `panes.rs` `ERROR_NOTE` 109, `error_body` 441 | error | with a line, without (2) | note |
| 20 | `empty_state.rs` | `panes.rs` `ROUTINE_EMPTY_LINES` 51, `CHAT_ERROR_NOTE` 58, `CHAT_NO_BOTS` 61, `CHAT_NO_BOT` 64, `CHAT_EMPTY_NOTE` 67, `ACTIVITY_EMPTY_LINES` 94, `INBOX_EMPTY_LINES` 100, `NO_ROW_SELECTED` 112, `filter_miss_body` 481, `activity_empty_body` 570, `inbox_empty_body` 885, `routines_empty_body` 1223 | kind | activity, inbox, routines, no bot, no bots, no messages, filter miss, nothing selected (8) | note |
| 21 | `first_run.rs` | `panes.rs` `FIRST_RUN_TITLE` 106, `first_run_body` 590 | state | index built, index missing (2) | note, the run glyphs |
| 22 | `banner.rs` | `view/banner.rs` `inbox_key`, `text`, `draw` 37-86 | open count, key | one item, several (2) | banner, needs_you, arrow_to |
| 23 | `status_line.rs` | `view/footer.rs` `status_text` 112, `rerun_of` 130, `status_row` 143, `status_color` 164, `draw_status` 202 | state, width | working count, failure, failure with re-run, notice, exit hint, exit hint with a draft, blank (7) | status, status_failed |
| 24 | `footer_keys.rs` | `view/footer.rs` `label_rows` 34, `labels` 57, `drawn_width` 65, `key_line` 76, `row` 176, `draw` 186 | state, width | list, inbox, chat, typing, answer panel, palette, help, shortened (8) | footer, separator |
| 25 | `panel.rs` | **extract**: the three `Block::bordered()` of `view/mod.rs:386`, `479` and `view/overlay.rs:349` | title, hidden rows above and below | plain, above, below, both (4) | panel, borders.panel, arrow_up, arrow_down |
| 26 | `overlay_panel.rs` | `view/overlay.rs` `MARK` 31, `mark_line` 293, `draw` 320. It draws the line of `layout::overlay::status_text` and does not own it | overlay, layout | decision, choice, typing, sending, refused, gone, grant, grant confirm, re-run, scrolled (10) | panel, panel_sending, panel_refused, overlay_mark |
| 27 | `palette_panel.rs` | `view/mod.rs` `draw_palette` 368 | state | all, filtered, no match, none armed, scrolled (5) | panel, row_selected, focus_mark, palette_name |
| 28 | `palette_confirm.rs` | `view/mod.rs` `draw_confirm_line` 455. It calls `layout::palette::confirm_text` and does not own it | verb, bot | in the palette, compact (2) | panel |
| 29 | `help_panel.rs` | `view/mod.rs` `draw_help` 468 | state | whole, scrolled (2) | panel, arrow_up, arrow_down |

The states add up to 122. What the survey calls absent today (sidebar, tile, toast, spinner, scrollbar) has no component: 009 and 002 write them when they draw them. The inconsistency of `research.md` section 4 stays as it is: "listener down" draws stale in the narrow header and error in the wide one.

009 merges the header and the tabs, moves the banner into the status row, draws panels without a box and drops the label column of the detail (`VS:117`, `VS:165`, `VS:204`, `VS:400`). At least six of these components and their pictures change in 009's build. That is why the pictures are taken in cut 2 (8.1), and why a component keeps the name of what it draws today: 009 edits values and bodies, and renames a file only where a part goes away.

---

## 8. THE GALLERY AND THE FRAME WRITER

### 8.1 Gallery

- `T/gallery.rs` holds one entry per state: component file, state name, size and a function that draws it from fixtures into a `TestBackend` with a fixed clock and a given `Look`. `T/gallery/` holds the entries in five files, frame, lists, chat, states and panels, so five briefs write five files.
- **Coverage test.** `every_component_has_every_state` reads `S/components/`, fails when a file other than `mod.rs` has no entry and when a component's entry count differs from the table in the same file. It fails when someone adds a component and shows none.
- **Draw test.** `every_state_draws` fails when an entry draws no cell or draws outside its size.
- **Every key.** `every_key_reaches_a_cell` (6.2).
- **In the terminal.** The same run writes ANSI to stdout, so `-- --nocapture` shows all of it in the real font. This is the visible library from cut 1 on.
- **Files.** The same run writes one `.ans` and one `.txt` per component into `CARGO_TARGET_TMPDIR/gallery/`. The run writes nothing under the repository.
- **Reference document.** `.skilled/skills/system-skilled-bots/assets/screenshots/components/index.md` is the one component reference: a table of the 29 with its file, inputs, states and roles, the head and the font. Cut 1 writes it with its picture column reading "after 020.009" and links it once from `.skilled/skills/system-skilled-bots/README.md`. No second document says the same. The folder is under `assets`, because the skill checker refuses a `screenshots` folder at a hub root and 020.009 put its shots at `assets/screenshots/terminal-screen`.
- **PNG, in cut 2.** `scratch/gallery/shoot.sh` runs the gallery, then `scratch/gallery/render.py`, then copies 29 PNG files into `components/mobile/` when the entry's grid is a phone grid and into `components/desktop/` otherwise, and fills the picture column. `render.py` is this child's own copy of 020.008's renderer, because 008's D2 keeps 008's harness out of `.skilled/`. Shot after 020.009's build, so the pictures show the redesign and are not redone.
- A PNG is a picture and not a proof, because a font differs by machine. The golden is the proof.

### 8.2 The frame writer

The frame tests compare drawn rows against two documents, `CR/design/mockups.md` (53 frames) and `CR/design/chat-mockups.md` (26 frames), and CI diffs each against its packet copy (`.github/workflows/bots-runtime.yml:180-187`). `·` stands on 254 and 231 of their lines and `│` on 847 and 430, and no writer exists, so a glyph or a column width changed by hand means editing hundreds of lines in four files.

- `T/common/frames.rs` gains `write_rows(doc, heading, size, drawn, rows)`. With `BOTS_FRAMES_WRITE=1` it writes each listed row that differs into the frame's block, trailing blanks cut, through a temporary file and a rename under one lock. Without the variable it does nothing.
- The six places that compare a frame call it first, with the rows they compare: `T/panes/support.rs` `assert_rows`, `T/panes/snapshot.rs`, `T/answer_flow/support.rs` `assert_frame`, `T/chat/snapshot.rs` and the two in `T/end_to_end.rs`. A row a test skips or replaces by a correction is never written. Each call is a line added before the compare, so no assert line goes (AC-012).
- `CR/design/write-frames.sh` runs `BOTS_FRAMES_WRITE=1 cargo test --locked --no-fail-fast` on `panes`, `chat`, `answer_flow` and `end_to_end`, copies both documents to their packet copies, then runs `CG`'s test targets other than `golden`, with `end_to_end`, plain and prints what still fails. That plain run holds the unit tests and `cli_client`, so a test line that spells the old glyph, such as `T/cli_client.rs:313`, is named by it.
- It is run by hand and never in CI, and its diff of the documents is read in the commit like the golden's. A document row the writer changed is a row a test draws, so it cannot hide a change the golden would not also show.
- Measured on a prototype in a scratch copy that was not kept, so an estimate until C1-28 (section 1): 72 of the 79 frames sit under a heading a test names. The writer leaves rows under a correction, frames no test draws and test lines that spell a glyph, and the plain run names the tests among them.

---

## 9. THE GOLDEN

**Form.** One block per frame: a line `=== <state> <cols>x<rows> <mode>`, one line per row with the cell symbols and trailing blanks cut, one line per run of cells with a style other than the default (`row:first-last fg bg modifiers`) and one line for the cursor when it is set. Three text files in `T/golden/` in cut 1, `lists.txt`, `chat.txt` and `panels.txt`, and `keys.txt` in cut 2.

**Coverage.** The 17 pane states and the 13 chat states of `frame_state`, each at 80x24, 120x40 and 24x8, and again at 80x24 in Mono and in ASCII, which is 150 frames. Then every row of `scratch/survey/tests.md` section 2d, the 96 rows of states that tests build inline (answer panel, palette, help, footer, header, banner, first run and composer), at the sizes and options that row names. The only rows left out are the timed budget row and the two pty and end-to-end rows that draw through a live app, each named in the test with its reason. The survey's own totals do not add up (it prints 104 states beside 17, 13 and 144), so the number is not used: the rows are. `state_table_is_complete` compares the state names in the golden with the list in the test and fails on a missing or an extra one. `keys.txt` is the key table, one line per row in table order with its context, key, conditions, action, label and footer line.

**Deterministic.** Every builder sets `now` to a constant. `tests.md` section 3 lists every way time, a timer, a path, the environment and a random value could reach a cell. Only `SystemClock` and `NO_COLOR` with `TERM` do, and no test reads them. A drawn frame uses no map with a random order. The golden is written twice in one run by one test and compared, so a frame that differs from itself fails.

**Cost.** Estimated from the prototype of section 1, which was not kept: 144 frames in about 0.15 s and 246 KB. 150 frames plus the 96 rows at one to five sizes give about 300 to 400 frames, so about 0.4 s and 500 to 700 KB of text, by the prototype's 1.7 KB and 1 ms per frame. The text compresses about 33 times in git. That is the whole price, and C1-03 records the real numbers.

**Rules.** `BOTS_GOLDEN_WRITE=1` is used only at C1-01, C1-02, C1-03 and C2-02, and `git diff --stat <commit of C1-03> -- $T/golden/` prints nothing through the end of cut 1, and from C2-02 through the end of cut 2. The file stays, because the frame tests will not see a colour after this unit either.

**Between the cuts every drawing row refreshes it.** Every TX and VR row whose change draws a different cell rewrites the golden with `BOTS_GOLDEN_WRITE=1` in its own commit, so the diff of the row shows the cells it changed, and runs the frame writer when it changes a glyph or a column width. Cut 2 re-takes it at its base before its first move (C2-02). Section 14.3 holds the line for the parent's amendment.

**What proves what.** The golden: every cell of every state. The frame documents and their tests, unchanged: the approved frames. `keys.txt` and `T/render_keys.rs:195`: no key. `T/pty_smoke.rs` unchanged: the built binary. 020.008's harness, run on each cut's base binary and on that cut's end binary the same day with the same payloads: 87 shots whose `.ans` text is equal after `[0-9]+[smhd]\b` is masked, because its ages are relative to the run.

---

## 10. THE SPLIT OF state.rs (cut 2)

The ranges below are read at `2c389fca444`. Cut 2 runs after 020.002 to 020.007 have changed `state.rs`, so its first step re-reads every range on its own base with the script behind `state.md`, keeps the item names and places every item those units added beside the function it sits with.

`S/state.rs` has 9622 lines. Production is 1 to 6696 and tests are 6702 to 9622. Every field of `State` is public, but 18 private functions are called across the new files, among them `activity_keys`, `draft_byte`, `reconcile_picker` and `issue_fetch`. Each such function becomes `pub(crate)` in the step that moves it, and the brief names them. The split as built went further: every moved private item became `pub(crate)`, 133 items in all, and 104 of them are named by no file outside their own folder. This is a known limit. The folder boundary is weaker than `pub(super)` would make it, and nothing fails at run time.

| New file | Items and ranges | Lines (about) |
|----------|------------------|---------------|
| `ids.rs` | `EpochMs` 30-31, `ItemId` 45-48, `BotId` 50-53, `Tab` 80-92, `Surface` 94-107, `impl Tab` 1156-1186 | 80 |
| `text/mod.rs` | `wrap` 6388-6394, `wrap_joined` 6396-6428 | 30 |
| `text/draft.rs` | `DraftRow` 1098-1104, `byte_at` 3603-3608, `PASTE_CHIP_LINES` 5655-5656, `expand_pastes` 5658-5684, `chip_spans` 5686-5699, `wrap_draft` 6064-6109, `draft_byte` 6111-6117, `readline_edit` 6119-6187, `line_start` 6189-6198, `line_end` 6200-6211, `draft_caret` 6213-6230, `draft_index_at` 6232-6251, `draft_rows` 6253-6320 | 175 |
| `text/age.rs` | `elapsed_label` 6430-6441 | 12 |
| `state/mod.rs` | `PaneState`, `Remote`, `Size`, `PaneView` 109-157, `DrillOrigin` 208-215, `impl DrillOrigin` 217-225, `RowFilters` 387-396, `State` 420-534, `impl Default for State` 550-607, `utc` 609-615, `RowCount` 1029-1033, the impls 1110-1154, `impl State` 1214-1252, `start_state` 3302-3311 | 230 |
| `state/messages.rs` | `Msg` to `Verb` 663-1003 (`Read` 794-801, `Payload` 803-818, `AnswerOk` 820-825, `ReadError` 827-834, `AnswerError` 836-847, `ChatOk` 849-856, `ChatError` 858-865, `FailKind` 867-880, `Effect` 882-977, `Scope` 979-988), `impl Verb` 1188-1199 | 275 |
| `state/rows.rs` | `ActivityKey` 55-78, `tab_filter` 4514-4522, `filtered_view` 4524-4545, `activity_key` to `routine_keys` 4652-4706 (`activity_keys` 4669-4684, `inbox_keys` 4686-4695) | 145 |
| `state/status.rs` | `StatusLine` to `AnsweredRow` 617-661 (`Source` 626-639, `Outcome` 641-650), `FINISHED_MS` 38-39, `Finished` 407-418, `Toast` 536-545, `TOAST_MS` 547-548, `is_notice` 5266-5274, `read_failure_text` 5850-5857, `finished_run` 6649-6684, `spinner_moving` 6686-6691 and the four counts cut 1 put at the end of `state.rs` (`bot_count` 6627-6636, `working_count` 6638-6647, `open_count` 6616-6625, `first_run` 6693-6696) | 100 |
| `state/overlay.rs` | `GRANT_HOURS` 33-36, `Overlay`, `OverlayView`, `Phase` 159-206, `grant_expiry` 1780-1783, `ListRow`, `list_rows`, `row_label` 4708-4780 | 120 |
| `state/chat.rs` | `ChatSending` to `PickerRow` 267-385 (`ChatQueued` 281-293, `FileList` 295-307, `ChatView` 309-354, `impl ChatView` 356-363, `ChatMode` 365-375), `HistorySearch` 1051-1063, `TranscriptSearch` 1065-1077, `print_text` 2491-2518, `chat_bots` 3238-3263, `picker_rows` 3265-3290, `picker_highlighted_row` 3292-3300, `history_matches` 3313-3330, `history_preview` 3332-3343, `transcript_matches` 3387-3406, `chat_search_line` 3500-3532, `chat_queued_line` 5418-5425, `file_list_filter` 5444-5456, `file_list_matches` 5458-5476, `HELD_REASONS` 5818-5819, `refusal_of` 5821-5833, `refusal_words` 5835-5848, `chat_held` 5859-5872, `chat_ask_item` 5884-5900, `chat_held_step_words` 5934-5940, `chat_held_step` 5942-5950, `NoticeKey` 5952-5960, `chat_notice` 5962-5984, `notice_key_label` 5986-5996, `chat_unanswered` 6587-6612 | 160 |
| `state/palette.rs` | `Palette` 227-240, `ThemeList` 242-249, `theme_choices` 251-258, `Command`, `MenuEntry` 1005-1027, `impl Command` 1201-1212, `menu_bot` 2396-2424, `palette_listed` 2426-2489, `palette_keys` 2520-2558, `palette_armed` 2560-2579, `palette_needle`, `entry_at_word_start`, `entry_inside_word` 2586-2622, `palette_on_paste` 5238-5255 | 185 |
| `state/help.rs` | `Help` 260-265, `help_labels` to `help_lines` 2636-2761 (`help_groups` 2656-2726, `help_title` 2728-2737), `help_key_rows` 2763-2791 | 125 |
| `state/context.rs` | `ExitHint` 398-405, `EXIT_HINT_MS` 41-43, `exit_hint_text` to `cond_with` 2272-2394 (`context_stack` 2301-2304, `stack_of` 2306-2334, `stack_with` 2336-2339, `help_stack` 2341-2344, `cond` 2346-2349), `detail_open` 3003-3008, `chat_fields_open` 3010-3013, `selected_row` 3015-3023 | 100 |
| `layout/chat.rs` | `TextLine` 1035-1049, `ChatLine` 1079-1096, `viewer_lines` 3534-3537, `viewer_width` 3539-3542, `viewer_rows` 3544-3547, `viewer_max` 3549-3552, `chat_width` 5796-5806, `chat_composer_framed` 5808-5816, `chat_captioned` 5874-5882, `chat_head_rows` 5902-5913, `file_list_window` 5915-5922, `chat_file_list_rows` 5924-5932, `chat_composer_rows` 5998-6006, `chat_transcript_rows` 6008-6019, `chat_window_rows` 6021-6027, `chat_window_rows_one_row` 6029-6039, `chat_draft_width` 6041-6044, `chat_draft_rows` 6046-6049, `chat_draft_drawn_rows` 6051-6062, `CHAT_TEXT_MAX` 6322-6323, `chat_text_lines` 6325-6335, `chat_text_rows` 6337-6346, `chat_text_budget` 6348-6352, `chat_turn_lines` 6354-6386, `chat_lines` to `chat_max_scroll` 6443-6585 (`chat_marker_rows` 6475-6486, `chat_window` 6488-6572) | 220 |
| `layout/palette.rs` | `palette_visible` 2581-2584, `help_visible` 2793-2796 | 8 of its lines |
| `update/mod.rs` | `update` 1254-1477, `mark_touched` 1479-1483, `on_tick` 1485-1494, `tick_exit_hint` 1496-1506, `on_resize` 1598-1602, `on_key` 1875-1894, `on_wheel` 1896-1942, `on_click` 1944-2009, `select_region` 2011-2019, `press_cell` 2021-2027, `open_at` 2029-2047, `select_rows` 2049-2066, `copy_selection` 2068-2084, `on_drag` 2086-2102, `on_multi_click` 2104-2117, `click_panel` 2119-2151, `click_chat` 2153-2216, `click_row` 2218-2270, `apply` 2798-2985, `plain_look` 4641-4650 | 195 |
| `update/reads.rs` | `refresh` 1508-1552, `merge_refresh` 1554-1596, `on_fetched` 1604-1628, `on_read` 1630-1718, `RowsSnapshot` 1720-1732, `rows_snapshot` 1734-1743, `rows_changed` 1745-1754, `seed_history` 1756-1778, `generation_of` to `keep_own_rows` 3025-3236 (`set_in_flight` 3036-3045, `store_read` 3047-3105, `mark_read_failed` 3107-3116, `issue_fetch` 3118-3130, `issue_chat_fetch` 3132-3150, `keep_answered_rows` 3152-3167, `trim_slash` 3169-3172, `own_identity` 3174-3187, `scoped` 3189-3193, `learn_identity` 3195-3220) | 330 |
| `update/answers.rs` | `on_answered` to `on_verb_sent` 1785-1873 (`send_verb` 1831-1835) | 90 |
| `update/shell.rs` | `arm_first_row` 2624-2634, `scroll_help`, `on_shell_action` 3702-3926 | 205 |
| `update/lists.rs` | `on_list_action`, `on_drill_action` 3928-4113, `reconcile_selection`, `clamp_scroll` 4547-4639 | 280 |
| `update/chat.rs` | `close_chat_lines` 2987-3001, `history_search_key` 3345-3385, `transcript_search_jump` 3408-3422, `transcript_search_key` 3424-3498, `viewer_key` 3554-3585, `early_draft` 3587-3601, `chat_first_choice` to `reconcile_picker` 3610-3700 (`start_bot` 3644-3658, `picker_position` 3660-3664, `picker_select` 3666-3682), `clear_transcript` to `on_chat_action` 4115-4152 (`choose_chat_bot` 4126-4139), `chat_action` 4154-4512, `removed_notice` 5257-5264, `on_chat_sent` 5276-5357, `draft_for_send` 5359-5380, `take_sent_draft` 5382-5392, `start_chat_send` 5394-5416, `restore_failed_text` 5427-5442, `file_list_key` 5478-5542, `file_list_passes` 5544-5548, `EDITOR_UNSET` 5550-5551, `on_editor_done` 5553-5584, `restore_queued_text` 5586-5600, `add_send_note` 5602-5612, `list_conversations` 5614-5624, `on_conversations_listed` 5626-5653, `keep_chips_whole` 5701-5754, `chat_on_paste` 5756-5794 | 495 |
| `update/overlay.rs` | `on_overlay_action` to `overlay_on_paste` 4782-5236 (`pick_row` 5009-5030, `max_top` 5032-5035, `row_shown` 5037-5045, `range_shown` 5047-5059, `reveal_row` 5061-5076, `open_grant_confirm` 5078-5102, `move_toward_shown` 5104-5109, `move_range_toward_shown` 5111-5127, `page_view` 5129-5147, `reconcile_overlay` 5149-5170, `overlay_on_answered` 5172-5215) | 440 |

Items added since the design are placed beside the function they serve.

Tests move with what they test (`state.md`, tables Tests and Test helpers): `on_overlay_action` 7789-8870 to `update/overlay.rs`, `on_shell_action` 7669-7787 to `update/shell.rs`, `on_chat_action` 8872-9326, `conversation_tests` 9415-9531 and `named_conversation_tests` 9533-9622 to `update/chat.rs` (the window tests 9223-9325 to `layout/chat.rs`) and `verb_tests` 9328-9413 to `update/answers.rs`. The first module 6702-7667 splits by its subject: 6853 to `update/overlay.rs`, 6871 to `update/lists.rs`, 6982-7070 to `update/answers.rs`, 7481-7505 to `update/mod.rs`, 7661 to `state/overlay.rs` and the rest to `update/reads.rs`. Its helpers 6708-6851 become `update/test_support.rs`, because three files use them.

**Cycles.** Cut 1 already cuts three: state to theme (`state.rs:2531`, `2933`, `2934`, `2938`, `3759`) by `text/`, state to view for counting (`state.rs:1064`) by the counts it puts in `state.rs`, and state to view for the answer panel's layout and the confirm line (`state.rs:18`, ten calls from `3009` to `3230`, `2156`), which become calls into `layout/` from `state.rs`. That leaves `state.rs` and `layout/` importing each other, which cut 2 ends by moving the callers to `update/`. Cut 2 cuts the rest first: state and model, state and keys (`state.rs:13`, `14`, `keys.rs:11`, `model.rs:13`), by `ids.rs`.

**Why this is the riskiest file, and the answer to each risk.** 24 of the 28 TX rows name it, so cut 2 comes after them and every step keeps a `pub use` in `state` at each old path a test or a sibling names until its last step. The reducer functions call each other across areas (`on_shell_action` calls `refresh`, `apply` and the chat, `on_fetched` calls the answer panel and the picker), so the `update/` files are one folder and may call each other through `super::`. The tests hold 2427 of the lines, and the survey gives each its new place, so a step moves a function with its tests.

---

## 11. THE OTHER LARGE FILES AND 019.003

Cut 1 maps every item of `S/view/` and `S/theme.rs`. Section 7 holds the components, and this table the rest:

| Old item | New home |
|----------|----------|
| `view/mod.rs` `MIN_COLS` 34, `MIN_ROWS` 37 | `style/metrics.rs` |
| `view/mod.rs` `Bands` 48, `bands` 81, `body_rect` 117 | `layout/frame.rs` |
| `view/mod.rs` `ConfirmFit` 67, `palette_rect` 122, `palette_inner` 129 (as arithmetic, with a test that it equals `Block::inner` for every size from 0x0 to 120x40), `palette_window` 136, `window_start` 142, `confirm_text` 156, `confirm_view` 170, `confirm_fit` 179, `palette_confirm_shown` 203 | `layout/palette.rs`. `confirm_text` stays with `confirm_fit`, because `confirm_fit` measures it (`view/mod.rs:188`, `194`) and that decides whether a key sends (`state.rs:2276`) |
| `view/mod.rs` `draw` 214, `draw_shell` 234, `ascii_pass` 343 | `screens/mod.rs` |
| `view/overlay.rs` `LABEL_WIDTH` 28 | `style/metrics.rs` as `PROMPT_LABEL` |
| `view/overlay.rs` `ListLayout` 38 (gains `mark: Option<usize>`), `field` 54, `overlay_rect` 59, `status_text` 70, `grant_confirm_text` 85, `answer_value` 107, `view_size` 164, `layout` 174, `content` 195, `content_rows` 208, `gone_options` 280, `head` 301 | `layout/overlay.rs`. `content_rows` calls `head` (`view/overlay.rs:215`) and `gone_options` (`:221`), so both stay with it. `layout` and `content` compute the marked line and no longer write the mark |
| `view/overlay.rs` `head_within` 131, `tail_within` 146 | `text/mod.rs` |
| `view/panes.rs` `WIDE` 36, `DETAIL_BAND` 39, `DETAIL_WIDTH` 42, `ROUTINE_LINES` 48 | `style/metrics.rs` |
| `view/panes.rs` `Pane` 119 | `components/pane_frame.rs`, its two fields `pub`, because components 6, 18 and 19 take `&Pane` (`panes.rs:460`, `428`, `441`) and a component imports no screen |
| `view/panes.rs` `ACTIVITY` 76, `INBOX` 82, `ROUTINES` 88 | `screens/activity.rs`, `screens/inbox.rs` and `screens/routines.rs`, each beside the one function that names it (`panes.rs:538`, `857`, `1153`), so no screen imports another |
| `view/panes.rs` `draw` 503 | `screens/body.rs`. `draw` keeps its name, so `view::panes::draw` becomes `screens::body::draw` |
| `view/panes.rs` `Geometry` 151, `geometry` 283 | `layout/pane.rs` |
| `view/panes.rs` `clip` 172, `pad` 242, `count` 274, `tail` 1275 | `text/mod.rs`. At C1-25 `clip` takes the ellipsis as an argument in place of `ascii` (**extract**), and every caller passes the sheet's `ellipsis` |
| `view/panes.rs` `clip_spans` 200 | `components/mod.rs`. It takes the ellipsis like `clip` at C1-25 (**extract**) |
| `view/panes.rs` `instant` 250, `age` 261 (takes `now` in place of the state, an **extract**), `clock` 1237 | `text/age.rs` |
| `view/panes.rs` `first_run` 498 | the counts block at the end of `state.rs` |
| `view/panes.rs` `kept_groups` 527, `activity_pane` 537, `activity_body` 625, `activity_selected_line` 689, `find_row` 707 | `screens/activity.rs` |
| `view/panes.rs` `EXPIRED_NOTE` 45, `selected_item` 837, `inbox_selected_line` 843, `inbox_pane` 856, `inbox_body` 899 | `screens/inbox.rs` |
| `view/panes.rs` `routines_pane` 1152, `routines_body` 1183 | `screens/routines.rs` |
| `view/panes.rs` `STALE_NOTE` 73, `chat_line` 1476 (its arms call components 14 to 16, an **extract**), `chat_pane` 1890 | `screens/chat.rs` |
| `view/header.rs` `span` 25, `age_label` 39, `stale_label` 48 | `text/age.rs` |
| `view/header.rs` `bot_count` 53, `view/footer.rs` `working_count` 99, `view/banner.rs` `open_count` 26 | the counts block at the end of `state.rs` |
| `view/footer.rs` `SEPARATOR` 27 | the `separator` glyph |
| `theme.rs` `Theme`, `Colors` with `Colors::all`, and from `impl Theme` the functions `new` and `colors` | `style/mod.rs`, `Colors` filled from the sheet (6.2 rule 8) |
| `theme.rs` `SYSTEM`, `MONO`, `GLYPHS`, `Glyph`, and from `impl Theme` the functions `marker`, `focus_mark` and `rule` | gone at C1-26, replaced by the sheet. No test outside `theme.rs` names them |
| `theme.rs` `marker`, `state_color` | `components/status_mark.rs`, its body. This is their one fate |
| `theme.rs` `printable` 257, `strip_hidden` 273 | `text/mod.rs` |
| `theme.rs` `ascii_symbol` 290-318 | `style/ascii.rs` |

Cut 2:

| File | Split |
|------|-------|
| `S/keys.rs` (3101) | `THEME_ROWS` 17-83 to `keys/theme.rs`, `SHELL_ROWS` 85-600 to `keys/shell.rs`, `LIST_ROWS` 602-731 to `keys/lists.rs`, `OVERLAY_ROWS` 733-1050 to `keys/overlay.rs` and `CHAT_ROWS` 1052-1542 to `keys/chat.rs`. Types and logic 1544-2189 to `keys/mod.rs`, tests 2195-3101 to `keys/tests.rs`. `rows()` keeps its order, because order decides precedence and footer priority (`keys.rs:2056`), and `keys.txt` proves it |
| `S/cli.rs` (1943) | `argv.rs` 40-53, 101-224, 226-275. `child.rs` 33-34, 55-73, 277-419. `read.rs` 75-95, 421-703. `write.rs` 705-1057. `parse.rs` 1059-1251. `mod.rs` the re-exports, `test_dir` and `test_program` 1257-1288 |

**How the map survives 019.003 and 020.002 to 020.007.** It names items, not only lines. Each cut's first step re-reads every range on its own base with the script behind `state.md` and rewrites the line numbers. A function PF-06, PF-12 or PF-13 adds goes to the file of the function it sits beside: the one-child refresh to `update/reads.rs` and `cli/read.rs`, the interval rule to `update/reads.rs`, the poll back-off to `cli/child.rs`. PF-01, PF-12 and PF-15 write files this unit does not move. A drawing item a TX row adds after cut 1 is already in `components/` or `screens/`.

**Visibility, closed.** Cut 2 made every moved private item `pub(crate)`, not only the 18 this design planned: 133 items across `src/update/`, `src/state/`, `src/cli/` and `src/text/draft.rs`, 104 of them used only inside their own folder by the cut 2 review's count. Under Q143 the close-out narrowed every folder item the compiler accepts narrower: an item in a folder file is `pub(super)`, an item in a folder's `mod.rs` is private, and a re-export no other folder names is a private `use`. 18 folder items stay `pub(crate)` because another folder calls them. The close-out's own census counted 137 folder items at `pub(crate)` before and 18 after, and `rg -c 'pub\(crate\)' src --glob '*.rs'` sums 145 lines before and 25 after. The limit is closed.

---

## 12. MIGRATION

One brief, one change, one worker in the crate at a time. `CG` is the guard every step runs, in this order, from the repository root: `cargo fmt --check --manifest-path $CR/Cargo.toml`, `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings`, `cargo test --locked --manifest-path $CR/Cargo.toml --lib --test golden --test architecture --test panes --test chat --test render_keys --test answer_flow --test cli_client`. At the end of each group the whole suite runs through `suite-lock.sh`. A step that breaks `CG` is fixed or reverted before the next. `BASE1`, `END1` and `BASE2` are the shas `tasks.md` reads from `implementation-summary.md`: the base of cut 1 (T009), its end (C1-32) and the base of cut 2 (C2-01). Every proof against a base reads that cut's base and that cut's end.

A **move** step cuts by line range with a script and never retypes a body, so a worker's brief stays short whatever the number of lines. An **extract** step cuts a part out of a larger body or changes a signature, and the golden proves it. No step renames an item. Every step leaves a `pub use` at each old path a test names (`view::draw`, `view::bands`, `view::TOO_SMALL`, `view::panes::draw`, `view::footer::key_line`, `view::footer::labels`, `view::header`, `theme::Theme` in cut 1, and the `state::` paths of 13.2 in cut 2), so no test goes red between steps. The close step of each cut moves the tests to the new paths and removes the re-exports.

### 12.1 Cut 1: 32 steps

| Step | Item moved or written, with its old place | New path | Verify |
|------|-------------------------------------------|----------|--------|
| **A. Guards** | | | |
| C1-01 | The golden's writer and reader and the 30 frame states (section 9) | `T/golden.rs`, `T/golden/lists.txt`, `chat.txt` | `golden_` tests pass twice, and a changed colour in a scratch copy of `theme.rs` fails them |
| C1-02 | The 2d rows of the list panes, header, footer, banner and composer | `T/golden.rs`, `T/golden/lists.txt`, `chat.txt` | the same |
| C1-03 | The 2d rows of the answer panel, palette and help panel, then `state_table_is_complete`. The frame count, bytes and seconds are written down | `T/golden.rs`, `T/golden/panels.txt` | the same, and removing one state from the golden fails the completeness test |
| C1-04 | Both checks with the cut-1 rows, the debt list of today and the two scanner tests | `T/architecture.rs` | the debt list's count is recorded, both scanner tests pass |
| **B. Leaves** | | | |
| C1-05 | `printable`, `strip_hidden` from `theme.rs`, `clip`, `pad`, `count`, `tail` from `panes.rs`, `head_within`, `tail_within` from `overlay.rs`, then the age labels of section 11 with their tests. `age` takes `now` (**extract**) | `S/text/mod.rs`, `S/text/age.rs` | CG, `rg -n 'crate::theme' $S/state.rs` prints nothing |
| C1-06 | The numbers of section 6.3, read by `state.rs` and `view/` from one place | `S/style/metrics.rs` | CG, `rg -n '== 24\|< 24\|>= 120\|saturating_sub\(7\)' $S/state.rs $S/view` prints nothing, and `rg -n 'PANEL_PADDING' $S` names `view/mod.rs`, `view/overlay.rs` and `state.rs` |
| **C. Measurement out of view** | | | |
| C1-07 | `open_count`, `bot_count`, `working_count`, `first_run` | the counts block at the end of `S/state.rs` | CG |
| C1-08 | `Bands`, `bands`, `body_rect`, then `Geometry`, `geometry` | `S/layout/frame.rs`, `S/layout/pane.rs` | CG |
| C1-09 | The answer panel's layout and its status line (section 11). `ListLayout` gains `mark` and the panel draws it (**extract**) | `S/layout/overlay.rs` | CG, the golden's scrolled answer panel states pass |
| C1-10 | The palette's rectangle, window and confirm fit, `confirm_text` with them. `palette_inner` is arithmetic on `PANEL_PADDING` with its test (**extract**) | `S/layout/palette.rs` | CG, `rg -n 'crate::view' $S/state.rs` prints nothing |
| **D. Components and screens** | | | |
| C1-11 | `clip_spans` and the list, `header`, `tab_bar`, `too_small`, then `rule` (**extract**) | `S/components/` | CG |
| C1-12 | `banner`, `status_line`, `footer_keys` | `S/components/` | CG |
| C1-13 | `pane_frame`, `pane_title`, `loading`, `error_body`, `empty_state`, `first_run` | `S/components/` | CG |
| C1-14 | `status_mark`, `activity_row`, then `group_heading` (**extract**) | `S/components/` | CG |
| C1-15 | `inbox_row`, `routine_row`, `picker_row` | `S/components/` | CG |
| C1-16 | `detail_block` | `S/components/` | CG |
| C1-17 | `turn`, `scroll_marker`, `working_line` (**extract**, the arms of `chat_line`) | `S/components/` | CG |
| C1-18 | `composer` | `S/components/` | CG |
| C1-19 | `panel` (**extract**, the three bordered blocks), then `overlay_panel` | `S/components/` | CG |
| C1-20 | `palette_panel`, `palette_confirm`, `help_panel` | `S/components/` | CG |
| C1-21 | The draw order, `body.rs` and the four panes. `view/` is removed and `lib.rs` keeps a `view` module of re-exports for the old paths | `S/screens/`, `S/lib.rs` | CG, `test ! -d $S/view` |
| **E. Style** | | | |
| C1-22 | `git mv` `theme.rs` to `style/mod.rs`, re-exported as `theme`. Then `look.rs` with the types and builders and `sheet.rs` with section 6.1, and the `sheet_` tests | `S/style/` | CG, `sheet_matches_the_consts` passes and a bad hex in a scratch copy fails the build |
| C1-23 | Components 1 to 8 and 22 to 24 read the look | their files | CG, those files off the literal debt list |
| C1-24 | Components 9 to 21 | their files | CG |
| C1-25 | Components 25 to 29 and `screens/`, then `clip` and `clip_spans` take the ellipsis in place of `ascii` (**extract**). Each caller passes the look's `ellipsis` glyph, and the unit tests of `clip` pass `"…"` or `"..."` where they passed `false` or `true`, with their expected values unchanged | their files, `S/text/mod.rs`, `S/components/mod.rs` | CG, the literal debt list is empty and `rg -c 'pub fn clip\(text: &str, width: usize, ellipsis: &str\)' $S/text/mod.rs` prints `1` |
| C1-26 | Remove `SYSTEM`, `MONO`, `GLYPHS`, `Glyph` and the three `Theme` glyph methods. `Colors` and `Theme::colors()` are filled from the sheet. `ascii_symbol` moves. A unit test that only reads a removed table is named in the step's report with the test that replaces it | `S/style/mod.rs`, `S/style/ascii.rs` | CG, `rg -n 'SYSTEM\|MONO\|GLYPHS' $S --glob '*.rs'` prints nothing, because `S/README.md:80` names them until C1-31 |
| **F. Library** | | | |
| C1-27 | The gallery, its five entry files, coverage, draw and every-key tests and its ANSI output | `T/gallery.rs`, `T/gallery/` | the three tests pass, `-- --nocapture` prints 29 names, removing one entry fails the coverage test |
| C1-28 | The frame writer and its script (8.2) | `T/common/frames.rs`, the six compare sites, `CR/design/write-frames.sh` | the script on the unchanged crate writes nothing (`git status --short $CR/design` prints nothing), and in a scratch copy a changed glyph is written into its frame rows |
| C1-29 | The component reference with its picture column reading "after 020.009", and the README link | `.skilled/skills/system-skilled-bots/assets/screenshots/components/index.md`, the skill README | `rg -c 'components/' index.md` prints `29`, `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots` passes |
| **G. Close of cut 1** | | | |
| C1-30 | Tests import the new paths, the `view` and `theme` re-exports go, both cut-1 debt lists are empty | `T/*.rs`, `S/lib.rs` | CG, `rg -n 'crate::(view\|theme)\b\|bots_tui::(view\|theme)\b' $S $T` prints nothing |
| C1-31 | A code README for each new folder, the styling guide among them, the crate and `src` READMEs, and every live document that names `src/view/` or `src/theme.rs`. The durable directory manifest is written again by its own script | `S/*/README.md`, `CR/README.md`, `S/README.md`, `T/README.md`, the skill's references, catalog and playbook, `ARCHITECTURE.md`, `.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json` | `rg -n 'src/(view/\|theme\.rs)' $CR/README.md $CR/src $CR/tests $SK --glob '!*.png'` prints nothing, `test_readme_manifest.py` prints no `FAILURES` |
| C1-32 | Whole gate, the 87 shots of `$BASE1` and of this head compared, `End of cut 1: <sha>` and the summary of cut 1 | `implementation-summary.md`, `scratch/capture/` | every cut-1 acceptance row's command |

### 12.2 Cut 2: 31 steps

| Step | Item moved or written | New path | Verify |
|------|-----------------------|----------|--------|
| **H. Base and pictures** | | | |
| C2-01 | Re-read every range of sections 10 and 11 on this base and place the items 020.002 to 020.007 added. Write `Base of cut 2: <sha>` into `implementation-summary.md` and this head's test names into `scratch/base-tests-cut2.txt` | `design/ui-architecture.md` sections 10 and 11 | the script's item count equals `rg -c` of top-level items |
| C2-02 | Re-take the golden at this base and add the key table dump | `T/golden/`, `T/golden/keys.txt` | `golden_` passes twice, swapping two rows in a scratch copy fails `keys.txt` |
| C2-03 | The import rows of the moved modules with today's debt | `T/architecture.rs` | the debt count is recorded |
| C2-04 | The 29 pictures and the picture column | `scratch/gallery/`, the skill's `assets/screenshots/components/desktop/` and `components/mobile/` | `find .../components/desktop .../components/mobile -name '*.png' \| wc -l` prints `29` |
| **I. Leaves** | | | |
| C2-05 | `EpochMs`, `ItemId`, `BotId`, `Tab`, `Surface`, `impl Tab`. `model.rs` and `keys.rs` import it, `state` re-exports | `S/ids.rs` | CG, two cycles off the debt list |
| C2-06 | `wrap`, `elapsed_label`, then the draft functions | `S/text/mod.rs`, `S/text/age.rs`, `S/text/draft.rs` | CG |
| C2-07 | `git mv` `state.rs` to `state/mod.rs`, nothing else | `S/state/mod.rs` | CG, `git diff -M --stat` shows a rename only |
| C2-08 | The counts block and the status types | `S/state/status.rs` | CG |
| C2-09 | The chat measurements with their two tests, `palette_visible`, `help_visible` | `S/layout/chat.rs`, `S/layout/palette.rs` | CG |
| **J. Split the reducer** | | | |
| C2-10 | `on_list_action`, `on_drill_action`, `reconcile_selection`, `clamp_scroll`, tests and shared helpers | `S/update/lists.rs`, `test_support.rs`, `mod.rs` (empty shell) | CG |
| C2-11 | The answer panel's actions with their tests | `S/update/overlay.rs` | CG |
| C2-12 | The chat's actions with their tests | `S/update/chat.rs` | CG |
| C2-13 | Reads, replies and identity with their tests | `S/update/reads.rs` | CG |
| C2-14 | Answers and verbs with their tests | `S/update/answers.rs` | CG |
| C2-15 | Shell actions with their tests | `S/update/shell.rs` | CG |
| C2-16 | `update`, `on_tick`, `tick_exit_hint`, `on_resize`, `on_key`, `apply` | `S/update/mod.rs` | CG, the debt list has no `state` to `layout` and no `state` to `update` line |
| **K. Split the data** | | | |
| C2-17 | Messages and effects | `S/state/messages.rs` | CG |
| C2-18 | The answer panel's data | `S/state/overlay.rs` | CG |
| C2-19 | The chat's data | `S/state/chat.rs` | CG |
| C2-20 | The palette's data | `S/state/palette.rs` | CG |
| C2-21 | Help lines | `S/state/help.rs` | CG |
| C2-22 | Contexts, conditions and the exit hint | `S/state/context.rs` | CG |
| C2-23 | List keys, filters, `activity_key` to `routine_line` | `S/state/rows.rs` | CG, `S/state/mod.rs` holds only what section 10 lists for it |
| **L. Keys and cli** | | | |
| C2-24 | The four binding tables | `S/keys/shell.rs`, `lists.rs`, `overlay.rs`, `chat.rs` | CG, `keys.txt` unchanged |
| C2-25 | Types and resolver, then the tests | `S/keys/mod.rs`, `S/keys/tests.rs` | CG, `keys.txt` unchanged |
| C2-26 | Program and argv, then child start, wait and kill | `S/cli/argv.rs`, `S/cli/child.rs` | CG |
| C2-27 | Reads, then writes and the chat send | `S/cli/read.rs`, `S/cli/write.rs` | CG |
| C2-28 | Parsing and refusals | `S/cli/parse.rs`, `S/cli/mod.rs` | CG |
| **M. Close of cut 2** | | | |
| C2-29 | Tests import the new paths, every temporary re-export and every debt line goes | `T/*.rs`, `S/lib.rs`, `S/state/mod.rs` | CG, `rg -n 'pub use crate::' $S` prints nothing, both debt lists are empty |
| C2-30 | The READMEs of the new folders and every live document that names `src/state.rs`, `src/keys.rs` or `src/cli.rs`, among them `ARCHITECTURE.md` lines 130, 131, 159, 663 and 667 to 684, 735 and 839 at the base. The manifest again | the same set as C1-31 | the scan of T019 prints nothing, playbook 58/0, `test_readme_manifest.py` prints no `FAILURES` |
| C2-31 | Whole gate, the 87 shots of `$BASE2` and of this head compared, and the summary | `implementation-summary.md`, `scratch/capture/` | every acceptance row's command |

### 12.3 The place of each cut in the crate order

The crate is written by one unit at a time (PD-1). With this unit's two cuts the order is:

**019.003, then 020.010 cut 1, then 020.009, then 020.002 to 020.007, then 020.010 cut 2.**

- **Cut 1 before 020.009.** 009 restyles the app through the sheet and the components instead of drawing the same views twice. Its VR rows then edit values in `sheet.rs` and bodies in `components/` (14.1).
- **Cut 2 after 020.007, the last crate unit of 020.** 24 of the 28 TX rows of 002 to 007 name `state.rs` and 15 name `keys.rs` by line. Built after them, cut 2 forces no TX row to translate its paths and its tests through a re-anchor table, reads `state.rs` once in its last shape, and keeps the riskiest move apart from every row that adds behaviour. Nothing the operator asked for waits on it: the style sheet, the library and the gallery are in cut 1.
- **The cost of that place.** `state.rs` grows with those rows, so cut 2 re-reads its ranges (C2-01), and this unit stays open until then. The alternative is cut 2 straight after 009 and before 002: the TX rows then land in small files, and each of them reads its paths through 14.2. The operator decides with the build order (section 18).
- Cut 2 changes no drawn cell, so 008's after set may be taken before or after it.

The risk order, highest first: cut 2's group J (the reducer), C1-09 (the answer panel's layout), C1-18 and C1-19 (the composer and the panels), C1-23 to C1-25 (the restyle), then the rest.

---

## 13. MOVE MAP

Sections 7, 10 and 11 map every item. The public paths a test, a sibling or `state.rs` names:

### 13.1 Cut 1

| Old | New |
|-----|-----|
| `bots_tui::theme::Theme` | `bots_tui::style::Theme` |
| `bots_tui::view::draw` | `bots_tui::screens::draw` |
| `bots_tui::view::bands` | `bots_tui::layout::frame::bands` |
| `bots_tui::view::TOO_SMALL` | `bots_tui::components::too_small::TOO_SMALL` |
| `bots_tui::view::panes::draw` | `bots_tui::screens::body::draw` |
| `bots_tui::view::footer::key_line`, `labels` | `bots_tui::components::footer_keys::key_line`, `labels` |
| `bots_tui::view::header::*` | `bots_tui::components::header::*`, and the age labels at `bots_tui::text::age` |
| `bots_tui::view::palette_confirm_shown`, `window_start`, `palette_rect` | `bots_tui::layout::palette::` the same names |

### 13.2 Cut 2

| Old | New |
|-----|-----|
| `bots_tui::state::{update, ...}` functions / types | `bots_tui::update::update` / `bots_tui::state` |
| `bots_tui::state::{chat_window, chat_lines, chat_window_rows}` | `bots_tui::layout::chat` |
| `bots_tui::state::{BotId, ItemId, Tab, Surface}` | `bots_tui::ids` |
| `bots_tui::state::{activity_key, exit_hint_text, palette_armed, palette_listed}` | `bots_tui::state::rows`, `context` and `palette`, re-exported from `state` |
| `bots_tui::cli`, `bots_tui::keys`, `bots_tui::model`, `bots_tui::app::App`, `bots_tui::Options` | same path |

---

## 14. RE-ANCHOR TABLE

Cut 1 lands before 009 and 002 to 007, so their rows read the cut-1 paths for drawing and style. Cut 2 lands after all of them, so their `state.rs`, `keys.rs` and `cli.rs` paths stay as written.

### 14.1 020.009 rows (VR), as of `1abef0280c0`

| Row | Files it names today | Where the work lands |
|-----|----------------------|----------------------|
| VR-01 | `src/theme.rs`, `src/lib.rs`, `src/main.rs` | `style/sheet.rs` (values, tiers, new inks, roles and glyphs), `style/look.rs` (no reshape, 5.5), `style/ascii.rs` (new stand-ins), `lib.rs` and `main.rs` (the tier rule). Its test `vr_01_` goes to `style/look.rs`. Notices unchanged |
| VR-02 | `src/view/mod.rs`, `src/state.rs`, `src/view/banner.rs` | `style/metrics.rs` (`CHROME_ROWS`), `layout/frame.rs`, `state.rs`, `components/banner.rs` |
| VR-03 | `src/view/header.rs`, `tabs.rs`, `mod.rs` | `components/header.rs`, `components/tab_bar.rs`, `components/rule.rs`, `screens/mod.rs` |
| VR-04 | `src/view/footer.rs`, `banner.rs`, `mod.rs` | `components/status_line.rs`, `components/footer_keys.rs`, `components/banner.rs`, `screens/mod.rs` |
| VR-05 | `src/view/footer.rs` | `style/sheet.rs` (`footer`), `components/footer_keys.rs` only if text moves |
| VR-06 | `src/view/panes.rs` | `components/activity_row.rs`, `inbox_row.rs`, `routine_row.rs`, `group_heading.rs`, `pane_title.rs`, `screens/*.rs`, `layout/pane.rs` |
| VR-07 | `src/model.rs`, `state.rs`, `lib.rs`, `view/panes.rs` | `model.rs`, `state.rs` (the offset function), `text/age.rs` (times), `components/detail_block.rs`, `layout/pane.rs`, `lib.rs` |
| VR-08 | `src/view/panes.rs` | `components/empty_state.rs`, `loading.rs`, `error_body.rs`, `first_run.rs` |
| VR-09 | `src/view/panes.rs`, `src/state.rs` | `components/turn.rs`, `composer.rs`, `working_line.rs`, `screens/chat.rs`, `state.rs` |
| VR-10 | `src/model.rs`, `view/overlay.rs`, `view/mod.rs`, `state.rs` | `components/panel.rs`, `overlay_panel.rs`, `palette_panel.rs`, `help_panel.rs`, `layout/overlay.rs`, `layout/palette.rs`, `model.rs`, `state.rs` |
| VR-12 | crate READMEs | `S/style/README.md`, `S/components/README.md`, `S/screens/README.md` and the READMEs of C1-31 |
| VR-14 | `model.rs`, `state.rs`, `view/mod.rs`, `panes.rs`, `view/sidebar.rs` (new) | `components/sidebar.rs` (new), `state.rs`, `layout/frame.rs`, `screens/mod.rs`, `model.rs` |
| VR-15 | `view/panes.rs`, `state.rs` | `layout/pane.rs`, `components/pane_frame.rs`, `state.rs` |
| VR-11, VR-13, VR-16, VR-17, VR-19 | none, or tests and shots | unchanged. VR-16 stays in `T/pty_smoke.rs` |

The Breaks columns of VR-01 to VR-10 name "unit tests of" a file. Those tests moved with their item in cut 1: `src/theme.rs` to `style/`, `src/view/mod.rs` to `layout/frame.rs`, `layout/palette.rs` and `screens/mod.rs`, `src/view/overlay.rs` to `layout/overlay.rs` and `components/overlay_panel.rs`, `src/view/panes.rs` to the component and screen files. Each VR row gains two breaks: the golden, rewritten in its own commit, and the gallery entries of the component it draws. A row that changes a glyph or a column width runs the frame writer, which rewrites `design/mockups.md` and `design/chat-mockups.md` with their packet copies (VR-01's Breaks list names both). 009's Files to Change names `src/view/sidebar.rs`, which becomes `src/components/sidebar.rs`.

### 14.2 020.001 to 020.008 rows

`W` is the file the row writes after cut 1. Rows with no crate file are 001's sixteen and TX-21. Paths of `state.rs`, `keys.rs`, `cli.rs`, `app.rs`, `event.rs`, `terminal.rs`, `lib.rs` and `data.rs` are unchanged by cut 1 and are not repeated.

| Row | Drawing and style files today | After cut 1 |
|-----|-------------------------------|-------------|
| TX-01, TX-23, TX-26 | none | same |
| TX-07 | `theme.rs`, `view/panes.rs` | `style/look.rs` (the `Frames` type), `style/sheet.rs` (the `spinner` line), `components/status_mark.rs`, `components/working_line.rs` |
| TX-08 | `view/footer.rs` | `components/status_line.rs` |
| TX-02, TX-10, TX-11, TX-15 | none | same |
| TX-13, TX-27, TX-05, TX-06 | `view/panes.rs` | `components/composer.rs` |
| TX-03 | `view/panes.rs` | `components/detail_block.rs`, `layout/pane.rs`, `style/metrics.rs` (`WIDE`, which 004's tasks name at `view/panes.rs:36`) |
| TX-09 | `view/mod.rs` | `components/help_panel.rs` |
| TX-14 | `view/mod.rs` | `components/palette_panel.rs` |
| TX-20 | `view/mod.rs` | `components/palette_panel.rs`, `style/sheet.rs` (a role) |
| TX-24 | `view/tabs.rs` | `components/tab_bar.rs` |
| TX-04 | `view/markdown.rs` (new), `view/mod.rs`, `view/panes.rs` | `components/markdown.rs` (new), `components/turn.rs`, `screens/chat.rs`, roles in `style/sheet.rs` |
| TX-17 | `theme.rs`, `view/overlay.rs`, `view/mod.rs` | `style/sheet.rs` (the `dark` and `light` ink blocks), `style/look.rs` (the theme choice), `components/theme_list.rs` (new) on `components/panel.rs` |
| TX-19 | `view/highlight.rs` (new), `view/mod.rs`, `view/panes.rs`, `theme.rs` | `components/highlight.rs` (new), `components/markdown.rs`, `style/sheet.rs` |
| TX-12, TX-16, TX-22 | `view/panes.rs` | `components/scroll_marker.rs`, `components/turn.rs`, `screens/chat.rs` |
| TX-18 | `view/overlay.rs` | `components/panel.rs` |
| TX-25 | none | same |
| TX-28 | `view/panes.rs` | `components/composer.rs`, `components/file_list.rs` (new) |
| 008 | its inventory's 133 source lines | the after set's inventory is written again from the crate of that day, as 008's own tasks say. The before set stays as it is |

### 14.3 Lines for the parent's amendment

PD-3 of 020's spec names `view/markdown.rs` and `view/highlight.rs`, and the Shared files table names the old files. Both are the parent's and change in its next amendment, not here. The amendment adds:

- **The order.** 019.003, then 020.010 cut 1, then 020.009, then 020.002 to 020.007, then 020.010 cut 2 (12.3).
- **The golden line.** "Every TX and VR row whose change draws a different cell rewrites `tests/golden/` with `BOTS_GOLDEN_WRITE=1` in its own commit, and runs `design/write-frames.sh` when it changes a glyph or a column width."
- **The sibling checks that read a path cut 1 or cut 2 moves.** These fail or read the wrong line after the move and are re-pointed in the amendment, since this unit writes no sibling spec (T019): the table in section 19.

### 14.4 Tests

No test changes what it asserts. Each changes its `use` lines at C1-30 and C2-29 by the move map, and the frame compare sites gain one `write_rows` line at C1-28. The first-run, frame, label and pty tests stay whole. Unit tests travel with their item (sections 10 and 11). `T/README.md` gains `golden`, `architecture` and `gallery`.

---

## 15. RESTRAINT PASS

Each addition with its present use. An addition with none was cut.

| Added | Present use |
|-------|-------------|
| `style/sheet.rs`, `look.rs` | The operator's request of 2026-12-02 |
| Three tiers, the 16-colour weights and the background in `look.rs` | 009's VR-01, the next crate unit, writes `muted`, `attention`, the tile and the band with them (5.5). Without them VR-01 reshapes the sheet one unit later |
| `Inks` named by roles | Every role drawn in one ink follows one edit, and 005's TX-17 swaps inks per theme without touching a role |
| `style/metrics.rs` | Each number is written in two places today or is read by both the drawing and the key logic (6.3) |
| `text/` (two files in cut 1) | Shared string functions that `state.rs`, `layout/` and the components all call, and two of three copies of a width walk end |
| `layout/` | The answer panel's and the palette's measures, which the reducer reads, leave `view/` without going into a component |
| `components/`, one file per part | The operator's request. `panel.rs` has three drawn users today, `status_mark.rs` three |
| `screens/` | The four panes and the draw order have no other home |
| `T/golden.rs` | Proves this unit, and is the only test that reads the colours 009 and 005 change |
| `T/architecture.rs` | Four cycles exist today that no test stops, and the literal rule is what makes the sheet true |
| `T/gallery.rs`, `index.md` | The operator's request, visible from cut 1 |
| `write_rows`, `write-frames.sh` | The operator's ease of a glyph or spacing change, and 009's VR-01 changes `›` to `❯` in both documents next |
| Cut 2's `ids`, `state/`, `update/`, `keys/`, `cli/` | The request's "really clear file names, folder structure", `state.rs` of 6400 lines and 24 TX rows that name it |

Cut, with the reason:

| Cut | Why |
|-----|-----|
| The JSON file and its schema | Rust sheet recommended (5.3). The operator's choice, one step away (5.2) |
| Reading the sheet from a path, `--style`, a `bots ui --style` pass-through | A rebuild costs 2.2 s, and `.skilled/bin/bots.cjs` has other writers |
| Per-user override under the state root, live reload | No user, the owner-only rule D4, a watcher or a poll in the draw loop |
| Selectors and specificity | No user |
| The `Frames` type for the spinner now | 002's TX-07 is its user and adds it with its line, without reshaping another line |
| The tier rule now | VR-01 writes it in `lib.rs`. Cut 1 passes one tier |
| An indent and a panel padding in the sheet | The key logic reads both (6.3) |
| A MONO table in the sheet | Mono is a rule |
| A `Role` enum, a lookup by name, a macro for roles | Struct fields do it |
| A `Component` or `Widget` trait, a struct per part | Functions do it |
| Folders inside `components/` | 29 files in one listing |
| A gallery screen, `--demo` flag | A key and a screen with no user |
| A golden of the gallery, a gallery in Mono and ASCII | The frame golden covers both |
| A second component document | `index.md` is the one |
| The pictures in cut 1 | 009 redraws at least six components (section 7) |
| The key table dump in cut 1 | Cut 1 moves no key code. `T/render_keys.rs:195` already holds the table, and `keys.txt` comes with the keys split |
| Five `text/` files | Two in cut 1 and the draft functions in a third in cut 2 hold about 415 lines |
| `ids.rs` in cut 1 | `text/` names `EpochMs` alone, which cut 2 moves |
| A `runtime/` folder for `app.rs`, `event.rs`, `terminal.rs`, `data.rs` | Nobody asked for it, and 019.003 writes them |
| A workspace of crates, insta, VHS | `research.md` section 13 |
| Words of the app in the sheet | Words are not style |

---

## 16. REJECTED

| Option | Reason |
|--------|--------|
| The JSON file as the default | Section 5.3. Kept as the operator's alternative |
| Per-component style blocks | One place becomes 29, and a theme must reach each |
| Layout sizes in the sheet | The key logic reads them, so a wrong value changes what a key does |
| Feature folders, one per tab | They cut across the one reducer and the one key table |
| Reducer and data in one folder | The cycle with `layout` stays |
| Moving and restyling in one step | Two ways to fail in one diff |
| Keeping `state.rs` and only adding files | A newcomer still opens 6400 lines |
| One build of 71 steps before 009 | Both asked-for parts land about 20 steps later, and the `state.rs` split would sit in front of 009 for no part of the request |
| Writing the frame documents from the golden | The golden and the frames hold different states and formats. The frame tests' own draws are what they compare |

---

## 17. RISKS

| Risk | Answer |
|------|--------|
| A moved line changes a cell | The golden fails, and the step is reverted |
| A part drawn with no style today gets a role, and its `reset` colour covers a colour a parent line sets | The golden compares the colour of each cell. Where it differs the part keeps no style in that place |
| 019.003 or 002 to 007 move ranges | Each cut's first step rebuilds them, and the map names items (section 11) |
| Two units need the crate | One unit at a time (PD-1). This unit stops between groups if the order changes |
| 009's design changes while cut 1 is built | The component names come from what is drawn today. A change of look edits values and bodies, not names |
| A change of the look by hand forgets the golden | `CG` fails and names the frames |
| The frame writer hides a real change | Run by hand only, never in CI, its diff read in the commit, and the golden must be rewritten as a second, separate diff |
| The literal check is too blunt | Each breach is one line of the debt list with a reason, and the list is empty at the end of each cut |
| The golden hides a real change by being rewritten | Only C1-01 to C1-03 and C2-02 write it in this unit, and `git diff` of `T/golden/` is empty for every other step |
| The unit stays open across six other units | Cut 1 closes its own rows (section 12.1 C1-32), and cut 2 is a separate dispatch |

---

## 18. OPEN POINTS FOR THE OPERATOR

1. Style form: the Rust sheet (recommended, 5.1) or the JSON file (5.2).
2. The path flag: none (chosen), or one `--style <path>` on `bots-ui` on top. The 2.2 s rebuild is the cost of none.
3. Build order: cut 1 after 019.003 and before 020.009, which is AD-2 of `spec.md`, and cut 2 after 020.007 (12.3), or straight after 020.009.
4. The parent's rows (PD-3, the Shared files table, the Phase map, the order and the golden line) change in the parent's next amendment (14.3).

---

## 19. SIBLING CHECKS THAT READ A MOVED PATH

Collected on 2026-12-03 from the `.md` files of 020.001 to 020.008 in this worktree and 020.009 in WT 639, outside `research/`, `scratch/` and `review/`. Each check reads a path or a line that cut 1 or cut 2 moves and is re-pointed in the parent's amendment (14.3).

The order of 12.3 decides which checks break. A check of 020.002 to 020.009 that reads `src/view/` or `src/theme.rs` runs after cut 1 and breaks. A check that reads `src/state.rs`, `src/keys.rs` or `src/cli.rs` runs in its own unit's build, before cut 2, and holds: 8 such checks, among them 009's `git diff --quiet "$BB" -- $CR/src/keys.rs` (`spec.md:201`, `tasks.md:191`, `acceptance-criteria.md:74`). The 45 `ct` and `vt` filters read test names only and hold. Three checks read `$CR/src` whole and still find what they look for (005 `spec.md:82`, 009 `spec.md:89`, `tasks.md:137`). These 24 break:

| Folder | File:line | Reads | After cut 1 |
|--------|-----------|-------|-------------|
| 002 | `plan.md:116` | `pub const SYSTEM` in `src/theme.rs` | the inks of `src/style/sheet.rs` |
| 003 | `plan.md:114` | `draft\|composer` in `src/view/panes.rs` | `src/components/composer.rs` |
| 004 | `plan.md:113` | `const WIDE` in `src/view/panes.rs` | `src/style/metrics.rs` |
| 004 | `plan.md:114` | `draw_help\|draw_palette` in `src/view/mod.rs` | `src/components/help_panel.rs`, `palette_panel.rs` |
| 004 | `spec.md:79` | `const WIDE` in `src/view/panes.rs` | `src/style/metrics.rs` |
| 004 | `tasks.md:50` | the same | the same |
| 004 | `tasks.md:156` | the same | the same |
| 005 | `plan.md:118` | `pub const SYSTEM\|pub const MONO` and `Colors` in `src/theme.rs` | `src/style/sheet.rs`, `Colors` in `src/style/mod.rs` |
| 005 | `plan.md:119` | `pub fn draw` in `src/view/mod.rs`, `panes.rs`, `overlay.rs` | `src/screens/`, `src/components/overlay_panel.rs` |
| 005 | `spec.md:79` | `pub const SYSTEM` in `src/theme.rs` | `src/style/sheet.rs` |
| 005 | `tasks.md:158` | the same | the same |
| 006 | `plan.md:107` | `PgDn` in `src/view/panes.rs` | `src/components/scroll_marker.rs` |
| 006 | `plan.md:108` | `scroll\|follow` in `src/view/panes.rs` | `src/screens/chat.rs`, `src/components/scroll_marker.rs` |
| 006 | `spec.md:78` | `PgDn` in `src/view/panes.rs` | `src/components/scroll_marker.rs` |
| 006 | `tasks.md:50` | the same | the same |
| 006 | `tasks.md:159` | the same | the same |
| 007 | `plan.md:112` | `draft\|composer` in `src/view/panes.rs` | `src/components/composer.rs` |
| 008 | `plan.md:113` | `MIN_COLS`, `MIN_ROWS`, `WIDE`, `DETAIL_BAND` in `src/view` | `src/style/metrics.rs` |
| 008 | `spec.md:79` | the same | the same |
| 009 | `plan.md:98` | `Theme::muted\|Theme::state_style` in `src` | roles in `src/style/sheet.rs`, read through `look.role` |
| 009 | `spec.md:77` | `Color::(Blue\|Magenta\|DarkGray)` in `src/theme.rs` | `BLUE`, `MAGENTA`, `DARK_GRAY` in `src/style/sheet.rs` |
| 009 | `spec.md:82` | `saturating_sub\(7\)` in `src/state.rs` and `src/view/mod.rs` | `CHROME_ROWS` in `src/style/metrics.rs` |
| 009 | `spec.md:85` | `Modifier::REVERSED` in `src/view` | `.reversed()` in `src/style/sheet.rs` |
| 009 | `spec.md:133` | phrases in `src/view/README.md` | `src/components/README.md`, `src/screens/README.md` |

A Measured Behavior line among them records what was true when its spec was written and is not rerun. It still points the next reader at the wrong file, so it is re-pointed with the rest. The 88 `src/view/` citations in 008's `inventory.md` are citations, not checks, and 008's own tasks rewrite its after set's inventory (14.2).

---

## 20. ANSWERS TO THE THREE REVIEWS OF 2026-12-03

Each finding was checked against the source before it was answered.

| Finding | Held | Answer |
|---------|------|--------|
| P1-1 prompt layout breaks the import table | Yes: `view/overlay.rs:215` calls `head`, `:221` calls `gone_options` | Both go to `layout/overlay.rs`, only the mark goes to the panel (section 11) |
| P1-2 `confirm_text` assigned twice | Yes: `view/mod.rs:188`, `194`, `state.rs:2156` | It stays in `layout/palette.rs`, the component calls it (component 28) |
| P1-3 `panes.rs` map incomplete, group F not pure moves | Yes, the eight and also `kept_groups`, `Pane` and the notes | Every item of `view/` and `theme.rs` has one home (sections 7 and 11), extracts are marked |
| P1-4 removing `Colors` contradicts AC-012 | Yes: `T/render_keys.rs:616`, `741`, `750`, `T/chat.rs:341` | `Colors` and `Theme::colors()` stay, filled from the sheet (6.2 rule 8) |
| P1-5 old test paths go red | Yes: 13 test files `use bots_tui::view` | Every step keeps a `pub use` at each old path, and `view::panes::draw` keeps its name as `screens::body::draw` (12, 13) |
| P1-6 exit-1 check place and test | Yes: `bots.cjs:3049-3058`, `lib.rs:220`, `175`, `185` | The Rust sheet has no start-up check. The JSON step places it on the run branch and tests `--version` and the message (5.2) |
| P1-7 two spacing keys the keys read | Yes: `view/mod.rs:129-131`, `overlay.rs:168`, `state.rs:1569-1572`, `3753-3764` | `PANEL_PADDING` goes to `metrics.rs`, the indent is not a key (6.3) |
| P1-8 nothing proves a glyph or spacing key reaches a cell | Yes | `every_key_reaches_a_cell` perturbs every key (6.2) |
| P1-9 walkthrough understates glyphs and spacing | Yes: 254, 231, 847 and 430 lines, CI diff at `bots-runtime.yml:180-187` | The frame writer, measured on a prototype, and the true cost in 5.1 (8.2) |
| P1-10 009's palette does not fit one function | Yes: `VS:64`, `76-77`, 002's D9 | Tiers, 16-colour weights and backgrounds are made in cut 1, Mono keeps the 16-colour weights, the spinner is TX-07's (5.5) |
| P1-11 siblings not told what breaks | Yes: 004's `tasks.md` reads `const WIDE` in `view/panes.rs` | The golden line, TX-03's `metrics.rs` and the list of sibling checks (14.2, 14.3, 19) |
| P2 names | Yes | One word per concept, the code's type word (DA-13) |
| P2 scanner | Yes: `cli.rs:920`, every test module at its file's end | `crate::CONTRACT` in the cli row, `super::` barred in `mod.rs`, shorthands and `Block::bordered(` in the literal check, cut at the first `#[cfg(test)]` (section 4) |
| P2 visibility | Yes: `activity_keys` 2808, `draft_byte` 3626, `reconcile_picker` 1965, `issue_fetch` 1761 are private | `pub(crate)` in the step that moves each, named in its brief (section 10). The count of 18 is the review's and is re-counted at C2-01 |
| P2 slips | Yes, each | The first version's MS-08 `instant`, `age` and `field` have homes, PF-15 corrected, `status_mark` has one fate, `lib.rs` is no longer "unchanged", `ARCHITECTURE.md` lines in C2-30, a glyph is exactly one cell (sections 1, 3, 6.2, 11, 12) |
| P2 restraint | Yes | `text/` is two files in cut 1, pictures after 009, the style and components land before the `state.rs` split (15) |
| P2 smaller first cut | Yes | Cut 1, 32 steps (12.1) |

### The second review

| Finding | Held | Answer |
|---------|------|--------|
| N1 `Pane` lands in `screens/` | Yes: `panes.rs:428`, `441`, `460` take `&Pane` | `Pane` goes to `components/pane_frame.rs`, and each pane constant to the one screen that names it (section 11) |
| N2 one build base for two cuts | Yes: T009, AC-012 to AC-014, REQ-013 and T020 | A base per cut, `BASE1` at T009 and `BASE2` at C2-01, and the end of cut 1, `END1`, at C1-32. Each proof reads that cut's base and that cut's end (9, 12, `tasks.md`, `acceptance-criteria.md`, `spec.md`) |
| N3 debt lines the cut-1 check cannot hold | Yes: `state.rs` is not checked in cut 1 | C1-05 and C1-10 check `state.rs` with `rg` for `crate::theme` and `crate::view` (4, 12.1) |
| N4 stale requirement range | Yes: REQ-017 at `spec.md:194` | REQ-006 to REQ-017 in `spec.md`, `plan.md` and `tasks.md` |
| N5 four gallery tests against three | Yes: 8.1 names three | Three tests (C1-27, T015) |
| N6 C1-26's `rg` reads a README | Yes: `S/README.md:80` | The `rg` reads `*.rs` only (C1-26, T014) |
| N7 the writer's plain run misses spelled glyphs | Yes: `T/cli_client.rs:313` | The plain run is `CG`'s targets other than `golden`, with `end_to_end` (8.2) |
| N8 two line cites off | Yes: `lib.rs:220`, `175`, `185` | Corrected in 5.2 and in the table above |
| `ellipsis` half-applies | Yes: `panes.rs:176`, `208`, `430`, `1484` and `1893` each write their own | The sheet owns it. `clip` and `clip_spans` take it as an argument at C1-25, and `text/` reads no style (6.2 rule 5, 11, 12.1) |
| Prototype measurements not verifiable | Yes: the prototypes were not kept | Marked as estimates in sections 1, 5.1, 8.2 and 9, measured again at C1-03, C1-22 and C1-28 |

### The third review

| Finding | Held | Answer |
|---------|------|--------|
| R1 `B1` and `B2` name a boundary and a sha | Yes: `spec.md:124-125` against `tasks.md:28` | The shas are `BASE1`, `END1` and `BASE2` in `tasks.md`, `acceptance-criteria.md` and section 12. `B1` and `B2` name only the boundaries |
| Rule 9 keeps `sending…` while component 26 takes `status_text` | Yes: `S/view/overlay.rs:72` and `:74` hold `\u{b7}` and `\u{2026}`, which `components_hold_no_look` bars | `status_text` goes to `layout/overlay.rs` at C1-09 and component 26 draws its line. Reading the glyphs from the sheet would change ASCII bytes, because the ASCII pass draws `…` as `.` and the sheet's `ellipsis` stand-in is three dots (6.2 rule 9, 11, 12.1) |

---

## 21. APPROVAL RECORD

| Field | Value |
|-------|-------|
| **Asked** | 2026-12-03, by this design's third version, the style choice and the order with it |
| **Answer** | Q083, Q084 and Q085 of the 003 parent decision record. On 2026-12-03 at 06:03 the operator chose "Approve, Rust sheet (Recommended)", "010 cut 1 first (Recommended)" and "After 020.007 (Recommended)". So the style sheet is `src/style/sheet.rs`, the JSON walkthrough stays only as the rejected alternative, cut 1 builds after 019.003 and before the 020.009 build, and cut 2 builds after 020.007 |
| **Approved** | Met |
