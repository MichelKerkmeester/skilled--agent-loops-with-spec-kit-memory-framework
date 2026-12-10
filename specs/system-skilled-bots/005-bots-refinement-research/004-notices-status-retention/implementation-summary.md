---
title: "Implementation Summary"
description: "Build record for Phase 4 of the bots refinement build: a failing fatigue stop tells its targets, bots status notes a failing intake job, the needs-you row shows delivery state, requests/done/ gets a bound, and a quarantined resume answer can be sent again. Two tasks wait on a payload sample that the packet does not list."
trigger_phrases:
  - "notices status retention implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/004-notices-status-retention"
    last_updated_at: "2026-12-10T13:15:08Z"
    last_updated_by: "markdown-agent"
    recent_action: "Build ran. Five of six changes landed, T014 and T021 blocked on the payload sample"
    next_safe_action: "Add delivery: [] to both status.json copies, then re-run T014"
    blockers:
      - "T014 and T021 need specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json and .skilled/crates/bots-tui/tests/fixtures/payloads/status.json, neither of which is in Files to Change"
    key_files:
      - "spec.md"
      - "plan.md"
      - "tasks.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "build-004-notices-status-retention"
      parent_session_id: null
    completion_pct: 87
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
| **Status** | In Progress: five of the six changes landed and their checks pass. T014 and T021 need two payload samples that are not in Files to Change |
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
- **C13, the resend.** The duplicate guard now returns `duplicate` only while the item's resume request is not in `quarantine/`. A resend after quarantine removes the seen marker and queues the same request id again. `requestQuarantined` and `forgetSeenMarker` back it. The drain is not edited, so `resumeRequestId` stays set and `itemAwaitingResume` keeps its current behaviour.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modified | The `told` line treats the threshold failure as untold, so that failure tells its targets (C2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` | Modified | The `resolveDeliveryEntries` comment states the real rule. The quiet test at line 180 is unchanged (C2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Modified | Intake note loop after the bot-row loop (C7). `ItemStatusRow` and `itemRows` carry `delivery`, and the needs-you line prints it (C11) |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Modified | `doneRequestsPerIdentity` in `RetentionConfig` and `DEFAULT_RETENTION`, default 200 (C19) |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Modified | `doneRequestsPastBound` beside `pruneSeenMarkers` (C19). `requestQuarantined` and `forgetSeenMarker` beside `atRetryBound` (C13) |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | Modified | `folders` hoisted above the duplicate guard, which now checks `requestQuarantined`, the seen marker removed before the enqueue, and the item written when the request id changes (C13) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` | Modified | `RetentionPlan.doneFiles` and `RetentionReport.doneRequestsDeleted`, `identityOfKey` beside the plan, the plan filled through `queuePaths`, and a done-folder boundary check at deletion (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts` | Modified | IO-21 asserts two messages and the second target (C2) |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | Modified | `writeIntakeRecord` helper, two intake note cases, the `itemOf` fixture gains `delivery: []`, and two needs-you delivery cases (C7, C11) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | Modified | `STATUS_ITEM_KEYS` lists `delivery` as an array (C11) |
| `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts` | Modified | Default expectation, full-file case and two refusal assertions for the new key (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts` | Modified | A `finished` helper and two done-bound cases (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts` | Modified | The retention literal gains the new key and one rebuild case covers the bound (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts` | Modified | Two C13 cases through the real `enqueueRequest`. No existing line was removed |

One change went beyond the packet's own file list and is worth naming. The `WF-09` case in `tests/status.vitest.ts` built its intake install record inline, so the two new intake cases shared a helper `writeIntakeRecord` that the `WF-09` case now calls too. The literal exists once, and the `WF-09` assertion is unedited.

<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The tasks ran in the order `tasks.md` gives: the baseline, then C2, C7, C11, C19 and C13, then the phase checks. Every `npx vitest` command ran from `.skilled/skills/system-skilled-bots/runtime`.

The one command substitution: the TypeScript check. `npx tsc --noEmit -p tsconfig.json` resolves to an unrelated package published as `tsc` on the registry, because the runtime has no local TypeScript. The package's own script holds the real compiler path, so `npm run typecheck` ran instead. It runs the same flags and it exited 0 before any edit and again at the end.

The baseline was `Test Files  7 passed (7)` with `Tests  238 passed (238)`. The final run of the same seven files is `Test Files  1 failed | 6 passed (7)` with `Tests  1 failed | 246 passed (247)`. The single failure is `payload types` in `tests/cli-run.vitest.ts`, which is T014's check. Every test this phase added or edited passes.

### The two open tasks

T014 and T021 both fail on one fixture that `spec.md` does not list under Files to Change:

- `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/status.json`

`tests/cli-run.vitest.ts` reads the design copy and checks its needs-you rows against `STATUS_ITEM_KEYS`. Those three rows carry `kind`, `identity`, `itemId`, `botId`, `runId`, `state`, `createdAt` and `expiresAt`, so the new `delivery` key reads as missing. The fix is `"delivery": []` on each of the three needs-you rows, in both copies, because packet `018-improvements-build/007-channel-health` established that the two copies stay byte-identical and its own check is a `diff` that prints nothing.

The file was left untouched for two reasons. It belongs to another packet's frozen design record, and the two-copy parity rule makes the edit wider than it looks, since the second copy is a Rust test fixture. `tasks.md` and `spec.md` name the gap so the operator can widen Files to Change in one edit and re-run T014 and T021.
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
| CLI contract | `cd RT && npx vitest run --no-coverage tests/cli-run.vitest.ts` | FAIL. `Tests  1 failed | 57 passed`, the `payload types` sample check named above |
| Config cases | `cd RT && npx vitest run --no-coverage tests/repo-config.vitest.ts` | PASS. `Tests  17 passed (17)` |
| Done helper cases | `cd RT && npx vitest run --no-coverage tests/request-queue.vitest.ts -t "a bound on the done folder"` | PASS. `Tests  2 passed | 16 skipped` |
| Index rebuild case | `cd RT && npx vitest run --no-coverage tests/status-index.vitest.ts` | PASS. `Tests  23 passed (23)` |
| C13 cases | `cd RT && npx vitest run --no-coverage tests/answer.vitest.ts -t "quarantined"` | PASS. `Tests  2 passed | 55 skipped` |
| Resend requeue guard | `cd RT && npx vitest run tests/answer.vitest.ts tests/request-queue.vitest.ts` | PASS. `Test Files  2 passed (2)`, `Tests  77 passed (77)`, including the two cases where a third answer is a duplicate once the fresh resume waits in the inbox or has finished |
| Answer regression set | `cd RT && npx vitest run --no-coverage tests/answer.vitest.ts tests/needs-you.vitest.ts tests/approval-ladder.vitest.ts` | PASS. `Test Files  3 passed (3)`, `Tests  98 passed (98)` |
| No removed assertion | `git diff -U0 -- RT/tests/answer.vitest.ts \| grep -c "^-[^-]"` | Printed `0` |
| Drain untouched | `git diff --stat -- RT/lib/request-drain.ts` | Printed nothing |
| T021, the phase check | the same seven-file command as the baseline | FAIL. `Test Files  1 failed | 6 passed (7)`, `Tests  1 failed | 246 passed (247)`, the same `payload types` case |
| Comment hygiene | `git diff -U0 -- RT/lib \| rg -n "^\+.*(C2\|C7\|C11\|C13\|C19)"` | PASS. Printed nothing, exit 1 |
| Type check | `cd RT && npm run typecheck` | PASS, exit 0 with no output |
| Spec gate | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention --strict` | PASS. `Summary: Errors: 0  Warnings: 0`, `RESULT: PASSED` |
| Whole runtime suite, after the edits | `cd RT && npx vitest run --no-coverage` | `Test Files  1 failed | 101 passed (102)`, `Tests  1 failed | 1945 passed (1946)`. The one failure is the same `payload types` sample check, so no other suite moved |

The spec gate needed one repair first. The validator reported `SOURCE_FINGERPRINT_MISMATCH` and a description drift in the generated metadata, both recomputable, and its own `repair-derived.cjs --apply` rewrote `graph-metadata.json` inside this folder. The gate passed on the run after it.

<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **T014 and T021 are open.** The two payload samples named above need `"delivery": []` on their three needs-you rows. Until then, `tests/cli-run.vitest.ts` fails its sample check, and no other test does. Both copies must change together, because a `diff` of the pair is expected to print nothing.
2. **The intake note may keep a recovered job's note.** launchd keeps the last exit code until the job exits again, so a job that crashed once and then recovered can show a stale note. Open question 1 asks for a host check before any wording change.
3. **The C11 join is per run.** A chat-started run that parks an item also shows the state of its chat reply (open question 3).
4. **The done bound runs only on an index rebuild.** That happens through `bots status --rebuild` or a missing index, and the intake tick never prunes.
5. **A done file that cannot be parsed is never deleted.** It stays in `requests/done/` for ever, which is deliberate, since deleting unread data is unsafe. An operator has to look at it.
6. **Deleted done files cannot be restored.** Lowering the bound or reverting the code does not bring back a file an earlier rebuild deleted. Raise `retention.doneRequestsPerIdentity` before the first rebuild on a host where the history matters.
7. **A resend after an orphan quarantine can repeat side effects.** When the orphan path quarantined a resume that had dispatch evidence, the first attempt may already have acted. Only an explicit `bots answer` starts it again, and the reason file names the cause.
8. **The needs-you row says nothing about a quarantine.** The operator finds the reason in `quarantine/` and resends. Showing the quarantine in the row is outside this phase.
9. **The second quarantine replaces the first one's files.** A resend reuses the request id, so a second quarantine writes the same names. Run records are keyed by run id and keep each attempt's outcome.
<!-- /ANCHOR:limitations -->

---
