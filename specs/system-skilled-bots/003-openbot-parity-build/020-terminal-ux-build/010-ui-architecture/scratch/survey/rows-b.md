# Rows B: crate citations of 020.005, 020.006, 020.007 and 020.008

Read-only survey. Crate root is `.skilled/crates/bots-tui`. Every path and line number below was read in this session with `rg -n` or `sed -n`. A row that names no Rust item says `none` rather than a guess.

## 005-rendering-and-theme

| Row | Crate files named | Items named | Line citations | Test and its file | Where read (spec file and line) |
|---|---|---|---|---|---|
| TX-04 Markdown reply renderer | `src/view/markdown.rs` (create), `src/view/mod.rs`, `src/view/panes.rs`, `src/state.rs`, `tests/chat.rs`, `design/chat-mockups.md` (frame only) | none | none | `tx_04_` in `tests/chat.rs` | spec.md:104, spec.md:134, spec.md:144, spec.md:166, tasks.md:57, plan.md:67, plan.md:97, plan.md:150, acceptance-criteria.md:66 |
| TX-17 Four themes, theme list | `src/theme.rs`, `src/keys.rs`, `src/lib.rs`, `src/view/overlay.rs`, `src/view/mod.rs`, `src/state.rs`, `tests/panes.rs`, `design/mockups.md` (frame only) | `SYSTEM` const, `MONO` const, `Colors` type, `Args` type, `parse_args` fn, `draw` fn | `theme.rs:21`, `theme.rs:38` | `tx_17_` and `tx_17_no_color_beats_theme` in `tests/panes.rs` | spec.md:105, spec.md:140, spec.md:141, spec.md:142, spec.md:145, spec.md:167, tasks.md:58, plan.md:73, plan.md:75, plan.md:103, plan.md:105, plan.md:118, plan.md:119, plan.md:151, acceptance-criteria.md:67 |
| TX-19 Fenced block colouring | `src/view/highlight.rs` (create), `src/view/mod.rs`, `src/view/panes.rs`, `src/theme.rs`, `src/state.rs`, `src/keys.rs`, `tests/chat.rs`, `design/chat-mockups.md` (frame only) | none | none | `tx_19_` in `tests/chat.rs` | spec.md:106, spec.md:135, spec.md:137, spec.md:144, spec.md:168, tasks.md:59, plan.md:68, plan.md:98, plan.md:152, acceptance-criteria.md:68 |

Notes for this folder:

- `theme.rs:21` reads `pub const SYSTEM: Colors = Colors {` and `theme.rs:38` reads `pub const MONO: Colors = Colors {`. Both confirmed with `sed -n`.
- `Colors` is a struct at `theme.rs:113`. `parse_args` is at `lib.rs:124`. `draw` resolves to three functions: `view/mod.rs:214`, `view/panes.rs:503` and `view/overlay.rs:320`.
- TX-17 also names `.skilled/bin/bots.cjs` for the `ui` verb pass-through. That path is outside `src/`, `tests/` and `design/`.
- REQ-002 requires `ct mono_` to print at least `1`. No test whose name holds `mono_` exists at this sha. The nearest is `ui_28_no_color_and_a_dumb_term_draw_mono` at `tests/cli_client.rs:280`.

## 006-history-and-search

