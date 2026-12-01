---
title: "Feature Specification: Phase 9: screen-commands"
description: "The screen runs operator verbs from its command menu, filters and drills into its lists and greets a new repository with a check page."
trigger_phrases:
  - "screen commands"
  - "phase 9 screen commands"
  - "operator verbs from the palette"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 9: screen-commands

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

An operator watching the screen can read state but cannot act on it, because the palette is not a command surface, lists cannot be filtered or drilled into, and a new repository gets no check page. The palette gains operator verbs, every tab gains list ergonomics, a first-run check page draws when the repository has no bot, and the chat tab lists and picks conversations. The first goal criterion runs the four crate test prefixes `io_12_`, `io_25_`, `io_30_` and `io_33_` and the ten `ui_` prefixes of the P0 parity rows and prints one number of at least `1` per prefix with no `fail` line.

**Key Decisions**: D1 approved parity key map gates crate wave. D2 palette verbs reuse existing write verbs. D3 first-run page only without bots. D4 chat list stays a read.

**Critical Dependencies**: `018.017` and `016.004`, both met, and `018.003`, whose multi-row draft UI-18 needs. `018.007` and `018.008` are file order only: `018.007` gates the crate wave and both gate `bots.cjs`

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 9 of 19 |
| **Predecessor** | `008-record-provenance` |
| **Successor** | `010-event-intake` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 9** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: The screen becomes a place to act: a palette that runs operator verbs, lists you can drive, a first-run page and a conversation picker. Rows: IO-12, IO-25, IO-30 and IO-33, and the eleven parity rows section 8 step 3 of `016.004`'s `design/interaction-spec.md` gives this child.

**Dependencies**:
- `018.017`: the architecture map, which builds first and shows every connection this child adds.
- `018.007`: file order only, on the crate, `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. This child's edits there wait for its merge, which parks the crate wave W2, the `bots.cjs` brief of T002 and T007. Nothing else waits.
- `018.008`: file order only, on `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. This child's edits there wait for its merge, which parks the `bots.cjs` brief of T002 and T007. Nothing else waits.
- `018.003`: merged before this child starts, because UI-18 needs the multi-row draft of UI-06, which 018.003 builds.
- `016.004`, the approved Claude Code parity key map and interaction spec, which this child's screen work follows. Its `design/key-map.md` replaces 009's approved delta (Q042). It merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is").

**Deliverables**:
- `.skilled/crates/bots-tui/src/keys.rs`, `state.rs`, `cli.rs`, `data.rs`, `event.rs`, `app.rs`, `terminal.rs`, `view/panes.rs`, `view/footer.rs`, `view/mod.rs` and `view/overlay.rs`.
- The crate tests `.skilled/crates/bots-tui/tests/render_keys.rs`, `panes.rs`, `chat.rs`, `chat/flow.rs` and `pty_smoke.rs`.
- `.skilled/crates/bots-tui/README.md`.
- `.skilled/crates/bots-tui/design/chat-mockups.md` with its 010 packet copy when a frame changes.
- `.skilled/bin/bots.cjs` and `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts`, with the tests `cli-chat` and `conversation`.
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md`.
- No delta: `016.004`'s `design/key-map.md` replaces 009's approved `design/key-map-delta.md`, which stays unchanged as the record of Q040 (Q042).
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator watching the screen can read state but cannot act on it, because the palette is not a command surface with run now, pause, resume, enable, disable, open item and go to bot. Lists on every tab cannot be filtered, drilled into, refreshed or moved through with the keyboard, and `?` opens no help view. A new repository gets no check page naming what is installed and what is missing, and the chat tab cannot list a bot's conversations or pick one.

### Purpose
The screen runs operator verbs from its command menu, filters and drills into its lists and greets a new repository with a check page.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ rg -n 'label: "Enter' $CR/src/keys.rs
216:        label: "Enter select",
292:        label: "Enter open",
359:        label: "Enter send",
435:        label: "Enter type",
459:        label: "Enter send",
523:        label: "Enter choose",
$ rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md
1
```

