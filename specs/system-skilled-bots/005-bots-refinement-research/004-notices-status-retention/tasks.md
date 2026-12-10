---
title: "Tasks: Phase 4: notices-status-retention"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "notices status retention tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: notices-status-retention

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

Shell variables used below. `RT` is `.skilled/skills/system-skilled-bots/runtime` and `F` is `specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention`. Every `npx vitest` command runs from `RT`. Every `rg` path is relative to the repository root.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [ ] T001 Record the baseline of the seven touched test files before any edit (`RT/tests/delivery.vitest.ts`, `RT/tests/status.vitest.ts`, `RT/tests/status-index.vitest.ts`, `RT/tests/cli-run.vitest.ts`, `RT/tests/repo-config.vitest.ts`, `RT/tests/request-queue.vitest.ts`, `RT/tests/answer.vitest.ts`). If the suite cannot start, stop and report `STATUS=FAIL` with the start error. Verify: `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts tests/status.vitest.ts tests/status-index.vitest.ts tests/cli-run.vitest.ts tests/repo-config.vitest.ts tests/request-queue.vitest.ts tests/answer.vitest.ts` exits 0 and prints `Test Files  7 passed (7)`. Record the summary line in implementation-summary.md.
- [ ] T002 [P] Confirm the baseline type check (`RT/tsconfig.json`). Verify: `cd RT && npx tsc --noEmit -p tsconfig.json` exits 0. A non-zero exit before any edit is recorded as a pre-existing failure, not a new one.
- [ ] T003 [P] List every retention literal before the C19 edit (`RT/lib`, `RT/tests`). Verify: `rg -n "closedNeedsYouPerIdentity|rowsDeleted: 0" RT/lib RT/tests` prints the 11 `closedNeedsYouPerIdentity` lines and the two `rowsDeleted: 0` lines in `RT/lib/status-index.ts`. Record the list in implementation-summary.md, because T016 and T019 depend on it.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

### C2, the stopping failure tells its targets

- [ ] T004 Change the `told` computation so a count that reaches the threshold is untold (`RT/lib/runner.ts`, lines 2129 to 2130, and the comment above at line 2128). The new condition is `failureCount > 1 && failureCount < context.config.fatigueThreshold && streakWasTold(...)`. Verify: `rg -n "failureCount < context.config.fatigueThreshold" RT/lib/runner.ts` prints one line.
- [ ] T005 Rewrite the comment that says the streak stays quiet until the fatigue stop raises its own item (`RT/lib/delivery.ts`, lines 156 to 158). The quiet test at line 179 keeps `failureStreak > 1`. Verify: `rg -n "until the fatigue stop raises its own item" RT/lib/delivery.ts` prints nothing and exits 1, and `rg -n "failureStreak > 1" RT/lib/delivery.ts` prints one line.
- [ ] T006 Add the sender assertion to IO-21 (`RT/tests/delivery.vitest.ts`, the `IO-21 fatigue threshold through the runner` block at line 231). After the two failures, assert `messages` has length 2 and `messages[1]?.target` is `desktop:oncall`. Verify: `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts -t "IO-21"` exits 0 and prints `1 passed`.
- [ ] T007 Confirm the quiet rule still holds below the threshold (`RT/tests/delivery.vitest.ts`, IO-03 cases and the case named "tells the second failure when the first notice failed to send", both unedited). Verify: `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts` exits 0 with the whole file passing.

### C7, a loaded intake job that failed gets a note

- [ ] T008 Add the intake note loop after the bot-row loop (`RT/lib/status.ts`, after line 616). For each check whose `botId` starts with `intake:` (read with `intakeProvider`, imported from `./installer.js` beside `isBotId`), call `printLabel(label, input.seams)` for each label and push one `notes` line when the result is `presence === 'loaded'` and `lastExitCode` is a number other than 0. The line names the job and the code. Verify: `rg -n "intakeProvider" RT/lib/status.ts` prints at least 2 lines, and `rg -n "lastExitCode !== 0" RT/lib/status.ts` prints one line near 382 for the bot rows and one line in the new loop.
- [ ] T009 Add the intake note tests (`RT/tests/status.vitest.ts`). The happy case stubs the launchctl print for `intake:clickup` with `last exit code = 4` and expects `formatStatus` to return a line that starts `note: intake:clickup`. The edge case stubs exit 0 and expects no note. Verify: `cd RT && npx vitest run --no-coverage tests/status.vitest.ts -t "intake"` exits 0 and prints the two intake cases as passed.

