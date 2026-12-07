---
title: "Feature Specification: Phase 1: trust-gates"
description: "Only a roster actor starts a run from a chat, event text reaches a bot as untrusted data, and the approval overlay shows the whole question."
trigger_phrases:
  - "trust gates"
  - "phase 1 trust gates"
  - "roster gate and untrusted prompts"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: trust-gates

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
| **Phase** | 1 of 19 |
| **Predecessor** | None |
| **Successor** | `002-cli-clarity` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: Three paths by which someone other than the operator can shape a run, or an operator can approve unread. The rows are IO-02, WF-01 and IO-01, and the parity rows UI-05, UI-03 and UI-04.

**Dependencies**:
- 018.017, the architecture map, which builds first and shows every connection this child adds, and 017 merged.
- 016.004, the approved Claude Code parity key map and interaction spec, which this child's screen work follows. It merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is").

**Deliverables**:
- `$RT/lib/channel-link.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts`, `channel-signal.ts`, `dispatch.ts` and `request-record.ts`, the seven runtime files the gate, the label and the allow-list land in.
- The four runtime tests `channel-link`, `channel-conformance`, `dispatch` and `request-record`, one named test per row.
- `$CR/src/view/overlay.rs`, `$CR/src/keys.rs`, `$CR/src/state.rs` and `$CR/tests/answer_flow.rs`, the prompt's numbered list, its typed-answer row and its wrap and scroll, with the `io_01_`, `ui_05_`, `ui_03_` and `ui_04_` tests.
- `$P/contracts/prompt-sections.md`, which names `REQUEST_UNTRUSTED_LABEL`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Three paths let someone other than the operator shape a run, or let an operator approve unread. A chat line from an actor the roster no longer holds can still start a run, and an unlink leaves its pending link code behind. Event text reaches a bot as if the operator had written it, and the approval overlay draws a long question and its options without wrapping or scrolling, so the operator can approve what they never read.

