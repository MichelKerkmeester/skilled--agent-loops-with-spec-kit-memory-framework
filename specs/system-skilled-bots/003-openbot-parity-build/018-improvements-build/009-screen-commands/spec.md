---
title: "Feature Specification: Phase 9: screen-commands"
description: "The screen runs operator verbs from its palette, filters and drills into lists, and greets a new repository with a check page."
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

An operator watching the screen can read state but cannot act on it, because the palette is not a command surface, lists cannot be filtered or drilled into, and a new repository gets no check page. The palette gains operator verbs, every tab gains list ergonomics, a first-run check page draws when the repository has no bot, and the chat tab lists and picks conversations. The first goal criterion runs the four crate test prefixes `io_12_`, `io_25_`, `io_30_` and `io_33_` and prints one number of at least `1` per prefix with no `fail` line.

**Key Decisions**: D1 approved parity key map gates crate wave. D2 palette verbs reuse existing write verbs. D3 first-run page only without bots. D4 chat list stays a read.

**Critical Dependencies**: `018.017`, `018.007`, `018.008` and `016.004`

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | Draft |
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

**Scope Boundary**: The screen becomes a place to act: a palette that runs operator verbs, lists you can drive, a first-run page and a conversation picker. Rows: IO-12, IO-25, IO-30, IO-33.

**Dependencies**:
- `018.017`: the architecture map, which builds first and shows every connection this child adds.
- `018.007`: merged before this child starts.
- `018.008`: merged before this child starts.
- `016.004`, the approved Claude Code parity key map and interaction spec, which this child's screen work follows. 009's delta is superseded by the parity key map (Q042).