The key-map line was re-run on 2026-11-30, after 016.004 merged as `7abc37ddf0d`. It printed an IO error at `d90d0bcfd1f` and prints `1` now.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-12: Turn the palette into a command surface with operator verbs: run now, pause, resume, enable, disable, open item, go to bot
- IO-25: List ergonomics on every tab: `r` refresh, `Enter` drill-in from Activity and Routines, `j` and `k` to move, `?` for help and the menu command `filter <text>` as the filter
- IO-30: Add a first-run check page to the screen that names what is installed and what is missing
- IO-33: List a bot's conversations and pick one on the chat tab
- The eleven parity rows of section 8 step 3 of `016.004`'s `design/interaction-spec.md`, in the order it lands them: UI-02, UI-07, UI-17, UI-09, UI-26, UI-27, UI-32, UI-20, UI-19, UI-15 and UI-18. The parity key map keeps every key of 009's approved delta (Q040), `r` refresh and `Enter` drill-in on Activity and Routines among them. `/` now opens the menu, so the row filter of IO-25 is the menu command `filter <text>`, and the menu of IO-12 holds `filter`, the five verbs and the read commands `open` and `bot`, the open item and go to bot of the delta

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-12 | Turn the palette into a command surface with operator verbs: run now, pause, resume, enable, disable, open item, go to bot | High | M | 18 |
| IO-25 | List ergonomics on every tab: `/` filter, `Enter` drill-in from Activity and Routines, `r` refresh, `j` and `k`, and `?` as a help view | Medium | M | 41 |
| IO-30 | Add a first-run check page to the screen that names what is installed and what is missing | Medium | M | 42 |
| IO-33 | List a bot's conversations and pick one on the chat tab | Low | S | 50 |

### UI rows

The parity rows this child builds, in the order section 8 step 3 of `016.004`'s `design/interaction-spec.md` lands them. Each rule is in section 7 of that file and each key in `016.004`'s `design/key-map.md`. UI-27 and UI-32 need UI-02, and UI-18 needs UI-06, UI-19 and UI-20.

| Row | Rule | Key map | Files |
|-----|------|---------|-------|
| UI-02 | `?` in `main` and `inbox` opens the help panel, which lists the keys of the context it was opened from and runs nothing | `?` changes in `main` and `inbox`. New context `help` | `keys.rs`, `state.rs`, `view/mod.rs` and `README.md` |
| UI-07 | `/` and `Ctrl+P` open the command menu of `filter`, the five verbs and the read commands `open` and `bot`, and a verb waits on a confirm line | New `/`. `Ctrl+P` and `Enter` in `palette` change. New confirm mode in `palette` | `keys.rs`, `state.rs`, `cli.rs`, `view/mod.rs` and `view/footer.rs` |
| UI-17 | Matching is case-blind and a match at a word start ranks first. No row is armed when nothing matches at a word start | `Up` and `Down` in `palette` arm the first row when none is armed | `keys.rs`, `state.rs` and `view/mod.rs` |
| UI-09 | `Ctrl+C` in `main` and `inbox` and `Ctrl+D` outside `too-small` quit only on a second press while the exit hint is drawn | `Ctrl+C` in `main` and `inbox`, and `Ctrl+D` outside `too-small`, change | `keys.rs`, `state.rs`, `view/footer.rs` and `README.md` |
| UI-26 | `j` and `k` move the list selection as `Down` and `Up` do, and are text in a menu, an answer or a draft | New `j` and `k` in `list` | `keys.rs`, `view/footer.rs` and `README.md` |
| UI-27 | `Ctrl+L` outside `too-small` clears the terminal and redraws the frame, changing no state | New `Ctrl+L` | `keys.rs`, `state.rs`, `app.rs` and `README.md` |
| UI-32 | `Ctrl+Z` outside `too-small`, on Unix, restores the terminal modes and suspends, and the continue signal redraws in full | New `Ctrl+Z`, on Unix only | `keys.rs`, `terminal.rs`, `app.rs`, `event.rs` and `README.md` |
| UI-20 | The draft and the typed answer each hold a caret that `Left`, `Right`, `Home` and `End` move | New `Left`, `Right`, `Home` and `End` in `chat` typing and `overlay` typing | `keys.rs`, `event.rs`, `state.rs`, `view/panes.rs` and `view/overlay.rs` |
| UI-19 | `Ctrl+J` inserts a line feed at the caret, and a paste keeps its line feeds | New `Ctrl+J` in `chat` typing | `keys.rs`, `state.rs`, `event.rs` and `view/panes.rs` |
| UI-15 | `Ctrl+U` empties the draft and keeps it as the newest history line | New `Ctrl+U` in `chat` typing | `keys.rs`, `state.rs` and `view/footer.rs` |
| UI-18 | In a draft of more than one row, `Up` and `Down` move the caret between rows before they recall history | `Up` and `Down` in `chat` typing gain a condition | `state.rs` and `view/panes.rs` |

### Decisions

