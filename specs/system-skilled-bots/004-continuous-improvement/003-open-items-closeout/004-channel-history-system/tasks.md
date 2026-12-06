---
title: "Tasks: Phase 4: channel-history-system"
description: "Three setup tasks, fourteen implementation tasks and twenty-two verification tasks that give each chat channel its own conversation with reset, delete, prune and search, from the ADRs to the isolation tests."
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
- [x] T002 Confirm `003-runtime-faults` is merged into the lane's base (`git log`). Verify: `git log --oneline --grep 003-runtime-faults -1` prints its merge. Evidence: `git merge --ff-only system-skilled-bots` fast-forwarded to `6e77014ed00`, 'Merge the close-out child 003 into system-skilled-bots'.
- [x] T003 Capture the baseline (`RT`). Verify: `suite-lock.sh` run of `npm test` prints the passed count, recorded in `goal.md` section 4. Evidence: baseline 81 files, 1674 passed on the committed code; typecheck exit 0; playbook validator scenarios=96 violations=0.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Red: one case per network transport sends two messages and asserts the second block holds the first and its reply (`T/channel-transports.vitest.ts`). Verify: the four cases fail with one `<human>` line, output saved to `evidence/red-transports.txt`. Evidence: `evidence/red-transports.txt`, 4 failed, each 'expected 1 to be 2'.
- [x] T005 Red: drain order case `h1, h2, b1` renders `h1, b1, h2` for `h2` and leaves out `h3` (`T/queued-run.vitest.ts`). Verify: fails today, output saved. Evidence: `evidence/red-drain-order.txt`, 2 failed.
- [x] T006 Add the channel conversation id function (`L/conversation.ts`, ADR-001). Verify: unit cases for sanitizing, the hash and a thread pass. Evidence: `channelConversationId` at `L/conversation.ts:122`; 'channel conversation id' cases pass.
- [x] T007 Add the dispatch render with the target last, the cut note and speaker names (`L/conversation.ts`, ADR-003, ADR-004, ADR-009). Verify: render cases pass. Evidence: `renderDispatchBlock` at `L/conversation.ts:657`, `cutNote` at `:628`; 'the dispatch render' cases pass.
- [x] T008 Render in the drain before `run(...)`; skip the reply when the message is gone (`L/request-drain.ts`). Verify: T005 turns green. Evidence: `promptAtDispatch` at `L/request-drain.ts:301`; both T005 cases green.
- [x] T009 [P] Telegram: topic thread inbound, append path, threaded delivery, `/reset` (`L/channel-telegram.ts`). Verify: its T004 case turns green. Evidence: `L/channel-telegram.ts:594` reset, `:606` store, `:681` topic, `:910` send thread; telegram case green.
- [x] T010 [P] Slack: `thread_ts` inbound, append path, threaded delivery, `/reset` (`L/channel-slack.ts`). Verify: its T004 case turns green. Evidence: `L/channel-slack.ts:602` reset, `:614` store, `:696` thread, `:991` send thread; slack case green.
- [x] T011 [P] Signal: append path, `/reset` (`L/channel-signal.ts`). Verify: its T004 case turns green. Evidence: `L/channel-signal.ts:465` reset, `:477` store; signal case green.
- [x] T012 [P] WhatsApp: append path, `/reset` (`L/channel-whatsapp.ts`). Verify: its T004 case turns green. Evidence: `L/channel-whatsapp.ts:499` reset, `:511` store; whatsapp case green.
- [x] T013 Terminal on the render-at-dispatch rule (`L/channel-terminal.ts`). Verify: the existing terminal and cli-chat cases stay green. Evidence: no edit needed in `L/channel-terminal.ts`: its key is `chat:msg-<stamp>`, so the drain renders it at dispatch; terminal and cli-chat cases green.
- [x] T014 [P] Remove and search functions (`L/conversation.ts`, ADR-006 to ADR-008). Verify: unit cases pass, including a sibling file surviving a remove. Evidence: `L/conversation.ts:941` remove, `:974` search, `:996` prune; 'remove, search and prune' cases pass, sibling survives.
- [x] T015 [P] `bots chat` flags `--reset`, `--delete`, `--prune --older-than <days>`, `--search` and the channel column (`.skilled/bin/bots.cjs`). Verify: cli-chat cases pass, `--prune` with no value exits 2. Evidence: `.skilled/bin/bots.cjs:437` checkChat, `:1143` search, `:1161` remove, `:1173` prune; 'chat history verbs' pass; `--prune` alone exits 2.
- [x] T016 Isolation tests: two chats of one bot, two identities with one chat id (`T/conversation.vitest.ts`, ADR-010). Verify: both pass. Evidence: 'isolation' describe in `T/conversation.vitest.ts`, both cases pass.
- [x] T017 Reset keeps memory: memory file bytes unchanged after `/reset` and `--reset` (`T/channel-transports.vitest.ts`). Verify: passes. Evidence: reset cases in `T/channel-transports.vitest.ts` and `T/cli-chat.vitest.ts` compare the memory file bytes; pass.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T018 Full suite and typecheck through `suite-lock.sh` (`RT`). Verify: exit 0, count against the T003 baseline. Evidence: `evidence/gates.txt`.
- [x] T019 Test conversation per transport, several turns referring back (`manual-testing-playbook/conversations/`). Verify: validator prints `violations=0`. Evidence: BOT-110 to BOT-113; validator scenarios=104 violations=0.
- [x] T020 Playbook scenarios for reset, listing, search and retention (`manual-testing-playbook/conversations/`). Verify: validator prints `violations=0`. Evidence: BOT-114 to BOT-117; validator violations=0.
- [x] T021 Run every new scenario with the stub and with pi GLM 5.3 Flash through a pi-worker DeepSeek worker in a clean tmux session (`evidence/scenario-runs.md`). Verify: one row per scenario and executor, no FAIL. Evidence: `evidence/scenario-runs.md`, 16 rows, all PASS.
- [x] T022 Docs: ARCHITECTURE chat flow, USER-GUIDE chat sections, feature catalog (`ARCHITECTURE.md`, `USER-GUIDE.md`, `feature-catalog/conversations/`). Verify: `rg -n 'render' ARCHITECTURE.md` names the dispatch render and `rg -n -- '--search' USER-GUIDE.md` prints a line. Evidence: `evidence/docs-lines.txt`.
- [x] T023 Rerun the Measured Behavior command. Verify: `appendMessage=1` or more for all four network transports. Evidence: `evidence/measured-behavior-after.txt`: each transport stores through `storeChannelMessage=1`, which calls `appendMessage` at `L/conversation.ts:835`; the literal `appendMessage=` count reads 0 (see goal.md deviations).