| Row | Crate files named | Items named | Line citations | Test and its file | Where read (spec file and line) |
|---|---|---|---|---|---|
| TX-05 Reverse history search | `src/keys.rs`, `src/state.rs`, `src/view/panes.rs`, `tests/chat.rs` | none | none | `tx_05_` in `tests/chat.rs` | spec.md:104, spec.md:138, spec.md:139, spec.md:140, spec.md:144, spec.md:167, tasks.md:58, plan.md:66, plan.md:67, plan.md:68, plan.md:72, plan.md:123, acceptance-criteria.md:67 |
| TX-12 Transcript jumps | `src/keys.rs`, `src/state.rs`, `src/view/panes.rs`, `tests/chat.rs`, `design/mockups.md` (frame only), `design/chat-mockups.md` (frame only) | none | `panes.rs:1539`, `panes.rs:1545` | `tx_12_` in `tests/chat.rs` | spec.md:105, spec.md:79, spec.md:80, spec.md:140, spec.md:144, spec.md:168, tasks.md:59, tasks.md:159, plan.md:103, plan.md:123, acceptance-criteria.md:68 |
| TX-16 Transcript search | `src/keys.rs`, `src/state.rs`, `src/view/panes.rs`, `tests/chat.rs` | none | none | `tx_16_` in `tests/chat.rs` | spec.md:106, spec.md:138, spec.md:139, spec.md:140, spec.md:144, spec.md:169, tasks.md:60, plan.md:123, acceptance-criteria.md:69 |
| TX-18 Transcript viewer | `src/keys.rs`, `src/state.rs`, `src/view/overlay.rs`, `tests/render_keys.rs` | none | none | `tx_18_` in `tests/render_keys.rs` | spec.md:107, spec.md:141, spec.md:145, spec.md:170, tasks.md:61, plan.md:69, plan.md:73, plan.md:123, acceptance-criteria.md:70 |
| TX-22 Sticky header | `src/view/panes.rs`, `src/state.rs`, `tests/chat.rs`, `design/mockups.md` (frame only), `design/chat-mockups.md` (frame only) | none | none | `tx_22_` in `tests/chat.rs` | spec.md:108, spec.md:139, spec.md:140, spec.md:144, spec.md:171, tasks.md:62, plan.md:103, plan.md:123, acceptance-criteria.md:71 |
| TX-25 Print to scrollback | `src/state.rs`, `src/app.rs`, `src/terminal.rs`, `tests/render_keys.rs`, `tests/pty_smoke.rs` | none | none | `tx_25_` in `tests/pty_smoke.rs`, plus `tx_14_` updated in `tests/render_keys.rs` | spec.md:109, spec.md:139, spec.md:142, spec.md:143, spec.md:145, spec.md:146, spec.md:172, tasks.md:63, plan.md:70, plan.md:71, plan.md:74, plan.md:123, acceptance-criteria.md:72 |

Notes for this folder:

- The two line citations are stale by one. `panes.rs:1539` is `let full = format!(` and `panes.rs:1545` is `}`. The `PgDn` strings the docs quote sit at `panes.rs:1540` and `panes.rs:1546`, confirmed with `rg -n 'PgDn'`.
- `fn tx_14_` does not exist in `tests/render_keys.rs` at this sha, so the TX-25 brief's update of 004's test has no anchor yet.

## 007-composer-extras

| Row | Crate files named | Items named | Line citations | Test and its file | Where read (spec file and line) |
|---|---|---|---|---|---|
| TX-06 Queue a line during send | `src/keys.rs`, `src/state.rs`, `src/data.rs`, `src/view/panes.rs`, `tests/chat.rs`, `design/mockups.md` (frame only), `design/chat-mockups.md` (frame only) | none | none | `tx_06_` in `tests/chat.rs` | spec.md:101, spec.md:134, spec.md:135, spec.md:136, spec.md:137, spec.md:140, spec.md:163, tasks.md:59, plan.md:65, plan.md:66, plan.md:68, plan.md:69, plan.md:72, plan.md:106, plan.md:127, acceptance-criteria.md:67 |
| TX-15 External editor | `src/external_editor.rs` (create), `src/lib.rs`, `src/terminal.rs`, `src/state.rs`, `src/keys.rs`, `tests/pty_smoke.rs` | `external_editor` module, plus the std items `std::process::Command`, `std::fs::OpenOptions`, `std::env::temp_dir()`, `libc::kill`, `std::sync::Mutex`, `std::io::Error`, `std::io::Result`, `std::fmt::Display`, `std::error::Error` | `terminal.rs:80` (child-level Measured Behavior, not the row) | `tx_15_` in `tests/pty_smoke.rs` | spec.md:102, spec.md:133, spec.md:134, spec.md:135, spec.md:138, spec.md:139, spec.md:141, spec.md:164, spec.md:167, spec.md:172, tasks.md:60, plan.md:67, plan.md:70, plan.md:71, plan.md:73, plan.md:75, plan.md:127, acceptance-criteria.md:68 |
| TX-28 At-sign file list | `src/keys.rs`, `src/state.rs`, `src/view/panes.rs`, `tests/chat.rs`, `design/mockups.md` (frame only), `design/chat-mockups.md` (frame only) | none | none | `tx_28_` in `tests/chat.rs` | spec.md:103, spec.md:134, spec.md:135, spec.md:137, spec.md:140, spec.md:165, tasks.md:61, plan.md:65, plan.md:66, plan.md:69, plan.md:77, plan.md:106, plan.md:127, acceptance-criteria.md:69 |

Notes for this folder:

- `terminal.rs:80` reads `crossterm::execute!(std::io::stdout(), crossterm::event::EnableBracketedPaste)`, confirmed with `rg -n 'EnableBracketedPaste'`.
- TX-15 also names `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` and the licence section of `.skilled/crates/bots-tui/README.md`. Both are outside `src/`, `tests/` and `design/`.
- TX-15 names no crate item beyond the module. The rest of its item list is std and third-party vocabulary that the port replaces.

