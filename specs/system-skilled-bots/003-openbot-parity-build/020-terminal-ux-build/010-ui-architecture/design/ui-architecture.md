---
title: "Design: the style file, the component library and the module layout of bots-ui"
description: "One plain style file with named roles, a library of 29 named components with a gallery and a folder layout with one import direction for the bots-ui terminal app, with the move map, the golden that proves nothing changed and the migration steps."
trigger_phrases:
  - "bots ui architecture design"
  - "bots ui style file"
  - "bots ui component library design"
importance_tier: "important"
contextType: "implementation"
version: 1.0.0.0
---

# The style file, the component library and the module layout of bots-ui

The operator asked on 2026-12-02: "Ps we need it easy to style the html / css of our terminal app, and also have proper component library of visual components used in terminal app". There is no HTML or CSS, so this design gives the same ease: one plain file that decides how things look, one named component per visual part with a gallery and a layout of files a newcomer reads without a guide. No drawn cell and no key changes. Nothing is built until the last line reads Met.

---

## 1. INPUTS AND BASE

- Crate (CR): `.skilled/crates/bots-tui`. `S` is `CR/src` and `T` is `CR/tests`. Line numbers are read at `89f7aad26d9`, where no product file differs from `b4ee6a8b259`.
- Research: `research/research.md`.
- Surveys of stage 2, the inputs of the build briefs: `scratch/survey/state.md` (every item and test of `S/state.rs` with its range and callers), `scratch/survey/style.md` (389 style decisions, one per line), `scratch/survey/tests.md` (every test's imports, the drawn states and every source of time) and `scratch/survey/rows-a.md` with `rows-b.md` (what each 020 row names). Checked by script on 2026-12-03: 389 of 389 quoted values stand on their line, and all 167 top-level items of `S/state.rs` found by a second parser have the same range in `state.md`.
- Redesign this must carry: 020.009's `design/visual-spec.md` at `1abef0280c0` in WT 639, read only. It may still change.
- 019.003 edits this crate first: PF-01 (`app.rs`, `event.rs`, `terminal.rs`, `pty_smoke.rs`), PF-06 (`state.rs`, `data.rs`, `cli.rs`), PF-12 (`event.rs`, `app.rs`), PF-13 (`cli.rs`), PF-15 (`pty_smoke.rs`, `cli_client.rs`). Section 11 says how the map survives.

Measured on this machine on 2026-12-03 in a scratch copy of the crate, load 3.7 to 5.4, one run each unless a second is named:

| What | Result |
|------|--------|
| Release build of every crate, registry warm | 6.2 s |
| Release build after one changed colour in `theme.rs` | 2.2 s |
| Debug build after the same change | 0.5 s |
| `cargo test --test panes`, changed colour, build and 70 tests | 0.9 s, of which 0.15 s are the tests |
| Prototype golden: 16 frame states at 3 sizes in 3 modes, 144 frames | 0.13 s and 0.15 s in two runs, 245,627 bytes, 7,369 bytes compressed |

---

## 2. DECISIONS

| ID | Decision | Why |
|----|----------|-----|
| DA-1 | The look lives in one plain file, `S/style/style.json`, embedded at build. Components name roles and nothing else | Section 5, by the operator's own test |
| DA-2 | The file is not read from a path and there is no new flag | A rebuild after a change takes 2.2 s, so a flag saves one command and costs a second source of truth. It stays the operator's one-flag option (section 18) |
| DA-3 | Sizes that the key logic also reads stay in Rust, in `S/style/metrics.rs` beside the file | 13 numbers decide scrolling, what a prompt hides and which keys act, so they are behaviour with tests and not only look |
| DA-4 | Whole-cell golden before the first move, unchanged by every step | The frame tests compare glyphs, and few tests read a colour or a weight (`scratch/survey/tests.md` section 2) |
| DA-5 | Plain functions, one file per component, no trait, no struct with an impl and no macro | The crate has one reducer and one key table. A second owner of state or keys breaks both |
| DA-6 | Folders `keys`, `model`, `text`, `style`, `state`, `layout`, `update`, `components`, `screens` and `cli`, one direction of import, a test that fails on a breach | The four cycles of `research.md` section 5 grew because nothing stopped them |
| DA-7 | Data (`state`), measurement (`layout`) and reducer (`update`) are three folders | The reducer needs measured rows and the measurement needs the data, so one folder for all three keeps the cycle inside |
| DA-8 | Move first, restyle second, in separate steps | Each step then has one way to fail |
| DA-9 | `app.rs`, `event.rs`, `terminal.rs`, `data.rs`, `lib.rs` and `main.rs` stay where they are | 019.003 writes them first, and nothing in the request asks to move them |
| DA-10 | The gallery is a test target, not a screen, a flag or a key | No drawn byte and no key changes |

---

## 3. TARGET TREE

One line per file. A file is new unless it says otherwise. `(r)` marks a file that replaces the old one named.

```text
src/
├── main.rs                  unchanged: passes argv in and the exit code out
├── lib.rs                   unchanged but its module list: arguments, options, start
├── app.rs                   unchanged: the loop
├── event.rs                 unchanged: terminal events and the clock
├── terminal.rs              unchanged: the terminal guard and the signals
├── data.rs                  unchanged: the read worker and the chat worker
├── ids.rs                   BotId, ItemId, EpochMs, Tab and Surface, the names everything shares
├── model.rs                 unchanged but one import: the payload shapes
├── cli/                     (r) cli.rs
│   ├── mod.rs               the public calls, re-exported, and the test helpers
│   ├── argv.rs              Program and the argv of every verb
│   ├── child.rs             starts, waits for and kills a child
│   ├── read.rs              the read calls
│   ├── write.rs             the write calls and the chat send
│   └── parse.rs             turns stdout and stderr into payloads and lines
├── keys/                    (r) keys.rs
│   ├── mod.rs               contexts, keys, conditions, the resolver
│   ├── shell_rows.rs        tab, menu, help and quit rows
│   ├── list_rows.rs         list rows
│   ├── overlay_rows.rs      prompt rows
│   ├── chat_rows.rs         chat rows
│   └── tests.rs             the key table's tests
├── text/                    pure functions over strings, no style and no state
│   ├── mod.rs
│   ├── sanitize.rs          printable and strip_hidden
│   ├── width.rs             clip, pad, count, head and tail within a width
│   ├── wrap.rs              wrap
│   ├── draft.rs             the draft's rows, caret and line edges
│   └── age.rs               age, stale, elapsed and clock labels
├── style/                   the one place that decides how things look
│   ├── mod.rs               Theme and look(), the only style entry
│   ├── style.json           colours, roles, glyphs, borders, spacing
│   ├── schema.rs            the file's shape, its parse and its checks
│   ├── look.rs              the file resolved for a mode: styles, glyphs, numbers
│   ├── metrics.rs           sizes the key logic reads too
│   └── ascii.rs             the last ASCII pass's symbol table
├── state/                   (r) state.rs, what the app knows: data and questions about it
│   ├── mod.rs               State, Remote, PaneState, PaneView, Size
│   ├── messages.rs          Msg, Effect, replies, Verb, Scope
│   ├── rows.rs              list keys, filters and selection lookups
│   ├── status.rs            status line, outcome marks, counts, first run
│   ├── prompt.rs            the prompt's data and list rows
│   ├── chat.rs              the chat's data and picker rows
│   ├── menu.rs              the command menu's data and entries
│   ├── help.rs              the help panel's groups and rows
│   └── context.rs           key contexts, conditions, the exit hint
├── layout/                  where things go: rectangles, windows, wrapped rows
│   ├── mod.rs
│   ├── frame.rs             the bands and the body
│   ├── pane.rs              list and detail geometry, the list window
│   ├── chat.rs              transcript lines, window and composer rows
│   ├── prompt.rs            the prompt's lines, rows and view
│   └── menu.rs              the menu's and help panel's rectangles and fits
├── update/                  how it changes: the reducer
│   ├── mod.rs               update, on_tick, on_resize, on_key, apply
│   ├── reads.rs             refresh, replies, generations, identity
│   ├── answers.rs           answers and operator verbs
│   ├── shell.rs             tabs, menu and help actions
│   ├── lists.rs             list and drill actions, selection, scroll
│   ├── prompt.rs            the prompt's actions
│   ├── chat.rs              the chat's actions and replies
│   └── test_support.rs      fixtures the reducer tests share, test builds only
├── components/              (r) most of view/, one visual part per file, section 7
│   ├── mod.rs               the list of components and clip_spans
│   └── 29 files             section 7
└── screens/                 (r) the rest of view/, what stands where
    ├── mod.rs               draw, the shell's draw order and the ASCII pass
    ├── activity.rs          the Activity pane from its components
    ├── inbox.rs             the Inbox pane
    ├── routines.rs          the Routines pane
    └── chat.rs              the Chat pane
tests/
├── golden.rs                the whole-cell golden and the key table dump
├── golden/                  the golden files
├── architecture.rs          the import check and the literal check
├── gallery.rs               the gallery and its coverage check
├── gallery/                 the fixtures of each component's states
└── every file of today      unchanged but its use lines
```

`S/view/` and `S/theme.rs` are gone at the end. Every new folder carries a code `README.md` (`sk-doc`), and `S/style/README.md` is the styling guide.

---

## 4. MODULE GRAPH AND IMPORT RULES

```text
ids ◄─ model                ids ◄─ keys       ids ◄─ text
   ▲      ▲                        ▲               ▲
   └──────┴──── style ── model     │               │
                  ▲                │               │
   state ─────────┴── metrics only ┴───────────────┘
     ▲
   layout ──► style::metrics
     ▲
   update
     ▲            components ──► layout, state, keys, text, style
     │               ▲
     │            screens ──► components
     └──── app, data, event, cli ───┘
```

| Module | May import from the crate | Ratatui |
|--------|---------------------------|---------|
| `ids` | nothing | no |
| `model` | `ids` | no |
| `keys` | `ids` | no |
| `text` | `ids`, `model` (for `parse_utc`) | no |
| `style` | `model` (for `RunState`), `Options` of `lib` | yes |
| `state` | `ids`, `model`, `keys`, `text`, `style::metrics` | no |
| `layout` | `ids`, `model`, `state`, `text`, `style::metrics` | `ratatui::layout` only |
| `update` | `ids`, `model`, `keys`, `state`, `layout`, `text` | no |
| `components` | `ids`, `model`, `keys`, `state`, `layout`, `text`, `style` | yes |
| `screens` | all of the row above, `components`, `Options` of `lib` | yes |
| `cli` | `ids`, `model`, `state` | no |
| `data` | `ids`, `state`, `cli` | no |
| `event` | `ids`, `keys`, `state`, `terminal` | no |
| `terminal` | nothing | no |
| `app`, `lib`, `main` | any | yes |

`super::` stays inside its folder. A component never calls a screen, a screen never calls another screen and no drawing module calls `update`. The table binds shipped code. Unit tests in `#[cfg(test)]` modules may import any module, as today's tests of the prompt draw a whole frame.

**The check** is `T/architecture.rs`, two tests and one scanner test each. It reads the sources through `CARGO_MANIFEST_DIR`, drops comments and every `#[cfg(test)]` module, and then:

- `imports_follow_the_table`: each `crate::<module>` word in a file must be in its row, and a grouped `use crate::{` fails by itself so one line names one module.
- `components_hold_no_look`: under `components/` and `screens/` no `Color::`, `Modifier::`, `.fg(`, `.bg(`, `add_modifier`, `Style::default(`, `BorderType::`, `Padding::`, no character at or above U+0080 and no `\u{` escape.

Both begin with the known breaches as a list in the test, one line per file and word. A step may only remove lines, or name in its brief the temporary line it adds. The list is empty at MS-67. Each scanner test feeds a small bad source and asserts that the scanner names it, so a broken scanner cannot pass.

---

## 5. THE STYLE CHOICE

The question put to both forms: what does the operator do, step by step, to change a colour, a weight, a spacing or a glyph and see it in every component?

### 5.1 One plain style file (chosen)

1. Open `.skilled/crates/bots-tui/src/style/style.json`. The four things sit in four blocks: `colors`, `roles` (with their `weight`), `glyphs`, `spacing`.
2. Change a value.
   - Colour: `"dim": "darkgray"` becomes `"dim": "#808080"`. Every role that names `dim` follows.
   - Weight: `"tab_active": { "color": "text", "weight": ["reversed"] }` becomes `"weight": ["bold"]`.
   - Spacing: `"bot_column": 17` becomes `20`.
   - Glyph: `"focus_mark": ["›", ">"]` becomes `["❯", ">"]`, the second cell being the `--ascii` one.
3. See it in every component, in the real terminal and its real font, with one command: `cargo test -q --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test gallery -- --nocapture`. It draws all 29 components in all 122 states and prints them in colour. `--test panes` took 0.9 s with its rebuild (section 1), so about a second is expected and is measured when the gallery exists.
4. See it in the app: `cargo build --release --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` (about 2 s), then `bots ui`.
5. A slip answers in the file's own words, in the shape `serde_json` gives: the message names the wrong word, the allowed words, the line and the column. The gallery run and `bots-ui` print the same.
6. To keep it: `BOTS_GOLDEN_WRITE=1 cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test golden` rewrites the golden, and `git diff` then shows which cells of which frames changed. A changed glyph or number also moves the frame documents, which is the rule PD-11 of 020 already sets.

Cost over the Rust form: `schema.rs` (about 150 lines with its checks), five tests, one start-up error path, no dependency (`serde_json` is there, `Cargo.toml` does not change). Parsed once at the first use and never per frame.

### 5.2 Rust-only tokens (the alternative, offered at approval)

1. Open `.skilled/crates/bots-tui/src/style/look.rs`. The same four groups are Rust constants.
2. Change a value.
   - Colour: `dim: Color::DarkGray,` becomes `dim: Color::Rgb(0x80, 0x80, 0x80),`.
   - Weight: `tab_active: role(TEXT, Modifier::REVERSED),` becomes `Modifier::BOLD`.
   - Spacing: `bot_column: 17,` becomes `20`.
   - Glyph: `focus_mark: Pair("\u{203a}", ">"),` becomes `Pair("\u{276f}", ">")`.
3. The same gallery command.
4. The same build and `bots ui`.
5. A slip is a compiler error that names the line and a Rust type.
6. The same golden rewrite.

Cost: none over today's `theme.rs`. No parse, no start-up error and a missing role cannot compile.

### 5.3 Compared

| | Plain file | Rust tokens |
|---|---|---|
| Steps to see a change | 4 | 4 |
| What the operator types | words, numbers, `#RRGGBB` and the glyph itself | Rust types, escapes and modifier flags |
| A missing or unknown role | refused at parse, by name, line and column, and by a test before it ships | refused by the compiler |
| Wrong colour word, weight, glyph width or number range | refused by the schema with the list of allowed values | colour and weight by the compiler, width and range by nobody |
| 16, 256 and truecolor tiers | a value takes three forms when 009's VR-01 needs them (5.5) | a struct of three when VR-01 needs it |
| `NO_COLOR`, `TERM=dumb`, `--mono` | Mono resets every colour after the file is read, so no value can put colour back | the MONO table of today |
| `--ascii` | the second cell of each glyph | the same pair |
| 005's `--theme` | TX-17 adds a `themes` block beside `colors`, and only colour names change (5.5) | TX-17 adds two consts |
| New failure at run time | a bad edit that skipped the tests makes the binary print the error and exit 1 before it opens the terminal | none |
| Lines of code | about 150 more | fewer |

**The file wins on step 2 and step 5, which are the steps the operator asked about.** Both need a build, so the form is the whole difference: with the file a person who knows CSS changes the look without reading Rust, and a slip is answered in the file's own words. The Rust form fails that request today, because a colour is a type and a glyph is an escape. If the operator prefers no new failure at run time, 5.2 replaces `style.json` and `schema.rs` with one Rust file, and every other section of this design stands.

### 5.4 Not chosen for this unit

A path to read the file from (DA-2), an override per user under the state root, live reload and per-component blocks (section 15).

### 5.5 What 009 and 005 change in the shape

They change this, and nothing is built for them here:

- **009 (VR-01) adds tiers.** A colour value may then be one string, or the three strings `["darkgray", "244", "#808080"]` for 16, 256 and truecolor. One function in `look.rs` picks one by the tier rule. New roles (the band behind a turn, the tile, `muted`) are new lines and new fields.
- **009 (VR-01) changes the values of roles, glyphs and spacing.** Every later VR row reads them by name.
- **005 (TX-17) adds themes.** `colors` becomes the `system` block and `themes` holds `dark` and `light` with only the names they change (PD-5). Mono stays first (PD-18) because it is applied after the theme.
- **005 (TX-04, TX-19) adds roles** for markdown and code, and draws them in two new components.

---

## 6. THE STYLE MODEL

### 6.1 The file, whole, with today's values

This is the file MS-57 writes. Every value is read from the code at the cited line, and the golden proves it.

```json
{
  "colors": {
    "text": "reset", "dim": "darkgray", "accent": "cyan", "stale": "yellow", "error": "red",
    "needs_you": "yellow", "working": "cyan", "scheduled": "blue", "done": "green",
    "stopped": "darkgray", "failed": "red", "recurring": "magenta", "unknown": "reset"
  },
  "roles": {
    "app_title":            { "color": "text" },
    "flag_failed":          { "color": "error" },
    "flag_stale":           { "color": "stale" },
    "tab":                  { "color": "text" },
    "tab_active":           { "color": "text", "weight": ["reversed"] },
    "rule":                 { "color": "dim" },
    "pane_title":           { "color": "text" },
    "divider":              { "color": "dim" },
    "group_heading":        { "color": "text" },
    "row":                  { "color": "text" },
    "row_closed":           { "color": "dim", "weight": ["dim"] },
    "row_selected":         { "weight": ["reversed"] },
    "detail":               { "color": "text" },
    "mark_needs_you":       { "color": "needs_you" },
    "mark_working":         { "color": "working" },
    "mark_scheduled":       { "color": "scheduled" },
    "mark_done":            { "color": "done" },
    "mark_stopped":         { "color": "stopped" },
    "mark_failed":          { "color": "failed" },
    "mark_recurring":       { "color": "recurring" },
    "mark_unknown":         { "color": "unknown" },
    "turn_label":           { "color": "text" },
    "turn_text":            { "color": "text" },
    "composer":             { "color": "text" },
    "composer_rule":        { "color": "dim" },
    "composer_rule_typing": { "color": "accent" },
    "hint":                 { "color": "dim" },
    "note":                 { "color": "text" },
    "banner":               { "color": "needs_you" },
    "status":               { "color": "text" },
    "status_failed":        { "color": "error" },
    "footer":               { "color": "text" },
    "panel":                { "color": "text" },
    "panel_sending":        { "color": "dim" },
    "panel_refused":        { "color": "error" }
  },
  "glyphs": {
    "needs_you": ["!", "!"], "working": ["·", "*"], "scheduled": ["○", "o"], "done": ["✓", "+"],
    "stopped": ["–", "-"], "failed": ["✗", "x"], "recurring": ["↻", "r"], "unknown": ["?", "?"],
    "focus_mark": ["›", ">"], "prompt_mark": ["❯", ">"], "composer_prompt": [">", ">"],
    "rule": ["─", "-"], "divider": ["│", "|"], "separator": ["·", "-"], "arrow_to": ["→", ">"],
    "arrow_up": ["↑", "^"], "arrow_down": ["↓", "v"], "ellipsis": ["…", "..."],
    "tab_open": ["[", "["], "tab_close": ["]", "]"]
  },
  "borders": { "panel": "plain" },
  "spacing": {
    "indent": 2, "bot_column": 17, "activity_state_column": 12, "inbox_state_column": 9,
    "inbox_time_column": 9, "detail_label": 9, "chat_detail_label": 13, "menu_name": 9, "panel_padding": 1
  }
}
```

13 colours, 35 roles, 20 glyphs, one border and nine spacing numbers.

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
| `focus_mark`, `prompt_mark` | `S/theme.rs:181`, `S/view/overlay.rs:31` |
| `separator`, `arrow_to`, `arrow_up`, `arrow_down`, `ellipsis` | 5, 1, 9 and 7 places, listed under Duplicates in `scratch/survey/style.md` |
| `borders.panel`, `panel_padding` | `S/view/mod.rs:130`, `386`, `479`, `S/view/overlay.rs:349` |
| `spacing` | `S/view/panes.rs:765`, `964` to `966`, `270`, `1249`, `S/view/mod.rs:423` |

### 6.2 Rules of the model

1. A role is a colour name and a list of weights. A role without a colour patches what it lies on, which is how `row_selected` works, with `Style::patch` of ratatui.
2. Weights are `bold`, `dim`, `italic`, `underlined` and `reversed`. A value is a colour name, an index or `#RRGGBB`, read by `Color::from_str`. `lightgray` reads as white there, so the file's own list in the guide leaves it out.
3. Mono resets every colour and keeps every weight, after the file is resolved. `NO_COLOR`, `TERM=dumb` and `--mono` reach it as today.
4. ASCII takes the second glyph. The last ASCII pass of today stays, so a payload or a border still draws no byte at or above 0x80.
5. A glyph is one cell, and its ASCII form is one to three ASCII characters. `ellipsis` is the one that uses three, because `clip` measures it.
6. The struct in `schema.rs` is the closed list. An unknown key, a missing key, an unknown colour or weight, a glyph of two cells and a spacing above 60 are each refused with a message.
7. Components take `&Look`, which `theme.look()` returns: `look.roles.tab_active` is a `Style`, `look.glyphs.focus_mark` a `&'static str` and `look.spacing.bot_column` a number. There is no lookup by string and no enum of roles.
8. Words are not style. A sentence, a label and a key label stay where they are, and a glyph inside a sentence that `state`, `layout` or `keys` builds stays in that sentence. Two of those carry an ellipsis that the ASCII pass turns into one dot and not three: `sending…` of the prompt's status line (`S/view/overlay.rs:74`) and `Type an answer…` (`S/state.rs:2940`). They stay as they are, so ASCII draws the same cells.

9. `bots-ui` checks the embedded file at start through one function that takes the text and returns the exit code and the message. The shipped call passes the embedded text, and the test passes a bad one.

Tests, each named for what it catches:

| Test | Fails when |
|------|-----------|
| `style_shipped_file_is_valid` | `style.json` does not parse or breaks a rule |
| `style_refuses_unknown_key`, `style_refuses_missing_key`, `style_refuses_unknown_word`, `style_refuses_wide_glyph`, `style_refuses_number_out_of_range` | the schema accepts the fault or the message does not name it |
| `style_mono_holds_no_colour` | any role keeps a colour in Mono |
| `style_ascii_holds_no_wide_byte` | any ASCII glyph has a byte at or above 0x80 |
| `style_role_reaches_the_drawn_cell` | a style text with one changed role colour leaves the cells of a component that names it unchanged |
| `style_matches_the_consts` | the file and `SYSTEM`, `MONO` or `GLYPHS` differ. It exists from MS-58 and goes with the consts at MS-64 |
| `bad_style_exits_before_the_terminal` | a bad text returns another code than 1, or the terminal guard opens first |

### 6.3 Sizes that stay in Rust

`S/style/metrics.rs`, each with the two or more places that write it today:

| Name | Value | Today |
|------|-------|-------|
| `MIN_COLS`, `MIN_ROWS` | 24, 8 | `S/view/mod.rs:34`, `37`, `S/state.rs:853` |
| `CHROME_ROWS` | 7 | `S/view/mod.rs:91`, `S/state.rs:858` |
| `WIDE` | 120 | `S/view/panes.rs:36`, `S/state.rs:868` |
| `DETAIL_BAND`, `DETAIL_WIDTH` | 48, 47 | `S/view/panes.rs:39`, `42`, `S/state.rs:3534` |
| `PANEL_MAX_COLS`, `PANEL_MARGIN` | 100, 2 | `S/view/mod.rs:123`, `S/view/overlay.rs:60`, `S/state.rs:1570` |
| `PROMPT_MAX_ROWS` | 17 | `S/view/overlay.rs:61` |
| `PROMPT_LABEL` | 9 | `S/view/overlay.rs:28`, `55` |
| `ROUTINE_LINES` | 4 | `S/view/panes.rs:48`, `S/state.rs:2873` |
| `COMPOSER_FRAMED_ROWS`, `COMPOSER_MAX_ROWS` | 6, 5 | `S/state.rs:3542`, `3581` |
| `HELP_CELL` | 24 | `S/state.rs:1574`, `1583` |

009's five chrome rows, its 132 and 100 column classes and its 28 body rows land here.

---

## 7. THE COMPONENT LIST

29 components, one file each in `S/components/`. Inputs are the arguments besides the area, the `Look` and the width. A component that shows a pane reads `&State`, because the state is already the view model, and a smaller part takes plain values. Every component is a function, `draw_x(frame, area, ...)` or `x_lines(...) -> Vec<Line>`, and its file holds the words it alone writes.

| # | File | Moves from | Inputs | States drawn in the gallery | Roles and glyphs |
|---|------|------------|--------|------------------------------|------------------|
| 1 | `header.rs` | `view/header.rs:63` to `140`, `view/mod.rs:259` | state | plain, stale, status failed, listener down, flag alone (5) | app_title, flag_failed, flag_stale, separator |
| 2 | `tab_bar.rs` | `view/tabs.rs`, `view/mod.rs:294` to `337` | active tab, width | first active, last active, shortened (3) | tab, tab_active, tab_open, tab_close |
| 3 | `rule.rs` | `view/mod.rs:237` | width | one (1) | rule |
| 4 | `too_small.rs` | `view/mod.rs:39`, `222` | none | one (1) | note |
| 5 | `pane_frame.rs` | `panes.rs:126` to `148`, `320` to `425` | body, composer | narrow, wide (2) | divider, detail |
| 6 | `pane_title.rs` | `panes.rs:459` to `478`, `1289` | state, pane | plain, stale, filtered (3) | pane_title, separator |
| 7 | `group_heading.rs` | `panes.rs:655` | text | plain, clipped (2) | group_heading |
| 8 | `status_mark.rs` | `theme.rs:220` to `251` | run state | eight (8) | mark_*, the run glyphs |
| 9 | `activity_row.rs` | `panes.rs:718` to `778` | row, selected | each of eight states, selected (9) | row, row_selected, focus_mark, bot_column, activity_state_column |
| 10 | `inbox_row.rs` | `panes.rs:801` to `834`, `939` to `978` | item, selected | open, expired, answered, open selected, expired selected (5) | row, row_closed, row_selected, mark_needs_you, needs_you, focus_mark, bot_column, inbox_state_column, inbox_time_column |
| 11 | `routine_row.rs` | `panes.rs:1020` to `1093` | routine, selected, line | idle, selected (2) | row, row_selected, focus_mark |
| 12 | `picker_row.rs` | `panes.rs:1319` to `1418` | row, marked | bot, bot marked, conversation, conversation marked (4) | row, row_selected, focus_mark |
| 13 | `detail_block.rs` | `panes.rs:268`, `780` to `799`, `980` to `1018`, `1095` to `1149`, `1247` to `1287`, `1776` to `1887` | the selected row | activity, inbox, inbox with a grant, routine, chat, none (6) | detail, detail_label, chat_detail_label, separator |
| 14 | `turn.rs` | `panes.rs:1420` to `1473`, `1495` | message | human, human unanswered, bot done, bot needs you, bot failed, unknown role (6) | turn_label, turn_text, mark_*, arrow_to |
| 15 | `scroll_marker.rs` | `panes.rs:1485` to `1492`, `1534` to `1551` | count | earlier, newer whole, newer short, newer bare (4) | note, arrow_up, arrow_down |
| 16 | `working_line.rs` | `panes.rs:1496` to `1527` | bot, elapsed | one (1) | mark_working, ellipsis |
| 17 | `composer.rs` | `panes.rs:136` to `148`, `1553` to `1774` | draft, caret, width | idle, typing empty, typing, several rows, bare, bare wrapped, sending (7) | composer, composer_rule, composer_rule_typing, hint, composer_prompt |
| 18 | `loading.rs` | `panes.rs:427` to `438`, `1921` | pane | one (1) | note, ellipsis |
| 19 | `error_body.rs` | `panes.rs:440` to `457`, `1926` | error | with a line, without (2) | note |
| 20 | `empty_state.rs` | `panes.rs:480` to `495`, `569` to `586`, `884` to `896`, `1222` to `1234` | kind | activity, inbox, routines, no bot, no bots, no messages, filter miss, nothing selected (8) | note |
| 21 | `first_run.rs` | `panes.rs:588` to `622` | state | index built, index missing (2) | note, mark glyphs |
| 22 | `banner.rs` | `view/banner.rs:36` to `82` | open count, key | one item, several (2) | banner, needs_you, arrow_to |
| 23 | `status_line.rs` | `view/footer.rs:109` to `173`, `201` | state, width | working count, failure, failure with re-run, notice, exit hint, exit hint with a draft, blank (7) | status, status_failed |
| 24 | `footer_keys.rs` | `view/footer.rs:33` to `96`, `175` to `199` | state, width | list, inbox, chat, typing, prompt, menu, help, shortened (8) | footer, separator |
| 25 | `panel.rs` | `view/mod.rs:386` to `389`, `479` to `489`, `view/overlay.rs:349` to `358` | title, hidden rows above and below | plain, above, below, both (4) | panel, borders.panel, panel_padding, arrow_up, arrow_down |
| 26 | `approval_panel.rs` | `view/overlay.rs:279` to `317`, `319` to `410` | overlay, layout | decision, choice, typing, sending, refused, gone, grant, grant confirm, re-run, scrolled (10) | panel, panel_sending, panel_refused, prompt_mark |
| 27 | `command_menu.rs` | `view/mod.rs:367` to `449` | state | all, filtered, no match, none armed, scrolled (5) | panel, row_selected, focus_mark, menu_name |
| 28 | `confirm_line.rs` | `view/mod.rs:155` to `167`, `451` to `465` | verb, bot | in the menu, compact (2) | panel |
| 29 | `help_panel.rs` | `view/mod.rs:467` to `497` | state | whole, scrolled (2) | panel, arrow_up, arrow_down |

`indent` is read by every row and body component. The states add up to 122. What the survey calls absent today (sidebar, tile, toast, spinner, scrollbar) has no component: 009 and 002 write them when they draw them. The inconsistency of `research.md` section 4 stays as it is: "listener down" draws stale in the narrow header and error in the wide one.

---

## 8. THE GALLERY

- `T/gallery.rs` holds one entry per state: component file, state name, size and a function that draws it from fixtures into a `TestBackend` with a fixed clock. `T/gallery/` holds the entries in five files, frame, lists, chat, states and panels, so five briefs write five files.
- **Coverage test.** `every_component_has_every_state` reads `S/components/`, fails when a file other than `mod.rs` has no entry and when a component's entry count differs from the table in the same file. It fails when someone adds a component and shows none.
- **Draw test.** `every_state_draws` fails when an entry draws no cell or draws outside its size.
- **In the terminal.** The same run writes ANSI to stdout, so `-- --nocapture` shows all of it in the real font.
- **Files.** The same run writes one `.ans` and one `.txt` per component into `CARGO_TARGET_TMPDIR/gallery/`. The run writes nothing under the repository.
- **PNG.** `scratch/gallery/shoot.sh` runs the gallery, then `scratch/gallery/render.py`, then copies 29 PNG files to `.skilled/skills/system-skilled-bots/assets/screenshots/components/`. `render.py` is this child's own copy of 020.008's renderer at the base head, because 008's D2 keeps 008's harness out of `.skilled/`. The folder is under `assets`, because the skill checker refuses a `screenshots` folder at a hub root and 020.009 put its shots at `assets/screenshots/terminal-screen`.
- **Reference document.** `assets/screenshots/components/index.md` is the one component reference: a table of the 29 with its file, inputs, states, roles and picture, the head and the font. It is linked once from `.skilled/skills/system-skilled-bots/README.md`. No second document says the same.
- A PNG is a picture and not a proof, because a font differs by machine. The golden is the proof.

---

## 9. THE GOLDEN

**Form.** One block per frame: a line `=== <state> <cols>x<rows> <mode>`, one line per row with the cell symbols and trailing blanks cut, one line per run of cells with a style other than the default (`row:first-last fg bg modifiers`) and one line for the cursor when it is set. Four text files in `T/golden/`: `lists.txt`, `chat.txt`, `panels.txt` and `keys.txt`.

**Coverage.** The 17 pane states and the 13 chat states of `frame_state`, each at 80x24, 120x40 and 24x8, and again at 80x24 in Mono and in ASCII, which is 150 frames. Then every row of `scratch/survey/tests.md` section 2d, the 96 rows of states that tests build inline (prompt, menu, help, footer, header, banner, first run and composer), at the sizes and options that row names. The only rows left out are the timed budget row and the two pty and end-to-end rows that draw through a live app, each named in the test with its reason. The survey's own totals do not add up (it prints 104 states beside 17, 13 and 144), so the number is not used: the rows are. `state_table_is_complete` compares the state names in the golden with the list in the test and fails on a missing or an extra one. `keys.txt` is the key table, one line per row in table order with its context, key, conditions, action, label and footer line.

**Deterministic.** Every builder sets `now` to a constant. `tests.md` section 3 lists every way time, a timer, a path, the environment and a random value could reach a cell. Only `SystemClock` and `NO_COLOR` with `TERM` do, and no test reads them. A drawn frame uses no map with a random order. The golden is written twice in one run by one test and compared, so a frame that differs from itself fails.

**Cost.** Measured by the prototype: 144 frames in about 0.15 s and 246 KB. 150 frames plus the 96 rows at one to five sizes give about 300 to 400 frames, so about 0.4 s and 500 to 700 KB of text, by the prototype's 1.7 KB and 1 ms per frame. The text compresses about 33 times in git. That is the whole price, and MS-03 records the real numbers.

**Rules.** Never rewritten by a step of this unit, `BOTS_GOLDEN_WRITE=1` is used only at MS-01, MS-02 and MS-03, and `git diff --stat <commit of MS-03> -- $T/golden/` prints nothing after it. Later units rewrite it in the commit of the row that changes a look, so the diff of a row shows the cells it changed. The file stays, because the frame tests will not see a colour after this unit either.

**What proves what.** The golden: every cell of every state. The frame documents and their tests, unchanged: the approved frames. `keys.txt` and `T/render_keys.rs:195`: no key. `T/pty_smoke.rs` unchanged: the built binary. 020.008's harness, run on the base binary and on the final one the same day with the same payloads: 87 shots whose `.ans` text is equal after `[0-9]+[smhd]\b` is masked, because its ages are relative to the run.

---

## 10. THE SPLIT OF state.rs

`S/state.rs` has 6400 lines. Production is 18 to 3973 and tests are 3974 to 6400. Every field of `State` is public, so an `impl` or a function in another module needs no visibility change. Ranges are the first and last line of each item with its doc comment.

| New file | Items and ranges | Lines (about) |
|----------|------------------|---------------|
| `ids.rs` | `EpochMs` 24-25, `ItemId` 32-35, `BotId` 37-40, `Tab` 67-79, `Surface` 81-94, `impl Tab` 787-817 | 80 |
| `text/wrap.rs` | `wrap` 3766-3794 | 30 |
| `text/draft.rs` | `DraftRow` 729-735, `wrap_draft` 3584-3623, `draft_byte`, `line_start`, `line_end`, `draft_caret`, `draft_index_at`, `draft_rows` 3625-3751 | 175 |
| `text/age.rs` | `elapsed_label` 3796-3807 | 12 |
| `state/mod.rs` | `PaneState`, `Remote`, `Size`, `PaneView` 96-144, `RowFilters` 296-305, `State` 316-373, `RowCount` 704-708, the impls 741-785, `impl State` 844-870 | 230 |
| `state/messages.rs` | `Msg` to `Verb` 421-680, `impl Verb` 819-830 | 275 |
| `state/rows.rs` | `ActivityKey` 42-65, `tab_filter`, `filtered_view` 2637-2668, `activity_key` to `routine_line` 2790-2874 | 145 |
| `state/status.rs` | `StatusLine` to `AnsweredRow` 375-419, `is_notice` 3394-3402 | 60 |
| `state/prompt.rs` | `GRANT_HOURS` 27-30, `Overlay`, `OverlayView`, `Phase` 146-190, `grant_expiry` 1119-1122, `ListRow`, `list_rows`, `row_label` 2876-2942 | 120 |
| `state/chat.rs` | `ChatSending` to `PickerRow` 214-294, `chat_bots`, `picker_rows`, `picker_highlighted_row` 1865-1915, `chat_unanswered` 3946-3971 | 160 |
| `state/menu.rs` | `Palette` 192-205, `Command`, `MenuEntry` 682-702, `impl Command` 832-842, `menu_bot` to `palette_armed` 1317-1427, `palette_needle`, `entry_at_word_start`, `entry_inside_word` 1434-1460 | 185 |
| `state/help.rs` | `Help` 207-212, `help_labels` to `help_lines` 1474-1590 | 125 |
| `state/context.rs` | `ExitHint` 307-314, `exit_hint_text` to `cond_with` 1228-1315 | 100 |
| `layout/chat.rs` | `ChatLine` 710-727, `chat_width` to `chat_draft_drawn_rows` 3531-3582, `chat_text_lines` 3753-3764, `chat_lines` to `chat_max_scroll` 3809-3944 | 220 |
| `layout/menu.rs` | `palette_visible` 1429-1432, `help_visible` 1592-1595 | 8 of its lines |
| `update/mod.rs` | `update`, `on_tick`, `tick_exit_hint` 872-957, `on_resize` 999-1003, `on_key` 1214-1226, `apply` 1597-1683 | 195 |
| `update/reads.rs` | `refresh` 959-997, `on_fetched`, `seed_history` 1005-1117, `generation_of` to `keep_own_rows` 1685-1863 | 330 |
| `update/answers.rs` | `on_answered` to `on_verb_sent` 1124-1212 | 90 |
| `update/shell.rs` | `arm_first_row` 1462-1472, `scroll_help`, `on_shell_action` 1982-2176 | 205 |
| `update/lists.rs` | `on_list_action`, `on_drill_action` 2178-2338, `reconcile_selection`, `clamp_scroll` 2670-2788 | 280 |
| `update/chat.rs` | `chat_first_choice` to `reconcile_picker` 1917-1980, `clear_transcript` to `on_chat_action` 2340-2635, `removed_notice` 3385-3392, `on_chat_sent` to `chat_on_paste` 3404-3529 | 495 |
| `update/prompt.rs` | `on_overlay_action` to `overlay_on_paste` 2944-3383 | 440 |

Tests move with what they test (`state.md`, tables Tests and Test helpers): `on_overlay_action` 4801-5777 to `update/prompt.rs`, `on_shell_action` 4678-4799 to `update/shell.rs`, `on_chat_action` 5779-6104, `conversation_tests` 6193-6309 and `named_conversation_tests` 6311-6400 to `update/chat.rs` (the two window tests 6061-6103 to `layout/chat.rs`) and `verb_tests` 6106-6191 to `update/answers.rs`. The first module 3977-4676 splits by its subject: 4113 to `update/prompt.rs`, 4131 to `update/lists.rs`, 4242-4328 to `update/answers.rs`, 4490-4514 to `update/mod.rs`, 4670 to `state/prompt.rs` and the rest to `update/reads.rs`. Its helpers 3983-4111 become `update/test_support.rs`, because three files use them.

**Cycles, cut in this order, before any split of the file:**

| Order | Cycle | Cut by |
|-------|-------|--------|
| 1 | state and model, state and keys (`state.rs:13`, `14`, `keys.rs:11`, `model.rs:13`) | `ids.rs` takes the five types both sides name |
| 2 | state to theme (`state.rs:2531`, `2933`, `2934`, `2938`, `3759`) | `text/sanitize.rs` takes `printable` and `strip_hidden` |
| 3 | state to view, counting (`state.rs:1064`) | `state/status.rs` takes `open_count` |
| 4 | state to view, the prompt's layout (`state.rs:18` and ten calls from `3009` to `3230`) | `layout/prompt.rs`, and the marked line becomes an index the panel draws |
| 5 | state to view, the confirm line (`state.rs:2156`) | `layout/menu.rs` |

**Why this is the riskiest file, and the answer to each risk.** 24 of the 28 TX rows name it, so the order is leaves first and every step keeps a `pub use` in `state` until MS-67. The reducer functions call each other across areas (`on_shell_action` calls `refresh`, `apply` and the chat, `on_fetched` calls the prompt and the picker), so the `update/` files are one folder and may call each other through `super::`. The tests hold 2427 of the lines, and the survey gives each its new place, so a step moves a function with its tests.

---

## 11. THE OTHER LARGE FILES AND 019.003

| File | Split |
|------|-------|
| `S/keys.rs` (2264) | `SHELL_ROWS` 17-435, `LIST_ROWS` 437-503, `OVERLAY_ROWS` 505-727 and `CHAT_ROWS` 729-947 each to their file. Types and logic 949-1376 to `keys/mod.rs`, tests 1383-2264 to `keys/tests.rs`. `rows()` keeps its order, because order decides precedence and footer priority (`keys.rs:1289`), and `keys.txt` proves it |
| `S/view/panes.rs` (2051) | components 5 to 21, `layout/pane.rs` (`Geometry` 150-162, `geometry` 282-318), `text/width.rs` (`clip`, `pad`, `count`, `tail`), `state/status.rs` (`first_run` 497), `screens/` for the four pane functions 502-567, 855, 1151, 1889 |
| `S/view/overlay.rs` (967) | `layout/prompt.rs` (`ListLayout` 37-47, `field` to `content_rows` 53-277, `status_text` among them), `components/approval_panel.rs` (the rest), `text/width.rs` (`head_within`, `tail_within`) |
| `S/view/mod.rs` (674) | `layout/frame.rs` (bands 46-112, `body_rect`), `layout/menu.rs` (`palette_rect` to `palette_confirm_shown` 121-208), `layout/pane.rs` (`window_start` 141), `screens/mod.rs` (`draw`, `draw_shell`, `ascii_pass`) and components 2, 3, 4, 25 to 29 |
| `S/cli.rs` (1497) | `argv.rs` 40-53, 69-192, 194-243. `child.rs` 30-34, 55-63, 245-296. `read.rs` 298-479. `write.rs` 481-820. `parse.rs` 822-973. `mod.rs` the re-exports, `test_dir` and `test_program` 979-1010 |
| `S/theme.rs` (623) | `style/mod.rs` (`Theme`, `marker`, `state_color`), `style/ascii.rs` (290-318), `text/sanitize.rs` (253-288). `SYSTEM`, `MONO` and `GLYPHS` become the file and leave at MS-64 |

**How the map survives 019.003.** It names items, not only lines. The build's first task re-reads every range on the base head of that day with the script behind `state.md` and rewrites the line numbers. A function PF-06, PF-12 or PF-13 adds goes to the file of the function it sits beside: the one-child refresh to `update/reads.rs` and `cli/read.rs`, the interval rule to `update/reads.rs`, the poll back-off to `cli/child.rs`. PF-01, PF-12 and PF-15 write files this unit does not move.

---

## 12. MIGRATION

One brief, one change, one worker in the crate at a time. `CG` is the guard every step runs, in this order, from the repository root: `cargo fmt --check --manifest-path $CR/Cargo.toml`, `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings`, `cargo test --locked --manifest-path $CR/Cargo.toml --lib --test golden --test architecture --test panes --test chat --test render_keys --test answer_flow --test cli_client`. At the end of each group the whole suite runs through `suite-lock.sh`. A step that breaks `CG` is fixed or reverted before the next. A step only moves text: no rename of an item, no rewording and no reordering of a body unless the row says so. A move step cuts by line range with a script and never retypes a body, so a worker's brief stays short whatever the number of lines.

| Step | Item moved or written, with its old place | New path | Verify |
|------|-------------------------------------------|----------|--------|
| **A. Guards** | | | |
| MS-01 | The golden's writer and reader and the 30 frame states (section 9) | `T/golden.rs`, `T/golden/lists.txt`, `chat.txt` | `golden_` tests pass twice, and a changed colour in a scratch copy of `theme.rs` fails them |
| MS-02 | The 2d rows of the list panes, header, footer, banner and composer | `T/golden.rs`, `T/golden/lists.txt`, `chat.txt` | the same |
| MS-03 | The 2d rows of the prompt, menu and help panel, then `state_table_is_complete`. The frame count, bytes and seconds are written down | `T/golden.rs`, `T/golden/panels.txt` | the same, and removing one state from the golden fails the completeness test |
| MS-04 | Write the key table dump | `T/golden.rs`, `T/golden/keys.txt` | swapping two rows in a scratch copy fails it |
| MS-05 | Write both checks with the debt list of today and the two scanner tests | `T/architecture.rs` | `rg -c` of the debt list is recorded, both scanner tests pass |
| **B. Leaves** | | | |
| MS-06 | `EpochMs`, `ItemId`, `BotId`, `Tab`, `Surface`, `impl Tab` from `state.rs`. `model.rs` and `keys.rs` import it, `state` re-exports | `S/ids.rs` | CG, two cycles off the debt list |
| MS-07 | `printable`, `strip_hidden` from `theme.rs` 253-288 with their tests | `S/text/sanitize.rs` | CG, `state` to `theme` off the list |
| MS-08 | `clip`, `pad`, `count` from `panes.rs` 164-194, 241-280, `tail` 1274-1287, `head_within`, `tail_within` from `overlay.rs` 130-161 | `S/text/width.rs` | CG |
| MS-09 | `wrap` from `state.rs` 3766-3794 | `S/text/wrap.rs` | CG |
| MS-10 | The draft functions from `state.rs` (section 10) | `S/text/draft.rs` | CG |
| MS-11 | `span`, `age_label`, `stale_label` from `header.rs` 24-50, `elapsed_label` from `state.rs`, `instant`, `age`, `clock` from `panes.rs`. `age` takes `now` in place of the state | `S/text/age.rs` | CG |
| MS-12 | The numbers of section 6.3, read by `state.rs` and `view/` from one place | `S/style/metrics.rs`, `S/style/mod.rs` | CG, `rg -n '== 24|< 24|>= 120|saturating_sub\(7\)' $S/state.rs $S/view` prints nothing |
| **C. Cut state from view** | | | |
| MS-13 | `git mv` `state.rs` to `state/mod.rs`, nothing else | `S/state/mod.rs` | CG, `git diff -M --stat` shows a rename only |
| MS-14 | `git mv` `theme.rs` to `style/theme.rs`, re-exported as `theme` for now | `S/style/theme.rs` | CG |
| MS-15 | `open_count`, `bot_count`, `working_count`, `first_run` from `banner.rs`, `header.rs`, `footer.rs`, `panes.rs` | `S/state/status.rs` | CG |
| MS-16 | `Bands`, `bands`, `body_rect` from `view/mod.rs` | `S/layout/frame.rs` | CG |
| MS-17 | `Geometry`, `geometry` from `panes.rs`, `window_start` from `view/mod.rs` | `S/layout/pane.rs` | CG |
| MS-18 | The chat measurements from `state.rs` (section 10) with their two tests | `S/layout/chat.rs` | CG |
| MS-19 | The prompt's layout from `overlay.rs` (section 11). `layout()` returns the marked line as an index and the panel draws the mark | `S/layout/prompt.rs` | CG, the golden's scrolled prompt states pass |
| MS-20 | The menu's and help panel's rectangles and fits, `palette_visible`, `help_visible`. `palette_inner` is arithmetic, with a test that it equals `Block::inner` for every size from 0x0 to 120x40 | `S/layout/menu.rs` | CG, the debt list has no `state` to `view` line |
| **D. Split state** | | | |
| MS-21 | `on_list_action`, `on_drill_action`, `reconcile_selection`, `clamp_scroll`, tests and shared helpers | `S/update/lists.rs`, `test_support.rs`, `mod.rs` (empty shell) | CG |
| MS-22 | The prompt's actions with their tests | `S/update/prompt.rs` | CG |
| MS-23 | The chat's actions with their tests | `S/update/chat.rs` | CG |
| MS-24 | Reads, replies and identity with their tests | `S/update/reads.rs` | CG |
| MS-25 | Answers and verbs with their tests | `S/update/answers.rs` | CG |
| MS-26 | Shell actions with their tests | `S/update/shell.rs` | CG |
| MS-27 | `update`, `on_tick`, `tick_exit_hint`, `on_resize`, `on_key`, `apply` | `S/update/mod.rs` | CG, the debt list has no `state` to `update` line |
| MS-28 | Messages and effects | `S/state/messages.rs` | CG |
| MS-29 | The prompt's data | `S/state/prompt.rs` | CG |
| MS-30 | The chat's data | `S/state/chat.rs` | CG |
| MS-31 | The menu's data | `S/state/menu.rs` | CG |
| MS-32 | Help rows | `S/state/help.rs` | CG |
| MS-33 | Contexts, conditions and the exit hint | `S/state/context.rs` | CG |
| MS-34 | List keys, filters, `activity_key` to `routine_line` | `S/state/rows.rs` | CG, `S/state/mod.rs` holds only what section 10 lists for it |
| **E. Keys and cli** | | | |
| MS-35 | The four row tables | `S/keys/shell_rows.rs`, `list_rows.rs`, `overlay_rows.rs`, `chat_rows.rs` | CG, `keys.txt` unchanged |
| MS-36 | Types and resolver, then the tests | `S/keys/mod.rs`, `S/keys/tests.rs` | CG, `keys.txt` unchanged |
| MS-37 | Program and argv | `S/cli/argv.rs` | CG |
| MS-38 | Child start, wait and kill | `S/cli/child.rs` | CG |
| MS-39 | Reads | `S/cli/read.rs` | CG |
| MS-40 | Writes and the chat send | `S/cli/write.rs` | CG |
| MS-41 | Parsing and refusals | `S/cli/parse.rs`, `S/cli/mod.rs` | CG |
| **F. Components, moved whole** | | | |
| MS-42 | `clip_spans` and the empty list of components | `S/components/mod.rs` | CG |
| MS-43 | `header`, `tab_bar`, `rule`, `too_small` | `S/components/` | CG |
| MS-44 | `banner`, `status_line`, `footer_keys` | `S/components/` | CG |
| MS-45 | `pane_frame`, `pane_title` | `S/components/` | CG |
| MS-46 | `loading`, `error_body`, `empty_state`, `first_run` | `S/components/` | CG |
| MS-47 | `status_mark`, `group_heading`, `activity_row` | `S/components/` | CG |
| MS-48 | `inbox_row` | `S/components/` | CG |
| MS-49 | `routine_row` | `S/components/` | CG |
| MS-50 | `detail_block` | `S/components/` | CG |
| MS-51 | `picker_row` | `S/components/` | CG |
| MS-52 | `turn`, `scroll_marker`, `working_line` | `S/components/` | CG |
| MS-53 | `composer` | `S/components/` | CG |
| MS-54 | `panel`, `approval_panel` | `S/components/` | CG |
| MS-55 | `command_menu`, `confirm_line`, `help_panel` | `S/components/` | CG |
| MS-56 | The draw order, the four panes, the ASCII pass. `view/` is removed, `lib.rs` re-exports `screens` as `view` for now | `S/screens/` | CG, `test ! -d $S/view` |
| **G. Style** | | | |
| MS-57 | The file of section 6.1 and its schema, with the five schema tests | `S/style/style.json`, `S/style/schema.rs` | CG, each of the five refusals has a failing input |
| MS-58 | `Look`: the file resolved for colour, Mono and ASCII. A start-up check in `main_with` prints the error and exits 1 | `S/style/look.rs`, `S/style/mod.rs`, `S/lib.rs` | CG, a test that Mono holds no colour, a test that `look()` equals `SYSTEM`, `MONO` and `GLYPHS` value by value |
| MS-59 | Components 1 to 4 and 22 to 24 read roles, glyphs and spacing from `Look` | their files | CG, those files off the literal debt list |
| MS-60 | Components 5 to 8 and 18 to 21 | their files | CG |
| MS-61 | Components 9 to 13 | their files | CG |
| MS-62 | Components 14 to 17 | their files | CG |
| MS-63 | Components 25 to 29 and `screens/` | their files | CG, the literal debt list is empty |
| MS-64 | Move `ascii_symbol` to `S/style/ascii.rs`. Remove `SYSTEM`, `MONO`, `GLYPHS`, `Colors`, `marker` and `state_color`. `Theme` stays with `mono`, `ascii` and `look()`. The theme tests move to `S/style/` with what they test, and one that only reads a removed table is named in the step's report with the test that replaces it | `S/style/mod.rs` | CG, `rg -n 'SYSTEM|MONO' $S` prints nothing |
| **H. Library** | | | |
| MS-65 | The gallery, its five entry files, coverage and draw tests and its ANSI output | `T/gallery.rs`, `T/gallery/` | the three tests pass, `-- --nocapture` prints 29 names, removing one entry fails the coverage test |
| MS-66 | The renderer copy, `shoot.sh`, 29 PNG files, `index.md` and the README link | `scratch/gallery/`, the skill's `assets/screenshots/components/` | `ls .../components/*.png \| wc -l` prints `29`, `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots` passes |
| **I. Close** | | | |
| MS-67 | Tests import the new paths, every temporary re-export and every debt line goes | `T/*.rs`, `S/lib.rs`, `S/state/mod.rs` | CG, `rg -n 'pub use crate::' $S` prints nothing, both debt lists are empty |
| MS-68 | A code README for every new folder, the styling guide among them, and the crate README | `S/*/README.md`, `S/README.md`, `CR/README.md`, `T/README.md` and the READMEs under `T/` | `sk-doc` README validation passes |
| MS-69 | Path and line references to moved code | `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md`, three playbook scenarios, `ARCHITECTURE.md` lines 672 to 684, 735 and 839 and `assets/architecture-map.html` where it names a path | the reference scan of T019 in `tasks.md` prints nothing, playbook 58/0 |
| MS-70 | The durable directory manifest is written again by its own script. It is already stale at the base by five folders no unit of this build wrote, and the same write clears those | `.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json` | `python3 .skilled/skills/sk-doc/scripts/tests/test_readme_manifest.py` prints no `FAILURES` |
| MS-71 | Whole gate, the 87 shots compared and the summary | `implementation-summary.md`, `scratch/capture/` | every acceptance row's command |

71 steps. Every step leaves the tree usable, so the unit can stop after any group. The risk order, highest first: D (state), C (MS-19, the prompt's layout), F (MS-53 and MS-54, the composer and the prompt), G (MS-59 to MS-63), then the rest.

---

## 13. MOVE MAP

Sections 10 and 11 map the four large files. What is left:

| Old | New |
|-----|-----|
| `S/view/banner.rs` `open_count` / `inbox_key`, `text`, `draw` | `state/status.rs` / `components/banner.rs` |
| `S/view/header.rs` labels / counts / `draw` | `text/age.rs` / `state/status.rs` / `components/header.rs` |
| `S/view/footer.rs` `SEPARATOR` / key lines / status row | `look.glyphs.separator` / `components/footer_keys.rs` / `components/status_line.rs` |
| `S/view/tabs.rs` | `components/tab_bar.rs` |
| `S/view/mod.rs` `MIN_COLS`, `MIN_ROWS` / `TOO_SMALL` | `style/metrics.rs` / `components/too_small.rs` |
| `bots_tui::theme::Theme` | `bots_tui::style::Theme` |
| `bots_tui::view::draw`, `view::bands` | `bots_tui::screens::draw`, `bots_tui::layout::frame::bands` |
| `bots_tui::view::panes::draw` | `bots_tui::screens::draw_pane` |
| `bots_tui::view::footer::key_line`, `labels` | `bots_tui::components::footer_keys` |
| `bots_tui::state::{update, ...}` functions / types | `bots_tui::update::update` / `bots_tui::state` |
| `bots_tui::state::{chat_window, chat_lines, chat_window_rows}` | `bots_tui::layout::chat` |
| `bots_tui::state::{BotId, ItemId, Tab, Surface}` | `bots_tui::ids` |
| `bots_tui::cli`, `bots_tui::keys`, `bots_tui::model`, `bots_tui::app::App`, `bots_tui::Options` | same path |

---

## 14. RE-ANCHOR TABLE

### 14.1 020.009 rows (VR), as of `1abef0280c0`

| Row | Files it names today | Where the work lands |
|-----|----------------------|----------------------|
| VR-01 | `src/theme.rs`, `src/lib.rs`, `src/main.rs` | `style/style.json` (values, tiers, new roles and glyphs), `style/schema.rs` and `style/look.rs` (the tier rule), `style/ascii.rs` (new stand-ins), `lib.rs`, `main.rs`. Its test `vr_01_` goes to `style/look.rs`. Notices unchanged |
| VR-02 | `src/view/mod.rs`, `src/state.rs`, `src/view/banner.rs` | `style/metrics.rs` (`CHROME_ROWS`), `layout/frame.rs`, `state/mod.rs`, `components/banner.rs` |
| VR-03 | `src/view/header.rs`, `tabs.rs`, `mod.rs` | `components/header.rs`, `components/tab_bar.rs`, `components/rule.rs`, `screens/mod.rs` |
| VR-04 | `src/view/footer.rs`, `banner.rs`, `mod.rs` | `components/status_line.rs`, `components/footer_keys.rs`, `components/banner.rs`, `screens/mod.rs` |
| VR-05 | `src/view/footer.rs` | `style/style.json` (`footer`), `components/footer_keys.rs` only if text moves |
| VR-06 | `src/view/panes.rs` | `components/activity_row.rs`, `inbox_row.rs`, `routine_row.rs`, `group_heading.rs`, `pane_title.rs`, `screens/*.rs`, `layout/pane.rs` |
| VR-07 | `src/model.rs`, `state.rs`, `lib.rs`, `view/panes.rs` | `model.rs`, `state/mod.rs` (the offset function), `text/age.rs` (times), `components/detail_block.rs`, `layout/pane.rs`, `lib.rs` |
| VR-08 | `src/view/panes.rs` | `components/empty_state.rs`, `loading.rs`, `error_body.rs`, `first_run.rs` |
| VR-09 | `src/view/panes.rs`, `src/state.rs` | `components/turn.rs`, `composer.rs`, `working_line.rs`, `layout/chat.rs`, `update/chat.rs` |
| VR-10 | `src/model.rs`, `view/overlay.rs`, `view/mod.rs`, `state.rs` | `components/panel.rs`, `approval_panel.rs`, `command_menu.rs`, `help_panel.rs`, `layout/prompt.rs`, `layout/menu.rs`, `model.rs` |
| VR-12 | crate READMEs | `S/style/README.md`, `S/components/README.md`, `S/screens/README.md` and the READMEs of MS-68 |
| VR-14 | `model.rs`, `state.rs`, `view/mod.rs`, `panes.rs`, `view/sidebar.rs` (new) | `components/sidebar.rs` (new), `state/status.rs`, `layout/frame.rs`, `screens/mod.rs`, `model.rs` |
| VR-15 | `view/panes.rs`, `state.rs` | `layout/pane.rs`, `components/pane_frame.rs`, `layout/chat.rs` |
| VR-11, VR-13, VR-16, VR-17, VR-19 | none, or tests and shots | unchanged. VR-16 stays in `T/pty_smoke.rs` |

The Breaks columns of VR-01 to VR-10 name "unit tests of" a file. Those tests move with the item: `src/theme.rs` to `style/`, `src/view/mod.rs` to `layout/frame.rs`, `layout/menu.rs` and `screens/mod.rs`, `src/view/overlay.rs` to `layout/prompt.rs` and `components/approval_panel.rs`, `src/view/panes.rs` to the component files, `src/state.rs` to `update/` and `layout/`. Each VR row gains one break: the golden, rewritten in its own commit, and the gallery entries of the component it draws. 009's Files to Change names `src/view/sidebar.rs`, which becomes `src/components/sidebar.rs`.

### 14.2 020.001 to 020.008 rows

`W` is the file the row writes after the move. Rows with no crate file are 001's sixteen and TX-21.

| Row | Today | After |
|-----|-------|-------|
| TX-01 | `notify_osc.rs` (new), `app.rs`, `lib.rs` | same |
| TX-07 | `theme.rs`, `event.rs`, `view/panes.rs` | `style/style.json` (frames as glyphs), `event.rs`, `components/status_mark.rs`, `components/working_line.rs` |
| TX-08 | `state.rs`, `view/footer.rs` | `update/reads.rs`, `state/status.rs`, `components/status_line.rs` |
| TX-23 | `lib.rs` | same |
| TX-02 | `keys.rs`, `state.rs` | `keys/chat_rows.rs`, `keys/overlay_rows.rs`, `update/chat.rs`, `update/prompt.rs`, `text/draft.rs` |
| TX-10 | `paste_burst.rs` (new), `app.rs`, `state.rs`, `lib.rs` | same, with `update/chat.rs` |
| TX-11 | `terminal.rs`, `keys.rs`, `state.rs` | `terminal.rs`, `keys/chat_rows.rs`, `update/chat.rs` |
| TX-13 | `keys.rs`, `state.rs`, `view/panes.rs` | `keys/chat_rows.rs`, `update/chat.rs`, `components/composer.rs` |
| TX-27 | `state.rs`, `view/panes.rs` | `update/chat.rs`, `text/draft.rs`, `components/composer.rs` |
| TX-03 | `keys.rs`, `state.rs`, `view/panes.rs` | `keys/mod.rs`, `keys/list_rows.rs`, `update/shell.rs`, `state/context.rs`, `components/detail_block.rs`, `layout/pane.rs` |
| TX-09 | `keys.rs`, `state.rs`, `view/mod.rs` | `keys/`, `state/help.rs`, `components/help_panel.rs` |
| TX-14 | `keys.rs`, `state.rs`, `view/mod.rs` | `keys/`, `state/menu.rs`, `components/command_menu.rs` |
| TX-20 | `view/mod.rs` | `components/command_menu.rs`, `style/style.json` (a role) |
| TX-24 | `keys.rs`, `state.rs`, `view/tabs.rs` | `keys/shell_rows.rs`, `update/shell.rs`, `components/tab_bar.rs` |
| TX-26 | `terminal.rs`, `event.rs`, `state.rs`, `lib.rs` | `terminal.rs`, `event.rs`, `update/mod.rs`, `lib.rs` |
| TX-04 | `view/markdown.rs` (new), `view/mod.rs`, `view/panes.rs`, `state.rs` | `components/markdown.rs` (new), `components/turn.rs`, `layout/chat.rs`, roles in `style/style.json` |
| TX-17 | `theme.rs`, `keys.rs`, `lib.rs`, `view/overlay.rs`, `view/mod.rs`, `state.rs` | `style/style.json` (the `themes` block), `style/schema.rs`, `style/look.rs`, `lib.rs`, `keys/shell_rows.rs`, `components/theme_list.rs` (new) on `components/panel.rs`, `update/shell.rs` |
| TX-19 | `view/highlight.rs` (new), `view/mod.rs`, `view/panes.rs`, `theme.rs`, `state.rs`, `keys.rs` | `components/highlight.rs` (new), `components/markdown.rs`, `style/style.json`, `update/chat.rs`, `keys/chat_rows.rs` |
| TX-05 | `keys.rs`, `state.rs`, `view/panes.rs` | `keys/chat_rows.rs`, `update/chat.rs`, `components/composer.rs` |
| TX-12, TX-16 | `keys.rs`, `state.rs`, `view/panes.rs` | `keys/chat_rows.rs`, `update/chat.rs`, `layout/chat.rs`, `components/scroll_marker.rs`, `components/turn.rs` |
| TX-18 | `keys.rs`, `state.rs`, `view/overlay.rs` | `keys/`, `update/shell.rs`, `components/panel.rs`, `layout/chat.rs` |
| TX-22 | `view/panes.rs`, `state.rs` | `components/turn.rs`, `layout/chat.rs` |
| TX-25 | `state.rs`, `app.rs`, `terminal.rs` | `state/menu.rs`, `update/shell.rs`, `app.rs`, `terminal.rs` |
| TX-06 | `keys.rs`, `state.rs`, `data.rs`, `view/panes.rs` | `keys/chat_rows.rs`, `update/chat.rs`, `data.rs`, `components/composer.rs` |
| TX-15 | `external_editor.rs` (new), `lib.rs`, `terminal.rs`, `state.rs`, `keys.rs` | same, with `update/chat.rs` and `keys/chat_rows.rs` |
| TX-28 | `keys.rs`, `state.rs`, `view/panes.rs` | `keys/chat_rows.rs`, `update/chat.rs`, `components/composer.rs`, `components/file_list.rs` (new) |
| 008 | its inventory's 133 source lines | the after set's inventory is written again from the crate of that day, as 008's own tasks say. The before set stays as it is |

PD-3 of 020's spec names `view/markdown.rs` and `view/highlight.rs`, and the Shared files table names the old files. Both are the parent's and are changed in the parent's next amendment, not here (section 18).

### 14.3 Tests

No test changes what it asserts. Each changes its `use` lines at MS-67 by the Move map, and the first-run, frame, label and pty tests stay whole. Unit tests travel with their item (section 10 and 11). `T/README.md` gains `golden`, `architecture` and `gallery`.

---

## 15. RESTRAINT PASS

Each addition with its present use. An addition with none was cut.

| Added | Present use |
|-------|-------------|
| `style/style.json`, `schema.rs`, `look.rs` | The operator's request of 2026-12-02, and the redesign and theme units, which change these values next |
| `style/metrics.rs` | Each number is written in two places today or is read by both the drawing and the key logic (section 6.3) |
| `ids.rs`, `text/`, `layout/` | Each cuts a cycle named in section 10. `text/` also ends two of three copies of a width walk |
| `update/`, `state/` split | `state.rs` of 6400 lines, 24 TX rows |
| `keys/`, `cli/` | The request's "really clear file names, folder structure", and 16 TX rows edit the key table |
| `components/`, one file per part | The operator's request. `panel.rs` has three drawn users today, `status_mark.rs` three |
| `screens/` | The four pane functions and the draw order have no other home |
| `T/golden.rs` | Proves this unit, and is the only test that reads the colours 009 and 005 change |
| `T/architecture.rs` | Four cycles exist today that no test stops, and the literal rule is what makes the style file true |
| `T/gallery.rs`, PNG, `index.md` | The operator's request |
| `scratch/gallery/` | The PNG files need a renderer that 008 may not place under `.skilled/` |

Cut, with the reason:

| Cut | Why |
|-----|-----|
| Reading the style from a path, `--style` | A rebuild costs 2.2 s. One flag later if the operator asks |
| A `bots ui --style` pass-through | Follows from the row above, and `.skilled/bin/bots.cjs` has other writers |
| Per-user override under the state root, live reload | No user, the owner-only rule D4, a watcher or a poll in the draw loop |
| Selectors and specificity | No user |
| Colour tiers and four themes now | 009 and 005 own them and change one function and one block (section 5.5) |
| A MONO table in the file | Mono is a rule |
| A `Role` enum, a lookup by name, a macro for roles | Struct fields do it |
| A `Component` or `Widget` trait, a struct per part | Functions do it |
| Folders inside `components/` | 29 files in one listing |
| A gallery screen, `--demo` flag | A key and a screen with no user |
| A golden of the gallery, a gallery in Mono and ASCII | The frame golden covers both |
| A second component document | `index.md` is the one |
| A `runtime/` folder for `app.rs`, `event.rs`, `terminal.rs`, `data.rs` | Nobody asked for it, and 019.003 writes them |
| A workspace of crates, insta, VHS | `research.md` section 13 |
| Words of the app in the file | Words are not style |

---

## 16. REJECTED

| Option | Reason |
|--------|--------|
| Rust-only tokens | Section 5.3. Kept as the operator's alternative |
| Per-component style blocks | One place becomes 29, and a theme must reach each |
| Layout sizes in the file | The key logic reads them, so a wrong value changes what a key does |
| Feature folders, one per tab | They cut across the one reducer and the one key table |
| Reducer and data in one folder | The cycle with `layout` stays |
| Moving and restyling in one step | Two ways to fail in one diff |
| Keeping `state.rs` and only adding files | A newcomer still opens 6400 lines |

---

## 17. RISKS

| Risk | Answer |
|------|--------|
| A moved line changes a cell | The golden fails, and the step is reverted |
| A part drawn with no style today gets a role, and its `reset` colour covers a colour a parent line sets | The golden compares the colour of each cell. Where it differs the part keeps no style in that place |
| 019.003 moves ranges | T009 rebuilds them, and the map names items (section 11) |
| Two units need the crate | One unit at a time (PD-1). This unit stops between groups if the order changes |
| 009's design changes while this is built | The component names come from what is drawn today. A change of look edits values and bodies, not names |
| A change of the look by hand forgets the golden | `CG` fails and names the frames |
| The literal check is too blunt | Each breach is one line of the debt list with a reason, and the list is empty at the end |
| The golden hides a real change by being rewritten | MS-01, MS-02 and MS-03 are the only writes, and `git diff` of `T/golden/` is empty for every other step |
| A long build keeps 009 waiting | The groups can land on their own, and 009 needs A to G only, with H following |

---

## 18. OPEN POINTS FOR THE OPERATOR

1. Style form: the plain file (chosen) or Rust-only tokens (section 5.2).
2. The path flag: none (chosen), or one `--style <path>` on `bots-ui` on top. The 2.2 s rebuild is the cost of none.
3. Build order: after 019.003 and before 020.009, which is AD-2 of `spec.md` and still waits for the operator's word. Without it 020.009 draws the same views twice, and the components are the pieces 009 draws with.
4. The parent's rows (`PD-3`, the Shared files table and the Phase map) change in the parent's next amendment.

---

## 19. APPROVAL RECORD

| Field | Value |
|-------|-------|
| **Asked** | 2026-12-03, by this design, the style choice with it |
| **Approved** | Pending |
