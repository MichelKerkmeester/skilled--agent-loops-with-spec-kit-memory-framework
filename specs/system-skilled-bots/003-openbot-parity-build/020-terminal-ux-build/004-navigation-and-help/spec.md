---
title: "Feature Specification: Phase 4: navigation-and-help"
description: "Plans the six navigation and help rows of the terminal UX build, TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26, each with a test named after it, so a list row opens its detail at any width, help describes each key, the palette runs the actions of its context, matching letters draw bold, `Esc` returns from a drill and `--mouse` turns on the wheel and the click."
trigger_phrases:
  - "navigation and help"
  - "phase 4 navigation and help"
  - "terminal detail and help keys"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: navigation-and-help

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-02 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 4 of 10 |
| **Predecessor** | `003-composer-editing` |
| **Successor** | `005-rendering-and-theme` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, the crate gate passes through `suite-lock.sh`, the playbook still validates with 58 scenarios and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the 020 terminal UX build, a phase parent with ten children, seven of them themed.

**Scope Boundary**: The six navigation and help rows of the 016.006 research, TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26, so a list row opens its detail at any width, help describes each key, the palette runs the actions of its context, the matching letters of a menu entry draw bold, `Esc` returns from a drill and `--mouse` turns on the wheel and the click. Three of the six change keys, so this child waits for `001-key-map-delta` to be approved.

