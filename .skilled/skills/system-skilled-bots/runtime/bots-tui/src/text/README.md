---
title: "bots-tui src/text: the pure string functions"
description: "The pure string functions the bots-ui screens share: the sanitizers, the cut, the pad, the count and the forms that name an age or a timestamp."
trigger_phrases:
  - "bots-tui text helpers"
  - "printable and strip hidden"
  - "age and clock labels"
version: 1.0.0.0
---

# bots-tui src/text: the pure string functions

---

## 1. OVERVIEW

`text/` holds the pure string functions of the `bots-ui` binary. A function here takes a `&str`, a width or a timestamp and returns an owned `String`, a count or a pair of both. Nothing in the folder draws a cell, reads the clock, opens a file or starts a process, so any module can reach a helper without reaching the frame.

The folder holds no style. It names no colour, no weight, no border and no glyph, and it imports no style module. `clip` takes the ellipsis as an argument, so the caller decides the mark the cut leaves. The only name it takes from the screen state is the `EpochMs` type, a count of milliseconds, and it reads no `State` value.

`mod.rs` holds the sanitizers, the cut, the pad, the count and the helpers that keep a line inside a width. `age.rs` holds the formatters that turn a duration or a timestamp into the words a row draws. `draft.rs` wraps the composer's draft into rows, maps its caret to a row and column and back, and stands a long paste in as a chip. `markdown.rs` reads a reply's markdown into display lines at a width, and `highlight.rs` splits a line of a fenced block into the kinds of code it holds. Both name meanings only, so the components pick the look.

---

## 2. DIRECTORY TREE

```text
text/
├── mod.rs        # the sanitizers, the cut, the pad, the count and the width helpers
├── age.rs        # the duration units, the age and stale labels, the instant and clock forms
├── draft.rs      # the draft's rows, its caret, its line edges and its paste chips
├── markdown.rs   # the markdown subset a reply draws: the marks of each run and the wrap at a width
├── highlight.rs  # the fence tag's language and the kinds of code one block line splits into
└── README.md
```

---

## 3. KEY FILES

| File | Item | What it does |
|---|---|---|
| `mod.rs` | `printable` | Replaces every control character and every bidirectional override with a question mark, so a payload cannot move the cursor or reorder a cell. |
| `mod.rs` | `strip_hidden` | Removes the characters a draft must not carry into a send and returns the cleaned text with the number it removed. The line feed and the zero-width joiner stay. |
| `mod.rs` | `clip` | Cuts text to a display width and appends the ellipsis the caller passes. The walk stops at the first character that does not fit, so a double-width character is never split across two cells and a combining mark is dropped with the base it modifies. |
| `mod.rs` | `title_line`, `TITLE_MAX_CHARS` | Makes a conversation title safe to draw: every control character becomes one space, the format characters (bidi marks and isolates, zero-width space, word joiner, byte-order mark, soft hyphen, tag characters) leave, the zero-width joiner and non-joiner stay, runs of white space become one space, the ends are trimmed and at most 320 characters are kept. A title with nothing printable left is none. |
| `mod.rs` | `pad` | Pads text with spaces to a display width and always adds at least one space. |
| `mod.rs` | `count` | A count with its noun, singular at one and plural otherwise. |
| `mod.rs` | `tail` | The tail of a text that fits a display width, so the newest typed character stays on screen. |
| `mod.rs` | `head_within` | The head of a line that fits a display width, so the text after a caret stops at the edge. |
| `mod.rs` | `tail_within` | The tail of a line that fits a display width, so the end of a long line stays in view. |
| `age.rs` | `span` | The largest whole unit a duration fits, rounded down to seconds, minutes, hours or days. |
| `age.rs` | `age_label` | How long ago an instant was (with `ago`) or how far ahead it is (with `in`). |
| `age.rs` | `stale_label` | The age of the last good read as a stale flag. The header and every pane title draw this one formatter. |
| `age.rs` | `instant` | A timestamp with its fraction dropped and a `Z` at the end. `?` when the text does not parse. |
| `age.rs` | `age` | The age of a timestamp from `now`. `?` when the text does not parse. |
| `age.rs` | `clock` | The UTC hour and minute of a timestamp as `HH:MM`. `?` when the text does not parse. |
| `draft.rs` | `wrap_draft`, `draft_caret`, `draft_index_at` | The draft's rows at a width with no row starting on a space, the caret's row and column, and the character index a row and column point at. |
| `draft.rs` | `PASTE_CHIP_LINES`, `expand_pastes`, `chip_spans` | The line count above which a paste lands as a chip, the draft with every chip replaced by its paste, and the spans the chips cover. |
| `markdown.rs` | `render` | A reply's markdown as display lines no wider than a width, each run marked as plain, bold, italic, code, heading, list mark or block. A marker with no partner stays as its character. |
| `highlight.rs` | `lang`, `tokens` | The language a fence tag names, and the runs one line of code splits into, which join back into the line. |

Each file keeps its tests in a `mod tests` block at the end. They cover the printable replacement, the hidden characters, the clip width at every width from 0 to 12 and the span boundaries at a minute, an hour and a day.

---

## 4. BOUNDARIES

| Boundary | Rule |
|---|---|
| Imports | The crate modules this folder may name are `model` and `state`, which the import table in `tests/architecture.rs` holds. `age.rs` names `model::parse_utc` and `state::EpochMs`. `mod.rs` names no crate module. It measures with `unicode_width` and builds its output with `std`. |
| Style | No file names a colour, a weight, a border or a glyph, and no file imports `style`. The ellipsis is an argument of `clip`, so the caller owns the mark. |
| State | The folder reads no `State`. The only state name is the `EpochMs` alias that `age.rs` takes for `now` and `at`. |
| Side effects | None. No file, no process, no thread, no terminal mode and no environment variable. |
| Ownership | A function returns a new `String` or a count and leaves its input borrowed and unchanged. A caller that needs a cell, a style or a scroll position owns that decision. |

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test architecture
```

The first command runs the `mod tests` blocks of `mod.rs` and `age.rs` with the rest of the crate's unit tests. The second runs the import table that gives this folder its row. Expected result: each target prints a `test result: ok` line and cargo exits 0.

---

## 6. RELATED

- [`../README.md`](../README.md) the modules of the bots-ui binary
- [`../../README.md`](../../README.md) the crate: build, run, keys and exit codes
- [`../../tests/README.md`](../../tests/README.md) the integration tests
- [the module layout design](../../../../../../../specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md) the design document for the module layout
