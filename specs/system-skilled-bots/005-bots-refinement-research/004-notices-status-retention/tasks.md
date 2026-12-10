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

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

Shell variables used below. `RT` is `.skilled/skills/system-skilled-bots/runtime` and `F` is `specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention`. Every `npx vitest` command runs from `RT`. Every `rg` path is relative to the repository root.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

**Two tasks stay open.** T014 and T021 both need a file that `spec.md` does not list under Files to Change, which is the frozen design payload sample at `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json`. Its three needs-you rows lack the `delivery` key that REQ-005 adds. Its twin at `.skilled/crates/bots-tui/tests/fixtures/payloads/status.json` must gain the same key, because a prior packet keeps the two copies identical. `implementation-summary.md` records the exact fix and the reason the edit was not made here.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the baseline of the seven touched test files before any edit (`RT/tests/delivery.vitest.ts`, `RT/tests/status.vitest.ts`, `RT/tests/status-index.vitest.ts`, `RT/tests/cli-run.vitest.ts`, `RT/tests/repo-config.vitest.ts`, `RT/tests/request-queue.vitest.ts`, `RT/tests/answer.vitest.ts`). If the suite cannot start, stop and report `STATUS=FAIL` with the start error. Verify: `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts tests/status.vitest.ts tests/status-index.vitest.ts tests/cli-run.vitest.ts tests/repo-config.vitest.ts tests/request-queue.vitest.ts tests/answer.vitest.ts` exits 0 and prints `Test Files  7 passed (7)`. Record the summary line in implementation-summary.md. Evidence: printed `Test Files  7 passed (7)` and `Tests  238 passed (238)` before any edit.
- [x] T002 [P] Confirm the baseline type check (`RT/tsconfig.json`). Verify: `cd RT && npx tsc --noEmit -p tsconfig.json` exits 0. A non-zero exit before any edit is recorded as a pre-existing failure, not a new one. Evidence: `npx tsc` resolves to an unrelated registry package in this repo, so the package's own `npm run typecheck` was used and exited 0.
- [x] T003 [P] List every retention literal before the C19 edit (`RT/lib`, `RT/tests`). Verify: `rg -n "closedNeedsYouPerIdentity|rowsDeleted: 0" RT/lib RT/tests` prints the 11 `closedNeedsYouPerIdentity` lines and the two `rowsDeleted: 0` lines in `RT/lib/status-index.ts`. Record the list in implementation-summary.md, because T016 and T019 depend on it. Evidence: 13 lines, 11 named keys and the two `rowsDeleted: 0` lines at `status-index.ts` 558 and 715.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

### C2, the stopping failure tells its targets

- [x] T004 Change the `told` computation so a count that reaches the threshold is untold (`RT/lib/runner.ts`, lines 2129 to 2130, and the comment above at line 2128). The new condition is `failureCount > 1 && failureCount < context.config.fatigueThreshold && streakWasTold(...)`. Verify: `rg -n "failureCount < context.config.fatigueThreshold" RT/lib/runner.ts` prints one line. Evidence: printed `runner.ts:2131`.
- [x] T005 Rewrite the comment that says the streak stays quiet until the fatigue stop raises its own item (`RT/lib/delivery.ts`, lines 156 to 158). The quiet test at line 179 keeps `failureStreak > 1`. Verify: `rg -n "until the fatigue stop raises its own item" RT/lib/delivery.ts` prints nothing and exits 1, and `rg -n "failureStreak > 1" RT/lib/delivery.ts` prints one line. Evidence: the first rg printed nothing and exited 1, the second printed `delivery.ts:180`.
- [x] T006 Add the sender assertion to IO-21 (`RT/tests/delivery.vitest.ts`, the `IO-21 fatigue threshold through the runner` block at line 231). After the two failures, assert `messages` has length 2 and `messages[1]?.target` is `desktop:oncall`. Verify: `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts -t "IO-21"` exits 0 and prints `1 passed`. Evidence: printed `Tests  1 passed | 24 skipped`.
- [x] T007 Confirm the quiet rule still holds below the threshold (`RT/tests/delivery.vitest.ts`, IO-03 cases and the case named "tells the second failure when the first notice failed to send", both unedited). Verify: `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts` exits 0 with the whole file passing. Evidence: printed `Tests  25 passed (25)`.

