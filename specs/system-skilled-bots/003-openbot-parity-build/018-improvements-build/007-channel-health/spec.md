---
title: "Feature Specification: Phase 7: channel-health"
description: "Keep channel listeners alive, show whether each is up, and print the channel signals an operator lacks."
trigger_phrases:
  - "channel health"
  - "phase 7 channel health"
  - "listener health and channel signals"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 7: channel-health

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

A channel listener dies with the machine it runs on, and nothing says whether it is up, how many prompts a chat is holding or who keeps trying to answer one. `bots schedule install listen:<channel>` now renders a kept-alive job through the existing plist renderer, `channel list`, `status` and the screen header print up-since or down, a group link prints one warning line, a queued chat message gets one receipt line before the run's reply and `channel list --json` carries `held` and `notApprover` with `lastAttemptAt`. The first goal criterion proves it: each of the five rows has a named test and the filtered vitest run prints `1`.

**Key Decisions**: D1 kept-alive job from the lease, D2 up-since or down everywhere, D3 one group link warning, D4 receipt line before the reply, D5 additive held and notApprover.

**Critical Dependencies**: `018.017`, `018.001` and `018.002`, all merged. `018.004` is file order only. It gates `status.ts`, the crate's `model.rs` and `bots.cjs`, and not this child's start.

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
| **Phase** | 7 of 19 |
| **Predecessor** | `006-declared-workflows` |
| **Successor** | `008-record-provenance` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 7** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: Listeners that survive a reboot and say whether they are up, plus the small channel signals an operator lacks. Rows: IO-13, IO-20, IO-10, IO-19, IO-35.

**Dependencies**:
- `018.017`: the architecture map, which builds first and shows every connection this child adds.
- `018.001`: the roster gate in `channel-link.ts` and the transports, in file order.
- `018.002`: the `--json` error object and `installer.ts`, in file order.
- `018.004`: file order only, on `status.ts`, the crate's `model.rs`, `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. This child's edits there wait for its merge, which parks T005, T006, T007 and T008. Nothing else waits.

**Deliverables**:
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `plist-render.ts`, `label.ts`, `channel.ts`, `channel-link.ts`, the four chat transports, `status.ts` and `.skilled/bin/bots.cjs`.
- `.skilled/crates/bots-tui/src/view/header.rs`, `model.rs` and a crate test.
- `status.json` in both fixture copies.
- The runtime tests `installer`, `channel-link`, `channel-conformance` and `cli-channel`.
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` and `refusals.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A channel listener dies with the machine it runs on, and nothing says whether it is up. An operator cannot see how many prompts a chat is holding, or who keeps trying to answer one. Linking a group chat gives no warning that it can receive a prompt it cannot answer, and a typed message gets no answer until the run replies.

### Purpose
Keep channel listeners alive, show whether each is up, and print the channel signals an operator lacks.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ rg -c listenLeaseFile $RT/lib/channel.ts
3
$ rg -c KeepAlive $RT/lib/plist-render.ts
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-13: Keep channel listeners alive with a launchd job per listener and show listener health from the listen lease
- IO-20: Warn at link time that a group chat can receive a prompt it cannot answer
- IO-10: Print the count of prompts a chat is holding in `bots channel list`, from the index the verb already reads
- IO-19: Answer a typed chat message at once with "received, run started", and a typing action where the platform has one
- IO-35: Carry the who-keeps-trying counts in `channel list --json`, with the time of the last attempt

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-13 | Keep channel listeners alive with a launchd job per listener and show listener health from the listen lease | High | M | 11 |
| IO-20 | Warn at link time that a group chat can receive a prompt it cannot answer | Medium | S | 24 |
| IO-10 | Print the count of prompts a chat is holding in `bots channel list`, from the index the verb already reads | Medium | S | 29 |
| IO-19 | Answer a typed chat message at once with "received, run started", and a typing action where the platform has one | Medium | S | 31 |
| IO-35 | Carry the who-keeps-trying counts in `channel list --json`, with the time of the last attempt | Low | S | 54 |

### Decisions

