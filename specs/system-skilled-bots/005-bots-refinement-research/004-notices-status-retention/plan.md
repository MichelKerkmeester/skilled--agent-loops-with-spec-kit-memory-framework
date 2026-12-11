---
title: "Implementation Plan: Phase 4: notices-status-retention"
description: "Change set B of the bots refinement research: a failure that reaches the fatigue threshold tells its onFailure targets, bots status notes a loaded intake job that last exited non-zero, the needs-you row shows its run's delivery state, and requests/done/ gets a per-identity bound pruned during a status index rebuild."
trigger_phrases:
  - "notices status retention plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: notices-status-retention

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript (ES modules) in `.skilled/skills/system-skilled-bots/runtime/lib/`, run by Node.js |
| **Framework** | None. Plain modules, with `better-sqlite3` behind the status index |
| **Storage** | The user state root: the SQLite status index, run record folders, and the request queue folders (`inbox`, `claimed`, `done`, `seen`, `quarantine`) under each identity |
| **Testing** | Vitest, run from `.skilled/skills/system-skilled-bots/runtime/` with `npx vitest run --no-coverage`, against the existing `tests/*.vitest.ts` files |

### Overview
This phase changes five behaviours in the bot runtime, and each change has one code owner. The runner stops treating the failure that reaches `fatigueThreshold` as one more repeat, so that failure reaches the `onFailure` targets (C2). The status report reads launchd for each installed `intake:<provider>` job and pushes one `note:` line for a loaded job whose last exit was non-zero (C7). The needs-you row gains a `delivery` array taken from the deliveries of the item's run (C11). The status index rebuild prunes `requests/done/` down to a new `retention.doneRequestsPerIdentity` bound, which defaults to 200 (C19, which may trail). The answer path sends a quarantined resume again when the operator answers again, by queuing a fresh resume under the same request id (C13, carried by operator decision 1). The proof is one Vitest run over the seven touched test files, and its headline is IO-21 with `fatigueThreshold: 2`, where the `onFailure` stub sender must receive the second failure. The C13 cases in `tests/answer.vitest.ts` use the real enqueue seam.

Trace ids (C2, C7, C11, C13, C19 and change set B) appear in this packet only. They never go into a code comment.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES
<!-- FILL: Turn each gate into a check a command can answer. Keep the boxes unticked until they pass. GOOD: `ls scripts/rotate-logs.sh` prints the path and `ls logs/archive | wc -l` prints 10 before the task starts. WEAK: The team agrees the plan is ready. -->

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified

Each gate below is a command. The boxes stay unticked until the command prints the stated output.