### C7, a loaded intake job that failed gets a note

- [x] T008 Add the intake note loop after the bot-row loop (`RT/lib/status.ts`, after line 616). For each check whose `botId` starts with `intake:` (read with `intakeProvider`, imported from `./installer.js` beside `isBotId`), call `printLabel(label, input.seams)` for each label and push one `notes` line when the result is `presence === 'loaded'` and `lastExitCode` is a number other than 0. The line names the job and the code. Verify: `rg -n "intakeProvider" RT/lib/status.ts` prints at least 2 lines, and `rg -n "lastExitCode !== 0" RT/lib/status.ts` prints one line near 382 for the bot rows and one line in the new loop. Evidence: 2 `intakeProvider` lines at 34 and 622, and `lastExitCode !== 0` at 382 and 625.
- [x] T009 Add the intake note tests (`RT/tests/status.vitest.ts`). The happy case stubs the launchctl print for `intake:clickup` with `last exit code = 4` and expects `formatStatus` to return a line that starts `note: intake:clickup`. The edge case stubs exit 0 and expects no note. Verify: `cd RT && npx vitest run --no-coverage tests/status.vitest.ts -t "intake"` exits 0 and prints the two intake cases as passed. Evidence: printed `Tests  3 passed | 44 skipped`, which is the existing WF-09 case plus the two new ones.

### C11, the needs-you row shows delivery

- [x] T010 Add `delivery: Array<{ channel: string; state: string }>` to `ItemStatusRow` (`RT/lib/status.ts`, lines 135 to 144) and fill it in `itemRows` (lines 411 to 424) from `snapshot.deliveries`, filtered to `entry.identityKey === key && entry.runId === item.runId`. Verify: `rg -n "entry.runId === item.runId" RT/lib/status.ts` prints one line. Evidence: printed `status.ts:426`.
- [x] T011 Append the delivery part to the needs-you line (`RT/lib/status.ts`, the `lines.push` at line 971, which ends with `see bots inbox`). The part is `\tdelivery <channel>:<state>` joined by commas, and it is added only when the array is not empty. Verify: `rg -n "see bots inbox" RT/lib/status.ts` prints one line, and the new `delivery` push sits after it. Evidence: printed `status.ts:987`, with the `delivery desktop:failed` push on the following line.
- [x] T012 Add `delivery: []` to the `itemOf` fixture (`RT/tests/status.vitest.ts`, lines 631 to 642). Verify: `rg -n "delivery: \[\]" RT/tests/status.vitest.ts` prints one line inside `itemOf`. Evidence: printed one line inside `itemOf`.
- [x] T013 Add the needs-you delivery tests (`RT/tests/status.vitest.ts`). The happy case gives an item a `desktop` delivery in state `failed` and expects its line to end with `delivery desktop:failed`. The edge case keeps the empty array and expects no extra part, with the golden rows assertion at line 703 passing unedited. Verify: `cd RT && npx vitest run --no-coverage tests/status.vitest.ts -t "delivery"` exits 0. Evidence: printed `Tests  2 passed | 47 skipped`, and the whole file printed `49 passed (49)` with the golden rows case unedited.
- [ ] T014 Add `checked('delivery', 'array')` to `STATUS_ITEM_KEYS` (`RT/tests/cli-run.vitest.ts`, lines 1118 to 1127). Verify: `cd RT && npx vitest run --no-coverage tests/cli-run.vitest.ts` exits 0. Evidence: the key is added, and the file prints `1 failed | 57 passed`. The one failure is `payload types`, which reads the frozen design payload sample whose three needs-you rows lack `delivery`. That file is not in `spec.md` Files to Change, so it was not edited. Not done, blocked on the scope addition named in the notation above.

### C19, a bound on requests/done (may trail)