## 008-screen-captures

This child writes no crate file and has no TX row. Its citations come in nine kinds.

| Kind | Crate files named | Items named | Line citations | Test and its file | Where read (spec file and line) |
|---|---|---|---|---|---|
| K1 inventory `Source` column, 87 B rows | `src/keys.rs`, `src/lib.rs`, `src/state.rs`, `src/theme.rs`, `src/view/banner.rs`, `src/view/footer.rs`, `src/view/header.rs`, `src/view/mod.rs`, `src/view/overlay.rs`, `src/view/panes.rs`, `src/view/tabs.rs` | none | 133 distinct, listed in the note below | none | inventory.md:19 to inventory.md:105, column rule at inventory.md:149 |
| K2 inventory prose, composer line | `src/state.rs` | `chat_composer_framed` fn | `state.rs:3541` | none | inventory.md:13 |
| K3 spec D6, shim and timeouts | `src/cli.rs`, `src/view/panes.rs` | `Program::production` fn, `AnswerError` type, `kill_tree` fn | `cli.rs:71`, `cli.rs:80`, `cli.rs:267`, `cli.rs:287`, `cli.rs:533-545`, `panes.rs:498`, `panes.rs:510` | none | spec.md:110 |
| K4 spec D7, sizes and mono routes | `src/lib.rs`, `src/view/mod.rs`, `src/view/panes.rs` | `MIN_COLS` const, `MIN_ROWS` const, `WIDE` const, `DETAIL_BAND` const, `draw_header` fn, `draw_tabs` fn, `ascii_pass` fn | `mod.rs:34`, `mod.rs:37`, `mod.rs:263`, `mod.rs:298`, `mod.rs:343`, `panes.rs:36`, `panes.rs:39`, `panes.rs:1640`, `lib.rs:101`, `lib.rs:134` | none | spec.md:111 |
| K5 spec D13 and the three shot rows | `src/keys.rs`, `src/state.rs`, `src/view/footer.rs`, `src/view/overlay.rs` | none | `keys.rs:93`, `keys.rs:492`, `keys.rs:583`, `state.rs:1266`, `footer.rs:139`, `footer.rs:152`, `overlay.rs:74`, `overlay.rs:260` | none | spec.md:117, spec.md:121, spec.md:129 |
| K6 spec Measured Behavior block | `src/view/mod.rs`, `src/view/panes.rs` | `MIN_COLS` const, `MIN_ROWS` const, `WIDE` const, `DETAIL_BAND` const | `mod.rs:34`, `mod.rs:37`, `panes.rs:36`, `panes.rs:39` | none | spec.md:80, spec.md:81, spec.md:82, spec.md:83 |
| K7 spec D6, test and fixture paths | `tests/pty_smoke.rs`, `tests/fixtures/payloads/`, `tests/fixtures/bots` | `write_shim` fn | `pty_smoke.rs:162` | none, 008 writes no test | spec.md:110 |
| K8 spec design note | `design/mockups.md` | none | none | none | spec.md:86 |
| K9 crate test tree read by the gap check | `tests/` | none | none | none | tasks.md:43, tasks.md:70, acceptance-criteria.md:62 |

K1 line citations, grouped by file, all 133 read with `sed -n`:

- `src/keys.rs`: 264, 384, 432, 444, 492, 583, 768, 784
- `src/lib.rs`: 101, 103
- `src/state.rs`: 1242, 1563, 2135, 2924, 2932, 3388, 3541
- `src/theme.rs`: 169, 300, 301
- `src/view/banner.rs`: 68, 79
- `src/view/footer.rs`: 76, 114, 119, 139, 145, 152, 169, 190, 195, 205
- `src/view/header.rs`: 49, 83, 90, 96, 116, 124, 134
- `src/view/mod.rs`: 158, 163, 221, 223, 228, 387, 405, 444, 460, 480
- `src/view/overlay.rs`: 73, 74, 75, 76, 232, 247, 267, 274, 282, 345, 347, 381
- `src/view/panes.rs`: 45, 52, 95, 101, 106, 112, 284, 285, 365, 432, 451, 465, 476, 483, 498, 558, 559, 561, 562, 565, 579, 617, 681, 795, 807, 808, 809, 872, 873, 875, 876, 879, 891, 923, 932, 964, 1001, 1011, 1170, 1171, 1173, 1174, 1177, 1215, 1306, 1320, 1338, 1364, 1410, 1434, 1439, 1441, 1485, 1493, 1495, 1517, 1528, 1559, 1583, 1585, 1586, 1828, 1878, 1922, 1938, 1941, 1943, 1955, 1960, 1971, 1973
- `src/view/tabs.rs`: 32, 63