**Deliverables**:
- `.skilled/crates/bots-tui/src/keys.rs`, `state.rs`, `cli.rs`, `data.rs`, `view/panes.rs`, `view/footer.rs` and `view/mod.rs`.
- The crate tests `.skilled/crates/bots-tui/tests/render_keys.rs`, `panes.rs` and `chat.rs`.
- `.skilled/crates/bots-tui/README.md`.
- `.skilled/crates/bots-tui/design/chat-mockups.md` with its 010 packet copy when a frame changes.
- `.skilled/bin/bots.cjs` and `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts`, with the tests `cli-chat` and `conversation`.
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md`.
- `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/design/key-map-delta.md`, kept as the record of the earlier approval that the parity key map of `016.004` supersedes (Q042).
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator watching the screen can read state but cannot act on it, because the palette is not a command surface with run now, pause, resume, enable, disable, open item and go to bot. Lists on every tab cannot be filtered, drilled into, refreshed or moved through with the keyboard, and `?` opens no help view. A new repository gets no check page naming what is installed and what is missing, and the chat tab cannot list a bot's conversations or pick one.

### Purpose
The screen runs operator verbs from its palette, filters and drills into lists, and greets a new repository with a check page.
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
rg: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md: IO error for operation on specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md: No such file or directory (os error 2)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-12: Turn the palette into a command surface with operator verbs: run now, pause, resume, enable, disable, open item, go to bot
- IO-25: List ergonomics on every tab: `/` filter, `Enter` drill-in from Activity and Routines, `r` refresh, `j` and `k`, and `?` as a help view
- IO-30: Add a first-run check page to the screen that names what is installed and what is missing
- IO-33: List a bot's conversations and pick one on the chat tab

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-12 | Turn the palette into a command surface with operator verbs: run now, pause, resume, enable, disable, open item, go to bot | High | M | 18 |
| IO-25 | List ergonomics on every tab: `/` filter, `Enter` drill-in from Activity and Routines, `r` refresh, `j` and `k`, and `?` as a help view | Medium | M | 41 |
| IO-30 | Add a first-run check page to the screen that names what is installed and what is missing | Medium | M | 42 |
| IO-33 | List a bot's conversations and pick one on the chat tab | Low | S | 50 |

### Decisions

| D | Decision |
|---|---|
| D1 | New keys `/`, `r`, `j`, `k`, `?`, and `Enter` on Activity and Routines are listed in `design/key-map-delta.md`, and 009's delta is superseded by the parity key map (Q042). The crate wave opens only when the parity key map holds a row `\| **Approved** \| Met \|`. It follows the approved parity key map and interaction spec of `016.004`. Where the parity key map differs from these keys, the parity key map wins. |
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
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | New keys `/`, `r`, `j`, `k`, `?`, and `Enter` on Activity and Routines (D1) |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The palette runs operator verbs (D2) |
| `.skilled/crates/bots-tui/src/cli.rs` | Modify | Palette verbs call the existing `run`, `pause`, `resume`, `enable` and `disable` through the write worker (D2) |
| `.skilled/crates/bots-tui/src/data.rs` | Modify | The chat tab lists a bot's conversations (IO-33) |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | Typing `/pb-` on Activity draws only rows whose bot id contains `pb-` (REQ-002) |
| `.skilled/crates/bots-tui/src/view/footer.rs` | Modify | `?` as a help view (IO-25) |
| `.skilled/crates/bots-tui/src/view/mod.rs` | Modify | A repository with no bot draws the check page (REQ-003) |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | Modify | `ct io_12_` prints at least `1` (REQ-001) |
| `.skilled/crates/bots-tui/tests/panes.rs` | Modify | `ct io_25_` prints at least `1` (REQ-002) |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | `ct io_33_` prints at least `1` (REQ-005) |
| `.skilled/crates/bots-tui/README.md` | Modify | The README key table lists each new key |
| `.skilled/crates/bots-tui/design/chat-mockups.md` | Modify | When a frame changes, with its 010 packet copy |
| `.skilled/bin/bots.cjs` | Modify | `bots chat <id> --list [--json]` is a read (D4) |
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | Modify | `--list --json` prints both names with their last message time (REQ-004) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Modify | `vt cli-chat.vitest.ts IO-33` prints `1` (REQ-004) |
| `.skilled/skills/system-skilled-bots/runtime/tests/conversation.vitest.ts` | Modify | `--list --json` prints both names with their last message time (REQ-004) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modify | The contract holds the `--list --json` shape (REQ-004) |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/design/key-map-delta.md` | Create | The delta is superseded by the parity key map (Q042, REQ-006) |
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
| REQ-002 | IO-25 | Typing `/pb-` on Activity draws only rows whose bot id contains `pb-` | `ct io_25_` prints at least `1` |
| REQ-003 | IO-30 | A repository with no bot draws the check page | `ct io_30_` prints at least `1` |
| REQ-004 | IO-33 | After two named conversations exist, `--list --json` prints both names with their last message time | `vt cli-chat.vitest.ts IO-33` prints `1` |
| REQ-005 | IO-33 | The chat tab picks a conversation | `ct io_33_` prints at least `1` |
| REQ-006 | IO-25 | The parity key map of `016.004` is approved, and 009's delta is superseded by it (Q042) | `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1` |
| REQ-007 | IO-33 | `bots chat <id> --list` is a read and stays open inside a bot run (D4) | V-012 in `acceptance-criteria.md` prints nothing (it prints `1` today) |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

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
- **SC-007**: The approved parity key map row is present in `016.004`'s `design/key-map.md`, and 009's delta is superseded by it (Q042).
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` merged | This child cannot start | The wave waits for the merge |
| Dependency | `018.007` merged | This child cannot start | The wave waits for the merge |
| Dependency | `018.008` merged | This child cannot start | The wave waits for the merge |
| Dependency | `016.004` approved | This child cannot start, because its screen work follows the approved Claude Code parity key map and interaction spec | The wave waits until the parity key map is approved |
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
- Failure path: `016.004`'s `design/key-map.md` is missing today, so REQ-006's check prints nothing until the map holds the approved row (REQ-006).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 25/25 | Files: 18, LOC: about 990, Systems: 3, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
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


