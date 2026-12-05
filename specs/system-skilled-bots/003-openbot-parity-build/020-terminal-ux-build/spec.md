---
title: "Feature Specification: Phase 20: terminal-ux-build"
description: "A phase parent for the terminal UX build: the 28 reviewed TX rows of the 016.006 research built in children 001 to 007, the key-map delta for the 16 key-changing rows first and approved by the operator, one crate unit at a time behind 019.003, an eighth child that captures every screen before and after the build, a ninth that redesigns the look and a tenth that gives the code a style sheet, a component library and a clear module layout."
trigger_phrases:
  - "terminal ux build"
  - "phase 20 terminal ux build"
  - "tx rows build"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build"
    last_updated_at: "2026-12-03T07:00:00Z"
    last_updated_by: "020-009-phase-1b"
    recent_action: "Added children 009 and 010 and the crate order of Q084 and Q085"
    next_safe_action: "Run child 001 from its tasks.md T000 once D2 holds"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-parent"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->

<!-- SPECKIT_LEVEL: 2 -->
<!-- CONTENT DISCIPLINE: PHASE PARENT
  FORBIDDEN content (do NOT author at phase-parent level):
    - merge/migration/consolidation narratives (consolidate*, merged from, renamed from, collapsed, X→Y, reorganization history)
    - migrated from, ported from, originally in
    - heavy docs: plan.md, tasks.md, decision-record.md, implementation-summary.md. These belong in child phase folders only
  REQUIRED content (MUST author at phase-parent level):
    - Root purpose: what problem does this entire phased decomposition solve?
    - Sub-phase list: which child phase folders exist and what each one does
    - What needs done: the high-level outcome the phases work toward
-->

# Feature Specification: Phase 20: terminal-ux-build

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-12-02 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build` |
| **Phase** | 20 of 20 |
| **Predecessor** | `019-performance-audit` |
| **Successor** | None |
| **Handoff Criteria** | Child 001 closes with `design/key-map.md` reading `\| **Approved** \| Met \|` and every acceptance row Met. Children 002 to 007, 009 and both cuts of 010 close with no Unmet row and merged into `system-skilled-bots` in crate order, child 008 closes with no Unmet row after its after set, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $N --recursive --strict` prints `RESULT: PASSED` for this folder and every child. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The 016.006 research ranked 28 rows, `TX-01` to `TX-28`, that bring the terminal app closer in UI and UX to Claude Code and the best terminal UIs in the context repos and online, and its `research/review.md` ends `Final verdict: PASS`. The research merged in commit `31e19203852` and none of the 28 rows is built: `rg -c 'fn tx_' .skilled/crates/bots-tui` finds nothing at that head (exit 1), so no row has a test yet. The operator asked on 2026-12-01 for a build phase, decision Q058 in `../decision-record.md`.

### Purpose
Build the 28 reviewed TX rows in children 001 to 007, the key-map delta first and approved by the operator, so the terminal app works closer to Claude Code. Child 008 captures every screen and UI state of the terminal app as PNG before and after that build (Q070 to Q074). Child 009 redesigns the look toward Orca and Claude Code's conversation text, approved by the operator with the approve guard folded in (Q075 to Q078, Q082). Child 010 gives the code one Rust style sheet, a component library with a gallery and a module layout with one import direction, in two cuts (Q083 to Q085).

