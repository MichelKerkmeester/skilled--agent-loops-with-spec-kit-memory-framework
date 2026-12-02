# Rows A: crate citations of 020.001, 020.002, 020.003 and 020.004

Read-only survey. Crate root is `.skilled/crates/bots-tui`. Every path and line number below was read in this session with `rg -n` or `sed -n`. A row that names no Rust item says `none` rather than a guess. Read at HEAD `89f7aad26d9`.

## 001-key-map-delta

This child writes no product file, so no row names a crate path. Its 16 rows name keys and contexts only. The folder names 26 crate paths in its Out of Scope list at spec.md:146 to spec.md:150. Those are counted in the last section.

| Row | Crate files named | Items named | Line citations | Test and its file | Where read (spec file and line) |
|---|---|---|---|---|---|
| TX-02 Readline keys | none | none | none | none, D6 adds no test | spec.md:103-108 |
| TX-03 Detail at any width | none | none | none | none | spec.md:109-110 |
| TX-05 Reverse history search | none | none | none | none | spec.md:111-112 |
| TX-06 Queued send | none | none | none | none | spec.md:113 |
| TX-11 Modified Enter | none | none | `016.004` key-map line 171, the printable-key rule it reverses | none | spec.md:114-115, spec.md:178 |
| TX-12 Transcript jumps | none | none | none | none | spec.md:116 |
| TX-13 Draft stash | none | none | none | none | spec.md:117 |
| TX-15 External editor | none | none | none | none | spec.md:118 |
| TX-16 Transcript search | none | none | none | none | spec.md:119-121 |
| TX-17 Theme list | none | none | none | none | spec.md:122-123 |
| TX-18 Transcript viewer | none | none | none | none | spec.md:124-125 |
| TX-19 Code highlighting toggle | none | none | none | none | spec.md:126 |
| TX-24 Back after a drill | none | none | none | none | spec.md:127 |
| TX-26 Mouse | none | none | none | none | spec.md:128 |
| TX-27 Paste chip | none | none | none | none | spec.md:129 |
| TX-28 File list | none | none | `016.004` key-map line 171, the printable-key rule it reverses | none | spec.md:130-131, spec.md:178 |

Notes for this folder:

- The key table at spec.md:101 to spec.md:131 is the only per-row content. It names keys and contexts, never a file. The contexts it names are `chat` typing, `overlay` typing, `list`, `detail` (new), `main`, `inbox`, the theme list, the file list, the history search line and the transcript search line.
- `Context` is a real enum at `src/keys.rs:958` with eight variants, `Main`, `Inbox`, `List`, `Overlay`, `Palette`, `TooSmall`, `Chat` and `Help`. `detail` is not among them, so TX-03 adds a variant. Read with `sed -n '955,985p' src/keys.rs`.
- Line 171 of `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` reads `Inside a typed message, a typed answer and the menu's filter line every printable key is text.` Read with `sed -n '171p'`.
- The 26 crate paths at spec.md:146 to spec.md:150 are named as out of scope, not as work. They are the whole crate surface the later children touch, so they are listed in the last section with the folder marked `001 (out of scope)`.
- plan.md:30 states the child writes no product file. tasks.md:57 copies the key rows into `design/key-map.md` and adds no key.

## 002-status-signals

