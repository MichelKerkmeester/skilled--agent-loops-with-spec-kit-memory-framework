---
title: "Tasks: Phase 4: channel-history-system"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "channel history system tasks"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: channel-history-system

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`L` is `.skilled/skills/system-skilled-bots/runtime/lib`. `T` is `.skilled/skills/system-skilled-bots/runtime/tests`. `RT` is `.skilled/skills/system-skilled-bots/runtime`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Write the design as ADRs (`decision-record.md`). Verify: `rg -c '^## ADR-' decision-record.md` prints 11.
- [ ] T002 Confirm `003-runtime-faults` is merged into the lane's base (`git log`). Verify: `git log --oneline --grep 003-runtime-faults -1` prints its merge.
- [ ] T003 Capture the baseline (`RT`). Verify: `suite-lock.sh` run of `npm test` prints the passed count, recorded in `goal.md` section 4.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T004 Red: one case per network transport sends two messages and asserts the second block holds the first and its reply (`T/channel-transports.vitest.ts`). Verify: the four cases fail with one `<human>` line, output saved to `evidence/red-transports.txt`.
- [ ] T005 Red: drain order case `h1, h2, b1` renders `h1, b1, h2` for `h2` and leaves out `h3` (`T/queued-run.vitest.ts`). Verify: fails today, output saved.
- [ ] T006 Add the channel conversation id function (`L/conversation.ts`, ADR-001). Verify: unit cases for sanitizing, the hash and a thread pass.
- [ ] T007 Add the dispatch render with the target last, the cut note and speaker names (`L/conversation.ts`, ADR-003, ADR-004, ADR-009). Verify: render cases pass.
- [ ] T008 Render in the drain before `run(...)`; skip the reply when the message is gone (`L/request-drain.ts`). Verify: T005 turns green.
- [ ] T009 [P] Telegram: topic thread inbound, append path, threaded delivery, `/reset` (`L/channel-telegram.ts`). Verify: its T004 case turns green.
- [ ] T010 [P] Slack: `thread_ts` inbound, append path, threaded delivery, `/reset` (`L/channel-slack.ts`). Verify: its T004 case turns green.
- [ ] T011 [P] Signal: append path, `/reset` (`L/channel-signal.ts`). Verify: its T004 case turns green.
- [ ] T012 [P] WhatsApp: append path, `/reset` (`L/channel-whatsapp.ts`). Verify: its T004 case turns green.
- [ ] T013 Terminal on the render-at-dispatch rule (`L/channel-terminal.ts`). Verify: the existing terminal and cli-chat cases stay green.
- [ ] T014 [P] Remove and search functions (`L/conversation.ts`, ADR-006 to ADR-008). Verify: unit cases pass, including a sibling file surviving a remove.
- [ ] T015 [P] `bots chat` flags `--reset`, `--delete`, `--prune --older-than <days>`, `--search` and the channel column (`.skilled/bin/bots.cjs`). Verify: cli-chat cases pass, `--prune` with no value exits 2.
- [ ] T016 Isolation tests: two chats of one bot, two identities with one chat id (`T/conversation.vitest.ts`, ADR-010). Verify: both pass.
- [ ] T017 Reset keeps memory: memory file bytes unchanged after `/reset` and `--reset` (`T/channel-transports.vitest.ts`). Verify: passes.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T018 Full suite and typecheck through `suite-lock.sh` (`RT`). Verify: exit 0, count against the T003 baseline.
- [ ] T019 Test conversation per transport, several turns referring back (`manual-testing-playbook/conversations/`). Verify: validator prints `violations=0`.
- [ ] T020 Playbook scenarios for reset, listing, search and retention (`manual-testing-playbook/conversations/`). Verify: validator prints `violations=0`.
- [ ] T021 Run every new scenario with the stub and with pi GLM 5.3 Flash through a pi-worker DeepSeek worker in a clean tmux session (`evidence/scenario-runs.md`). Verify: one row per scenario and executor, no FAIL.
- [ ] T022 Docs: ARCHITECTURE chat flow, USER-GUIDE chat sections, feature catalog (`ARCHITECTURE.md`, `USER-GUIDE.md`, `feature-catalog/conversations/`). Verify: `rg -n 'render' ARCHITECTURE.md` names the dispatch render and `rg -n -- '--search' USER-GUIDE.md` prints a line.
- [ ] T023 Rerun the Measured Behavior command. Verify: `appendMessage=1` or more for all four network transports.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] `evidence/scenario-runs.md` holds a stub and an external PASS row per new scenario
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Decisions**: See `decision-record.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A blocked task is marked `[B]` with its blocker named in `goal.md` section 4.
<!-- /ANCHOR:protocol -->

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md (`spec.md` section 4)
- [x] CHK-002 [P0] Technical approach defined in plan.md and decision-record.md
- [ ] CHK-003 [P1] `003-runtime-faults` merged into the lane base (T002)
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] `npm run typecheck` exits 0
- [ ] CHK-011 [P0] `npm test` prints no unexpected warning lines
- [ ] CHK-012 [P1] Every refusal returns a named reason, never a throw on the inbound path
- [ ] CHK-013 [P1] New functions sit beside their neighbours in `conversation.ts`; no new module
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] Every acceptance row except the review row is Met with evidence
- [ ] CHK-021 [P0] Red output kept for T004 and T005
- [ ] CHK-022 [P1] Edge cases: reset between enqueue and dispatch, torn line, missing file
- [ ] CHK-023 [P1] `--prune` and `--delete` refusals exit 2 before any remove
<!-- /ANCHOR:testing -->

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-FIX-001 [P0] The finding (Fable 1.3) is class `cross-consumer`: four transports share one missing path.
- [ ] CHK-FIX-002 [P0] Same-class producers: `rg -n 'renderChannelBlock\('` in `L` lists exactly the four transports, all fixed.
- [ ] CHK-FIX-003 [P0] Consumers of `conversationId` and the render inventoried (plan.md affected surfaces).
- [ ] CHK-FIX-004 [P0] Path cases for the id: `..`, `/`, a leading `-`, `group:` and `+` all produce a safe segment.
- [ ] CHK-FIX-005 [P1] Matrix axes and row count listed in `evidence/` before close.
- [ ] CHK-FIX-006 [P1] Hostile state: a conversation file that is a symlink or a directory is not read as a conversation.
- [ ] CHK-FIX-007 [P1] Evidence pinned to the fix SHA.
<!-- /ANCHOR:fix-completeness -->

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] A stored secret literal in a channel message is refused before the append on all four transports
- [ ] CHK-031 [P0] Every conversation id passes `isSafeSegment` before it reaches a path
- [ ] CHK-032 [P1] Only an approver may `/reset` a chat
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] Spec, plan, tasks and decision record agree
- [ ] CHK-041 [P1] Code comments state the why of the order rule and the reset fallback
- [ ] CHK-042 [P2] `ARCHITECTURE.md:528` no longer draws an append the code does not do
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] Temp files in scratch/ only
- [ ] CHK-051 [P1] scratch/ cleaned before completion
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 2/12 |
| P1 Items | 13 | 0/13 |
| P2 Items | 1 | 0/1 |

**Verification Date**: 2026-12-05 (design step)
<!-- /ANCHOR:summary -->

---
