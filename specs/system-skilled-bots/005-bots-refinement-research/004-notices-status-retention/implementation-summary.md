---
title: "Implementation Summary"
description: "Build record for Phase 4 of the bots refinement build. The operator approved the status sample update, build commit 03be0cd9913 added delivery: [], and the payload check now passes."
trigger_phrases:
  - "notices status retention implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/004-notices-status-retention"
    last_updated_at: "2026-12-10T18:23:47Z"
    last_updated_by: "markdown-agent"
    recent_action: "Approved sample update in commit 03be0cd9913, payload test passed"
    next_safe_action: "Continue the phase 011 refinement cycle"
    blockers: []
    key_files:
      - "spec.md"
      - "plan.md"
      - "tasks.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "build-004-notices-status-retention"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions:
      - "Open question 1 in spec.md: keep the bot-row predicate, host check before any change"
      - "Open question 2 in spec.md: doneRequestsPerIdentity defaults to 200"
      - "Open question 3 in spec.md: accept the per-run delivery join"
      - "Open question 4 in spec.md: the done prune runs only on an index rebuild"
      - "Open question 5 in spec.md: status-index.ts is added to scope"
      - "Open question 6 in spec.md: the stopping notice keeps the ordinary failure text"
      - "Open question 7 in spec.md: tests/status-index.vitest.ts is added to scope"
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 004-notices-status-retention |
| **Status** | Complete |
| **Built** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A bot that fails its way to the fatigue threshold now tells its `onFailure` channel about the failure that switches it off, `bots status` names a loaded intake job that last exited with an error, the needs-you row ends with the delivery state of its run, and `requests/done/` is bounded. An answer whose resume was quarantined can also be sent again, and it queues a fresh resume under the same request id.

### Phase 4: notices-status-retention

This phase is change set B of the combined bots refinement synthesis. The synthesis numbers C2, C7, C11, C13 and C19 appear in these spec documents only and never in a code comment. T022 confirmed that no added line of `runtime/lib` carries one.