| Row | Crate files named | Items named | Line citations | Test and its file | Where read (spec file and line) |
|---|---|---|---|---|---|
| TX-01 OSC 9 notification | `src/notify_osc.rs` (create), `src/app.rs`, `src/lib.rs`, `tests/end_to_end.rs`, `design/mockups.md` (frame only), `design/chat-mockups.md` (frame only) | `notify_osc` module, `NotificationCapabilities` type (a Codex type, rewritten as a `TERM_PROGRAM` check), `TERM_PROGRAM` env check | none | `tx_01_osc9_names_the_open_count` in `tests/end_to_end.rs` | spec.md:90, spec.md:100, spec.md:132-134, spec.md:140, spec.md:143, spec.md:150, plan.md:67-69, plan.md:75, plan.md:97-99, plan.md:105, plan.md:113, plan.md:149, tasks.md:56, tasks.md:62-63 |
| TX-07 Spinner | `src/theme.rs`, `src/event.rs`, `src/view/panes.rs`, `tests/panes.rs`, `design/mockups.md` (frame only), `design/chat-mockups.md` (frame only) | `TICK_INTERVAL` const, `SYSTEM` const | `event.rs:27` | `tx_07_` in `tests/panes.rs` | spec.md:91, spec.md:101, spec.md:135-136, spec.md:138, spec.md:141, spec.md:150, plan.md:70-71, plan.md:73, plan.md:100-101, plan.md:103, plan.md:113, plan.md:150, tasks.md:57-58 |
| TX-08 Finish and fail toast | `src/state.rs`, `src/view/footer.rs`, `tests/panes.rs` | none | none | `tx_08_` in `tests/panes.rs` | spec.md:92, spec.md:102, spec.md:137, spec.md:139, spec.md:141, plan.md:72, plan.md:74, plan.md:102, plan.md:104, plan.md:151, tasks.md:59 |
| TX-21 Startup regression baseline | none, `tests/pty_smoke.rs` is named only to say no assertion is added there | none | none | none, the compare is a `measure.mjs --report` step and not a crate test | spec.md:93, spec.md:103, spec.md:144-145, plan.md:109-110, tasks.md:61 |
| TX-23 Non-tty colour off | `src/lib.rs`, `tests/end_to_end.rs` | `NO_COLOR` env check, `TERM` env check | none | `tx_23_` in `tests/end_to_end.rs` | spec.md:94, spec.md:104, spec.md:134, spec.md:140, plan.md:69, plan.md:99, plan.md:105, plan.md:152, tasks.md:60 |

Notes for this folder:

- `event.rs:27` reads `const TICK_INTERVAL: Duration = Duration::from_secs(1);` and `theme.rs:21` reads `pub const SYSTEM: Colors = Colors {`. Both confirmed with `sed -n`.
- `NotificationCapabilities` does not exist in the crate. `rg -n 'NotificationCapabilities' src tests` prints nothing, so it is a Codex type the port rewrites rather than a crate item.
- The upstream paths TX-01 names are `codex-rs/tui/src/notifications/osc.rs` and `codex-rs/tui/src/terminal_capabilities.rs`, both at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`. They are not crate paths and are not counted below.
- TX-07 also names the spinner frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` and the ASCII frames `| / - \` at spec.md:118. They are glyphs, not Rust items.
- TX-01 names `ratatui::crossterm::execute` becoming `crossterm::execute` and `assert_eq!` replacing `pretty_assertions`. Both are call-site spellings, not crate items.
- `ct tx_01_` is a shell helper that runs `cargo test --locked --manifest-path $CR/Cargo.toml tx_01_`, defined at acceptance-criteria.md:59. It filters by test name and names no file.

## 003-composer-editing

| Row | Crate files named | Items named | Line citations | Test and its file | Where read (spec file and line) |
|---|---|---|---|---|---|
| TX-02 Readline keys | `src/keys.rs`, `src/state.rs`, `tests/chat.rs`, `tests/answer_flow.rs` | `label` field | `keys.rs:785` (stale, see note) | `tx_02_` in `tests/chat.rs` and in `tests/answer_flow.rs` | spec.md:93, spec.md:103, spec.md:136-137, spec.md:142-143, plan.md:65-66, plan.md:72-73, plan.md:146, tasks.md:57 |
| TX-10 Paste burst | `src/paste_burst.rs` (create), `src/app.rs`, `src/state.rs`, `src/lib.rs`, `tests/chat.rs` | `paste_burst` module, `Duration` and `Instant` from `std::time` | none | `tx_10_` in `tests/chat.rs` | spec.md:94, spec.md:104, spec.md:135, spec.md:138, spec.md:140, spec.md:142, plan.md:67-68, plan.md:70, plan.md:72, plan.md:147, tasks.md:58 |
| TX-11 Modified Enter | `src/terminal.rs`, `src/keys.rs`, `src/state.rs`, `tests/pty_smoke.rs` | crossterm keyboard enhancement flags | `keys.rs:793` (stale, see note) | `tx_11_` in `tests/pty_smoke.rs` | spec.md:95, spec.md:105, spec.md:136, spec.md:139, spec.md:144, plan.md:65, plan.md:69, plan.md:74, plan.md:148, tasks.md:59 |
| TX-13 Draft stash | `src/keys.rs`, `src/state.rs`, `src/view/panes.rs`, `tests/chat.rs` | none | none | `tx_13_` in `tests/chat.rs` | spec.md:96, spec.md:106, spec.md:136-137, spec.md:141-142, plan.md:65-66, plan.md:71-72, plan.md:149, tasks.md:60 |
| TX-27 Paste chip | `src/state.rs`, `src/view/panes.rs`, `tests/chat.rs` | none | none | `tx_27_` in `tests/chat.rs` | spec.md:97, spec.md:107, spec.md:137, spec.md:141-142, plan.md:66, plan.md:71-72, plan.md:150, tasks.md:61 |

Notes for this folder:

- The two line citations are stale. spec.md:80 and spec.md:81 quote `785: label: "Ctrl+U clear",` and `793: label: "Ctrl+J new line",`. At HEAD `89f7aad26d9`, `sed -n '785p' src/keys.rs` reads `line: FooterLine::One,` and `sed -n '793p' src/keys.rs` reads the same. The labels now sit at `src/keys.rs:832` and `src/keys.rs:840`, read with `rg -n 'Ctrl\+U clear|Ctrl\+J new line' src/keys.rs`.
- The upstream path TX-10 names is `codex-rs/tui/src/bottom_pane/paste_burst.rs` at Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`. It is not a crate path and is not counted below.
- TX-02 names the keys `Ctrl+A`, `Ctrl+E`, `Ctrl+W`, `Ctrl+K`, `Ctrl+Y`, `Alt+B`, `Alt+F`, `Alt+D` and `Ctrl+U`. TX-11 names `Shift+Enter`, `Alt+Enter` and `Ctrl+J`. TX-13 names `Ctrl+S`. TX-27 names `Backspace`. Keys are not Rust items.
- TX-10 names `assert_eq!` replacing `pretty_assertions` at spec.md:120. That is a call-site spelling, not a crate item.
- `src/paste_burst.rs` is absent on disk today. `ls src/paste_burst.rs` exits 1, so TX-10 creates it.

## 004-navigation-and-help