### Review r1 fixes

- [x] T024 Drain a conversation's lines in send order (`L/request-queue.ts` `listInboxInSendOrder`, `L/request-drain.ts`). Verify: 'chat lines drain in the order they were sent' red then green. Evidence: `evidence/r1/red-p1-order-and-midrun.txt`, `evidence/r1/green-targeted.txt`; BOT-117 turn 4.
- [x] T025 Check the asked message again before a reply is appended (`L/request-drain.ts` `appendReply`). Verify: 'a conversation cleared while its run works' red then green. Evidence: `evidence/r1/red-p1-order-and-midrun.txt`, `evidence/r1/green-targeted.txt`; BOT-114 turn 5.
- [x] T026 A run with a reply target tells only that target (`L/delivery.ts` `resolveDeliveryEntries`). Verify: 'tells only the chat that asked' red then green. Evidence: `evidence/r1/red-p2-1-delivery.txt`.
- [x] T027 A remove clears the blocks finished and quarantined requests kept (`L/conversation.ts` `clearKeptBlocks`). Verify: 'a remove also clears the blocks finished requests kept' red then green. Evidence: `evidence/r1/red-p2-2-5-6-conversation.txt`.
- [x] T028 Amend ADR-002 to the `<channel>:<platform id>` message id (`decision-record.md`). Verify: `rg -n 'msg-<channel>' decision-record.md` prints only the amendment note.
- [x] T029 A Slack reply under a post of this host keeps the chat conversation (`L/channel-queue.ts` `postedOutsideThread`, `L/channel-slack.ts`). Verify: red then green. Evidence: `evidence/r1/red-p2-4-slack-run-thread.txt`.
- [x] T030 `/reset@<name>` resets only for this host's own bot account (`L/conversation.ts` `resetCommand`, the four transports). Verify: unit and Telegram cases red then green. Evidence: `evidence/r1/red-p2-2-5-6-conversation.txt`, `evidence/r1/red-p2-4-5-transports.txt`.
- [x] T031 The channel column needs a stored message from that channel (`L/conversation.ts` `conversationChannel`, `.skilled/bin/bots.cjs` list). Verify: red then green. Evidence: `evidence/r1/red-p2-2-5-6-conversation.txt`.
- [x] T032 Evidence and doc nits: `evidence/measured-behavior-after.txt` count, USER-GUIDE `--search` wording and the four `chat` usage lines. Verify: `rg -n 'in any of the bot.s conversations' USER-GUIDE.md` prints a line.

