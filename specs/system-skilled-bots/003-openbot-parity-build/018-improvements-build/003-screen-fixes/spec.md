---
title: "Feature Specification: Phase 3: screen-fixes"
description: "Close the eleven deferred screen findings so the chat tab holds its place and the screen never draws wrong data."
trigger_phrases:
  - "screen fixes"
  - "phase 3 screen fixes"
  - "chat tab and screen failures"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: screen-fixes

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 3 of 19 |
| **Predecessor** | `002-cli-clarity` |
| **Successor** | `004-routine-clock` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: The eleven deferred screen findings, so the screen holds its place and never draws wrong data. The rows are IO-06, IO-16 and IO-32, and the sixteen parity rows section 8 step 2 of `016.004`'s `design/interaction-spec.md` gives this child.

**Dependencies**:
- 018.017, the architecture map, which builds first and shows every connection this child adds, and 018.001, because the crate order and the `channel-whatsapp.ts` order come from it.
- 016.004, the approved Claude Code parity key map and interaction spec, which this child's screen work follows. It merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is").

**Deliverables**:
- `$CR/src/state.rs`, `cli.rs`, `model.rs`, `theme.rs`, `view/panes.rs`, `view/overlay.rs`, `view/mod.rs` and `view/footer.rs`, the eight crate source files the picker, the `--ascii` bytes, the payload error and the frame parts land in, and `keys.rs`, `lib.rs`, `main.rs`, `app.rs` and `terminal.rs`, which the parity rows add.
- `$CR/tests/chat.rs`, `answer_flow.rs` and `panes.rs`, the three crate tests that hold the `io_06_`, `io_16_` and `io_32_` rows, and `chat/flow.rs`, `render_keys.rs`, `cli_client.rs`, `end_to_end.rs` and `pty_smoke.rs`, which hold the `ui_` rows.
- `$CR/README.md`, whose flags table lists all six flags, `--bell` among them.
- `$RT/lib/channel-whatsapp.ts`, whose stale comment goes.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Eleven screen findings were deferred, so the chat tab loses its place and the screen can draw wrong data. The caret, the picker window, the picker's bot id and the send's conversation are still wrong, and a screen failure gives the operator no next step. A small or plain terminal also loses frame parts, and the README and a WhatsApp comment have drifted from the code.

### Purpose
Close the eleven deferred screen findings so the chat tab holds its place and the screen never draws wrong data.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ rg -n -e F030 -e F041 -e F105 -e F106 -e F107 -e F108 -e F109 -e F110 -e F112 -e F113 -e F114 $P/015-deep-review/review/fix-ledger.md | rg -c deferred
11
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-06: Fix the chat tab's four deferred defects: caret, picker window, picker keyed by bot id, send pinned to its conversation
- IO-16: Give every screen failure a next step and never draw wrong data: a re-run line after a timed-out answer, a cancelled read not shown as a timeout, no foreign rows on the first poll, a broken payload shown as an error
- IO-32: Serve small and plain terminals and fix the doc drift: frame between the size floor and the mockup size, a true `--ascii`, all five flags in the README, the stale WhatsApp comment
- The sixteen parity rows of section 8 step 2 of `016.004`'s `design/interaction-spec.md`, in the order it lands them: UI-21, UI-25, UI-06, UI-22, UI-01, UI-29, UI-13, UI-12, UI-11, UI-14, UI-08, UI-23, UI-24, UI-28, UI-10 and UI-16

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-06 | Fix the chat tab's four deferred defects: caret, picker window, picker keyed by bot id, send pinned to its conversation | High | S | 6 |
| IO-16 | Give every screen failure a next step and never draw wrong data: a re-run line after a timed-out answer, a cancelled read not shown as a timeout, no foreign rows on the first poll, a broken payload shown as an error | Medium | S | 21 |
| IO-32 | Serve small and plain terminals and fix the doc drift: frame between the size floor and the mockup size, a true `--ascii`, all five flags in the README, the stale WhatsApp comment | Low | S | 47 |

### UI rows

The parity rows this child builds, in the order section 8 step 2 of `016.004`'s `design/interaction-spec.md` lands them. Each rule is in section 7 of that file. None adds a key. UI-06 needs UI-25, and UI-01, UI-06, UI-08, UI-23 and UI-24 each say what they do until 018.009 lands.