> **Phase-parent note:** This `spec.md` and `goal.md` are the only authored documents at the parent level. The plan, tasks, acceptance criteria and continuity of each work stream live in the twelve child folders listed in the Phase Documentation Map below.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- The 28 `TX-` rows the 016.006 review passed, built in children 001 to 007, each row in exactly one child's Rows table and none from the research's Rejected table (AUTO-DECISION 2)
- The key-map delta for the 16 key-changing rows first, in child 001, stopped at the operator's approval before any child with a key-changing row builds (AUTO-DECISION 3)
- The three lifted Codex modules, each an adapted port pinned to Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, with its Apache-2.0 header, its NOTICE lines and a `THIRD_PARTY_NOTICES.md` entry naming its source path and that commit, and no new dependency (AUTO-DECISION 6, PD-2, PD-14)
- The two in-crate renderers, the markdown subset renderer and the code tokenizer, with no new dependency in `Cargo.toml` (PD-3)
- A pty or snapshot test in `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/` for every behaviour a row changes, named `tx_NN_`, or `ph_NN_` for a phone row, with the crate gate green through `suite-lock.sh` (AUTO-DECISION 7, PD-12)
- One crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.010 cut 1, 020.009, 020.002 to 020.007, 020.010 cut 2, 020.011 and 020.012 (PD-1, Q084, Q085, Q108, Q134)
- The manual testing playbook at 58 scenarios, where a row that changes visible behaviour updates an existing scenario or records the gap under Known Limitations in its child's `implementation-summary.md` and in the closing `### Playbook gaps` note of this file (AUTO-DECISION 7, PD-13)
- Screen captures of every screen and UI state of the terminal app in child 008, a before set now and an after set once 007 has merged, through tmux emulation and a real Terminal window, with a harness that writes no file under `.skilled/` other than the skill folder's capture set (Q070 to Q074)
- The visual redesign of child 009 in the four areas the operator named, toward Orca and Claude Code's conversation text, with the approve guard folded into VR-10 (Q075 to Q078, Q082)
- The style sheet, component library, gallery and module layout of child 010, built in two cuts with the Rust sheet (Q083 to Q085)

### Out of Scope
- Any row the research's Rejected table lists (AUTO-DECISION 2)
- Any key change before the operator approves the delta, and any key the delta does not list for a child's rows (AUTO-DECISION 3)
- Any new dependency in `.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` (PD-3)
- Any product change in child 001, which writes only its own design and evidence files
- Any change that lets a bot start, queue, schedule or answer another bot, and any reopening of the build goal's D1 to D6 (D7)
- Any Anthropic branding, logo or wording (D7)
- A new manual testing scenario, because the playbook count never changes (AUTO-DECISION 7)
- Any item the build goal's D6 keeps out, since no row reopens D1 to D6 (D7)

### Plan decisions

The coordinator's plan decisions, revisable like the AUTO-DECISIONs (Q058). Every child cites them by number.