**Dependencies**:
- D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight.
- `001-key-map-delta/design/key-map.md` reading `| **Approved** | Met |` on its last line, because TX-03, TX-24 and TX-26 change keys (D2).
- 019.003 closed as a whole unit: merged, with no `Unmet` row in its `acceptance-criteria.md`. Two escape clauses: the operator approves no 019 row (019.002's `research/research.md` reads `Approved rows: none`), or 019.003's approved rows name no crate file (its Phase 2 tasks, T101 upward, name no `bots-tui` path). In either case this child waits only for 019.002's approval record, its `Approved rows:` line (PD-15).
- `003-composer-editing` merged, because the crate order runs 020.002 to 020.007 in number order (PD-1).

**Deliverables**:
- The crate source files the six rows land in: `keys.rs`, `state.rs`, `view/panes.rs`, `view/mod.rs`, `view/tabs.rs`, `terminal.rs`, `event.rs` and `lib.rs`.
- `.skilled/bin/bots.cjs`, whose `ui` verb passes `--mouse` through to `bots-ui` (PD-4).
- `.skilled/crates/bots-tui/tests/render_keys.rs` and `tests/pty_smoke.rs`, the two crate tests that hold the `tx_03_`, `tx_09_`, `tx_14_`, `tx_20_`, `tx_24_` and `tx_26_` rows.
- `.skilled/crates/bots-tui/README.md`, whose key table gains the detail key and the back key and whose flags table gains `--mouse`.
- `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` and `USER-GUIDE.md`, the two guides that list the keys and the screens.
- `evidence/review.md`, the review rows.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The 016.006 research ranked 28 rows that bring the terminal app closer to Claude Code, its review ended `Final verdict: PASS`, and none is built. This child's six rows are navigation and help. The detail of a list row draws only from 120 columns, so a narrower terminal has no way to open it. The help panel lists a key and its label only. The command menu lists every entry it knows rather than the actions of the context it was opened from. The letters of a menu entry that match the filter draw like the rest of the label. `Esc` in `main` and `inbox` does nothing, so a drill has no way back. The screen never captures the mouse, so the wheel and a click do nothing.

### Purpose
Build the six navigation and help rows so a list row opens its detail at any width, help describes each key, the palette runs the actions of its context, the matching letters draw bold, `Esc` returns from a drill and `--mouse` turns on the wheel and the click.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `31e19203852`, from the repository root, with `P=specs/system-skilled-bots/003-openbot-parity-build`, `N=$P/020-terminal-ux-build`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs`, `TS=.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md`, `UG=.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `F=$N/004-navigation-and-help` and `L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `ct <prefix>` is the crate test helper `tasks.md` defines.

```text
$ rg -c 'fn tx_(03|09|14|20|24|26)_' $CR/tests
(exit 1)
$ rg -n 'const WIDE' $CR/src/style/metrics.rs
21:pub const WIDE: u16 = 120;
```

Re-pointed after 020.010 cut 1, which moved `src/theme.rs` and `src/view/` into `src/style/`, `src/layout/`, `src/components/` and `src/screens/`: the check that read a moved path reads its new home and was re-run at `c705341a768`.

No `tx_` test exists at `31e19203852`, so every row's check fails today, and the detail of a list row draws only from 120 columns, the width `WIDE` holds, so a narrower terminal cannot open it.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- TX-03: Open the selected list row's detail over the body at any width with `d`, close it with `d` or `Esc`, and leave `d` doing nothing from 100 columns because the detail is already drawn (PD-6; 100 as built, ADR-002, Q118). On the Chat tab `d` opens the chat fields as a panel docked under the transcript at every width, added under Q118 as REQ-012.
- TX-09: Give every help row a longer description beside its key, still grouped by context and scrolled with the same keys, held in a new `description` field on each key row in `$CR/src/keys.rs`.
- TX-14: List the rows of the context the command menu was opened from, `main`, `inbox` or `list`, ranked by the existing two-tier match, with `Enter` running the chosen action exactly as its key does.
- TX-20: Draw the letters of each menu entry that match the filter in bold, and keep the bold under ASCII and Mono.
- TX-24: Return `Esc` in `main` and `inbox` to the tab and row a drill left, with the tab bar showing the origin as a short crumb until then, and leave `Esc` doing nothing when no drill is pending (PD-6).
- TX-26: Turn on mouse capture with `--mouse` so the wheel scrolls lists, the transcript and panels one step and a click selects a tab or a row, and leave capture off without the flag (PD-4).

### Rows

| Row | Opportunity | Value | Cost | Key map |
|-----|-------------|-------|------|---------|
| TX-03 | Detail at any width | High | S | changes: d in list, new context detail with d and Esc |
| TX-09 | Described help | Medium | S | unchanged |
| TX-14 | Palette over actions | Medium | M | unchanged |
| TX-20 | Match highlight | Low | S | unchanged |
| TX-24 | Back after a drill | Low | S | changes: Esc in main and inbox after a drill |
| TX-26 | Mouse | Low | M | changes: wheel and click under --mouse |

### Decisions

| D | Decision |
|---|---|
| D1 | It builds only its six rows, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context above. |
| D2 | Keys: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. A row whose keys the operator strikes from the delta does not build: the child skips it, closes its REQ and AC rows `Waived` against the approval Q row, records the skip in `implementation-summary.md`, and its goal is amended to drop the row (PD-17). |
| D3 | Crate order: one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1). |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |
| D8 | `Esc` per PD-6: TX-03's detail view is a new context `detail`, where `d` or `Esc` closes it, and TX-24's `Esc` in `main` and `inbox` returns to the tab and row a drill left, with no drill pending `Esc` there still does nothing. So `Esc` keeps one meaning per context. |
| D9 | `--mouse` per PD-4: the flag is off by default, turns on capture so the wheel scrolls lists, the transcript and panels one step and a click selects a tab or a row, and the `ui` verb in `$B` passes it through to `bots-ui`. |
| D10 | The palette never lists a prompt row, so approve and deny never appear in it, and a verb still waits on the confirm line. |

### Out of Scope
- Any row the other six 020 children own - each of the 28 rows lands in exactly one child.
- Any key the approved delta does not list for these rows - D2 binds only those keys.
- Any new dependency in `Cargo.toml` - D6 bars it.
- Any change that lets a bot start, queue, schedule or answer another bot - D7 bars it.
- A frame fixture change that no row requires - a frame fixture changes only when a row requires it, and then its packet copy changes in the same commit (PD-11).
- Any prompt row in the palette - D10 keeps approve and deny out of it.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The `d` key of TX-03, the `description` field of TX-09, the context rows of TX-14 and the `Esc` of TX-24 |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The `detail` context, the drill origin, the palette selection and the mouse state the six rows read |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The detail over the body at any width (TX-03) |
| `.skilled/crates/bots-tui/src/view/mod.rs` | Modify | The described help rows of TX-09, the palette of TX-14 and the bold match of TX-20 |
| `.skilled/crates/bots-tui/src/view/tabs.rs` | Modify | The short crumb of the drill origin (TX-24) |
| `.skilled/crates/bots-tui/src/terminal.rs` | Modify | Enables and disables mouse capture under `--mouse` (TX-26) |
| `.skilled/crates/bots-tui/src/event.rs` | Modify | Routes the wheel and click events of TX-26 |
| `.skilled/crates/bots-tui/src/lib.rs` | Modify | The `--mouse` flag (TX-26, PD-4) |
| `.skilled/bin/bots.cjs` | Modify | The `ui` verb passes `--mouse` through to `bots-ui` (PD-4) |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | Modify | The `tx_03_`, `tx_09_`, `tx_14_`, `tx_20_` and `tx_24_` tests |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_26_` test of the wheel and the capture guard |
| `.skilled/crates/bots-tui/README.md` | Modify | The key table gains the detail key and the back key, and the flags table gains `--mouse` |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The key table and the screen notes gain the detail context, the described help, the palette, the back key and the mouse flag |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The key table and the steps gain the palette and the mouse flag |
| `evidence/review.md` | Create | The review rows |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` with their packet copies | Modify | Only when a row changes a frame, both copies in one commit (PD-11) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when a row changes how parts connect |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modify | Only by updating an existing scenario, so the count stays 58 |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | TX-03 | Detail at any width (PD-6): `d` in a list opens the selected row's detail over the body at any width, `d` or `Esc` closes it, and from 100 columns `d` does nothing because the detail is already drawn (100 as built, ADR-002, Q118). | `ct tx_03_` prints at least `1`, with the row's check: at 80 by 24 on Activity with a row selected, `d` draws the six detail fields and `Esc` returns to the list with the same row selected. It fails today, because no `tx_03_` test exists |
| REQ-002 | TX-09 | Described help: one help row per key, the key then a longer description, still grouped by context and scrolled with the same keys, with the text in a new `description` field on each key row in `$CR/src/keys.rs`. | `ct tx_09_` prints at least `1`, with the row's check: the help panel opened on the Chat tab draws the `Ctrl+J` row with words saying it adds a new line to the draft. It fails today, because no `tx_09_` test exists |
| REQ-003 | TX-14 | Palette over actions: the command menu lists the rows of the context it was opened from, `main`, `inbox` or `list`, ranked by the existing two-tier match, and `Enter` runs the chosen action exactly as its key does. It never lists a prompt row, so approve and deny never appear, and a verb still waits on the confirm line (D10). 006 adds a sixth entry, `print`, later and updates this child's `tx_14_` test then (PD-20). | `ct tx_14_` prints at least `1`, with the row's check: `Ctrl+P` on the Inbox tab lists `Enter open` and `r refresh` beside the five verbs and no approve or deny entry, and `Enter` on `Enter open` opens the selected item's prompt. It fails today, because no `tx_14_` test exists |
| REQ-004 | TX-20 | Match highlight: the letters of each menu entry that match the filter draw bold, and ASCII and Mono keep the bold. | `ct tx_20_` prints at least `1`, with the row's check: the filter `pa` draws the `p` and `a` of `pause` in bold. It fails today, because no `tx_20_` test exists |
| REQ-005 | TX-24 | Back after a drill (PD-6): after a drill, `Esc` in `main` or `inbox` returns to the tab and row the drill left, and the tab bar shows the origin as a short crumb until then. | `ct tx_24_` prints at least `1`, with the row's check: `Enter` on a Routines row opens Activity, and `Esc` returns to Routines with the same row selected. It fails today, because no `tx_24_` test exists |
| REQ-006 | TX-26 | Mouse (PD-4): `--mouse` turns on capture so the wheel scrolls lists, the transcript and panels one step and a click selects a tab or a row, and without the flag the guard never enables capture and native selection stays. | `ct tx_26_` prints at least `1`, with the row's check: with the flag a wheel-down event over the transcript scrolls it one step, and without it the guard never enables capture. It fails today, because no `tx_26_` test exists |
| REQ-007 | All | The child opens only after `001-key-map-delta/design/key-map.md` reads approved on its last line, because TX-03, TX-24 and TX-26 change keys (D2). | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1` |
| REQ-008 | All | The crate gate passes: `cargo test --locked`, `cargo fmt --check` and `cargo clippy -D warnings`, with every full `cargo test` through `suite-lock.sh`. | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 |
| REQ-009 | All | The manual testing playbook still validates with 58 scenarios and no violation. | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-010 | All | One Fable 5.2 medium review of the child's diff records a pass and no open fail, with no Opus stand-in (D5). | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-011 | All | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`. | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |
| REQ-012 | TX-03 | Chat detail (Q118, key map line 49, PD-6): on the Chat tab with no message typed, `d` opens the chat fields as a panel docked under the transcript at every width, and `d` or `Esc` closes it. While a message is typed `d` is a letter of the message. | `ct tx_03_` prints at least `1`, with the row's check: at 80 by 24 and at 140 by 40 on the Chat tab, `d` docks the fields `conversation`, `default bot` and `messages` in the lower half above the status row with `d/Esc close` on the footer, and `d` or `Esc` returns the frame drawn before |
| REQ-013 | TX-26 | Narrow review fixes (Q118 narrow review r1, Q122): a click keeps the drawn window so a second click on the same cell selects the same row (A-1); tests hold the click guards under a menu, prompt, detail, theme list and row filter, the first-run guard, the anchor and the dock (A-2); the routine gap with each neighbour selected (A-3); Chat `d` opens only with a bot chosen (B-1); on a short body the fields panel leaves the input its row (B-2) and a test and a golden frame hold the rows above the panel (B-3); the spec says 100 columns (C-1); two failures in one read lead with the first (D-1). | `ct tx_26_` and `ct tx_03_` print at least `1` each, with the long-list two-click test, the guard tests and the short-body panel test green |
| REQ-014 | TX-26 | Only this repository's bots (Q125): the runtime's status payload names the checkout's identity and its defined bot ids, the screen draws Activity, Inbox, Routines and the bot picker for that identity only, Chat offers only defined bots, and with none no transcript read is issued and the no-bot state shows. | A runtime vitest with a state root of another repository's rows yields this checkout's identity and an empty bot list, and a crate `tx_26_` test draws an empty Activity, the no-bot Chat state and issues no transcript fetch |
| REQ-015 | TX-26 | Mouse on by default (Q122): the binary captures the mouse unless `--no-mouse` is passed, `bots ui` passes `--no-mouse` through, `--mouse` stays accepted, a piped stdout, `TERM=dumb` and a non-tty never enable capture, and help and the guides name the selection modifier per terminal. | `ct tx_26_` prints at least `1` with the default-on and `--no-mouse` cases, the `bots.cjs` vitest passes and the playbook validates at 58/0 |
| REQ-016 | TX-26 | Footer key hints are click targets (Q122) and the typing footer is one line, `Enter send · Ctrl+J new line · Esc leave · ? every key`, with `?` on an empty draft opening help (Q125). | `ct tx_26_` prints at least `1` with a click on each drawn footer hint at 80, 100, 120 and 140 columns running its key's action, and footer frames at 80 and 140 columns |
| REQ-017 | TX-26 | Menus and lists take clicks (Q122): a command menu entry runs through its confirm line, a theme list row picks, the help panel's close target closes, a bot picker row picks, a click outside closes nothing a key would not, and the transcript's earlier and newer markers jump to that end. | `ct tx_26_` prints at least `1` with each target, a gap, a label edge and a covered target |
| REQ-018 | TX-26 | Ask choices take clicks (Q122): approve, deny and answer on a needs-you ask take the key's path, a click never skips a confirmation. | `ct tx_26_` prints at least `1` with each choice and its confirm step |
| REQ-019 | TX-26 | Chat controls take clicks (Q122, Q125): a click in the composer focuses it and places the caret at the clicked cell, the docked fields panel's controls act as their keys, and chat failures draw on a notice row above the composer with a clickable key. | `ct tx_26_` prints at least `1` with the caret placement over wide characters and wrapped lines and the notice row at 80x24, 141x40 and 92x12 |
| REQ-020 | TX-26 | Start on Chat (Q123): the app opens on the Chat tab with the composer focused, the bot being the last chatted with, else the only bot, else the first in the picker, and `1` to `4` and a tab click still switch tabs. | `ct tx_26_` prints at least `1` with the start tab, the focused composer and the bot choice |
| REQ-021 | TX-26 | The welcome block (Q123, Q125): while the transcript is empty a centred text block names the bot, the ready count, the last run and the main keys, each key line a click target, with a form for no bot, loading and refused, always above the composer, and the empty composer's placeholder names the bot. | `ct tx_26_` prints at least `1` with frames per form at 80, 100, 120 and 140 columns and 92x12 |
| REQ-022 | TX-26 | Short-body panels (Q126): on a short body the fields panel, the command menu and help dock above the chat input and take only the rows left, the held input's footer stops offering `Enter type`, and the composer-surroundings test asserts the input stays with the welcome block, the notice row and the docked fields panel added. | The surroundings gallery test passes with frames at 92x12 and 80x10 |
| REQ-023 | TX-26 | Drag to select (Q129): under capture a drag selects text anywhere in the body, the transcript and the detail panels included, a double-click selects a word, file path or URL and a triple-click the line, the selection draws in the sheet's `selection` role, and unmodified arrows, Enter and typing clear it. | `ct tx_26_` prints at least `1` with the drag, the double and triple click and the clearing keys |
| REQ-024 | TX-26 | Copy on release (Q129): the release copies the selection through `pbcopy` on macOS or `wl-copy`, `xclip` or `xsel` on Linux, also the tmux paste buffer inside tmux, and OSC 52 when `SSH_CONNECTION` is set; a short toast names the path or the failure, and `Ctrl+Shift+C` copies the selection too. No crate dependency is added. | `ct tx_26_` prints at least `1` with each path planned, a fake tool, OSC 52 through the sink and a failed tool, never the real clipboard |
| REQ-025 | TX-26 | Jump to bottom (Q129): while the transcript is scrolled up a `Jump to bottom` button stands above the input, and a click on it or `End` jumps and re-pins the follow. | `ct tx_26_` prints at least `1` with the button, the click and `End` |
| REQ-026 | TX-26 | Open a link (Q129): Cmd-click, or Ctrl-click off macOS, on an `http` or `https` link in a reply opens it through `open` or `xdg-open`, any other scheme opens nothing, and a plain click on a link selects nothing extra. | `ct tx_26_` prints at least `1` with a faked opener, never a browser |
| REQ-027 | TX-26 | Help and guides (Q129): help's Mouse group and the guides describe the in-app selection and copy on release, keep the native-selection key of round 2A for the terminal's own selection, and name `--no-mouse` as the way back to the terminal's copy-on-select. | `ct tx_26_` prints at least `1` with the help labels, and the playbook validates at 58/0 |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The `tx_03_`, `tx_09_`, `tx_14_`, `tx_20_`, `tx_24_` and `tx_26_` tests each pass, so every row has a named test.
- **SC-002**: The crate's format check, lint and tests pass, every full `cargo test` through the suite lock.
- **SC-003**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-004**: One Fable 5.2 medium review records a pass and no open failure.
- **SC-005**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-006**: The key map of `001-key-map-delta` reads approved before the first key-changing row builds.
- **SC-007**: `--mouse` is off by default and the `ui` verb passes it through, so the wheel and the click work only when the operator asks for them.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | The child cannot start, because a shared file with a unit in flight would be written twice | T000 checks each merge sha with `git merge-base --is-ancestor` before the first write |
| Dependency | `001-key-map-delta/design/key-map.md` reading `\| **Approved** \| Met \|` | The three key-changing rows cannot build, because D2 binds only the keys the approved delta lists | The child waits at T000, and the approval is the operator's through AskUserQuestion |
| Dependency | 019.003 closed as a whole unit, or 019.002's approval record alone under an escape clause (PD-15) | The child cannot start, because 019.003 and 020 both write the bots-tui crate | T000 runs the PD-15 checks: the whole-unit check, or the approval record with escape A or escape B |
| Dependency | `003-composer-editing` merged | The child cannot start, because the crate order runs 020.002 to 020.007 in number order (PD-1) | T000 checks that `rg -c '\| Unmet \|' $N/003-composer-editing/acceptance-criteria.md` prints nothing |
| Risk | A Vibe worker invents a key or a flag | High | The briefs name the exact REQ text, D2 binds only the approved keys and the row tests hold each behaviour |
| Risk | The CI design guard | Med | `.github/workflows/bots-runtime.yml` diffs `.skilled/crates/bots-tui/design/mockups.md` against `$P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `design/chat-mockups.md` against `$P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`, so both copies change in one commit (PD-11) |
| Risk | 019.003 holds a shared file | Med | The whole-unit wait of PD-15, and one crate worker slot inside this child |
| Risk | Fable usage runs out | Med | D5: the review stops and is reported. No Opus stand-in |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: no row sets a timing target, and TX-26's wheel scrolls one step per event.
- **NFR-P02**: N/A: no throughput target.

### Security
- **NFR-S01**: No row makes a network call.
- **NFR-S02**: No file carries a credential or a token.

### Reliability
- **NFR-R01**: The terminal guard restores the terminal on every exit, including the mouse capture TX-26 enables, which the guard never enables without `--mouse`.
- **NFR-R02**: N/A: no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: TX-24 with no drill pending leaves `Esc` doing nothing in `main` and `inbox`, and TX-09 draws one help row per key with no key left undescribed.
- Maximum input: TX-03 opens the detail at 80 by 24 and leaves `d` doing nothing from 100 columns, where the detail is already drawn (100 as built, ADR-002, Q118).
- Failure path: TX-26 without `--mouse` never enables capture, so native selection stays and a terminal that cannot capture the mouse is left as it was.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 12/25 | Fifteen files across the crate, the CLI verb and two test files, plus the two guides and the child's own docs |
| Risk | 9/25 | Three key-changing rows behind the operator's approval, a new `detail` context and a terminal capture flag |
| Research | 4/20 | The 016.006 research holds the row facts, and the crate's existing key, state and view code is the only read outside the docs |
| **Total** | **25/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
- The seven AUTO-DECISIONs of the phase are the coordinator's, taken while the operator slept (Q058), and are revisable.
- PD-1 to PD-13 are the coordinator's plan decisions and are revisable.
<!-- /ANCHOR:questions -->

---