| Row | Crate files named | Items named | Line citations | Test and its file | Where read (spec file and line) |
|---|---|---|---|---|---|
| TX-03 Detail at any width | `src/keys.rs`, `src/state.rs`, `src/view/panes.rs`, `tests/render_keys.rs` | `detail` context (new), `WIDE` const | `panes.rs:36` | `tx_03_` in `tests/render_keys.rs` | spec.md:92, spec.md:103, spec.md:137-139, spec.md:146, plan.md:66-68, plan.md:75, plan.md:144, tasks.md:58 |
| TX-09 Described help | `src/keys.rs`, `src/state.rs`, `src/view/mod.rs`, `tests/render_keys.rs` | `description` field (new), `label` field, `draw_help` fn | none | `tx_09_` in `tests/render_keys.rs` | spec.md:93, spec.md:104, spec.md:137, spec.md:140, spec.md:146, plan.md:66-67, plan.md:69, plan.md:75, plan.md:145, tasks.md:59 |
| TX-14 Palette over actions | `src/keys.rs`, `src/state.rs`, `src/view/mod.rs`, `tests/render_keys.rs` | `draw_palette` fn, `main`, `inbox` and `list` contexts | none | `tx_14_` in `tests/render_keys.rs` | spec.md:94, spec.md:105, spec.md:137-138, spec.md:140, spec.md:146, plan.md:66-67, plan.md:69, plan.md:75, plan.md:146, tasks.md:60 |
| TX-20 Match highlight | `src/view/mod.rs`, `tests/render_keys.rs` | none | none | `tx_20_` in `tests/render_keys.rs` | spec.md:95, spec.md:106, spec.md:140, spec.md:146, plan.md:69, plan.md:75, plan.md:147, tasks.md:61 |
| TX-24 Back after a drill | `src/keys.rs`, `src/state.rs`, `src/view/tabs.rs`, `tests/render_keys.rs` | `main` and `inbox` contexts, drill origin | none | `tx_24_` in `tests/render_keys.rs` | spec.md:96, spec.md:107, spec.md:137-138, spec.md:141, spec.md:146, plan.md:66-67, plan.md:70, plan.md:75, plan.md:148, tasks.md:62 |
| TX-26 Mouse | `src/terminal.rs`, `src/event.rs`, `src/state.rs`, `src/lib.rs`, `tests/pty_smoke.rs` | `--mouse` flag, `Args` type, `parse_args` fn, `map_event` fn | `.github/workflows/bots-runtime.yml:186-187` | `tx_26_` in `tests/pty_smoke.rs` | spec.md:97, spec.md:108, spec.md:142-144, spec.md:147, plan.md:71-73, plan.md:76, plan.md:149, tasks.md:63 |

Notes for this folder:

- `panes.rs:36` reads `const WIDE: u16 = 120;`, confirmed with `sed -n '36p' src/view/panes.rs`. spec.md:80 and tasks.md:50 both quote it as `36:const WIDE: u16 = 120;`.
- `Args` is at `src/lib.rs:51`, `parse_args` at `src/lib.rs:124`, `map_event` at `src/event.rs:184`, `draw_palette` at `src/view/mod.rs:368` and `draw_help` at `src/view/mod.rs:468`. All read with `rg -n`.
- `description` does not exist in `src/keys.rs` today. `rg -c 'description' src/keys.rs` prints nothing and exits 1, so TX-09 adds the field. `label:` is at `src/keys.rs:24` and many lines after it.
- plan.md:66 says the key table holds seven contexts. `src/keys.rs:958` holds eight variants. The count in the plan is one short of the enum.
- TX-26 also names `.skilled/bin/bots.cjs` for the `ui` verb pass-through. That path is outside `src/`, `tests/` and `design/`.
- The only non-crate line citation in 004 is `.github/workflows/bots-runtime.yml:186-187` at plan.md:108. The only one in 001 is line 171 of the `016.004` key map.

## Every distinct path

26 distinct crate paths across the four folders. 18 under `src/`, 6 under `tests/`, 2 under `design/`. 21 of them are named by a TX row. The other 5 are named only by 001's Out of Scope list.