### Review r2 fixes

- [x] T033 Hold a conversation's later requests while an earlier one is running, not yet due or deferred in the pass (`L/request-drain.ts`, `L/request-queue.ts` `requestConversation`). Verify: two 'never overtakes' cases red then green. Evidence: `evidence/r2/red-n1-n2-order.txt`, `evidence/r2/green-targeted.txt`; BOT-117 turn 5.
- [x] T034 Break a same-millisecond tie by the place of each message in the conversation file (`L/request-queue.ts` `listInboxInSendOrder`, `L/request-drain.ts` `messagePosition`). Verify: red then green. Evidence: `evidence/r2/red-n1-n2-order.txt`.
- [x] T035 Carry the reply target and the asked message on a parked chat run's item and resume, and check the message before a resume reply (`L/needs-you.ts`, `L/runner.ts`, `L/answer.ts`, `L/request-drain.ts`). Verify: 'a resumed chat run' red then green. Evidence: `evidence/r2/red-n3-n4-delivery.txt`.
- [x] T036 Keep `onFailure` targets for a failed chat run (`L/delivery.ts`). Verify: red then green. Evidence: `evidence/r2/red-n3-n4-delivery.txt`.
- [x] T037 Append a reply without the create flag (`L/conversation.ts` `appendMessage`, `L/request-drain.ts`). Verify: red then green. Evidence: `evidence/r2/red-n5-append.txt`.
- [x] T038 Stale references: BOT-114 triage names `resetCommand`, AC-010 cites `conversation.ts:811`. Verify: `rg -n isResetCommand .skilled/skills/system-skilled-bots` prints nothing.

### Review r3 fix