| Row | Rule | Key map | Files |
|-----|------|---------|-------|
| UI-21 | The panel title follows the shape: `Approval` with no options and `Question` with options | unchanged | `view/overlay.rs` |
| UI-25 | In a body of 6 rows or more the composer sits between two full-width rules, the top one titled with the bot id | unchanged | `view/panes.rs`, `theme.rs` and `design/chat-mockups.md` with its packet copy |
| UI-06 | The draft wraps at the composer width and draws at most 5 rows, and hidden rows are counted as `↑n` and `↓n` | unchanged | `view/panes.rs`, `state.rs` and `design/chat-mockups.md` with its packet copy |
| UI-22 | While the draft is empty and `Enter` is bound, the composer draws the dim hint `Enter sends` | unchanged | `view/panes.rs` |
| UI-01 | While the Chat tab is in typing mode and no panel is open, the terminal cursor sits one cell after the last draft character | unchanged | `view/panes.rs` and `view/mod.rs` |
| UI-29 | With no hint, failure or notice the status row draws `<n> working · read <age> ago` | unchanged | `view/footer.rs` and `design/mockups.md` with its packet copy |
| UI-13 | `Enter` removes hidden characters from the draft before the send, and the status row names how many | unchanged | `state.rs` and `theme.rs` |
| UI-12 | The send in flight records its start tick, and the chat title and the working line count the time since | unchanged | `state.rs`, `view/panes.rs` and `design/chat-mockups.md` with its packet copy |
| UI-11 | While the transcript is scrolled up, its last row draws `↓ <n> newer messages · PgDn` | unchanged | `state.rs`, `view/panes.rs` and `design/chat-mockups.md` with its packet copy |
| UI-14 | The first good transcript read sets the sent-line history from the human messages of that conversation | unchanged | `state.rs` |
| UI-08 | The menu lists an entry only when it can run where it was opened, and a filter that matches nothing draws `Nothing matches <filter>.` | unchanged | `keys.rs`, `state.rs` and `view/mod.rs` |
| UI-23 | A bordered menu is as tall as the body, and its border carries the position as `<armed> of <matches>` | unchanged | `view/mod.rs`, `keys.rs` and `design/mockups.md` with its packet copy |
| UI-24 | Footer labels are kept by priority with `Ctrl+D exit` first, and drawn in the line's own order | unchanged | `keys.rs` and `view/footer.rs` |
| UI-28 | `--mono`, a `NO_COLOR` that is not empty or `TERM=dumb` draws mono, and the environment only adds mono | unchanged | `lib.rs`, `main.rs` and `README.md` |
| UI-10 | `--bell` is off by default. With it set, a read whose open count rises writes one bell byte | unchanged | `lib.rs`, `state.rs`, `app.rs` and `README.md` |
| UI-16 | The terminal guard saves the title on entry, sets `bots` or `! <n> waiting - bots` and restores it on exit | unchanged | `terminal.rs`, `app.rs` and `README.md` |

### Decisions