- Baseline: `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/delivery.vitest.ts tests/status.vitest.ts tests/status-index.vitest.ts tests/cli-run.vitest.ts tests/repo-config.vitest.ts tests/request-queue.vitest.ts tests/answer.vitest.ts` runs once before any edit (task T001) and its summary line is recorded.

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `npx vitest run --no-coverage tests/delivery.vitest.ts tests/status.vitest.ts tests/status-index.vitest.ts tests/cli-run.vitest.ts tests/repo-config.vitest.ts tests/request-queue.vitest.ts tests/answer.vitest.ts` exits 0 and prints `Test Files  7 passed (7)`, with IO-21 passing and its second `desktop:oncall` message asserted, and with the C13 resend cases passing
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention --strict` prints `RESULT: PASSED`
- [ ] `git diff -U0 -- .skilled/skills/system-skilled-bots/runtime/lib` adds no line that contains C2, C7, C11, C13 or C19 (task T022)
- [ ] Docs updated (spec/plan/tasks/implementation-summary)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Derived reporting with one bounded deletion pass. The fatigue count, the bot rows and the needs-you rows are all derived from records on every call, and the retention pass is the only place that deletes.

### Key Components
- **`lib/runner.ts` (after a run's record is written)**: decides whether the failure that ends a run is told. Today it treats the threshold failure as a repeat, so it stays silent. The change makes the count that reaches `fatigueThreshold` untold (C2).
- **`lib/delivery.ts` (comment only)**: the `resolveDeliveryEntries` comment says the quiet streak waits for "the fatigue stop raises its own item", which reads as though the stop is told. The comment is rewritten. The quiet test at line 179 keeps `failureStreak > 1`.
- **`lib/status.ts` (intake note loop after line 616, and the needs-you row)**: the report draws rows only for bot ids, and `isBotId` drops every `intake:` id, so a dead intake job never appears (C7). The needs-you row carries a `delivery` array joined on the item's run (C11). The bot-row predicate at lines 368 and 381 to 384 is read as it is and not changed.
- **`lib/request-queue.ts` (new helper beside `pruneSeenMarkers`)**: lists the `done/` request files past the newest N, ordered by each file's `enqueuedAt`, and deletes nothing (C19).
- **`lib/repo-config.ts` (`RetentionConfig` and `DEFAULT_RETENTION`)**: gains `doneRequestsPerIdentity`, default 200, validated like its siblings (C19).
- **`lib/status-index.ts` (`RetentionPlan`, `planRetention`, `executeRetention`)**: the plan carries the done-file list, which `planRetention` fills from the helper and `executeRetention` removes after the new index is in place (C19).
- **`lib/answer.ts` (the duplicate guard and the enqueue, lines 528 to 553)**: a `bots answer` treats a resume request as sent only while it is not quarantined. A quarantined request is enqueued again under the same request id, after its seen marker is removed (C13). The drain (`lib/request-drain.ts`) is not changed.
- **`lib/request-queue.ts` (two helpers beside `quarantineRequest`)**: `requestQuarantined` reports whether `quarantine/` holds the request file, and `forgetSeenMarker` removes the seen marker of a request by its workflow and idempotency key (C13).

What fails today without each component: a fatigue stop is silent on its channel (C2), a dead intake job prints nothing (C7), a needs-you row cannot say that its notice failed (C11), `requests/done/` grows with no bound (C19), and a quarantined resume answer is lost on every later `bots answer` (C13).

### Data Flow
- **C2**: a failed run writes its record, then `failureStreak` counts the run. If the count is 2 or more and below the threshold, the `streakWasTold` read decides whether the failure is quiet. If the count equals the threshold, the failure is untold, so `seed.failureStreak` is 1, the quiet rule does not fire, and `resolveDeliveryEntries` sends to the declared failure targets.
- **C7**: `formatStatus` is fed rows and notes. The status build reads `installed.checks`, keeps the checks whose id has an `intake:` prefix, reads each label with `printLabel`, and pushes a note for each loaded label with a numeric non-zero last exit. `formatStatus` prints each note as a `note:` line.
- **C11**: `itemRows` reads `snapshot.deliveries` for the same identity key and run id, and `formatStatus` appends a `delivery channel:state` part to the needs-you line when the array is not empty.
- **C19**: `bots status --rebuild` (or a missing index) runs `planRetention` per identity. The plan lists done files past the bound, and `executeRetention` deletes them with the same boundary check the run folders use.
- **C13**: `answerItem` takes the item lock, reads the item, and checks its stored `resumeRequestId`. A set id returns `duplicate` unless `quarantine/` holds that request. Otherwise the answer removes the seen marker, builds the resume with the item id as its idempotency key, enqueues it, and writes the id back only when the id changed.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state. The implementation tasks group as follows: T004 to T007 for C2, T008 to T009 for C7, T010 to T014 for C11, T015 to T020 for C19 (which may trail), T024 to T027 for C13, and T021 to T023 for verification, and T022 is the comment hygiene check. The C13 tasks are numbered after T020 in `tasks.md` so the verification ids stay stable.

### Approach per item

**C2, the stopping failure tells its targets.** In `lib/runner.ts` the `told` computation at lines 2129 to 2130 becomes `failureCount > 1 && failureCount < context.config.fatigueThreshold && streakWasTold(...)`. A count that reaches the threshold is then untold, so `seed.failureStreak` is 1 and the failure sends its ordinary failure notice to the declared targets. The rule is unchanged below the threshold. `lib/delivery.ts` comment lines 156 to 158 are rewritten to say that a streak above one sends nothing, that the failure reaching the fatigue threshold is told, and that the fatigue stop raises its own inbox item. The IO-21 test in `tests/delivery.vitest.ts` gains the sender assertion: after two failures, `messages` has length 2 and `messages[1]?.target` is `desktop:oncall`. Line 137 of the same file already reads `messages[0]?.target` as `desktop:oncall`, so the target string is the full `channel:address` form. The wording of the notice stays the ordinary failure text (spec open question 6).

**C7, a loaded intake job that failed gets a note.** In `lib/status.ts`, after the bot-row loop at line 616, the rows loop walks `installed.checks`. For each check whose `botId` has an `intake:` prefix (read with `intakeProvider` from `lib/installer.ts`), each label goes to `printLabel(label, input.seams)`. When the result is `presence === 'loaded'` and `lastExitCode` is a number other than 0, one note is pushed to `notes`. The note names the job and the code, for example `intake:clickup is loaded and its last run exited with code 4`. This follows the synthesis correction: the note reads launchd's last exit code, not the install check, because a loaded job that refuses every restart reads `ok` in the install check. The bot-row predicate at lines 368 and 381 to 384 is not changed. Open question 1 in the spec covers a recovered job that keeps its note until its next exit.

**C11, the needs-you row shows delivery.** `ItemStatusRow` (lines 135 to 144) gains `delivery: Array<{ channel: string; state: string }>`. `itemRows` (lines 411 to 424) fills it from `snapshot.deliveries`, filtered to `entry.identityKey === key && entry.runId === item.runId`, and maps each entry to `{ channel, state }`. This is the same shape `lastRunOf` builds at lines 329 to 331. `formatStatus` appends `\tdelivery <channel>:<state>,...` after the existing `see bots inbox` part at line 971 only when the array is not empty. The `deliveries` table schema is not changed. Open question 3 in the spec covers the per-run join.

**C19, a bound on `requests/done/`.** Four files change. `lib/repo-config.ts` adds `doneRequestsPerIdentity: number` to `RetentionConfig` (lines 32 to 39) with default 200 in `DEFAULT_RETENTION` (lines 95 to 101), and the existing positive-integer block reader refuses other values with `retention.doneRequestsPerIdentity-invalid`. `lib/request-queue.ts` gets one exported helper beside `pruneSeenMarkers` (line 344). It lists the `done/` files, reads each one's `enqueuedAt`, sorts newest first with the file name as the tie break, and returns the names past the first N. A file that cannot be read or parsed is never returned, because deleting unread data is unsafe. The helper deletes nothing. Request ids are hashes of the workflow and idempotency key (`requestIdFor`), so file names do not order by time and the helper cannot sort by name. `lib/status-index.ts` adds a `doneFiles` list to `RetentionPlan` (lines 532 to 536). `planRetention` (line 550) fills it through `queuePaths(stateRoot, identity).done`, and the done folder comes from the identity the index holds for that key. `identityKey` lowercases the identity before it encodes it, so `decodeURIComponent(key)` can differ from the folder name. T017 checks the mapping against `identityStatePaths` first. `executeRetention` (line 598) removes each listed file after checking that its path sits inside the done folder. The helper runs only inside the rebuild path, which is `planRetention` called from the build at line 752, so the intake tick never prunes.

Two call sites need the new field and are named in the tasks. `tests/status-index.vitest.ts` line 261 passes a literal retention object with no `doneRequestsPerIdentity`. If the helper received `undefined`, `Array.prototype.slice(undefined)` would return every file and the pass would delete the whole folder. So the helper must receive a positive integer, and the literal at line 261 gains the key. The same risk applies to any other literal `RetentionPlan` or `RetentionConfig` object, so T014 lists every site with grep before editing.

**C13, a quarantined resume answer can be sent again (operator decision 1).** The duplicate guard in `lib/answer.ts` (lines 528 to 531) returns `duplicate` whenever `item.resumeRequestId` is set. That id stays set after the resume is quarantined, so every later `bots answer` returns `duplicate` and nothing is queued. The change has three parts, all in the answer path. First, the guard returns `duplicate` only when the named request is not in `quarantine/`, using a new helper `requestQuarantined(folders, requestId)` in `lib/request-queue.ts`. Second, `answerLocked` hoists `const folders = queueFolders(stateRoot, identity)` above the guard, and before the `enqueue` call at line 547 it removes the seen marker of the item's resume with `forgetSeenMarker(folders, item.botId, item.id)`. That removal is required, because `enqueueRequest` creates the seen marker with an exclusive write (`lib/request-queue.ts` lines 212 to 218), and a second enqueue with the same key returns `duplicate` with no file. Third, the write at lines 551 to 553 runs when the enqueued request id differs from the stored one. The id itself does not change, because `requestIdFor(item.botId, item.id)` names the same request each time (`lib/request-record.ts` lines 253 to 254 and 163 to 165).

**Decision D1: keep `resumeRequestId` and do not clear it in the drain.** The operator suggested clearing the id in the quarantine path of `lib/request-drain.ts`. That was checked against the code and ruled out for two reasons. Read (b) of the operator brief: a clear alone does not land the second request, because `quarantineRequest` (`lib/request-queue.ts` lines 681 to 697) moves the file and never touches `seen/`, so the seen marker removal above is needed in any design. Read the hold: `itemAwaitingResume` (`lib/needs-you.ts` lines 540 to 551) treats a null id as "resume not yet run", and `lib/runner.ts` line 1375 then holds every unattended run of that bot until someone answers again. A quarantined resume would stop the bot with no prompt to the operator. Keeping the id and checking `quarantine/` at answer time leaves `resumeRequestPending` (`lib/needs-you.ts` lines 525 to 529) as the only hold signal. A quarantined request is not pending, so the hold behaves as it does today. The drain is not edited.

**Read (c) of the operator brief: no double run.** Four facts hold it. A new resume is queued only by an explicit `bots answer`, under the item lock taken at `lib/answer.ts` line 371, and the drain never queues a resume. The guard keeps `duplicate` while the request is still in `inbox/` or `claimed/`, so two live resumes cannot exist. Quarantine happens after the run has ended (the outcome routes at `lib/request-drain.ts` lines 745 to 750 and the quarantine at line 796), or for an orphan only when `settleRunChild` reports no working child (line 618 sets `childWorking`), so the quarantined run is not live. A resend after a `done/` move is still `duplicate`, because `done/` is not `quarantine/`. The one exposure is an orphan quarantined with dispatch evidence, where the first attempt may already have acted. A resend then repeats the run, and the operator chose that by resending. spec.md section 6 records it as a risk.

The existing re-send cases at `tests/answer.vitest.ts` lines 166 to 184 and 214 to 228 use a stub `enqueue`, so they never see the seen marker, and they keep their assertions. The new cases use the real `enqueueRequest`.

### Order
1. C2 first, because it is the headline and needs only the runner, the comment and one test assertion.
2. C7 and C11 next, both in `lib/status.ts`. Their tests share `tests/status.vitest.ts`.
3. C19 next, and it may trail. Its default of 200 is open question 2 in the spec, which is now decided as 200.
4. C13 is listed last, and it can land at any point after C2. It touches only `lib/answer.ts`, `lib/request-queue.ts` and `tests/answer.vitest.ts`, and none of the C7, C11 or C19 files.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The coverage floor is one happy path plus one edge case for each changed surface. Each case below is a new or edited test, and the assertions do not change the existing IO-03 cases or the golden rows at `tests/status.vitest.ts` line 703.

| Surface | Happy path | Edge case | File |
|---------|-----------|-----------|------|
| C2 runner `told` | IO-21 with `fatigueThreshold: 2`: the second failure's send to `desktop:oncall` is asserted | A failure below the threshold keeps the quiet rule (IO-03 cases, unedited) | `tests/delivery.vitest.ts` |
| C7 intake note | A status test stubs `launchctl print` for `intake:clickup` with `last exit code = 4`, and `formatStatus` returns a line starting `note: intake:clickup` | A loaded job with exit 0, or one that is not loaded, adds no note | `tests/status.vitest.ts` |
| C11 needs-you delivery | An item whose run has a `desktop` delivery in state `failed` ends its line with `delivery desktop:failed` | An item with no deliveries adds nothing, and the golden rows at line 703 pass unedited | `tests/status.vitest.ts` |
| C11 JSON contract | `checked('delivery', 'array')` is listed in `STATUS_ITEM_KEYS` | (the same key list covers the empty array) | `tests/cli-run.vitest.ts` |
| C19 config | `doneRequestsPerIdentity` defaults to 200 in the default expectation at line 40 | `0` and `'200'` are refused with `retention.doneRequestsPerIdentity-invalid` | `tests/repo-config.vitest.ts` |
| C19 helper | Three done files with N = 2 return the oldest one | N at or above the file count returns none, and an unreadable file is never returned | `tests/request-queue.vitest.ts` |
| C19 rebuild | Bound 2 and three done files: one rebuild leaves the two newest | The claimed, seen and quarantine folders keep every file they held | `tests/status-index.vitest.ts` |
| C13 answer resend | The resume is moved to `quarantine/`, a resend with the same text and scope returns `enqueued` with the same request id, and one file is back in `inbox/` | A resend while the resume is in `inbox/` or `claimed/` returns `duplicate` and leaves one file in `inbox/` | `tests/answer.vitest.ts` |

The commands are these. Run each one from `.skilled/skills/system-skilled-bots/runtime/`.
- `npx vitest run --no-coverage tests/delivery.vitest.ts -t "IO-21"` exits 0 and shows two messages in the assertion.
- `npx vitest run --no-coverage tests/answer.vitest.ts -t "quarantined"` exits 0 with the two C13 cases reported as passed.
- `npx vitest run --no-coverage tests/delivery.vitest.ts tests/status.vitest.ts tests/status-index.vitest.ts tests/cli-run.vitest.ts tests/repo-config.vitest.ts tests/request-queue.vitest.ts tests/answer.vitest.ts` exits 0 and prints `Test Files  7 passed (7)`. This is the observable check for the whole phase.
- `npx tsc --noEmit -p tsconfig.json` exits 0 after the `RetentionConfig` and `RetentionPlan` changes, because both are typed interfaces.

Testing beyond the verification tasks in `tasks.md` is not planned. The C19 disk-growth claim was never measured (synthesis section 11), so no performance test is planned.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

- The runtime `node_modules` under `.skilled/skills/system-skilled-bots/runtime/`, with `vitest` and `better-sqlite3` installed from its `package-lock.json`. No package is added.
- The launchctl stand-in in `tests/status-support.ts`, which answers `print` from a table. The C7 test uses it and adds no new fixture.
- The `botWorld` and `writeItem` fixtures in `tests/answer.vitest.ts` and `tests/queue-support.ts`, which the C13 cases reuse. They drive the default `answerItem` path with the real enqueue, so no new fixture is added.
- `lib/installer.ts` exports `intakeProvider`, `isBotId` and `INTAKE_ID_PREFIX`, which `lib/status.ts` already imports in part. The import list grows by `intakeProvider`.
- No other phase blocks this one. The parent spec lists no predecessor (spec, Dependencies).
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: any of the following. The runner test IO-03 or the golden rows at `tests/status.vitest.ts` line 703 fail after an edit and the cause is not a missing edit. A needs-you row or a bot row changes for an identity with no deliveries. Or the done bound deletes a file the operator still needs.

Steps:
1. For C2, C7 and C11, revert the phase's commit. Each item is a small edit in one file, so the revert is one `git revert <commit>` with no data migration. No state on disk is written by these items, so no state needs repair.
2. For C19, reverting the code does not restore a deleted file. The bound deletes `requests/done/` files for good, which is the reason C19 may trail and the reason open question 2 needs the operator's answer before it lands. The safe rollback is to set `retention.doneRequestsPerIdentity` to a larger number, or to remove the key from `bots/config.json`, so the default 200 applies, and to revert the commit only after no bound is wanted. Files already deleted stay deleted, so a stop for yes is needed before the first rebuild on a real host.
3. For C13, revert the commit. The only disk change is the removed seen marker, and the resend that removed it recreates the marker when it enqueues, so no state needs repair. A resume that a resend queued stays where it is, in `inbox/` or `done/`, and the revert does not touch it.
4. After any revert, run `npx vitest run --no-coverage` from the runtime folder and confirm the same summary line as the baseline in T001.
<!-- /ANCHOR:rollback -->

---