Notes for this folder:

- The harness files are spec-folder tooling, not crate paths: `scratch/capture/capture.sh`, `scratch/capture/render.py`, `scratch/capture/window.sh`, `scratch/capture/sheet.py`, `scratch/capture/shots-before.tsv`, `scratch/capture/shots-after.tsv`, `scratch/capture/payloads/` and `scratch/capture/selftest/sample.ans`. Read at spec.md:142 to spec.md:148 and tasks.md:56 to tasks.md:60.
- `src/cli.rs:533-545` is the only range citation. `cli.rs:533` reads `Stop::Timeout => Err(AnswerError {` and `cli.rs:545` reads `rerun: Some(rerun_command(program, argv)),`.
- The `:287` and `:510` shorthands in spec.md:110 resolve to `cli.rs:287` (`fn kill_tree(child: &mut Child) {`) and `panes.rs:510` (`Tab::Activity if check => (first_run_body(state, theme, area), None),`).

## Every distinct path

26 distinct crate paths across the four folders. 18 under `src/`, 6 under `tests/`, 2 under `design/`.

| Path | Folders naming it | Count | State on disk |
|---|---|---|---|
| `src/app.rs` | 006 | 1 | exists |
| `src/cli.rs` | 008 | 1 | exists |
| `src/data.rs` | 007 | 1 | exists |
| `src/external_editor.rs` | 007 | 1 | absent, to create |
| `src/keys.rs` | 005, 006, 007, 008 | 4 | exists |
| `src/lib.rs` | 005, 007, 008 | 3 | exists |
| `src/state.rs` | 005, 006, 007, 008 | 4 | exists |
| `src/terminal.rs` | 006, 007 | 2 | exists |
| `src/theme.rs` | 005, 008 | 2 | exists |
| `src/view/banner.rs` | 008 | 1 | exists |
| `src/view/footer.rs` | 008 | 1 | exists |
| `src/view/header.rs` | 008 | 1 | exists |
| `src/view/highlight.rs` | 005 | 1 | absent, to create |
| `src/view/markdown.rs` | 005 | 1 | absent, to create |
| `src/view/mod.rs` | 005, 008 | 2 | exists |
| `src/view/overlay.rs` | 005, 006, 008 | 3 | exists |
| `src/view/panes.rs` | 005, 006, 007, 008 | 4 | exists |
| `src/view/tabs.rs` | 008 | 1 | exists |
| `tests/chat.rs` | 005, 006, 007 | 3 | exists |
| `tests/panes.rs` | 005 | 1 | exists |
| `tests/pty_smoke.rs` | 006, 007, 008 | 3 | exists |
| `tests/render_keys.rs` | 006 | 1 | exists |
| `tests/fixtures/bots` | 008 | 1 | exists |
| `tests/fixtures/payloads/` | 008 | 1 | exists |
| `design/chat-mockups.md` | 005, 006, 007 | 3 | exists |
| `design/mockups.md` | 005, 006, 007, 008 | 4 | exists |

Counts by folder, crate paths only: 005 names 13, 006 names 11, 007 names 11, 008 names 16. The union is 26 because 12 paths are shared.

Paths named outside `src/`, `tests/` and `design/`, kept here because the restructure also moves their neighbours:

| Path | Folders naming it | Count |
|---|---|---|
| `.skilled/bin/bots.cjs` | 005 | 1 |
| `.skilled/crates/bots-tui/Cargo.toml` | 005, 007 | 2 |
| `.skilled/crates/bots-tui/README.md` | 005, 006, 007 | 3 |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | 007 | 1 |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | 005, 006, 007 | 3 |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | 005, 006, 007 | 3 |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | 005, 006, 007, 008 | 4 |
| `.skilled/skills/system-skilled-bots/assets/architecture-map.html` | 005, 006, 007, 008 | 4 |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | 005, 006, 007 | 3 |
| `.github/workflows/bots-runtime.yml` | 005, 006, 007 | 3 |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` | 005, 006, 007 | 3 |
| `evidence/review.md` | 005, 006, 007, 008 | 4 |

## Rows with no crate path

None. Every TX row in 005, 006 and 007 names at least one path under `src/` or `tests/`. 008 names no TX row and its nine citation kinds all name a crate path except K8, which names `design/mockups.md` only.