| D | Decision |
|---|---|
| D1 | `bots schedule install listen:<channel>` renders a kept-alive job through the existing plist renderer. No new store: health is read from the listen lease |
| D2 | `channel list`, `status` and the screen header print up-since or down |
| D3 | Completing a link from a group prints one warning line. No rule changes |
| D4 | A queued chat message gets one receipt line before the run's reply. A typing action is sent only where the platform has one |
| D5 | `held` and `notApprover` with `lastAttemptAt` are additive |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- No new store: health is read from the listen lease (D1)
- No rule changes (D3)

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Modify | `schedule install listen:<channel>` renders a kept-alive job (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` | Modify | `parseLabel` accepts the listener job's label as its own kind, so the installer reads it and the bot sweep skips it (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts` | Modify | The plist holds `KeepAlive` (REQ-002) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts` | Modify | Health is read from the listen lease (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts` | Modify | A group link prints one warning line (D3) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts`, `channel-telegram.ts`, `channel-signal.ts` and `channel-whatsapp.ts` | Modify | The receipt line is queued before the reply (D4) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Modify | Prints up-since or down (D2) |
| `.skilled/bin/bots.cjs` | Modify | `channel list --json` carries `held` and `notApprover` (D5) |
| `.skilled/crates/bots-tui/src/view/header.rs` | Modify | The header draws the listener state (REQ-003) |
| `.skilled/crates/bots-tui/src/model.rs` | Modify | The model carries the listener state the header draws (REQ-003) |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | Modify | The header draws the listener state (REQ-003) |
| `.skilled/crates/bots-tui/tests/fixtures/payloads/status.json` and `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json` | Modify | Both copies carry the additive listener state the header draws (REQ-003) |
| `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts` | Modify | `vt installer.vitest.ts IO-13` (REQ-002) |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts` | Modify | `vt channel-link.vitest.ts IO-20` (REQ-004) |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts` | Modify | `vt channel-conformance.vitest.ts IO-19` (REQ-006) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts` | Modify | `vt cli-channel.vitest.ts IO-13`, `IO-10` and `IO-35` (REQ-001, REQ-005, REQ-007) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modify | The additive `held` and `notApprover` fields (D5) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Modify | No rule changes (D3) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | IO-13 | With no listener, `bots channel list --json` reports `listener: down` | `vt cli-channel.vitest.ts IO-13` prints `1` |
| REQ-002 | IO-13 | `schedule install listen:telegram` renders a plist with `KeepAlive`, and uninstall removes it | `vt installer.vitest.ts IO-13` prints `1` |
| REQ-003 | IO-13 | The header draws the listener state | `ct io_13_` prints at least `1` |
| REQ-004 | IO-20 | Linking a group prints the warning, a direct chat prints none | `vt channel-link.vitest.ts IO-20` prints `1` |
| REQ-005 | IO-10 | A chat with one open prompt prints a held line and a `held` count | `vt cli-channel.vitest.ts IO-10` prints `1` |
| REQ-006 | IO-19 | Every transport queues the receipt before the reply | `vt channel-conformance.vitest.ts IO-19` prints `1` |
| REQ-007 | IO-35 | After two refused answers, the JSON holds that actor with count 2 and a last attempt time | `vt cli-channel.vitest.ts IO-35` prints `1` |

Each `vt` check prints `1`.

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Each of the five rows has a named test and the filtered runtime run passes.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: The screen crate's format check, lint and tests pass.
- **SC-004**: Each write verb is refused `child-write-refused` inside a bot run marker.
- **SC-005**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-006**: The phase review records a Fable medium pass and no open failure.
- **SC-007**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` | The architecture map, which builds first and shows every connection this child adds | It merges first, in file order |
| Dependency | `018.001` | This child cannot start until 018.001 has merged | It merges first, in file order |
| Dependency | `018.002` | The additive `held` and `notApprover` fields wait on its `--json` work | It merges first, in file order |
| Dependency | `018.004` | File order only, on `status.ts`, the crate's `model.rs`, `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. One owner writes at a time | This child opens before it merges and parks T005, T006, T007 and T008 until it has |
| Risk | The CI design guard diffs the crate fixtures against their packet copies | Med | Change both `status.json` copies in one commit, because `.github/workflows/bots-runtime.yml:180-189` diffs them |
| Risk | Additive JSON without a contract bump | High | Re-run `rg deny_unknown_fields $CR/src`, which prints nothing today, so 018 D6 holds |
| Risk | `bots.cjs` has twelve owners across W21 to W33 | High | One wave each, and a held runtime unit holds every later one |
| Risk | A Vibe worker invents a line or flag | Med | Z2 and each child's row tests, with briefs that name the exact REQ text |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A: the plan sets no timing limit, and each change adds one output line or one JSON field.

### Security
- **NFR-S01**: N/A: the plan adds no credential, no network bind and no new permission.

### Reliability
- **NFR-R01**: The listener job carries `KeepAlive`, so a listener survives a reboot (REQ-002).

---

## 8. EDGE CASES

- Empty input: With no listener, `bots channel list --json` reports `listener: down` (REQ-001).
- Maximum input: After two refused answers, the JSON holds that actor with count 2 and a last attempt time (REQ-007).
- Failure path: `schedule uninstall listen:telegram` removes the kept-alive plist (REQ-002).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 24/25 | Files: 17 rows, LOC: about 660, Systems: 3 |
| Risk | 20/25 | Auth: N, API: Y, Breaking: N, Decisions: 5 |
| Research | 4/20 | No task reads outside the repository docs |
| Multi-Agent | 12/15 | Workstreams: 4, Waves: 6 |
| Coordination | 12/15 | Dependencies: 3 |
| **Total** | **72/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | The CI design guard diffs the crate fixtures against their packet copies | M | M | Change both `status.json` copies in one commit, because `.github/workflows/bots-runtime.yml:180-189` diffs them |
| R-002 | Additive JSON without a contract bump | H | L | Re-run `rg deny_unknown_fields $CR/src`, which prints nothing today, so 018 D6 holds |
| R-003 | `bots.cjs` has twelve owners across W21 to W33 | H | M | One wave each, and a held runtime unit holds every later one |
| R-004 | A Vibe worker invents a line or flag | M | M | Z2 and each child's row tests, with briefs that name the exact REQ text |

---

## 11. USER STORIES

### US-001: Keep channel listeners alive (Priority: P0)

**As an** operator, **I want** channel listeners kept alive with a launchd job per listener and listener health shown from the listen lease, **so that** listeners survive a reboot and say whether they are up.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: Warn at link time (Priority: P1)

**As an** operator, **I want** a warning at link time that a group chat can receive a prompt it cannot answer, **so that** the small channel signals I lack are printed where I link.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-003: Print the held prompt count (Priority: P1)

**As an** operator, **I want** the count of prompts a chat is holding printed in `bots channel list`, **so that** the small channel signals I lack are printed where I list.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-004: Answer a typed message at once (Priority: P1)

**As an** operator, **I want** a typed chat message answered at once with "received, run started", **so that** the small channel signals I lack reach me before the run replies.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-005: Carry who-keeps-trying counts (Priority: P2)

**As an** operator, **I want** the who-keeps-trying counts carried in `channel list --json` with the time of the last attempt, **so that** the small channel signals I lack are readable in JSON.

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


