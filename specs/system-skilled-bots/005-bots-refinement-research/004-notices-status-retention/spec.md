---
title: "Feature Specification: Phase 4: notices-status-retention"
description: "Change set B of the bots refinement research. A failing fatigue stop tells its failure targets, bots status reports a failing intake job, the needs-you row shows delivery state, and requests/done/ gets a bound."
trigger_phrases:
  - "notices status retention"
  - "phase 4 notices status retention"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: notices-status-retention

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | In Progress: five of six changes landed and their checks pass, T014 and T021 wait on a payload sample outside Files to Change |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/671-bots-refinement-research` |
| **Parent Spec** | ../spec.md |
| **Phase** | 4 of 10 |
| **Predecessor** | 003-chat-exit |
| **Successor** | 005-command-assets-drift-test |
| **Handoff Criteria** | The seven-file Vitest run exits 0 with IO-21 passing and the C13 resend cases passing, `validate.sh --strict` prints `RESULT: PASSED`, and C19 (tasks T015 to T020) is either landed or named as trailing in implementation-summary.md. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the Build phases that implement the 20 combined bots recommendations and the terminal app polish observations specification.

This packet is change set B of the combined synthesis (`../research/combined-synthesis.md`, section 4). It holds four synthesis items: C2, C7, C11 and C19. Operator decision 1 (2026-12-10) adds one runtime fix from another change set, C13, which this packet also carries. The synthesis numbers stay in this packet as trace references only, and they never go into a code comment.

**Scope Boundary**: The bot runtime notice, status and retention code under `.skilled/skills/system-skilled-bots/runtime/lib/` and the test files that cover it. Chat exit codes (C1), command assets (C3, C8, C9, C10, C12, C17, C18), the TUI (C4, C6, C14, C15, C16), the commit hook (C5) and the router and architecture docs (C20) belong to other phases. The answer path fix for C13 is the one runtime change outside change set B that this packet carries, by operator decision.

**Dependencies**:
- No other phase blocks this one. The synthesis places set B in parallel with the other change sets, and the parent spec lists no predecessor dependency for this phase.
- The runtime Vitest suite, which needs its `node_modules` installed under `.skilled/skills/system-skilled-bots/runtime/`.

**Deliverables**:
- A failure that reaches the fatigue threshold tells its declared `onFailure` targets, with an assertion in test IO-21.
- A `note:` line in `bots status` for each loaded intake job that last exited with a non-zero code.
- A delivery part on the needs-you status row, taken from the item's run.
- A `retention.doneRequestsPerIdentity` bound that prunes `requests/done/` during a status index rebuild. This deliverable may trail the other three.
- A `bots answer` sent again after the resume request it named was quarantined queues a fresh resume, so the answer is not lost (C13).
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A bot with an `onFailure` channel stays silent on that channel after its first failure, and the stop that switches the bot off is silent too. Ten failed runs in a row, the default `fatigueThreshold`, switch the bot off on the tenth failure, and the channel hears nothing about that stop. Two more gaps hide state from the operator: an intake job that cannot bind its port (47800 by default) prints nothing in `bots status`, and a needs-you notice whose send failed is not shown by the needs-you row of `bots status` or by `bots inbox`. Once the bot's next held fire becomes its last run, the bot row stops showing that failure too. Finished requests also stay in `requests/done/` with no bound, because the retention pass bounds every other store. When a resume request that an answer queued is quarantined, the item keeps that request id, so a second `bots answer` returns `duplicate` and the answer is lost (C13).

### Purpose
Success is a channel that hears the failure that stops a bot, a `note:` line in `bots status` for a dead intake job, a needs-you row that says whether its notice went out, and a `requests/done/` folder with a configured bound, and an answer that is sent again after its resume was quarantined queues a fresh resume.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
N/A: no command was run, because this packet only plans the change. The numbers above come from source. The default fatigue threshold of 10 is FATIGUE_THRESHOLD in lib/routine-state.ts, and the default intake port 47800 is DEFAULT_INTAKE_PORT in lib/event-intake.ts. The cited lines were re-read at commit df6c66b8245, and plan.md section 1 records the citation check. The C13 lines were re-read on 2026-12-10 in this worktree. In `lib/answer.ts` they are lines 371, 528 to 531, 547 and 551 to 553. In `lib/request-queue.ts` they are lines 199 to 218 and 681 to 697. In `lib/needs-you.ts` they are lines 525 to 529 and 540 to 548. In `lib/runner.ts` they are line 1375. In `lib/request-drain.ts` they are lines 618, 661, 702, 709, 761 and 796.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Make the failure that reaches `fatigueThreshold` tell its declared `onFailure` targets. Treat that count as untold in `lib/runner.ts`, and rewrite the `lib/delivery.ts` comment that says the stop raises its own item.
- Assert in test IO-21 that the `onFailure` stub sender received the second failure.
- Print one `note:` line in `bots status` for each installed `intake:<provider>` job that is loaded with a non-zero last exit code.
- Print the delivery state of a needs-you item's run at the end of its status row, joined on the run id.
- Bound `requests/done/` per identity with `retention.doneRequestsPerIdentity`, pruned during a status index rebuild. This item may trail the other three.
- Resend a quarantined resume answer (C13). In `lib/answer.ts`, a `bots answer` whose item names a quarantined resume request removes that request's seen marker and queues a fresh resume under the same request id. Two helpers in `lib/request-queue.ts` back it, `requestQuarantined` and `forgetSeenMarker`.

### Out of Scope
- The wording of the stopping notice. It keeps the ordinary failure text, because the wording is a later choice (synthesis open question 11).
- The quiet rule in `lib/delivery.ts`. It keeps its `failureStreak > 1` test, and only the streak value it receives changes.
- The fatigue count (`failureStreak` and `FATIGUE_THRESHOLD`). It stays derived from run records.
- The intake port guard and labels in `lib/installer.ts`. Install refusals keep their current rules.
- The bot-row predicate in `lib/status.ts` (lines 368 and 382 to 384). It is read as it is now.
- The `deliveries` table schema. No item id column is added, so the needs-you join stays per run.
- Launchd and systemd rendering, and the `printLabel` reader. Both are called unchanged.
- Seen markers, `pruneSeenMarkers` and quarantine, except the one seen marker that C13 removes for a quarantined resume. The C19 prune touches only `requests/done/`. The quarantine writers in `lib/request-drain.ts` are not changed.
- Clearing `resumeRequestId` in the drain. Decision D1 in plan.md section 4 keeps the id, because a null id makes `itemAwaitingResume` hold the bot.
- The CLI exit codes in `.skilled/bin/bots.cjs`, the TUI and the command assets. Other change sets own them.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modify | Lines 2129 to 2130: a streak count that reaches the fatigue threshold is untold, so that failure tells its targets (C2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` | Modify | Comment at lines 156 to 158 only. The quiet rule at line 179 keeps its test (C2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Modify | Intake note loop after line 616 (C7). `ItemStatusRow` (lines 135 to 144) and `itemRows` (lines 411 to 424) gain `delivery` (C11). The needs-you line at line 971 prints it |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Modify | `RetentionConfig` (lines 32 to 39) and `DEFAULT_RETENTION` (lines 95 to 101) gain `doneRequestsPerIdentity`, default 200 (C19) |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Modify | One exported helper beside `pruneSeenMarkers` that lists the `done/` files past the newest N and deletes nothing (C19). Two exported helers beside `quarantineRequest`, `requestQuarantined` and `forgetSeenMarker` (C13) |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | Modify | Lines 528 to 531: the duplicate guard returns only for a request that is not quarantined. Before the enqueue at line 547 the seen marker is removed. Lines 551 to 553 write the item id when the request id changes (C13) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` | Modify | `RetentionPlan` (lines 532 to 536) gains a done-file list. `planRetention` (lines 550 to 595) fills it, and `executeRetention` removes it (C19). The synthesis change set does not name this file, see open question 5 |
| `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts` | Modify | IO-21 (lines 231 to 246) asserts that the `desktop:oncall` stub received the second failure (C2) |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | Modify | The `itemOf` fixture (lines 631 to 642) gains `delivery: []`. New cases cover the intake note, the needs-you delivery part and the done bound (C7, C11, C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | Modify | `STATUS_ITEM_KEYS` (lines 1118 to 1127) lists `delivery` as an array (C11) |
| `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts` | Modify | Default expectation (lines 40 to 46), full-file case (lines 61 to 67) and a refusal case gain the new key (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts` | Modify | New cases for the done-file helper, modeled on the seen-marker cases at lines 201 to 244 (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts` | Modify | Two new cases beside the re-send cases at lines 166 and 214, using the real `enqueueRequest`: a resend after quarantine queues a fresh resume, and a resend while the resume is claimed queues nothing (C13). The existing cases keep their assertions |
| `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts` | Modify | Scope addition, see open question 7. The literal retention object at line 261 gains `doneRequestsPerIdentity`, and one rebuild case sets the bound to 2 and checks the two newest done files survive (C19) |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A failure whose count reaches `fatigueThreshold` tells its declared `onFailure` targets. | `npx vitest run --no-coverage tests/delivery.vitest.ts -t "IO-21"` exits 0, and its assertion shows two messages with the second message's target `desktop:oncall`. |
| REQ-002 | A failure below the threshold keeps the existing quiet rule. | The IO-03 cases and the case named "tells the second failure when the first notice failed to send" pass with their assertions unedited. |
| REQ-003 | `bots status` prints one `note:` line for each installed `intake:<provider>` job that is loaded with a non-zero last exit code. | A new status test stubs the launchctl print for an intake label with `last exit code = 4`, and `formatStatus` returns one line that starts with `note: intake:clickup`. |
| REQ-009 | A `bots answer` sent again after its resume request was quarantined queues a fresh resume under the same request id (C13). | `npx vitest run --no-coverage tests/answer.vitest.ts -t "quarantined"` exits 0 with the resend case passing. That case answers, moves the resume into `quarantine/`, answers again with the same text and scope, and expects status `enqueued`, the same request id and one file back in `inbox/`. |
| REQ-010 | A `bots answer` sent again while the resume request is still queued or claimed queues nothing (C13). | The same run exits 0 with the case named "keeps a resend duplicate while the resume is claimed, before it is quarantined" passing. It expects status `duplicate` and one file in `inbox/`. |
| REQ-011 | The existing re-send assertions keep their wording, and the drain's quarantine writers are not edited (C13). | `git diff -U0 -- tests/answer.vitest.ts` has no removed line, and `git diff --stat -- lib/request-drain.ts` prints nothing, as task T027 checks. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-004 | The needs-you row prints the delivery state of its run's deliveries, at the end of the line, and prints nothing extra when there are none. | A new status test shows `delivery desktop:failed` at the end of the needs-you line, and the golden rows assertion at `tests/status.vitest.ts` line 703 passes unedited. |
| REQ-005 | The JSON contract for needs-you rows lists `delivery` as an array. | `tests/cli-run.vitest.ts` lists `checked('delivery', 'array')` in `STATUS_ITEM_KEYS`, and `npx vitest run --no-coverage tests/cli-run.vitest.ts` exits 0. |
| REQ-006 | `retention.doneRequestsPerIdentity` accepts a positive whole number, defaults to 200, and refuses any other value with `retention.doneRequestsPerIdentity-invalid`. | `npx vitest run --no-coverage tests/repo-config.vitest.ts` exits 0 with the default expectation at line 40 showing `doneRequestsPerIdentity: 200`. |
| REQ-007 | A status index rebuild keeps the newest N `done/` files per identity and removes the rest, and it leaves the claimed, seen and quarantine folders alone. | A new status test with the bound set to 2 and three done files leaves the two newest files, and the claimed, seen and quarantine folders keep every file they held. |
| REQ-008 | The comments added or rewritten for this change carry no synthesis or run ids. | The added lines of `git diff -U0 -- .skilled/skills/system-skilled-bots/runtime/lib` contain none of the trace ids C2, C7, C11, C13 or C19, as task T022 checks. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: One `npx vitest run --no-coverage` over the seven touched test files exits 0, and IO-21 passes with the second failure's send asserted.
- **SC-002**: A test that loads an intake job with a non-zero last exit shows one `note:` line, and a needs-you row whose run failed to send shows `delivery desktop:failed`.
- **SC-003**: With the bound set to 2 and three done files, one status index rebuild leaves two files. This outcome may trail, see REQ-007 and the handoff note in implementation-summary.md.
- **SC-004**: After its resume was quarantined, a `bots answer` sent again queues one fresh resume, and a resend while the resume is still claimed queues nothing (REQ-009 and REQ-010).
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The runtime Vitest suite under `.skilled/skills/system-skilled-bots/runtime/`, with its `node_modules` installed and the launchctl intercept fixture in `tests/status-support.ts` | If the suite cannot start, no observable check runs and the packet cannot close | Task T001 runs the suite once before any edit. If it cannot start, report `STATUS=FAIL` with the start error and do not mark any task done |
| Risk | The C7 note reads the last exit code that launchd keeps. A job that crashed once, then recovered, can keep its note until its next exit. This is inferred from source and was not measured on a host | Medium: a false note makes an operator look at a healthy intake job | The note names the job and the exit code, so the operator can judge it. The predicate matches the one bot rows already use, and open question 1 asks for a host check before any wording change |
| Risk | A resend after an orphan quarantine with dispatch evidence can repeat side effects that the first attempt already made. This follows from the orphan path in `lib/request-drain.ts` (lines 604 to 661) and was not run on a host | Medium: the operator resends the same answer and the parked run goes again | The drain never resends. Only an explicit `bots answer` queues the resume, and the quarantine reason file names the cause, which the operator reads before resending |
| Risk | The resend reuses the quarantined resume's request id, so a lease side file that a crash left behind for the first attempt would match the new attempt in `dispatchEvidence` | Low: the orphan path quarantines the new attempt instead of running it, so the error leans toward caution and is not a double run | Leases are removed when a run ends normally (`lib/runner.ts` lines 575 and 2198), so only a crash leaves one. No test covers a crash |
| Risk | The second quarantine writes the same name, so it replaces the first quarantine entry and its reason file | Low: the first quarantine reason is lost from `quarantine/` | Accepted. Run records are keyed by run id, so each attempt keeps its own run outcome |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Open question 1: Should a recovered intake job lose its note sooner than its next exit? The packet keeps the bot-row predicate, and a host check is needed before any change. Decision: keep the bot-row predicate and make no change before a host check, operator accepted the recommended default.
- Open question 2: Is 200 the right default for `doneRequestsPerIdentity`? It matches `closedNeedsYouPerIdentity`, and the number needs the operator's confirmation before C19 lands. Decision: 200, operator accepted the recommended default.
- Open question 3: The C11 join is per run, because the `deliveries` table stores no item id. A chat-started run that parks an item also shows the state of its chat reply. Accept this, or add an item id column in a later schema change. Decision: accept the per-run join and add no item id column in this phase, operator accepted the recommended default.
- Open question 4: The `done/` bound runs only when the status index is rebuilt, through `bots status --rebuild` or a missing index, as the other retention bounds do. Is that enough, or should the prune also run on the intake tick? Decision: the prune runs only on a status index rebuild. This question states no default, so the option the plan leans to was chosen, and the plan keeps the intake tick out of the prune.
- Open question 5: The synthesis change set names `repo-config.ts` and `request-queue.ts` for C19, but the retention pass lives in `status-index.ts`. This packet adds that file to scope, and the operator needs to accept the addition. Decision: add `status-index.ts` to scope, operator accepted the recommended default.
- Open question 6: The stopping notice keeps the ordinary failure text. Should it also say that the bot was switched off? That wording is a later decision, not part of this phase (synthesis open question 11). Decision: keep the ordinary failure text, operator accepted the recommended default.
- Open question 7: The retention pass has its rebuild tests in `tests/status-index.vitest.ts`, and the literal at line 261 would otherwise lack the new key. The packet adds that file to scope, so the touched set is six test files, and the operator needs to accept the addition. The helper refuses a bound that is not a positive integer, so a missing key can never delete every done file. Decision: add `tests/status-index.vitest.ts` to scope, operator accepted the recommended default. With the C13 cases in `tests/answer.vitest.ts` counted, the touched set is seven test files.
<!-- /ANCHOR:questions -->

---