| PD | Decision |
|---|---|
| PD-1 | Serial crate. `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so the children write the crate one unit at a time: 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.010 cut 1, then 020.009, then 020.002 to 020.007 in number order, then 020.010 cut 2, then 020.011, then 020.012 (Q084, Q085, Q108, Q109, Q134). The same order holds for `$CR/README.md`, `$TS`, `$UG`, `$TP` and `$B`. Inside a child the rows run one after another in one crate worker slot, and the doc files run in parallel slots after the code. |
| PD-2 | Lift targets. TX-01 `codex-rs/tui/src/notifications/osc.rs` lands as `$CR/src/notify_osc.rs`, TX-10 `codex-rs/tui/src/bottom_pane/paste_burst.rs` as `$CR/src/paste_burst.rs` and TX-15 `codex-rs/tui/src/external_editor.rs` as `$CR/src/external_editor.rs`, each as an adapted port under PD-14 with the Apache-2.0 header, the Codex NOTICE lines "OpenAI Codex" and "Copyright 2025 OpenAI", the Ratatui attribution lines and a line saying the file was changed, registered in `$CR/src/lib.rs`, named in `$TP` and in the licence section of `$CR/README.md`. |
| PD-3 | In-crate renderers. TX-04's markdown subset renderer is `$CR/src/components/markdown.rs` and TX-19's tokenizer is `$CR/src/components/highlight.rs`, both registered in `$CR/src/components/mod.rs`, the component folder 020.010 cut 1 made in place of `src/view/`. No new dependency in `Cargo.toml`. |
| PD-4 | Flag names. `--theme <system\|dark\|light\|mono>`, default `system`, and `--mouse`, off by default. The `ui` verb in `$B` passes both through to `bots-ui`. |
| PD-5 | Theme values. `system` is today's SYSTEM palette. `dark` is SYSTEM with `dim` and `stopped` set to `Color::Gray`. `light` is SYSTEM with `dim` and `stopped` set to `Color::Black`, `accent`, `working` and `scheduled` set to `Color::Blue`, and `stale` and `needs_you` set to `Color::Magenta`. `mono` is today's MONO. Every theme keeps each glyph and label. Once 020.009 has merged its palette is the `system` theme and `light` varies its roles (Q082): `needs_you` stays on the attention role, no quiet state takes blue and the band of the operator's turn takes its light pair, text `#1e1e1e` and mark `#636363` on `#dedede` (234, 241 and 253), per `009-visual-redesign/design/visual-spec.md` section 3. |
| PD-6 | Detail and back keys. TX-03's detail view is a new context `detail`, where `d` or `Esc` closes it. TX-24's `Esc` in `main` and `inbox` returns to the tab and row a drill left, and with no drill pending it still does nothing. So `Esc` keeps one meaning per context. On Chat, which has no side column once 020.009 has merged, `d` opens the chat fields as a docked panel at every width. |
| PD-7 | Spinner. Unicode frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`, ASCII frames `\| / - \` under `--ascii`. The tick is 250 ms while any send or run is working and returns to the idle tick when nothing works (PD-21). |
| PD-8 | Paste chip. A paste over ten lines draws as the chip `[pasted N lines]` in the composer and sends in full. With the caret just after a chip, `Backspace` removes the whole chip. |
| PD-9 | File list. Inside a git repository the list comes from `git ls-files --cached --others --exclude-standard` run in the directory `bots ui` was started in, under the run rule of PD-19. Every path with a component starting with `.` is left out, the list is sorted and holds at most 200 entries. Outside a git repository the screen walks that directory, leaves out dot entries and runs no `git`. The screen reads no file content. |
| PD-10 | Startup row. TX-21 changes no crate file. Its edits live in 019.001's harness, `cases.json` and `measure.mjs` (PD-16), and T000 of 002 reads the harness as 019.001 built it and writes the exact edit into the TX-21 task before that task runs. |
| PD-11 | Frames. A frame fixture changes only when a row requires it, and then its packet copy changes in the same commit, because `.github/workflows/bots-runtime.yml` diffs each crate mockup file against its packet copy. |
| PD-12 | Test names. Each row's crate test is named `tx_NN_<what it checks>`, so `ct tx_NN_` finds it. A phone row's crate test is named `ph_NN_<what it checks>`, so `ct ph_NN_` finds it. TX-21 has no crate test. |
| PD-13 | Playbook gaps. A playbook gap goes under `Known Limitations` in the child's `implementation-summary.md`, owned by the operator, because 018.016 has merged before 020 starts. When 007 closes, the coordinator copies every child's gap into one closing note, a `### Playbook gaps` list in 020's parent `spec.md`, for the operator. |
| PD-14 | Adapted ports. Each Codex lift is an adapted port pinned to Codex commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, read from `https://github.com/openai/codex/blob/7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc/<path>`. It uses only `std`, `crossterm`, `ratatui` and `libc`, and each import outside those is replaced in-crate and named in the file's change line. Upstream tests that use `pretty_assertions` use `assert_eq!`. `Cargo.toml` dependencies stay unchanged: `git diff <Base> -- $CR/Cargo.toml` prints nothing. Each `$TP` entry names the pinned commit and points at the Apache-2.0 text already in the 008-vault section. T000 of 002, 003 and 007 writes `Codex: 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` under `### Gates`. |
| PD-15 | Whole-unit wait on 019.003. Each crate child, 002 to 007, opens only after 019.003 has closed as a whole unit: merged, with no `Unmet` row in its `acceptance-criteria.md`. Two escape clauses: the operator approves no 019 row (019.002's `research/research.md` reads `Approved rows: none`), or 019.003's approved rows name no crate file (its Phase 2 tasks, T101 upward, name no `bots-tui` path). In either case the child waits only for 019.002's approval record, its `Approved rows:` line. 001 writes no crate file and does not wait for 019.003. |
| PD-16 | TX-21 compare. TX-21's files are `cases.json` and `measure.mjs` in `$P/019-performance-audit/001-measure-and-audit/scratch/harness/`. `cases.json` records the `ui-idle` ready metric, and a `measure.mjs --report` step prints a run's ready median beside 019.001's baseline ready median from `scratch/baseline.md`. The compare is a harness report step, not a crate test. Writers in order: 019.001, then 019.003, then 002. The TX-21 task waits for 019.003 closed in every case, escape clauses included, because 019.003 measures with that harness. |
| PD-17 | Partly approved delta. The operator approves the delta row by row. A row the operator strikes is removed from the delta and listed on the approval record's `Struck rows:` line, which stays empty until the operator answers. It does not build: its child skips it, closes its REQ and AC rows `Waived` against the same Q row, records the skip in its `implementation-summary.md`, and the goals that name the row are amended to drop it. |
| PD-18 | Mono first. `NO_COLOR`, `TERM=dumb` or a stdout that is not a terminal each force Mono first, whatever `--theme` says, and the theme list then shows Mono only. Only then does `--theme` pick the theme. Check: `ct tx_17_no_color_beats_theme` prints at least `1`, a test in which `NO_COLOR=1` with `--theme light` draws no cell with a colour. |
| PD-19 | File list run rule. The screen looks for a `.git` entry in the start directory or a parent. In a repository `git ls-files` runs once each time the at-sign list opens, never per key, with stdin closed and a two-second limit, polled with `std::process::Child::try_wait` and killed at the limit. On the limit or a non-zero exit the list is empty, shows `no files` and the screen stays up. The `tx_28_` test runs in a temporary directory it makes itself. Outside a repository the walk stops at 200 entries or four levels deep, whichever comes first. |
| PD-20 | Sixth menu entry. TX-25 adds `print` as a sixth menu entry, so 006 updates 004's `tx_14_` test in `$CR/tests/render_keys.rs`, which asserts the five verbs, in the same brief as TX-25, and 006's files name that test. |
| PD-21 | Idle tick. TX-07 keeps the idle tick 019.003 leaves and changes only the tick while a send or run is working. One `ui-idle` run of three after TX-07 shows median CPU and idle wake-ups no higher than a run of three on the `Base:` head before TX-07 plus the noise margin of 019.003's verdict rule, the larger max-minus-min spread of the two sets. `measure.mjs` takes the suite lock around each run itself. |
| PD-22 | Fable only. Every 020 review check accepts only `\| fable \| medium \| pass \|`. No Opus row counts. |
| PD-23 | Golden refresh. Every TX and VR row whose change draws a different cell rewrites `tests/golden/` with `BOTS_GOLDEN_WRITE=1` in its own commit, and runs `design/write-frames.sh` when it changes a glyph or a column width. Both exist once 020.010 cut 1 has merged. Section 19 of `010-ui-architecture/design/ui-architecture.md` lists the 24 checks of 002 to 009 that read a path cut 1 moves. This amendment re-pointed all 24 in the sibling docs to the path that table names, by the coordinator's ruling on cut 1's review, and a check that reads `state.rs`, `keys.rs` or `cli.rs` stays as written until cut 2. |

### Files to Change
Every write lands under the twelve children's own folders, except the product files the rows change. Each child's `spec.md` section 3 lists its own files. One row per file group, with the children that own it.

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `001-key-map-delta/design/key-map.md` and `001-key-map-delta/evidence/review.md` | Create | 001 | The delta for the 16 key-changing rows, ending `\| **Approved** \| Unmet \|` until the operator approves it |
| `.skilled/crates/bots-tui/src/notify_osc.rs`, `paste_burst.rs` and `external_editor.rs` | Create | 002, 003, 007 | The three lifted Codex modules, each with its Apache-2.0 header and NOTICE lines (PD-2) |
| `.skilled/crates/bots-tui/src/components/markdown.rs` and `components/highlight.rs` | Create | 005 | The in-crate markdown renderer and code tokenizer (PD-3) |
| `.skilled/crates/bots-tui/src/keys.rs`, `state.rs`, `app.rs`, `lib.rs`, `terminal.rs`, `event.rs`, `data.rs` and the folders `text/`, `style/`, `layout/`, `components/` and `screens/` | Modify | 010 cut 1, 009, 002 to 007, 010 cut 2 | The screen changes, one crate unit at a time in the order of PD-1. The five folders hold what `theme.rs` and `view/` held before 010 cut 1, by 010's move map |
| `.skilled/crates/bots-tui/tests/end_to_end.rs`, `panes.rs`, `chat.rs`, `answer_flow.rs`, `pty_smoke.rs` and `render_keys.rs` | Modify | 010 cut 1, 009, 002 to 007, 010 cut 2 | One pty or snapshot test per row, named `tx_NN_`, `vr_NN_` or `ph_NN_` (PD-12) |
| `.skilled/crates/bots-tui/README.md` | Modify | 002 to 007 | The key table, the glyph table, the licence section and the `NO_COLOR` line |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | 002 to 007 | The key and screen reference, one owner at a time |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | 003 to 007 | The guide lines for the keys and screens each child adds |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modify | 009, 002, 003, 007 | One entry per lifted file, naming its source path (AUTO-DECISION 6), and the Orca section that 009's VR-01 writes |
| `.skilled/bin/bots.cjs` | Modify | 004, 005 | The `ui` verb passes `--mouse` and `--theme` through (PD-4) |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` and `measure.mjs` | Modify | 002 | TX-21's ready metric and the report step that prints it beside 019.001's baseline (PD-10, PD-16) |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` with their packet copies | Modify | 002 to 007, only when a frame changes | A frame fixture changes only when a row requires it, and its packet copy changes in the same commit (PD-11) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | 002 to 007, only when a row changes how parts connect | The architecture map, kept current |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modify | 002 to 007, only by updating an existing scenario | The count stays 58 (AUTO-DECISION 7) |
| `.skilled/crates/bots-tui/src/model.rs`, `main.rs`, `components/header.rs`, `components/banner.rs` and `components/sidebar.rs` (new), beside the crate files above, at the paths of 010's re-anchor table | Modify, Create | 009 | The visual redesign, VR-01 to VR-17 of `009-visual-redesign/spec.md` (Q075 to Q078, Q082) |
| `.skilled/crates/bots-tui/src/` and `tests/` as the tree of `010-ui-architecture/design/ui-architecture.md` section 3: `text/`, `style/`, `layout/`, `components/`, `screens/`, `tests/golden.rs` and `tests/golden/` in cut 1, the split of `state.rs`, `keys.rs` and `cli.rs` in cut 2, with `design/write-frames.sh` | Modify, Create | 010 cut 1, 010 cut 2 | The style sheet, the component library, the gallery and the module layout (Q083 to Q085) |
| `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/` and `assets/screenshots/components/` | Create, Modify | 009, 008, 010 | The current app's captures, replaced by 009's after set and then by 008's, and the component gallery's PNG files. Each set holds `desktop/` and `mobile/`: a capture goes in `mobile/` when its grid is a phone grid, otherwise in `desktop/` (Q090) |
| `.skilled/crates/bots-tui/` to `.skilled/skills/system-skilled-bots/runtime/bots-tui/`, with every live path to it | Move, Modify | 012 | The crate moves under the skill's `runtime/` in one rename commit, then CI, `bots.cjs`, `.gitignore`, the skill docs, the crate docs and tests and the skill packager's crate ignore follow (Q109, Q134) |
| `008-screen-captures/scratch/capture/`, `008-screen-captures/inventory.md` and `008-screen-captures/captures/` | Create | 008 | The capture harness, the inventory of every screen and UI state and the before and after shots with their index and contact sheet (Q070 to Q074) |
| Each child's own `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md`, `implementation-summary.md` and `evidence/review.md` | Create | 001 to 008 | The child's plan, tasks, criteria, goal, close and review rows |

Rows before 020.012 name the crate at `.skilled/crates/bots-tui/`, where it lived when they were built. Since 020.012 it lives at `.skilled/skills/system-skilled-bots/runtime/bots-tui/`.
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | `001-key-map-delta/` | The key-map delta for the 16 key-changing rows TX-02, TX-03, TX-05, TX-06, TX-11, TX-12, TX-13, TX-15, TX-16, TX-17, TX-18, TX-19, TX-24, TX-26, TX-27 and TX-28, stopped at the operator's approval. It builds no row | Complete |
| 2 | `002-status-signals/` | TX-01, TX-07, TX-08, TX-21 and TX-23: the desktop notification, the spinner, the finish and fail toast, the startup baseline and colour off when stdout is not a terminal | Complete |
| 3 | `003-composer-editing/` | TX-02, TX-10, TX-11, TX-13 and TX-27: readline keys, the paste burst, modified Enter, the draft stash and the paste chip | Complete |
| 4 | `004-navigation-and-help/` | TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26: detail at any width, described help, the palette over actions, match highlight, back after a drill and the mouse flag | Complete (rounds 2A and 2B built, Q122, Q123, Q128, Q129) |
| 5 | `005-rendering-and-theme/` | TX-04, TX-17 and TX-19: markdown replies, themes and code highlight | Complete |
| 6 | `006-history-and-search/` | TX-05, TX-12, TX-16, TX-18, TX-22 and TX-25: reverse history search, transcript jumps, transcript search, the transcript viewer, the sticky header and print to scrollback | Complete |
| 7 | `007-composer-extras/` | TX-06, TX-15 and TX-28: queue a line during a send, the external editor and the at-sign file list | Complete |
| 8 | `008-screen-captures/` | Screen captures of every screen and UI state of the terminal app as PNG, a before set now and an after set once 007 has merged, through tmux emulation and a real Terminal window. It builds no row and writes no product file (Q070 to Q074) | Complete |
| 9 | `009-visual-redesign/` | The visual redesign of the four areas the operator named, toward Orca's bots surfaces and Claude Code's conversation text, for the desktop and the Orca mobile app's terminal. The operator approved its mockups with the approve guard folded into VR-10 (Q075 to Q078, Q082). Its build is the crate unit after 020.010 cut 1 | Complete |
| 10 | `010-ui-architecture/` | One readable Rust style sheet, a library of named components with a gallery and a module layout with one import direction. Cut 1 builds before 020.009 and cut 2, the split of `state.rs`, `keys.rs` and `cli.rs`, after 020.007 (Q083 to Q085). It changes no drawn cell and no key | Complete |
| 11 | `011-desktop-grade-look/` | Research, design and build of a look that reads like a dedicated desktop app, like the context repos' apps and Warp, while it stays a terminal app: one `/deep:research` run of 12 DeepSeek flash max iterations through `cli-pi`, a Fable 5.2 medium synthesis peer-reviewed by Opus medium, a design the operator approves and a build. The research and design write only its own folder, and its build is the crate unit after 020.010 cut 2 (Q108) | Complete |
| 12 | `012-crate-move/` | The move of the `bots-tui` crate from `.skilled/crates/bots-tui/` to `.skilled/skills/system-skilled-bots/runtime/bots-tui/` as one rename commit, then every live path, the skill tools' ignores for the crate's `target/` and the open units' commands. It changes no drawn cell and no key, and it is the crate unit after 020.011 (Q109, Q134) | Complete |

### Phase Transition Rules

- Each phase MUST pass `.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $N --recursive` on parent to validate all phases as integrated unit
- 001 opens on D2 alone: 016 with its child 006 merged and every 018 code unit merged (018.013, 018.014, 018.019, 018.016 and their follow-ups). It writes no product file, so no crate order holds it
- 002 opens on D2, on the 019.003 wait of PD-15, on 020.009 merged (Q084) and on 019.001 merged for the TX-07 idle check and the TX-21 task. The TX-21 task also waits for 019.003 closed in every case (PD-16). It does not wait for 001, because none of its rows changes a key
- 003 to 007 open on D2, on 001's `design/key-map.md` reading `| **Approved** | Met |`, on the 019.003 wait of PD-15 and on the previous crate child merged. A row the operator struck from the delta does not build (PD-17)
- 008's before set opens now with no wait (Q071) and its after set waits for 007 merged. It writes no crate file, so no crate order holds it and it holds no shared file
- 010 cut 1 opens on 019.003 merged under the wait of PD-15 and on 010's `design/ui-architecture.md` reading `| **Approved** | Met |` (Q083, Q084)
- 009's build opens on 010 cut 1 merged and on its own `design/visual-spec.md` reading `| **Approved** | Met |` (Q082, Q084)
- 010 cut 2 opens on 007 merged (Q085)
- 012 opens on 011 closed and merged, after its review fixes (Q134)
- The crate order is one unit at a time: 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.010 cut 1, 020.009, 020.002, 020.003, 020.004, 020.005, 020.006, 020.007, 020.010 cut 2, 020.011 and 020.012 (PD-1, Q084, Q085, Q108, Q134). Inside a child the rows run one after another in one crate worker slot, and the doc files run in parallel slots after the code
- The 019.003 wait (PD-15): each crate child waits for 019.003 closed as a whole unit, merged with no `Unmet` row in its `acceptance-criteria.md`. Two escape clauses: 019.002's `research/research.md` reads `Approved rows: none`, or 019.003's Phase 2 tasks name no `bots-tui` path. In either case the child waits only for 019.002's `Approved rows:` line
- Every full `cargo test` runs through `suite-lock.sh`, and the crate gate (`cargo test --locked`, `cargo fmt --check`, `cargo clippy -D warnings`) stays green

### Shared files

A file two or more children write, or that 019.003 and a 020 child could both write, has one owner at a time. Every crate child waits for 019.003 as a whole unit or for an escape clause of PD-15, so no 020 child writes a crate file while 019.003 is open.

| File | Writers in order | Note |
|------|------------------|------|
| `.skilled/crates/bots-tui/src/keys.rs`, `state.rs`, `app.rs`, `lib.rs`, `terminal.rs`, `event.rs`, `data.rs` and the folders `text/`, `style/`, `layout/`, `components/` and `screens/` | 019.003, then 010 cut 1, 009, 002, 003, 004, 005, 006, 007 and 010 cut 2 | One owner at a time. 019.003 releases every file at once when it closes, or holds none under an escape clause of PD-15. The same order holds for `model.rs`, `main.rs`, `components/header.rs`, `components/banner.rs` and the new `components/sidebar.rs` that 009 writes. The five folders are the ones cut 1 made in place of `theme.rs` and `view/` |
| `.skilled/crates/bots-tui/tests/end_to_end.rs`, `panes.rs`, `chat.rs`, `answer_flow.rs`, `pty_smoke.rs` and `render_keys.rs` | 019.003, then 010 cut 1, 009, 002, 003, 004, 005, 006, 007 and 010 cut 2 | The same rule. One test per row, named `tx_NN_`, `vr_NN_` or `ph_NN_` (PD-12). Cut 1 adds `tests/golden.rs` and `tests/golden/`, which every drawing row refreshes (PD-23) |
| `.skilled/crates/bots-tui/README.md` | 019.003, then 010 cut 1, 009, 002, 003, 004, 005, 006, 007 and 010 cut 2 | The same rule. The key table, the glyph table, the licence section and the `NO_COLOR` line |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` | 019.003, then the child whose row changes a frame | The same rule. A frame fixture changes only when a row requires it, and its packet copy changes in the same commit (PD-11) |
| `.skilled/bin/bots.cjs` | 019.003, then 004, then 005 | The same rule. The `ui` verb passes `--mouse` and `--theme` through (PD-4) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | 019.003, then the child whose row changes how parts connect | The same rule |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | 010 cut 1, 009, 002, 003, 004, 005, 006, 007 and 010 cut 2 | One owner at a time, in the order of PD-1 |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | 003, 004, 005, 006 and 007 | One owner at a time, in number order (PD-1) |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | 009, then 002, 003 and 007 | One owner at a time. One entry per lifted file, naming its source path (AUTO-DECISION 6). 009's VR-01 writes the Orca section first |
| `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/` | 009, then 008 | 009's VR-19 replaces `desktop/` with its after set and fills `mobile/` with its phone after set, and 008 replaces `desktop/` with its own after set in the change that closes it (operator amendments, Q090) |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` and `measure.mjs` | 019.001, then 019.003, then 002 | TX-21's edits (PD-10, PD-16). The TX-21 task waits for 019.003 closed in every case, because 019.003 measures with this harness, and 002's T000 writes the exact edit into the TX-21 task before that task runs |

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-key-map-delta | 003-composer-editing to 007-composer-extras | The approval record's last line reads `\| **Approved** \| Met \|` and every acceptance row is Met | `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `1` |
| 010-ui-architecture, cut 1 | 009-visual-redesign | 010's approval line reads Met (Q083) and cut 1 has merged into `system-skilled-bots` (crate order, Q084) | `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md` prints `1` |
| 009-visual-redesign | 002-status-signals | The approval line reads Met (Q082), no Unmet row and merged into `system-skilled-bots` (crate order, Q084) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md` prints nothing |
| 002-status-signals | 003-composer-editing | No Unmet row and merged into `system-skilled-bots` (crate order) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/acceptance-criteria.md` prints nothing |
| 003-composer-editing | 004-navigation-and-help | No Unmet row and merged into `system-skilled-bots` (crate order) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing/acceptance-criteria.md` prints nothing |
| 004-navigation-and-help | 005-rendering-and-theme | No Unmet row and merged into `system-skilled-bots` (crate order) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/acceptance-criteria.md` prints nothing |
| 005-rendering-and-theme | 006-history-and-search | No Unmet row and merged into `system-skilled-bots` (crate order) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/acceptance-criteria.md` prints nothing |
| 006-history-and-search | 007-composer-extras | No Unmet row and merged into `system-skilled-bots` (crate order) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/acceptance-criteria.md` prints nothing |
| 007-composer-extras | 008-screen-captures | 007 has no Unmet row and has merged into `system-skilled-bots`, so the after set can run. The before set does not wait | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/acceptance-criteria.md` prints nothing |
| 007-composer-extras | 010-ui-architecture, cut 2 | No Unmet row and merged into `system-skilled-bots` (crate order, Q085) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/acceptance-criteria.md` prints nothing |
| 011-desktop-grade-look | 012-crate-move | No Unmet row and merged into `system-skilled-bots` (crate order, Q134) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/acceptance-criteria.md` prints nothing |

### Playbook gaps

Empty until 007 closes. The coordinator then copies here every playbook gap children 001 to 007 recorded under Known Limitations, for the operator (PD-13).
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- None block the plan.
- The seven AUTO-DECISIONs the coordinator took while the operator was asleep are the coordinator's, not the operator's, and are revisable (Q058).
- The twenty-three plan decisions of the Plan decisions table are the coordinator's too, and revisable (Q058). PD-14 to PD-22 settle the twelve findings of the round 1 plan review, and PD-23 is 020.010's golden line (its design section 14.3).
- The key-map delta's approval is the operator's step, and no worker can take it (AUTO-DECISION 3).
- The operator answered the five screen-capture questions, Q070 to Q074, so child 008 holds no open choice.
- The operator approved 009's design with the approve guard folded in (Q082) and 010's design with the Rust sheet (Q083), and set the crate order (Q084, Q085), so neither child holds an open choice.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: the twelve `[0-9][0-9][0-9]-*/` folders beside this file
- **Parent Spec**: `../spec.md`
- **Parent Goal**: `../goal.md`, whose row for this phase binds this folder's `goal.md`
- **Decisions**: Q057, Q058, Q070 to Q078 and Q082 to Q085 in `../decision-record.md`
- **Research**: `../016-improvement-research/006-terminal-ux-research/research/research.md` and its `review.md`
- **Key map**: `../016-improvement-research/004-claude-code-ui-parity/design/key-map.md`