### C11, the needs-you row shows delivery

- [ ] T010 Add `delivery: Array<{ channel: string; state: string }>` to `ItemStatusRow` (`RT/lib/status.ts`, lines 135 to 144) and fill it in `itemRows` (lines 411 to 424) from `snapshot.deliveries`, filtered to `entry.identityKey === key && entry.runId === item.runId`. Verify: `rg -n "entry.runId === item.runId" RT/lib/status.ts` prints one line.
- [ ] T011 Append the delivery part to the needs-you line (`RT/lib/status.ts`, the `lines.push` at line 971, which ends with `see bots inbox`). The part is `\tdelivery <channel>:<state>` joined by commas, and it is added only when the array is not empty. Verify: `rg -n "see bots inbox" RT/lib/status.ts` prints one line, and the new `delivery` push sits after it.
- [ ] T012 Add `delivery: []` to the `itemOf` fixture (`RT/tests/status.vitest.ts`, lines 631 to 642). Verify: `rg -n "delivery: \[\]" RT/tests/status.vitest.ts` prints one line inside `itemOf`.
- [ ] T013 Add the needs-you delivery tests (`RT/tests/status.vitest.ts`). The happy case gives an item a `desktop` delivery in state `failed` and expects its line to end with `delivery desktop:failed`. The edge case keeps the empty array and expects no extra part, with the golden rows assertion at line 703 passing unedited. Verify: `cd RT && npx vitest run --no-coverage tests/status.vitest.ts -t "delivery"` exits 0.
- [ ] T014 Add `checked('delivery', 'array')` to `STATUS_ITEM_KEYS` (`RT/tests/cli-run.vitest.ts`, lines 1118 to 1127). Verify: `cd RT && npx vitest run --no-coverage tests/cli-run.vitest.ts` exits 0.

### C19, a bound on requests/done (may trail)

- [ ] T015 Add `doneRequestsPerIdentity: number` to `RetentionConfig` after `closedNeedsYouPerIdentity` (`RT/lib/repo-config.ts`, lines 32 to 39) and `doneRequestsPerIdentity: 200` to `DEFAULT_RETENTION` (lines 95 to 101). Verify: `rg -n "doneRequestsPerIdentity" RT/lib/repo-config.ts` prints two lines, and `rg -n "doneRequestsPerIdentity: 200" RT/lib/repo-config.ts` prints one line.
- [ ] T016 Add the exported helper `doneRequestsPastBound(folders: QueueFolders, keep: number): string[]` beside `pruneSeenMarkers` (`RT/lib/request-queue.ts`, near line 344). It reads each file in `folders.done`, parses `enqueuedAt`, sorts newest first with the file name as the tie break, and returns the names past the first `keep`. An unreadable or unparseable file is never returned. It deletes nothing, and it refuses a `keep` that is not a positive integer by returning an empty list and never by slicing with `undefined`. Verify: `rg -n "export function doneRequestsPastBound" RT/lib/request-queue.ts` prints one line.
- [ ] T017 Add `doneFiles: Array<{ path: string }>` to `RetentionPlan` (`RT/lib/status-index.ts`, lines 532 to 536). `planRetention` (line 550) fills it with the helper, using `queuePaths` for the identity the index holds for that key. Confirm the mapping against `identityStatePaths` first, because `identityKey` lowercases the identity and `decodeURIComponent(key)` may not match the folder name, and `executeRetention` (line 598) removes each listed file after checking that its path sits inside the done folder. Update the literal `rowsDeleted: 0` plan at line 558 and the report at line 715 to match. Verify: `rg -n "doneFiles" RT/lib/status-index.ts` prints at least 4 lines.
- [ ] T018 Add the config cases (`RT/tests/repo-config.vitest.ts`). Add `doneRequestsPerIdentity: 200` to the default expectation (lines 40 to 46), to the full-file case (lines 61 to 67), and add a refusal case. The happy case accepts 5. The edge case refuses `0` and `'200'` with `retention.doneRequestsPerIdentity-invalid`. Verify: `cd RT && npx vitest run --no-coverage tests/repo-config.vitest.ts` exits 0.
- [ ] T019 Add the helper cases (`RT/tests/request-queue.vitest.ts`, modeled on the seen-marker cases at lines 201 to 244). The happy case keeps two of three done files and returns the oldest one. The edge case returns an empty list when `keep` is at or above the file count, and it never returns an unreadable file. Verify: `cd RT && npx vitest run --no-coverage tests/request-queue.vitest.ts -t "done"` exits 0.
- [ ] T020 Add the rebuild case and update the literal (`RT/tests/status-index.vitest.ts`). Line 261 gains `doneRequestsPerIdentity: 200` so its literal is complete. The new case sets the bound to 2, places three done files, runs one rebuild, and expects two files left, the two newest. A second assertion checks that the claimed, seen and quarantine folders keep every file they held. Verify: `cd RT && npx vitest run --no-coverage tests/status-index.vitest.ts` exits 0.