| Path | Folders naming it | Count | Named by a TX row | State on disk |
|---|---|---|---|---|
| `src/app.rs` | 001 (out of scope), 002, 003 | 3 | yes | exists |
| `src/data.rs` | 001 (out of scope) | 1 | no | exists |
| `src/event.rs` | 001 (out of scope), 002, 004 | 3 | yes | exists |
| `src/external_editor.rs` | 001 (out of scope) | 1 | no | absent, to create |
| `src/keys.rs` | 001 (out of scope), 003, 004 | 3 | yes | exists |
| `src/lib.rs` | 001 (out of scope), 002, 003, 004 | 4 | yes | exists |
| `src/notify_osc.rs` | 001 (out of scope), 002 | 2 | yes | absent, to create |
| `src/paste_burst.rs` | 001 (out of scope), 003 | 2 | yes | absent, to create |
| `src/state.rs` | 001 (out of scope), 002, 003, 004 | 4 | yes | exists |
| `src/terminal.rs` | 001 (out of scope), 003, 004 | 3 | yes | exists |
| `src/theme.rs` | 001 (out of scope), 002 | 2 | yes | exists |
| `src/view/footer.rs` | 001 (out of scope), 002 | 2 | yes | exists |
| `src/view/highlight.rs` | 001 (out of scope) | 1 | no | absent, to create |
| `src/view/markdown.rs` | 001 (out of scope) | 1 | no | absent, to create |
| `src/view/mod.rs` | 001 (out of scope), 004 | 2 | yes | exists |
| `src/view/overlay.rs` | 001 (out of scope) | 1 | no | exists |
| `src/view/panes.rs` | 001 (out of scope), 002, 003, 004 | 4 | yes | exists |
| `src/view/tabs.rs` | 001 (out of scope), 004 | 2 | yes | exists |
| `tests/answer_flow.rs` | 001 (out of scope), 003 | 2 | yes | exists |
| `tests/chat.rs` | 001 (out of scope), 003 | 2 | yes | exists |
| `tests/end_to_end.rs` | 001 (out of scope), 002 | 2 | yes | exists |
| `tests/panes.rs` | 001 (out of scope), 002 | 2 | yes | exists |
| `tests/pty_smoke.rs` | 001 (out of scope), 002, 003, 004 | 4 | yes | exists |
| `tests/render_keys.rs` | 001 (out of scope), 004 | 2 | yes | exists |
| `design/chat-mockups.md` | 001 (out of scope), 002, 003, 004 | 4 | yes | exists |
| `design/mockups.md` | 001 (out of scope), 002, 003, 004 | 4 | yes | exists |

Counts by folder, crate paths only: 001 names 26, 002 names 13, 003 names 12, 004 names 12. The union is 26 because 001 names every path the other three name.

Paths named outside `src/`, `tests/` and `design/`, kept here because the restructure also moves their neighbours:

| Path | Folders naming it | Count |
|---|---|---|
| `.skilled/crates/bots-tui/Cargo.toml` | 001, 002, 003 | 3 |
| `.skilled/crates/bots-tui/README.md` | 001, 002, 003, 004 | 4 |
| `.skilled/bin/bots.cjs` | 001, 004 | 2 |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | 001, 002, 003 | 3 |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | 001, 003, 004 | 3 |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | 001, 003, 004 | 3 |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | 001, 002, 003, 004 | 4 |
| `.skilled/skills/system-skilled-bots/assets/architecture-map.html` | 001, 002, 003, 004 | 4 |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | 001, 002, 003, 004 | 4 |
| `.github/workflows/bots-runtime.yml` | 003, 004 | 2 |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` | 002, 003, 004 | 3 |
| `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` | 001 | 1 |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` | 002 | 1 |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs` | 002 | 1 |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` | 002 | 1 |
| `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md` | 001 | 1 |
| `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 001 | 1 |
| `evidence/review.md` | 002, 003, 004 | 3 |
| `scratch/tx21.md` | 002 | 1 |
| `scratch/tx21-run.md` | 002 | 1 |
| `scratch/tx07-before.md` | 002 | 1 |
| `scratch/tx07-after.md` | 002 | 1 |

## Rows with no crate path

16 rows, all in 001-key-map-delta: TX-02, TX-03, TX-05, TX-06, TX-11, TX-12, TX-13, TX-15, TX-16, TX-17, TX-18, TX-19, TX-24, TX-26, TX-27 and TX-28. That child writes no product file, so no row of it names a path under `src/`, `tests/` or `design/`.

Every row of 002, 003 and 004 names at least one crate path. TX-21 of 002 names none of its own and only mentions `tests/pty_smoke.rs` to say no assertion is added there.