- [x] T015 Add `doneRequestsPerIdentity: number` to `RetentionConfig` after `closedNeedsYouPerIdentity` (`RT/lib/repo-config.ts`, lines 32 to 39) and `doneRequestsPerIdentity: 200` to `DEFAULT_RETENTION` (lines 95 to 101). Verify: `rg -n "doneRequestsPerIdentity" RT/lib/repo-config.ts` prints two lines, and `rg -n "doneRequestsPerIdentity: 200" RT/lib/repo-config.ts` prints one line. Evidence: printed `repo-config.ts:38` and `repo-config.ts:102`.
- [x] T016 Add the exported helper `doneRequestsPastBound(folders: QueueFolders, keep: number): string[]` beside `pruneSeenMarkers` (`RT/lib/request-queue.ts`, near line 344). It reads each file in `folders.done`, parses `enqueuedAt`, sorts newest first with the file name as the tie break, and returns the names past the first `keep`. An unreadable or unparseable file is never returned. It deletes nothing, and it refuses a `keep` that is not a positive integer by returning an empty list and never by slicing with `undefined`. Verify: `rg -n "export function doneRequestsPastBound" RT/lib/request-queue.ts` prints one line. Evidence: printed `request-queue.ts:393`.
- [x] T017 Add `doneFiles: Array<{ path: string }>` to `RetentionPlan` (`RT/lib/status-index.ts`, lines 532 to 536). `planRetention` (line 550) fills it with the helper, using `queuePaths` for the identity the index holds for that key. Confirm the mapping against `identityStatePaths` first, because `identityKey` lowercases the identity and `decodeURIComponent(key)` may not match the folder name, and `executeRetention` (line 598) removes each listed file after checking that its path sits inside the done folder. Update the literal `rowsDeleted: 0` plan at line 558 and the report at line 715 to match. Verify: `rg -n "doneFiles" RT/lib/status-index.ts` prints at least 4 lines. Evidence: printed 4 lines at 550, 573, 615 and 632.
- [x] T018 Add the config cases (`RT/tests/repo-config.vitest.ts`). Add `doneRequestsPerIdentity: 200` to the default expectation (lines 40 to 46), to the full-file case (lines 61 to 67), and add a refusal case. The happy case accepts 5. The edge case refuses `0` and `'200'` with `retention.doneRequestsPerIdentity-invalid`. Verify: `cd RT && npx vitest run --no-coverage tests/repo-config.vitest.ts` exits 0. Evidence: printed `Tests  17 passed (17)`.
- [x] T019 Add the helper cases (`RT/tests/request-queue.vitest.ts`, modeled on the seen-marker cases at lines 201 to 244). The happy case keeps two of three done files and returns the oldest one. The edge case returns an empty list when `keep` is at or above the file count, and it never returns an unreadable file. Verify: `cd RT && npx vitest run --no-coverage tests/request-queue.vitest.ts -t "done"` exits 0. Evidence: the two new cases print `2 passed`, and the whole file printed `18 passed (18)`.
- [x] T020 Add the rebuild case and update the literal (`RT/tests/status-index.vitest.ts`). Line 261 gains `doneRequestsPerIdentity: 200` so its literal is complete. The new case sets the bound to 2, places three done files, runs one rebuild, and expects two files left, the two newest. A second assertion checks that the claimed, seen and quarantine folders keep every file they held. Verify: `cd RT && npx vitest run --no-coverage tests/status-index.vitest.ts` exits 0. Evidence: printed `Tests  23 passed (23)`.

### C13, a quarantined resume answer can be sent again (operator decision 1)

These tasks are numbered after T020 so the verification ids stay stable. The design, and the reason the id is kept rather than cleared in the drain, is plan.md section 4, decision D1.