- **C2, the stopping failure.** The `told` line in `runner.ts` now requires the count to sit below `fatigueThreshold`, so the failure that reaches the threshold is untold. Its seed streak becomes 1, the quiet rule does not fire, and `resolveDeliveryEntries` sends the ordinary failure notice to the declared `onFailure` targets. IO-21 asserts two messages with `desktop:oncall` as the second one.
- **C7, the intake job.** The status report reads `printLabel` for each installed `intake:<provider>` check and pushes one note per label that is loaded with a numeric non-zero last exit. The note reads `intake:clickup is loaded and its last run exited with code 4`.
- **C11, the delivery state.** `ItemStatusRow` carries `delivery`, filled from `snapshot.deliveries` for the item's run, and `formatStatus` appends `delivery <channel>:<state>` after `see bots inbox` when the array is not empty. `STATUS_ITEM_KEYS` in the CLI contract test lists the key as an array.
- **C19, the done bound.** `retention.doneRequestsPerIdentity` defaults to 200. `doneRequestsPastBound` lists the done files past the newest N by each file's `enqueuedAt`, and `planRetention` carries them in `doneFiles` for `executeRetention` to remove after the new index is in place. The helper deletes nothing, never lists a file it could not parse, and returns an empty list for a bound that is not a positive integer.
- **C13, the resend.** The re-queue guard uses `requestAwaitingRequeue`, so a resume can be re-queued only while it is quarantined and not in `inbox/`, `claimed/` or `done/`. A resend removes the seen marker and queues the same request id again. The drain is not edited, so `resumeRequestId` stays set and `itemAwaitingResume` keeps its current behaviour.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modified | The `told` line treats the threshold failure as untold, so that failure tells its targets (C2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` | Modified | The `resolveDeliveryEntries` comment states the real rule. The quiet test at line 180 is unchanged (C2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Modified | Intake note loop after the bot-row loop (C7). `ItemStatusRow` and `itemRows` carry `delivery`, and the needs-you line prints it (C11) |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Modified | `doneRequestsPerIdentity` in `RetentionConfig` and `DEFAULT_RETENTION`, default 200 (C19) |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Modified | `doneRequestsPastBound` beside `pruneSeenMarkers` (C19). `requestAwaitingRequeue` checks quarantine and queue state (C13) |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | Modified | `folders` hoisted above the duplicate guard, which now checks `requestAwaitingRequeue`, the seen marker removed before enqueue, and the item written when the request id changes (C13) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` | Modified | `RetentionPlan.doneFiles` and `RetentionReport.doneRequestsDeleted`, `identityOfKey` beside the plan, the plan filled through `queuePaths`, and a done-folder boundary check at deletion (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts` | Modified | IO-21 asserts two messages and the second target (C2) |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | Modified | `writeIntakeRecord` helper, two intake note cases, the `itemOf` fixture gains `delivery: []`, and two needs-you delivery cases (C7, C11) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | Modified | `STATUS_ITEM_KEYS` lists `delivery` as an array (C11) |
| `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts` | Modified | Default expectation, full-file case and two refusal assertions for the new key (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts` | Modified | A `finished` helper and two done-bound cases (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts` | Modified | The retention literal gains the new key and one rebuild case covers the bound (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts` | Modified | Two C13 cases through the real `enqueueRequest`. No existing line was removed |
| `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json` | Modified by build commit `03be0cd9913` | The three needs-you rows gain `delivery: []` after operator approval |

One change went beyond the packet's own file list and is worth naming. The `WF-09` case in `tests/status.vitest.ts` built its intake install record inline, so the two new intake cases shared a helper `writeIntakeRecord` that the `WF-09` case now calls too. The literal exists once, and the `WF-09` assertion is unedited.

<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The tasks ran in the order `tasks.md` gives: the baseline, then C2, C7, C11, C19 and C13, then the phase checks. Every `npx vitest` command ran from `.skilled/skills/system-skilled-bots/runtime`.

The one command substitution: the TypeScript check. `npx tsc --noEmit -p tsconfig.json` resolves to an unrelated package published as `tsc` on the registry, because the runtime has no local TypeScript. The package's own script holds the real compiler path, so `npm run typecheck` ran instead. It runs the same flags and it exited 0 before any edit and again at the end.

The baseline was `Test Files  7 passed (7)` with `Tests  238 passed (238)`. After the operator-approved sample update, the CLI contract test passed 58 of 58. The eight phase 004 test files passed 274 tests, and the full runtime suite passed 103 files with 1955 tests.

### Payload sample approved and updated

The operator approved adding `"delivery": []` to the three needs-you rows because the new field broke the sample check and the design sample is the contract copy. Build commit `03be0cd9913` made the update. The CLI contract test printed `Tests  58 passed (58)`. The eight phase 004 test files printed `Test Files  8 passed (8)` and `Tests  274 passed (274)`. The full runtime suite printed `Test Files  103 passed (103)` and `Tests  1955 passed (1955)`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The threshold failure is untold, decided on the existing `told` line | One added comparison keeps the quiet rule intact below the threshold, so the IO-03 cases and the "first notice failed to send" case stay unedited. |
| The intake note reads launchd's last exit code through `printLabel` | An install check reports only install drift, so a loaded job that refuses every restart still reads `ok`. The note uses the predicate the bot rows already use. |
| The needs-you delivery join is per run, not per item | The `deliveries` table stores no item id, and adding one is a schema change this phase does not make (open question 3). |
| `doneRequestsPastBound` orders by `enqueuedAt` read from each file | Request ids are hashes, so file names carry no age. An unreadable file is never listed, because deleting unread data is unsafe. |
| The bound is checked before slicing | An absent or non-integer bound would make `slice` return every file and empty `requests/done/`. The helper returns an empty list instead. |
| `planRetention` takes the identity from the index, with the decoded key as the fallback | The key is the encoded folder name, and the done folder is rebuilt from an identity that maps back to the same key, so a row of another identity can never name this queue. |
| `executeRetention` re-checks the done folder at deletion | A planned path is only removed when it sits directly in a `requests/done` folder, the way a run folder is re-checked against the identity's runs folder. |
| C13 keeps `resumeRequestId` and removes the seen marker on the answer path, not in the drain | A clear in the drain would not land the second request, because `enqueueRequest` refuses a seen key that already exists. A null id would also make `itemAwaitingResume` hold the bot until someone answers again. The answer holds the item lock, so no live resume can be doubled. Plan D1 records the reasoning. |

<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

Every command ran from the repository root unless it names the runtime folder.

| Check | Command | Result |
|-------|---------|--------|
| Baseline, seven files | `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts tests/status.vitest.ts tests/status-index.vitest.ts tests/cli-run.vitest.ts tests/repo-config.vitest.ts tests/request-queue.vitest.ts tests/answer.vitest.ts` | PASS. `Test Files  7 passed (7)`, `Tests  238 passed (238)` |
| Baseline type check | `cd RT && npm run typecheck` | PASS, exit 0 with no output |
| Retention literals | `rg -n "closedNeedsYouPerIdentity|rowsDeleted: 0" RT/lib RT/tests` | Printed 11 key lines and the two `rowsDeleted: 0` lines at 558 and 715 |
| IO-21 | `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts -t "IO-21"` | PASS. `Tests  1 passed | 24 skipped` |
| Delivery file, whole | `cd RT && npx vitest run --no-coverage tests/delivery.vitest.ts` | PASS. `Tests  25 passed (25)` |
| Intake note cases | `cd RT && npx vitest run --no-coverage tests/status.vitest.ts -t "intake"` | PASS. `Tests  3 passed | 44 skipped` |
| Needs-you delivery cases | `cd RT && npx vitest run --no-coverage tests/status.vitest.ts -t "delivery"` | PASS. `Tests  2 passed | 47 skipped` |
| Status file, whole | `cd RT && npx vitest run --no-coverage tests/status.vitest.ts` | PASS. `Tests  49 passed (49)`, golden rows unedited |
| CLI contract | `cd RT && npx vitest run --no-coverage tests/cli-run.vitest.ts` | PASS. `Tests  58 passed (58)` after the approved sample update |
| Config cases | `cd RT && npx vitest run --no-coverage tests/repo-config.vitest.ts` | PASS. `Tests  17 passed (17)` |
| Done helper cases | `cd RT && npx vitest run --no-coverage tests/request-queue.vitest.ts -t "a bound on the done folder"` | PASS. `Tests  2 passed | 16 skipped` |
| Index rebuild case | `cd RT && npx vitest run --no-coverage tests/status-index.vitest.ts` | PASS. `Tests  23 passed (23)` |
| C13 cases | `cd RT && npx vitest run --no-coverage tests/answer.vitest.ts -t "quarantined"` | PASS. `Tests  2 passed | 55 skipped` |
| Resend requeue guard | `cd RT && npx vitest run tests/answer.vitest.ts tests/request-queue.vitest.ts` | PASS. `Test Files  2 passed (2)`, `Tests  77 passed (77)`, including the guard that re-queues only while the request is quarantined and absent from inbox, claimed and done |
| Answer regression set | `cd RT && npx vitest run --no-coverage tests/answer.vitest.ts tests/needs-you.vitest.ts tests/approval-ladder.vitest.ts` | PASS. `Test Files  3 passed (3)`, `Tests  98 passed (98)` |
| No removed assertion | `git diff -U0 -- RT/tests/answer.vitest.ts \| grep -c "^-[^-]"` | Printed `0` |
| Drain untouched | `git diff --stat -- RT/lib/request-drain.ts` | Printed nothing |
| T021, the phase check | Orchestrator-reported phase 004 test run | PASS. Eight phase test files printed `Test Files  8 passed (8)` and `Tests  274 passed (274)` |
| Comment hygiene | `git diff -U0 -- RT/lib \| rg -n "^\+.*(C2\|C7\|C11\|C13\|C19)"` | PASS. Printed nothing, exit 1 |
| Type check | `cd RT && npm run typecheck` | PASS, exit 0 with no output |
| Spec gate | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention --strict` | PASS. `Summary: Errors: 0  Warnings: 0`, `RESULT: PASSED` |
| Whole runtime suite, after the sample update | `cd RT && npx vitest run --no-coverage` | PASS. `Test Files  103 passed (103)`, `Tests  1955 passed (1955)` |

The spec gate needed one repair first. The validator reported `SOURCE_FINGERPRINT_MISMATCH` and a description drift in the generated metadata, both recomputable, and its own `repair-derived.cjs --apply` rewrote `graph-metadata.json` inside this folder. The gate passed on the run after it.

<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The intake note may keep a recovered job's note.** launchd keeps the last exit code until the job exits again, so a job that crashed once and then recovered can show a stale note. Open question 1 asks for a host check before any wording change.
2. **The C11 join is per run.** A chat-started run that parks an item also shows the state of its chat reply (open question 3).
3. **The done bound runs only on an index rebuild.** That happens through `bots status --rebuild` or a missing index, and the intake tick never prunes.
4. **A done file that cannot be parsed is never deleted.** It stays in `requests/done/` for ever, which is deliberate, since deleting unread data is unsafe. An operator has to look at it.
5. **Deleted done files cannot be restored.** Lowering the bound or reverting the code does not bring back a file an earlier rebuild deleted. Raise `retention.doneRequestsPerIdentity` before the first rebuild on a host where the history matters.
6. **A resend after an orphan quarantine can repeat side effects.** When the orphan path quarantined a resume that had dispatch evidence, the first attempt may already have acted. Only an explicit `bots answer` starts it again, and the reason file names the cause.
7. **The needs-you row says nothing about a quarantine.** The operator finds the reason in `quarantine/` and resends. Showing the quarantine in the row is outside this phase.
8. **The second quarantine replaces the first one's files.** A resend reuses the request id, so a second quarantine writes the same names. Run records are keyed by run id and keep each attempt's outcome.
<!-- /ANCHOR:limitations -->

---