### Purpose
Only a roster actor starts a run from a chat, event text reaches a bot as untrusted data, and the approval overlay shows the whole question.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ rg -n 'enqueueFromCheckout\(' $RT/lib/channel-*.ts
.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:545:          const queued = enqueueFromCheckout(
.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:484:          const queued = enqueueFromCheckout(
.skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts:456:          const queued = enqueueFromCheckout(
.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:549:          const queued = enqueueFromCheckout(
.skilled/skills/system-skilled-bots/runtime/lib/channel-terminal.ts:357:    const queued = enqueueFromCheckout(
exit=0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-02: Gate chat-started runs on the roster, drop pending link codes on unlink and lock roster writes
- WF-01: Wrap event-sourced request prompts as untrusted data and render only allow-listed event fields into them
- IO-01: Wrap and scroll the approval overlay's question and options, so nothing is approved unread
- UI-05, UI-03 and UI-04: the prompt's numbered list with a `❯` cursor, its `Type an answer…` row and its wrap and scroll, as section 8 step 1 of `016.004`'s `design/interaction-spec.md` assigns them

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-02 | Gate chat-started runs on the roster, drop pending link codes on unlink and lock roster writes | High | S | 1 |
| WF-01 | Wrap event-sourced request prompts as untrusted data and render only allow-listed event fields into them | High | S | 2 |
| IO-01 | Wrap and scroll the approval overlay's question and options, so nothing is approved unread | High | S | 3 |

### UI rows

The parity rows this child builds, in the order section 8 step 1 of `016.004`'s `design/interaction-spec.md` lands them. Each rule is in section 7 of that file and each key in `016.004`'s `design/key-map.md`. UI-03 and UI-04 build on the list of UI-05.

| Row | Rule | Key map | Files |
|-----|------|---------|-------|
| UI-05 | Both shapes draw one numbered list. `Up` and `Down` move a `❯` cursor that starts on no row, `Enter` picks the row under it, `1` to `9` pick by position and `y`, `n` and `t` stay as shortcuts | New `Up`, `Down` and `Enter` in `overlay`, list mode. `1` to `9` now pick in both shapes | `keys.rs`, `state.rs` and `view/overlay.rs` |
| UI-03 | Every prompt list ends with `Type an answer…`. Picking it, or pressing `t`, opens the text mode, and a typed line sends with scope once | `t` in `overlay` is now bound in both shapes | `keys.rs`, `state.rs` and `view/overlay.rs` |
| UI-04 | Prompt text wraps at word breaks to the panel width. `PgUp` and `PgDn` move the view by its own height, and hidden lines are counted as `↑n` and `↓n`. A row past the ninth is reached with the cursor | New `PgUp` and `PgDn` in `overlay` | `keys.rs` and `view/overlay.rs` |

### Decisions

| D | Decision |
|---|---|
| D1 | `mayStartFromChat` in `channel-link.ts` decides whether a linked chat may start a run. Every `enqueueFromCheckout(` call in the four chat transports, Telegram, Slack, WhatsApp and Signal, calls it first. A refusal queues nothing and sends `M24`, or `M17` when the host has no roster. `channel-terminal.ts:357` also calls `enqueueFromCheckout(`, and it is not gated, because its actor is the OS user, which is the operator. Amended 2026-11-30 by the operator's answer recorded as Q044 in the parent decision-record: a refused run start sends the start-specific `M24` instead of `M14`, which stays for answers, and a host with no roster sends `M17`. |
| D2 | `unlinkChannel` removes the channel's pending link code. A lockout stays |
| D3 | Roster writes hold the lock that `links.json` writes hold |
| D4 | `REQUEST_UNTRUSTED_LABEL` in `dispatch.ts` wraps the request text of every queued request whose `source` is not `answer`. Its wording copies the second sentence of `MEMORY_LABEL` |
| D5 | `renderEventFields(fields, allowList)` in `request-record.ts` is the only way an event field reaches a prompt |
| D6 | Superseded on 2026-11-30 by section 7 of `016.004`'s `design/interaction-spec.md`, which finds that the prompt's context binds no movement key today, so UI-04 adds `PgUp` and `PgDn`. The prompt builds UI-05, UI-03 and UI-04 in that order and binds only the keys `016.004`'s `design/key-map.md` lists for them: `Up`, `Down` and `Enter` in list mode, `1` to `9` in both shapes, `t` on a choice item too, plus `PgUp` and `PgDn`. The crate unit opens on that map's Approved row |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- Gating `channel-terminal.ts:357`, which also calls `enqueueFromCheckout(` and is not gated, because its actor is the OS user, which is the operator
- Removing a lockout on unlink, because a lockout stays
- A prompt key that `016.004`'s `design/key-map.md` does not list for UI-05, UI-03 and UI-04

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts` | Modify | `mayStartFromChat`, the pending code drop on unlink and the roster lock |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts` | Modify | Calls the gate before `enqueueFromCheckout(` |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts` | Modify | Calls the gate before `enqueueFromCheckout(` |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts` | Modify | Calls the gate before `enqueueFromCheckout(` |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts` | Modify | Calls the gate before `enqueueFromCheckout(` |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Modify | `REQUEST_UNTRUSTED_LABEL` around the request text |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | Modify | `renderEventFields` as the only path an event field takes |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts` | Modify | The IO-02 gate, unlink and roster lock tests |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts` | Modify | The IO-02 transport conformance test |
| `.skilled/skills/system-skilled-bots/runtime/tests/dispatch.vitest.ts` | Modify | The WF-01 label test |
| `.skilled/skills/system-skilled-bots/runtime/tests/request-record.vitest.ts` | Modify | The WF-01 allow-list test |
| `.skilled/crates/bots-tui/src/view/overlay.rs` | Modify | Draws the numbered list with its `❯` cursor and `Type an answer…` row, wraps to the panel width and scrolls |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The prompt keys of UI-05, UI-03 and UI-04: `Up`, `Down`, `Enter`, `1` to `9`, `t`, `PgUp` and `PgDn` |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The prompt's cursor and the row a digit or `Enter` picks |
| `.skilled/crates/bots-tui/tests/answer_flow.rs` | Modify | The `io_01_`, `ui_05_`, `ui_03_` and `ui_04_` tests |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md` | Modify | Names `REQUEST_UNTRUSTED_LABEL` |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | IO-02 | A chat line from an actor removed from the roster queues no request and is answered with `M24`, or `M17` when the host has no roster | `vt channel-link.vitest.ts IO-02` prints `1` |
| REQ-002 | IO-02 | Every transport that queues a chat run calls the gate | `vt channel-conformance.vitest.ts IO-02` prints `1` |
| REQ-003 | IO-02 | Unlink drops the pending code, and two roster writes at once both land | `vt channel-link.vitest.ts "IO-02 unlink"` and `vt channel-link.vitest.ts "IO-02 roster lock"` each print `1` |
| REQ-004 | WF-01 | The composed prompt of a queued request with source `clickup` holds the label around the request text, and one with source `answer` does not | `vt dispatch.vitest.ts WF-01` prints `1` |
| REQ-005 | WF-01 | A field off the allow-list never appears in the rendered text | `vt request-record.vitest.ts WF-01` prints `1` |
| REQ-006 | IO-01 | A 400-character question draws every word at 80 by 24, long options wrap, and the last option is reachable | `ct io_01_` prints at least `1` |
| REQ-007 | WF-01 | The prompt contract names the label | `rg -c 'REQUEST_UNTRUSTED_LABEL' $P/contracts/prompt-sections.md` prints `1` |
| REQ-008 | UI-05 | Both prompt shapes draw one numbered list with a `❯` cursor that starts on no row, so `Enter` pressed twice from the inbox opens the item and sends no answer, and a digit picks the shown row at that position in both shapes | `ct ui_05_` prints at least `1`. It fails today, because no `ui_05_` test exists |
| REQ-009 | UI-03 | A choice item at 80 by 24 ends its list with `Type an answer…` and draws `t type` in its footer, and a typed line sends with scope once | `ct ui_03_` prints at least `1`. It fails today, because no `ui_03_` test exists |
| REQ-010 | UI-04 | A 400-character question draws every word at 80 by 24 and the last of twelve options can be picked. `PgUp` and `PgDn` move the view by its own height, with hidden lines counted as `↑n` and `↓n` | `ct ui_04_` prints at least `1`. It fails today, because no `ui_04_` test exists |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every row has a named test and every one of those tests passes.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: The screen crate's format check, lint and tests pass.
- **SC-004**: Each write verb is refused `child-write-refused` inside a bot run.
- **SC-005**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-006**: One Fable medium review records a pass and no open failure.
- **SC-007**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 018.017 and 017 merged | The child cannot start, because 018.017 is the architecture map, which builds first and shows every connection this child adds, and 017 is the other dependency the 018 plan names | The child waits until 018.017 and 017 have merged |
| Dependency | 016.004 approved | The child cannot start, because its screen work follows the approved Claude Code parity key map and interaction spec | Met: 016.004 merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is") |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | The prompt's new keys | Med | The keys are the ones `016.004`'s `design/key-map.md` lists for UI-05, UI-03 and UI-04. A key it does not list stops the worker and is raised against that map |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: A 400-character question draws every word at 80 by 24, because the overlay wraps to the panel width and the last option stays reachable.

### Security
- **NFR-S01**: A chat line from an actor removed from the roster queues no request and is answered with `M24`, or `M17` when the host has no roster, and the `enqueueFromCheckout(` call at `channel-terminal.ts:357` stays ungated because its actor is the OS user.

### Reliability
- **NFR-R01**: Two roster writes at once both land, because roster writes hold the lock that `links.json` writes hold.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: REQ-005, an event whose fields are all off the allow-list renders no field text, so the prompt holds only the label and the request text.
- Maximum input: REQ-006, a 400-character question draws every word at 80 by 24, long options wrap and the last option is reachable.
- Failure path: REQ-001, a chat line from an actor removed from the roster queues no request and is answered with `M24`, or `M17` when the host has no roster.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 19/25 | Fifteen files across the runtime lib, the screen crate and the prompt contract, about 270 lines with tests, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
| Risk | 14/25 | A roster gate on four transports, a label on every queued prompt and a prompt list that binds the keys the parity key map lists for UI-05, UI-03 and UI-04 |
| Research | 4/20 | The measured checks hold the measurements, and the overlay's existing key bindings are the only read outside the docs |
| Multi-Agent | 6/15 | Three Vibe workers in W20 and two in W2 |
| Coordination | 3/15 | Two dependencies, 018.017 and 017 merged |
| **Total** | **46/100** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
<!-- /ANCHOR:questions -->

---