- [x] T024 Add two helpers beside `quarantineRequest` (`RT/lib/request-queue.ts`, near line 681). `requestQuarantined(folders: QueueFolders, requestId: string): boolean` is true when `folders.quarantine` holds `<requestId>.json`. `forgetSeenMarker(folders: QueueFolders, workflowId: string, idempotencyKey: string): void` removes `join(folders.seen, eventDigest(workflowId, idempotencyKey))` with `{ force: true }`. Verify: `rg -n "export function (requestQuarantined|forgetSeenMarker)" RT/lib/request-queue.ts` prints 2 lines. Evidence: printed `request-queue.ts:743` and `request-queue.ts:752`.
- [x] T025 Change the answer path (`RT/lib/answer.ts`). Hoist `const folders = queueFolders(stateRoot, identity)` above the guard at line 528 and delete the inner declaration at line 508, so the name is not shadowed. Make the guard return `duplicate` only when `!requestQuarantined(folders, item.resumeRequestId)`. Call `forgetSeenMarker(folders, item.botId, item.id)` before the `enqueue` call at line 547 when `item.resumeRequestId !== null`. Write the item at lines 551 to 553 when `item.resumeRequestId !== sent.value.requestId`. Add both helpers to the import from `./request-queue.js` at line 50. Verify: `rg -n "requestQuarantined|forgetSeenMarker" RT/lib/answer.ts` prints 3 lines. Evidence: printed `answer.ts` 50, 531 and 551.
- [x] T026 Add the two C13 cases to `RT/tests/answer.vitest.ts`, beside the re-send cases at lines 166 and 214. Drive both through `answerItem` with no stub `enqueue`, so the real `enqueueRequest` writes the seen marker and the inbox file. Case A, named "answers again once the resume is quarantined and queues a fresh resume": answer `merge` with scope `once`, move the one file in `inbox/` to `claimed/`, call `quarantineRequest` on it with `RETRY_BOUND_REASON` from `RT/lib/request-queue.ts`, then answer again with the same text and scope, and expect status `enqueued`, the same request id and one file back in `inbox/`. Case B, named "keeps a resend duplicate while the resume is claimed, before it is quarantined": answer, answer again while the file is in `inbox/`, then move it to `claimed/` and answer again, and expect `duplicate` each time with one file in `inbox/`. Verify: `cd RT && npx vitest run --no-coverage tests/answer.vitest.ts -t "quarantined"` exits 0 and reports both case names as passed. Evidence: printed `Tests  2 passed | 55 skipped` with both case names.
- [x] T027 Run the answer regression set and check that no existing assertion moved. Verify: `cd RT && npx vitest run --no-coverage tests/answer.vitest.ts tests/needs-you.vitest.ts tests/approval-ladder.vitest.ts` exits 0, `git diff -U0 -- RT/tests/answer.vitest.ts | grep -c "^-[^-]"` prints 0, and `git diff --stat -- RT/lib/request-drain.ts` prints nothing. Evidence: printed `Test Files  3 passed (3)` and `Tests  98 passed (98)`, the removed-line count printed `0`, and the drain diff printed nothing.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T021 Run the whole touched set, which is the observable check for the phase. Verify: `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts tests/status.vitest.ts tests/status-index.vitest.ts tests/cli-run.vitest.ts tests/repo-config.vitest.ts tests/request-queue.vitest.ts tests/answer.vitest.ts` exits 0 and prints `Test Files  7 passed (7)`, with IO-21 passing and the two C13 cases passing. Evidence: printed `Test Files  1 failed | 6 passed (7)` and `Tests  1 failed | 246 passed (247)`. The one failure is the T014 sample check. Not done, blocked on the same scope addition.
- [x] T022 Check comment hygiene on the added lines (`RT/lib`). Verify: `git diff -U0 -- RT/lib | rg -n "^\+.*(C2|C7|C11|C13|C19)"` prints nothing and exits 1. Evidence: printed nothing and exited 1.
- [x] T023 Run the type check and the spec gate. Verify: `cd RT && npx tsc --noEmit -p tsconfig.json` exits 0, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention --strict` prints `RESULT: PASSED`. Evidence: `npm run typecheck` exited 0 with no output. The validator first reported two generated-metadata errors, its own `repair-derived.cjs --apply` rewrote `graph-metadata.json` in this folder, and the next run printed `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [ ] Manual verification passed: T021 prints `Test Files  7 passed (7)` with IO-21 and the C13 cases passing, and T023 prints `RESULT: PASSED`

T023 passed. T021 does not, because of the sample file named in the notation above. Every other criterion is met, so the phase is implemented but not closed.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