| D | Decision |
|---|---|
| D1 | The keys are the ones `016.004`'s `design/key-map.md` lists, and that file replaces 009's approved `design/key-map-delta.md`, which stays unchanged as the record of Q040. This child binds the keys of its parity rows: `/` and `Ctrl+P` open the command menu, `?` opens help, `j` and `k` move a list, `Ctrl+C` and `Ctrl+D` take two presses. `Ctrl+L`, `Ctrl+Z`, `Ctrl+U`, `Ctrl+J`, `Left`, `Right`, `Home` and `End` are new. It keeps every key the operator approved in 009's delta (Q040): `r` refreshes the visible tab, `Enter` drills into a row on Activity and Routines and `y` sends a menu confirm line. `/` now opens the menu, so the row filter is the menu command `filter <text>`, a changed meaning the operator is to confirm. The crate wave opens on its Approved row |
| D2 | Palette verbs call the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker, each behind a confirm line. It follows the approved parity key map and interaction spec of `016.004` |
| D3 | The first-run page draws only when the repository has no bot |
| D4 | `bots chat <id> --list [--json]` is a read and stays open inside a bot run |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- A new verb: palette verbs call the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker, each behind a confirm line (D2)
- A check page in a repository that has a bot: the first-run page draws only when the repository has no bot (D3)
- A write verb for the chat list: `bots chat <id> --list [--json]` is a read and stays open inside a bot run (D4)

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The keys D1 names, as `016.004`'s `design/key-map.md` lists them (D1) |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The palette runs operator verbs (D2), `r` refreshes the visible tab and the read commands `open` and `bot` act at once |
| `.skilled/crates/bots-tui/src/cli.rs` | Modify | Palette verbs call the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker (D2) |
| `.skilled/crates/bots-tui/src/data.rs` | Modify | The chat tab lists a bot's conversations (IO-33) |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The menu command `filter pb-` on Activity draws only rows whose bot id contains `pb-` (REQ-002), `Enter` drills into a selected Activity or Routines row (REQ-021), and the caret and draft rows of UI-20, UI-19 and UI-18 |
| `.skilled/crates/bots-tui/src/view/footer.rs` | Modify | The exit hint of UI-09 and the labels of UI-07, UI-26 and UI-15 |
| `.skilled/crates/bots-tui/src/view/mod.rs` | Modify | A repository with no bot draws the check page (REQ-003), and the help panel of UI-02 and the command menu of UI-07 draw |
| `.skilled/crates/bots-tui/src/view/overlay.rs` | Modify | The caret of the typed answer (UI-20) |
| `.skilled/crates/bots-tui/src/event.rs` | Modify | The new keys reach the key mapper (UI-32, UI-20, UI-19) |
| `.skilled/crates/bots-tui/src/app.rs` | Modify | The redraw of UI-27 and the suspend and resume of UI-32 |
| `.skilled/crates/bots-tui/src/terminal.rs` | Modify | The terminal guard restores and resumes its modes around a suspend (UI-32) |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | Modify | `ct io_12_` prints at least `1` (REQ-001) |
| `.skilled/crates/bots-tui/tests/panes.rs` | Modify | `ct io_25_` prints at least `1` (REQ-002) |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | `ct io_33_` prints at least `1` (REQ-005) |
| `.skilled/crates/bots-tui/tests/chat/flow.rs` | Modify | The `ui_20_`, `ui_19_` and `ui_15_` tests |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `ui_32_` test |
| `.skilled/crates/bots-tui/README.md` | Modify | The README key table lists each new key |
| `.skilled/crates/bots-tui/design/chat-mockups.md` | Modify | When a frame changes, with its 010 packet copy |
| `.skilled/bin/bots.cjs` | Modify | `bots chat <id> --list [--json]` is a read (D4) |
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | Modify | `--list --json` prints both names with their last message time (REQ-004) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Modify | `vt cli-chat.vitest.ts IO-33` prints `1` (REQ-004) |
| `.skilled/skills/system-skilled-bots/runtime/tests/conversation.vitest.ts` | Modify | `--list --json` prints both names with their last message time (REQ-004) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modify | The contract holds the `--list --json` shape (REQ-004) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | IO-12 | Selecting a routine and running "pause" sends `pause -- <bot id>` to the fake CLI | `ct io_12_` prints at least `1` |
| REQ-002 | IO-25 | On Activity, `/` then `filter pb-` and `Enter` draws only rows whose bot id contains `pb-` | `ct io_25_` prints at least `1` |
| REQ-003 | IO-30 | A repository with no bot draws the check page | `ct io_30_` prints at least `1` |
| REQ-004 | IO-33 | After two named conversations exist, `--list --json` prints both names with their last message time | `vt cli-chat.vitest.ts IO-33` prints `1` |
| REQ-005 | IO-33 | The chat tab picks a conversation | `ct io_33_` prints at least `1` |
| REQ-006 | IO-25 | The parity key map of `016.004` is approved, and its `design/key-map.md` replaces 009's approved delta (Q042) | `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`. It passes today, because 016.004 merged as `7abc37ddf0d`, and it stays as a pre-implementation gate |
| REQ-007 | IO-33 | `bots chat <id> --list` is a read and stays open inside a bot run (D4) | V-012 in `acceptance-criteria.md` prints nothing (it prints `1` today) |
| REQ-008 | UI-02 | `?` on the Chat tab at 80 by 24 opens the help panel, which lists the `Enter type` and `b bot` entries and runs nothing, and a second `?` closes it | `ct ui_02_` prints at least `1`. It fails today, because no `ui_02_` test exists |
| REQ-009 | UI-07 | `/` on Routines with a bot selected, then `pause` and `Enter`, draws a confirm line that names the command and sends nothing until a second `Enter` | `ct ui_07_` prints at least `1`. It fails today, because no `ui_07_` test exists |
| REQ-010 | UI-17 | A filter that matches one verb only inside a word draws its row with no row armed, and `Enter` sends nothing | `ct ui_17_` prints at least `1`. It fails today, because no `ui_17_` test exists |
| REQ-011 | UI-09 | With a draft in chat typing, one `Ctrl+D` draws the exit hint and quits nothing, and a second `Ctrl+D` inside the window quits with code 0 | `ct ui_09_` prints at least `1`. It fails today, because no `ui_09_` test exists |
| REQ-012 | UI-26 | `j` on Routines moves the selection one row down, and `j` in an open menu adds the letter to the filter | `ct ui_26_` prints at least `1`. It fails today, because no `ui_26_` test exists |
| REQ-013 | UI-27 | `Ctrl+L` in chat typing with a draft leaves the draft and the mode unchanged, and the next frame is a full redraw | `ct ui_27_` prints at least `1`. It fails today, because no `ui_27_` test exists |
| REQ-014 | UI-32 | On Unix, in the pty test, `Ctrl+Z` leaves the alternate screen and stops the process, and a continue signal redraws the same tab | `ct ui_32_` prints at least `1`. It fails today, because no `ui_32_` test exists |
| REQ-015 | UI-20 | Typing `ac`, then `Left`, then `b` gives the draft `abc` | `ct ui_20_` prints at least `1`. It fails today, because no `ui_20_` test exists |
| REQ-016 | UI-15 | `Ctrl+U` on the draft `abc` leaves an empty draft, and `Up` then puts `abc` back | `ct ui_15_` prints at least `1`. It fails today, because no `ui_15_` test exists |
| REQ-017 | UI-18 | With a two-row draft and the caret on row two, `Up` moves the caret to row one and the draft text is unchanged | `ct ui_18_` prints at least `1`. It fails today, because no `ui_18_` test exists |
| REQ-019 | IO-12 | The menu lists the read commands `open` on Inbox and `bot` while the tab names a bot, the open item and go to bot of 009's approved delta (Q040), and each acts at once with no confirm line | `ct io_12_read` prints at least `1`. It fails today, because no `io_12_read` test exists |
| REQ-020 | IO-25 | `r` on Activity refreshes the visible tab at once, as 009's approved delta binds it (Q040) | `ct io_25_refresh` prints at least `1`. It fails today, because no `io_25_refresh` test exists |
| REQ-021 | IO-25 | `Enter` on a selected Activity or Routines row drills into that row, as 009's approved delta binds it (Q040) | `ct io_25_drill` prints at least `1`. It fails today, because no `io_25_drill` test exists |
| REQ-022 | IO-12 | `y` on a shown menu confirm line sends the command as a second `Enter` does, as 009's approved delta binds it (Q040) | `ct io_12_confirm_y` prints at least `1`. It fails today, because no `io_12_confirm_y` test exists |
| REQ-023 | Follow-up | The screen exits within 3 s when its terminal hangs up, and a SIGTERM after a hang-up is not needed. A SIGTERM with the terminal open still ends it. Added after the merge as a post-merge follow-up | `ct hangup_` prints at least `1` |