- [x] T039 Hold a conversation when its request is retried or another drain claims it first (`L/request-drain.ts`). Verify: 'a request that leaves the pass early still holds its conversation' red then green. Evidence: `evidence/r3/red-r3-1-hold.txt`, `evidence/r3/green-targeted.txt`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] `evidence/scenario-runs.md` holds a stub and an external PASS row per new scenario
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
- [x] CHK-003 [P1] `003-runtime-faults` merged into the lane base (T002). Evidence: `6e77014ed00` merge on the lane base
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `npm run typecheck` exits 0. Evidence: `evidence/gates.txt` tc-exit=0
- [x] CHK-011 [P0] `npm test` prints no unexpected warning lines. Evidence: `evidence/gates.txt`
- [x] CHK-012 [P1] Every refusal returns a named reason, never a throw on the inbound path. Evidence: `storeChannelMessage` returns `refused` with a reply; no throw on the inbound path
- [x] CHK-013 [P1] New functions sit beside their neighbours in `conversation.ts`; no new module. Evidence: all new functions in `conversation.ts`, `channel-queue.ts` and `bots.cjs`; no new runtime module (the stand-in is a test fixture)
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every acceptance row except the review row is Met with evidence. Evidence: acceptance-criteria.md AC-001 to AC-012 Met, the review row after r3 PASS
- [x] CHK-021 [P0] Red output kept for T004 and T005. Evidence: `evidence/red-transports.txt`, `evidence/red-drain-order.txt`
- [x] CHK-022 [P1] Edge cases: reset between enqueue and dispatch, torn line, missing file. Evidence: cleared-message fallback in `T/queued-run.vitest.ts`; torn line and missing file in `T/conversation.vitest.ts`
- [x] CHK-023 [P1] `--prune` and `--delete` refusals exit 2 before any remove. Evidence: BOT-116 runs: four refusals exit 2 with the file count still 3
<!-- /ANCHOR:testing -->

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] The finding (Fable 1.3) is class `cross-consumer`: four transports share one missing path.. Evidence: all four transports moved to `storeChannelMessage`
- [x] CHK-FIX-002 [P0] Same-class producers: `rg -n 'renderChannelBlock\('` in `L` lists exactly the four transports, all fixed.. Evidence: `renderChannelBlock` had exactly the four transport callers; all four moved off it and the function was removed (`evidence/measured-behavior-after.txt`)
- [x] CHK-FIX-003 [P0] Consumers of `conversationId` and the render inventoried (plan.md affected surfaces).. Evidence: consumers: the drain (`promptAtDispatch`, `appendReply`), delivery (`splitChatThread`), the send queue (`chatThreadId`), `bots chat --list`
- [x] CHK-FIX-004 [P0] Path cases for the id: `..`, `/`, a leading `-`, `group:` and `+` all produce a safe segment.. Evidence: 'is readable, hashed and a safe segment for every hostile chat id' covers `..`, `../x`, `a/b`, `-100123`, `group:`, `+`, empty and 200 chars
- [x] CHK-FIX-005 [P1] Matrix axes and row count listed in `evidence/` before close.. Evidence: axes: 4 network transports x {second message, reset, refusal, redelivery} plus 2 thread cases; playbook 8 scenarios x 2 executors = 16 rows
- [x] CHK-FIX-006 [P1] Hostile state: a conversation file that is a symlink or a directory is not read as a conversation.. Evidence: 'reads a link or a folder planted at a conversation path as nothing at dispatch'
- [x] CHK-FIX-007 [P1] Evidence pinned to the fix SHA.. Evidence: evidence pinned to the handoff commit named in implementation-summary.md
<!-- /ANCHOR:fix-completeness -->

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] A stored secret literal in a channel message is refused before the append on all four transports. Evidence: 'reset, refusal and redelivery on every transport' secret cases
- [x] CHK-031 [P0] Every conversation id passes `isSafeSegment` before it reaches a path. Evidence: `channelConversationId` output passes `isSafeSegment`; `conversationFile` checks every id
- [x] CHK-032 [P1] Only an approver may `/reset` a chat. Evidence: mallory non-approver `/reset` case: nothing removed
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan, tasks and decision record agree. Evidence: deviations recorded in goal.md section 4 and implementation-summary.md
- [x] CHK-041 [P1] Code comments state the why of the order rule and the reset fallback. Evidence: `promptAtDispatch` and `renderDispatchBlock` comments state the order rule and the fallback
- [x] CHK-042 [P2] `ARCHITECTURE.md:528` no longer draws an append the code does not do. Evidence: ARCHITECTURE chat diagram now draws the reset, the store and the dispatch render
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only. Evidence: run scripts and raw logs kept in the session scratchpad; evidence copies in `evidence/`
- [x] CHK-051 [P1] scratch/ cleaned before completion. Evidence: `scratch/` holds only what the design step left
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-05 (build close)
<!-- /ANCHOR:summary -->

---
