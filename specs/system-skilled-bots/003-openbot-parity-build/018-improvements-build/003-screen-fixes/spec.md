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
| **Status** | Draft |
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

**Scope Boundary**: The eleven deferred screen findings, so the screen holds its place and never draws wrong data. The rows are IO-06, IO-16 and IO-32.

**Dependencies**:
- 018.017, the architecture map, which builds first and shows every connection this child adds, and 018.001, because the crate order and the `channel-whatsapp.ts` order come from it.
- 016.004, the approved Claude Code parity key map and interaction spec, which this child's screen work follows.

**Deliverables**:
- `$CR/src/state.rs`, `cli.rs`, `model.rs`, `theme.rs`, `view/panes.rs`, `view/overlay.rs`, `view/mod.rs` and `view/footer.rs`, the eight crate source files the picker, the `--ascii` bytes, the payload error and the frame parts land in.
- `$CR/tests/chat.rs`, `answer_flow.rs` and `panes.rs`, the three crate tests that hold the `io_06_`, `io_16_` and `io_32_` rows.
- `$CR/README.md`, whose flags table lists all five flags.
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

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-06 | Fix the chat tab's four deferred defects: caret, picker window, picker keyed by bot id, send pinned to its conversation | High | S | 6 |
| IO-16 | Give every screen failure a next step and never draw wrong data: a re-run line after a timed-out answer, a cancelled read not shown as a timeout, no foreign rows on the first poll, a broken payload shown as an error | Medium | S | 21 |
| IO-32 | Serve small and plain terminals and fix the doc drift: frame between the size floor and the mockup size, a true `--ascii`, all five flags in the README, the stale WhatsApp comment | Low | S | 47 |

### Decisions

| D | Decision |
|---|---|
| D1 | No key is added |
| D2 | The picker selects by bot id. An in-flight send stays bound to the bot and conversation it was sent to |
| D3 | A payload without its envelope key is an error, never an empty list. A read cancelled at quit is not a timeout. The first poll draws no other checkout's rows |
| D4 | `--ascii` draws only bytes below 0x80. It follows the approved parity key map and interaction spec of `016.004` |
| D5 | A frame fixture changes only when a finding requires it, and then the packet copy changes in the same commit |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- Adding a key, because no key is added
- A frame fixture change that no finding requires, because a frame fixture changes only when a finding requires it, and then the packet copy changes in the same commit

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The picker selects by bot id, and an in-flight send stays bound to its bot and conversation |
| `.skilled/crates/bots-tui/src/cli.rs` | Modify | `--ascii` draws only bytes below 0x80 |
| `.skilled/crates/bots-tui/src/model.rs` | Modify | A payload without its envelope key is an error, never an empty list |
| `.skilled/crates/bots-tui/src/theme.rs` | Modify | `--ascii` draws only bytes below 0x80 |
| `.skilled/crates/bots-tui/src/view/panes.rs` | Modify | The picker windows and the composer places the cursor |
| `.skilled/crates/bots-tui/src/view/overlay.rs` | Modify | A timed-out answer draws the exact `bots answer` command to re-run |
| `.skilled/crates/bots-tui/src/view/mod.rs` | Modify | No frame part hides between 24 by 8 and 80 by 24 |
| `.skilled/crates/bots-tui/src/view/footer.rs` | Modify | The re-run line after a timed-out answer |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | The `io_06_` tests |
| `.skilled/crates/bots-tui/tests/answer_flow.rs` | Modify | The `io_16_` tests |
| `.skilled/crates/bots-tui/tests/panes.rs` | Modify | The `io_32_` tests |
| `.skilled/crates/bots-tui/README.md` | Modify | The flags table lists all five flags |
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
| REQ-006 | IO-32 | F041: the README flags table lists all five flags | V-006 in `acceptance-criteria.md` prints `5` (it prints `2` today) |
| REQ-007 | IO-32 | The stale comment is gone | `rg -c 'This build sends nothing' $RT/lib/channel-whatsapp.ts` prints nothing (it prints `1` today) |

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
- **SC-007**: The README flags table lists all five flags.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 018.017 and 018.001 merged | The child cannot start, because 018.017 is the architecture map, which builds first and shows every connection this child adds, and 018.001 owns `view/overlay.rs`, `keys.rs` and `channel-whatsapp.ts` in file order | The child waits until 018.017 and 018.001 have merged |
| Dependency | 016.004 approved | The child cannot start, because its screen work follows the approved Claude Code parity key map and interaction spec | The child waits until the parity key map is approved |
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
| Scope | 20/25 | Thirteen files across the screen crate and one runtime comment, about 270 lines with tests, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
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