### P1 - Required (complete OR user-approved deferral)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-018 | UI-19 | A scripted `Ctrl+J` between two words sends one message whose text holds one line feed. If the pty test shows that `Ctrl+J` does not reach the screen as its own key, the row waits and no other key takes its place without a new approval | `ct ui_19_` prints at least `1`. It fails today, because no `ui_19_` test exists |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The four crate test prefixes `io_12_`, `io_25_`, `io_30_` and `io_33_` each report at least one passing test and no failure.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: The screen crate's format check, lint and tests pass.
- **SC-004**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-005**: The phase review records a Fable medium pass and no open failure.
- **SC-006**: Strict validation of this folder passes and no acceptance row reads `Unmet`.
- **SC-007**: The approved parity key map row is present in `016.004`'s `design/key-map.md`, which replaces 009's approved delta (Q042).
- **SC-008**: The `ui_` test of each P0 parity row passes, and UI-19 passes or waits as its rule says.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` merged | This child cannot start | The wave waits for the merge |
| Dependency | `018.007` merged | File order only, on the crate, `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. One owner writes at a time | This child opens before it merges and parks the crate wave W2, the `bots.cjs` brief of T002 and T007 until it has |
| Dependency | `018.008` merged | File order only, on `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. One owner writes at a time | This child opens before it merges and parks the `bots.cjs` brief of T002 and T007 until it has |
| Dependency | `018.003` merged | This child cannot start, because UI-18 needs the multi-row draft of UI-06, which 018.003 builds | The wave waits for the merge |
| Dependency | `016.004` approved | This child cannot start, because its screen work follows the approved Claude Code parity key map and interaction spec | Met: 016.004 merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is") |
| Risk | The CI design guard | High | `.github/workflows/bots-runtime.yml:180-189` diffs the crate fixtures against their packet copies, so both copies change in one commit |
| Risk | Additive JSON without a contract bump | Med | 018 D6 rests on `rg deny_unknown_fields $CR/src` printing nothing, which it does today. Re-run it |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | `bots.cjs` has twelve owners across W21 to W33 | High | One wave each. A held runtime unit holds every later one |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A: the 018 plan sets no response time target for the screen.

### Security
- **NFR-S01**: N/A: the change adds no credential and no network surface.

### Reliability
- **NFR-R01**: N/A: the change adds no service and no uptime target.

---

## 8. EDGE CASES

- Empty input: A repository with no bot draws the check page (REQ-003).
- Maximum input: With two named conversations, `--list --json` prints both names with their last message time (REQ-004).
- Failure path: if `016.004`'s `design/key-map.md` lost its Approved row, REQ-006's check would print nothing and the crate wave would not open (REQ-006).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 25/25 | Files: 23, LOC: about 990, Systems: 3, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
| Risk | 20/25 | Auth: N, API: N, Breaking: N, Decisions: 4 |
| Research | 4/20 | No task reads outside docs first |
| Multi-Agent | 11/15 | Workstreams: 2, Waves: 6 |
| Coordination | 11/15 | Dependencies: 2 |
| **Total** | **71/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | The CI design guard | H | M | `.github/workflows/bots-runtime.yml:180-189` diffs the crate fixtures against their packet copies, so both copies change in one commit |
| R-002 | Additive JSON without a contract bump | M | L | 018 D6 rests on `rg deny_unknown_fields $CR/src` printing nothing, which it does today. Re-run it |
| R-003 | A Vibe worker invents a line or flag | H | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-004 | `bots.cjs` has twelve owners across W21 to W33 | H | M | One wave each. A held runtime unit holds every later one |

---

## 11. USER STORIES

### US-001: Palette runs operator verbs (Priority: P0)

**As an** operator, **I want** the palette to run operator verbs: run now, pause, resume, enable, disable, open item and go to bot, **so that** the screen becomes a place to act.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: List ergonomics on every tab (Priority: P1)

**As an** operator, **I want** list ergonomics on every tab: `/` filter, `Enter` drill-in from Activity and Routines, `r` refresh, `j` and `k`, and `?` as a help view, **so that** the screen becomes a place to act.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-003: First-run check page (Priority: P1)

**As an** operator, **I want** a first-run check page that names what is installed and what is missing, **so that** the screen becomes a place to act.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-004: Conversation picker on chat tab (Priority: P2)

**As an** operator, **I want** to list a bot's conversations and pick one on the chat tab, **so that** the screen becomes a place to act.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

None block the plan.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Parent Spec**: See `../spec.md`
- **Goal**: See `goal.md`

---