### C13, a quarantined resume answer can be sent again (operator decision 1)

These tasks are numbered after T020 so the verification ids stay stable. The design, and the reason the id is kept rather than cleared in the drain, is plan.md section 4, decision D1.

- [ ] T024 Add two helpers beside `quarantineRequest` (`RT/lib/request-queue.ts`, near line 681). `requestQuarantined(folders: QueueFolders, requestId: string): boolean` is true when `folders.quarantine` holds `<requestId>.json`. `forgetSeenMarker(folders: QueueFolders, workflowId: string, idempotencyKey: string): void` removes `join(folders.seen, eventDigest(workflowId, idempotencyKey))` with `{ force: true }`. Verify: `rg -n "export function (requestQuarantined|forgetSeenMarker)" RT/lib/request-queue.ts` prints 2 lines.
- [ ] T025 Change the answer path (`RT/lib/answer.ts`). Hoist `const folders = queueFolders(stateRoot, identity)` above the guard at line 528 and delete the inner declaration at line 508, so the name is not shadowed. Make the guard return `duplicate` only when `!requestQuarantined(folders, item.resumeRequestId)`. Call `forgetSeenMarker(folders, item.botId, item.id)` before the `enqueue` call at line 547 when `item.resumeRequestId !== null`. Write the item at lines 551 to 553 when `item.resumeRequestId !== sent.value.requestId`. Add both helpers to the import from `./request-queue.js` at line 50. Verify: `rg -n "requestQuarantined|forgetSeenMarker" RT/lib/answer.ts` prints 3 lines.
- [ ] T026 Add the two C13 cases to `RT/tests/answer.vitest.ts`, beside the re-send cases at lines 166 and 214. Drive both through `answerItem` with no stub `enqueue`, so the real `enqueueRequest` writes the seen marker and the inbox file. Case A, named "answers again once the resume is quarantined and queues a fresh resume": answer `merge` with scope `once`, move the one file in `inbox/` to `claimed/`, call `quarantineRequest` on it with `RETRY_BOUND_REASON` from `RT/lib/request-queue.ts`, then answer again with the same text and scope, and expect status `enqueued`, the same request id and one file back in `inbox/`. Case B, named "keeps a resend duplicate while the resume is claimed, before it is quarantined": answer, answer again while the file is in `inbox/`, then move it to `claimed/` and answer again, and expect `duplicate` each time with one file in `inbox/`. Verify: `cd RT && npx vitest run --no-coverage tests/answer.vitest.ts -t "quarantined"` exits 0 and reports both case names as passed.
- [ ] T027 Run the answer regression set and check that no existing assertion moved. Verify: `cd RT && npx vitest run --no-coverage tests/answer.vitest.ts tests/needs-you.vitest.ts tests/approval-ladder.vitest.ts` exits 0, `git diff -U0 -- RT/tests/answer.vitest.ts | grep -c "^-[^-]"` prints 0, and `git diff --stat -- RT/lib/request-drain.ts` prints nothing.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T021 Run the whole touched set, which is the observable check for the phase. Verify: `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts tests/status.vitest.ts tests/status-index.vitest.ts tests/cli-run.vitest.ts tests/repo-config.vitest.ts tests/request-queue.vitest.ts tests/answer.vitest.ts` exits 0 and prints `Test Files  7 passed (7)`, with IO-21 passing and the two C13 cases passing.
- [ ] T022 Check comment hygiene on the added lines (`RT/lib`). Verify: `git diff -U0 -- RT/lib | rg -n "^\+.*(C2|C7|C11|C13|C19)"` prints nothing and exits 1.
- [ ] T023 Run the type check and the spec gate. Verify: `cd RT && npx tsc --noEmit -p tsconfig.json` exits 0, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed: T021 prints `Test Files  7 passed (7)` with IO-21 and the C13 cases passing, and T023 prints `RESULT: PASSED`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