| D | Decision |
|---|---|
| D1 | No key is added. That holds for the sixteen parity rows too, as section 7 of `016.004`'s `design/interaction-spec.md` confirms |
| D2 | The picker selects by bot id. An in-flight send stays bound to the bot and conversation it was sent to |
| D3 | A payload without its envelope key is an error, never an empty list. A read cancelled at quit is not a timeout. The first poll draws no other checkout's rows |
| D4 | `--ascii` draws only bytes below 0x80. It follows the approved parity key map and interaction spec of `016.004` |
| D5 | A frame fixture changes only when a finding or a parity rule requires it, and then the packet copy changes in the same commit |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- Adding a key, because no key is added
- A frame fixture change that no finding or parity rule requires, because a frame fixture changes only when one requires it, and then the packet copy changes in the same commit

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The picker selects by bot id, and an in-flight send stays bound to its bot and conversation |
| `.skilled/crates/bots-tui/src/cli.rs` | Modify | A read cancelled at quit is not a timeout (D3) |
| `.skilled/crates/bots-tui/src/model.rs` | Modify | A payload without its envelope key is an error, never an empty list |
| `.skilled/crates/bots-tui/src/theme.rs` | Modify | `--ascii` draws only bytes below 0x80 |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The picker windows and the composer places the cursor |
| `.skilled/crates/bots-tui/src/view/overlay.rs` | Modify | A timed-out answer draws the exact `bots answer` command to re-run |
| `.skilled/crates/bots-tui/src/view/mod.rs` | Modify | No frame part hides between 24 by 8 and 80 by 24 |
| `.skilled/crates/bots-tui/src/view/footer.rs` | Modify | The re-run line after a timed-out answer |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The menu entries, its height and the footer label order of UI-08, UI-23 and UI-24. No key is added |
| `.skilled/crates/bots-tui/src/lib.rs` and `src/main.rs` | Modify | The `--bell` flag and the mono default of UI-10 and UI-28 |
| `.skilled/crates/bots-tui/src/app.rs` | Modify | The bell byte and the title of UI-10 and UI-16 |
| `.skilled/crates/bots-tui/src/terminal.rs` | Modify | The title mode of UI-16 |
| `.skilled/crates/bots-tui/design/chat-mockups.md` and `$P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | Modify | Only when UI-25, UI-06, UI-12 or UI-11 changes a chat frame, both copies in one commit |
| `.skilled/crates/bots-tui/design/mockups.md` and `$P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` | Modify | Only when UI-29 or UI-23 changes a frame, both copies in one commit |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `io_06_` tests |
| `.skilled/crates/bots-tui/tests/answer_flow.rs` | Modify | The `io_16_` tests |
| `.skilled/crates/bots-tui/tests/panes.rs` | Modify | The `io_32_` tests |
| `.skilled/crates/bots-tui/tests/chat/flow.rs`, `tests/render_keys.rs`, `tests/cli_client.rs`, `tests/end_to_end.rs` and `tests/pty_smoke.rs` | Modify | The `ui_` tests of the parity rows |
| `.skilled/crates/bots-tui/README.md` | Modify | The flags table lists all six flags, `--bell` among them |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts` | Modify | The stale comment is gone |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | IO-06 | F107: reordering status rows with the picker open still chooses the highlighted bot | `ct io_06_f107` prints at least `1` |
| REQ-002 | IO-06 | F106, F110, F112: the send stays bound, the composer places the cursor, the picker windows | `ct io_06_f106` prints at least `1`, `ct io_06_f110` prints at least `1`, `ct io_06_f112` prints at least `1` |
| REQ-003 | IO-16 | F105: a timed-out answer draws the exact `bots answer` command to re-run | `ct io_16_f105` prints at least `1` |
| REQ-004 | IO-16 | F030, F109, F108 | `ct io_16_f030` prints at least `1`, `ct io_16_f109` prints at least `1`, `ct io_16_f108` prints at least `1` |
| REQ-005 | IO-32 | F114 and F113: every byte under `--ascii` is below 0x80, and no frame part hides between 24 by 8 and 80 by 24 | `ct io_32_f114` prints at least `1`, `ct io_32_f113` prints at least `1` |
| REQ-006 | IO-32 | F041: the README flags table lists all six flags, `--bell` of UI-10 among them | V-006 in `acceptance-criteria.md` prints `6` (it prints `2` today) |
| REQ-007 | IO-32 | The stale comment is gone | `rg -c 'This build sends nothing' $RT/lib/channel-whatsapp.ts` prints nothing (it prints `1` today) |
| REQ-008 | UI-21 | A choice item draws the panel title `Question` and a decision item the title `Approval` at 80 by 24 | `ct ui_21_` prints at least `1`. It fails today, because no `ui_21_` test exists |
| REQ-009 | UI-25 | At 80 by 24 the composer sits between two rules, the top one titled with the bot id, and under `--ascii` every byte of it is below 0x80 | `ct ui_25_` prints at least `1`. It fails today, because no `ui_25_` test exists |
| REQ-010 | UI-06 | A 200-character draft at 80 by 24 draws its first and its last word at the same time, in at most 5 rows | `ct ui_06_` prints at least `1`. It fails today, because no `ui_06_` test exists |
| REQ-011 | UI-22 | Typing mode with an empty draft draws the dim hint `Enter sends`, and one typed character removes it | `ct ui_22_` prints at least `1`. It fails today, because no `ui_22_` test exists |
| REQ-012 | UI-01 | At 80 by 24 in typing mode with the draft `hi`, the terminal cursor sits one cell after the `i` on the composer row | `ct ui_01_` prints at least `1`. It fails today, because no `ui_01_` test exists |
| REQ-013 | UI-29 | With two working rows and no error the status row at 80 by 24 names `2 working`, and a failed read replaces it with the error line | `ct ui_29_` prints at least `1`. It fails today, because no `ui_29_` test exists |
| REQ-014 | UI-13 | A pasted draft holding one zero-width space sends its text without it, and the status row names one removed character | `ct ui_13_` prints at least `1`. It fails today, because no `ui_13_` test exists |
| REQ-015 | UI-12 | After a send and three ticks the working line at 80 by 24 reads `3s`, and under `--ascii` every byte of it is below 0x80 | `ct ui_12_` prints at least `1`. It fails today, because no `ui_12_` test exists |
| REQ-016 | UI-11 | With ten messages and the window paged up once, the last transcript row at 80 by 24 names the count of messages below the window | `ct ui_11_` prints at least `1`. It fails today, because no `ui_11_` test exists |
| REQ-017 | UI-14 | After a fresh start with a transcript of two human messages, `Up` in typing mode puts the newer one in the draft | `ct ui_14_` prints at least `1`. It fails today, because no `ui_14_` test exists |
| REQ-018 | UI-08 | The menu opened on Activity does not list `Enter open`, and the filter `zzz` draws the line `Nothing matches zzz.` | `ct ui_08_` prints at least `1`. It fails today, because no `ui_08_` test exists |
| REQ-019 | UI-23 | At 80 by 24 with eight entries the bordered menu draws more than 4 entries and the count `1 of 8` | `ct ui_23_` prints at least `1`. It fails today, because no `ui_23_` test exists |
| REQ-020 | UI-24 | At 30 columns on the Chat tab, footer line 2 still draws `Ctrl+D exit` | `ct ui_24_` prints at least `1`. It fails today, because no `ui_24_` test exists |
| REQ-021 | UI-28 | Started with `NO_COLOR` set to a value that is not empty and no flag, the binary draws every cell in the reset colour, and `TERM=dumb` does the same | `ct ui_28_` prints at least `1`. It fails today, because no `ui_28_` test exists |
| REQ-022 | UI-10 | With `--bell` set, a read that raises the open count from 1 to 2 writes one bell byte and the next read at 2 writes none. Without the flag no bell is written | `ct ui_10_` prints at least `1`. It fails today, because no `ui_10_` test exists |
| REQ-023 | UI-16 | In the pty test a read with one open item writes a title holding `1`, and exit writes the title restore sequence | `ct ui_16_` prints at least `1`. It fails today, because no `ui_16_` test exists |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The `io_06_`, `io_16_` and `io_32_` tests each pass, so every row has a named test.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: The screen crate's format check, lint and tests pass.
- **SC-004**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-005**: One Fable medium review records a pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: The README flags table lists all six flags, `--bell` among them.
- **SC-008**: The `ui_` test of each of the sixteen parity rows passes.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 018.017 and 018.001 merged | The child cannot start, because 018.017 is the architecture map, which builds first and shows every connection this child adds, and 018.001 owns `view/overlay.rs`, `keys.rs` and `channel-whatsapp.ts` in file order | The child waits until 018.017 and 018.001 have merged |
| Dependency | 016.004 approved | The child cannot start, because its screen work follows the approved Claude Code parity key map and interaction spec | Met: 016.004 merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is") |
| Risk | The CI design guard | Med | `.github/workflows/bots-runtime.yml:180-189` diffs the crate fixtures against their packet copies, so both copies change in one commit |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: No frame part hides between 24 by 8 and 80 by 24, because the frame draws between the size floor and the mockup size.

### Security
- **NFR-S01**: A payload without its envelope key is an error, never an empty list, so a broken payload is shown as an error.

### Reliability
- **NFR-R01**: A read cancelled at quit is not a timeout, and the first poll draws no other checkout's rows.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: REQ-004, a payload without its envelope key is an error, never an empty list.
- Maximum input: REQ-005, no frame part hides between 24 by 8 and 80 by 24, and every byte under `--ascii` is below 0x80.
- Failure path: REQ-003, a timed-out answer draws the exact `bots answer` command to re-run.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 20/25 | Twenty-seven files across the screen crate, its two mockups with their packet copies and one runtime comment, about 270 lines with tests before the sixteen parity rows, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
| Risk | 14/25 | A picker keyed by bot id, a payload error, a true `--ascii` and a frame fixture that changes only when a finding requires it |
| Research | 4/20 | The 018 plan holds the measurements, and the crate's existing frame and key code is the only read outside the docs |
| Multi-Agent | 5/15 | Two Vibe workers in W21 and one in W2 to W5 |
| Coordination | 3/15 | Two dependencies, 018.017 and 018.001 merged |
| **Total** | **46/100** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
<!-- /ANCHOR:questions -->

---
