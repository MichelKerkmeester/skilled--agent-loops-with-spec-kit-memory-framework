---
title: "Implementation Summary"
description: "Planning record for Phase 4 of the bots refinement build: a failing fatigue stop tells its targets, bots status notes a failing intake job, the needs-you row shows delivery state, and requests/done/ gets a bound. No code has changed yet."
trigger_phrases:
  - "notices status retention implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/004-notices-status-retention"
    last_updated_at: "2026-12-10T12:30:00Z"
    last_updated_by: "markdown-agent"
    recent_action: "C13 planned, open questions decided"
    next_safe_action: "Run T001 to record the baseline, then start T004 (C2)"
    blockers: []
    key_files:
      - "spec.md"
      - "plan.md"
      - "tasks.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "planning-004-notices-status-retention"
      parent_session_id: null
    completion_pct: 0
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 004-notices-status-retention |
| **Status** | Planned. Implementation has not started, and no code under `.skilled/skills/system-skilled-bots/runtime/` has changed |
| **Planned** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

Nothing is built yet. This folder holds the plan for the build, and the build has not started. Once it lands, a bot whose failure reaches the fatigue threshold tells its `onFailure` channel, `bots status` names a loaded intake job that last exited with an error, the needs-you row says whether its notice went out, `requests/done/` stops growing without a bound, and an answer whose resume was quarantined can be sent again. Each of those is a change in the bot runtime, and each is described below as planned.

### Phase 4: notices-status-retention

This phase is change set B of the combined bots refinement synthesis. It covers four synthesis items, C2, C7, C11 and C19, which the synthesis numbers as trace ids, and C13, which operator decision 1 adds. The trace ids stay in these spec documents and never enter a code comment. Item C19 may trail the other three.

- **C2, the stopping failure.** A bot with an `onFailure` channel went silent on that channel after its first failure, and the failure that switched the bot off was silent too. The runner will treat the count that reaches `fatigueThreshold` as untold, so that failure sends its ordinary notice to the declared targets.
- **C7, the intake job.** An intake job that cannot bind its port is invisible to `bots status`, because the status rows skip intake ids. The status report will read launchd for each installed intake job, and it will add one `note:` line for each job that is loaded with a non-zero last exit.
- **C11, the delivery state.** The needs-you row will end with `delivery <channel>:<state>` when its run has deliveries, so an operator sees a notice that failed to send.
- **C19, the done bound.** `retention.doneRequestsPerIdentity` will default to 200, and an index rebuild will delete the `requests/done/` files past the newest N for each identity.
- **C13, the resend (operator decision 1).** An answer whose resume was quarantined was lost, because the item kept its resume id and every later `bots answer` returned `duplicate`. The planned change is in the answer path only. A resend is refused only while the resume is in `inbox/` or `claimed/`, and a resend after quarantine removes the seen marker and queues the same request id again. The drain is not changed.

### Files Changed

Planned only. No file has been changed by this planning pass.

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Planned: Modified | The `told` computation at lines 2129 to 2130 treats the threshold failure as untold (C2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` | Planned: Modified | Comment at lines 156 to 158 rewritten. The quiet rule at line 179 keeps its test (C2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Planned: Modified | Intake note loop after line 616 (C7). `ItemStatusRow` and `itemRows` gain `delivery`, and the needs-you line at line 971 prints it (C11) |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Planned: Modified | `doneRequestsPerIdentity` in `RetentionConfig` and `DEFAULT_RETENTION`, default 200 (C19) |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Planned: Modified | New helper `doneRequestsPastBound` beside `pruneSeenMarkers`, which deletes nothing (C19). New helpers `requestQuarantined` and `forgetSeenMarker` beside `quarantineRequest` (C13) |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | Planned: Modified | The duplicate guard at lines 528 to 531 returns only for a request that is not quarantined. The seen marker is removed before the enqueue at line 547. The item id is written at lines 551 to 553 when it changes (C13) |
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` | Planned: Modified | `RetentionPlan` gains `doneFiles`, filled by `planRetention` and removed by `executeRetention` (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts` | Planned: Modified | IO-21 asserts the second failure's send to `desktop:oncall` (C2) |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | Planned: Modified | `itemOf` gains `delivery: []`. New intake note and delivery cases (C7, C11) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | Planned: Modified | `STATUS_ITEM_KEYS` lists `delivery` as an array (C11) |
| `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts` | Planned: Modified | Default, full-file and refusal cases for `doneRequestsPerIdentity` (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts` | Planned: Modified | Cases for the done-file helper (C19) |
| `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts` | Planned: Modified, scope addition | The literal at line 261 gains the new key, and one rebuild case covers the bound (C19). See open question 7 in `spec.md` |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts` | Planned: Modified, scope addition | Two C13 cases beside the re-send cases at lines 166 and 214, through the real enqueue. The existing assertions keep their wording |

<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. The planned order is T001 for the baseline, then C2 (T004 to T007), C7 (T008 to T009), C11 (T010 to T014), C19 (T015 to T020, which may trail), and C13 (T024 to T027). The verification tasks are T021 for the seven-file Vitest run with IO-21 and the C13 cases passing, T022 for comment hygiene, and T023 for the type check and `validate.sh --strict`.

The baseline has not been run. The suite has not been started for this packet, so no baseline number exists yet.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The threshold failure is untold, and the runner decides it through the existing `told` line | Changing one comparison in `runner.ts` keeps the quiet rule intact below the threshold, so IO-03 and its neighbours stay unedited. |
| The intake note reads launchd's last exit code through `printLabel` | An install check reports only install drift, so a loaded job that refuses every restart still reads `ok`. Reading the last exit code catches that case, and it uses the same predicate the bot rows already use. |
| The needs-you delivery join is per run, not per item | The `deliveries` table stores no item id, and adding one is a schema change that this phase does not make. Open question 3 in `spec.md` accepts the trade-off for now. |
| The done helper orders by `enqueuedAt` read from each file | Request ids are hashes of the workflow and idempotency key, so file names do not show age. An unreadable file is never returned, because deleting unread data is unsafe. |
| The bound is checked before slicing | An absent or non-integer bound would make `slice(undefined)` return every file, which would empty `requests/done/`. The helper returns an empty list for any bound that is not a positive integer. |
| C19 is the item allowed to trail | Deleting done files is permanent, and the default of 200 still needs the operator's confirmation (open question 2). The other three items do not depend on it. |
| C13 keeps `resumeRequestId` and removes the seen marker on the answer path, not in the drain | A plain clear in the drain would not land the second request, because `enqueueRequest` refuses a seen key that already exists, so the marker removal is needed anyway. A null id would also make `itemAwaitingResume` hold the bot until someone answers again. Checking `quarantine/` at answer time avoids both, and the answer holds the item lock, so no live resume can be doubled. Plan D1 in `plan.md` section 4 records the full reasoning. |

<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

Planning checks only. No code check has run for this phase.

| Check | Result |
|-------|--------|
| Spec, plan and tasks cite the current code lines | PASS for the citations re-read on 2026-12-10: runner 2129 to 2130, delivery 156 to 158 and 179, status 368, 381 to 384, 411 to 424, 616, 971 and 994, and the repo-config, request-queue and status-index retention lines. One drift: `status.ts` line 977 is the bot-row delivery print, not a needs-you line. The C13 lines were re-read the same day: answer 371, 508, 528 to 531, 547 and 551 to 553, request-queue 199 to 218 and 681 to 697, needs-you 525 to 548, runner 1375, and request-drain 618, 661, 702, 709, 761 and 796 |
| Every template placeholder is filled | Checked by a grep for the template placeholder marker across the four documents, which printed no match |
| The seven-file Vitest run exits 0 with IO-21 and the C13 cases passing | NOT RUN. This is task T021 and it runs after the edits |
| `validate.sh --strict` prints `RESULT: PASSED` | Pending the final run in this pass. The result line is recorded in the report to the operator |

<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The intake note may keep a recovered job's note.** launchd keeps the last exit code until the job exits again, so a job that crashed once and then recovered can show a stale note. Open question 1 in `spec.md` asks for a host check before any wording change. The note names the job and the code, so an operator can judge it.
2. **The C11 join is per run.** A chat-started run that parks an item also shows the state of its chat reply. Accept this, or add an item id column in a later schema change (open question 3).
3. **The done bound runs only on an index rebuild.** That happens through `bots status --rebuild` or a missing index, as the other retention bounds do. The intake tick does not prune `requests/done/` (open question 4).
4. **Deleted done files cannot be restored.** Lowering the bound or reverting the code does not bring back a file the rebuild already deleted. Raise `retention.doneRequestsPerIdentity` before the first rebuild on a host where the history matters.
5. **A resend after an orphan quarantine can repeat side effects.** When the orphan path quarantined a resume that had dispatch evidence, the first attempt may already have acted. A resend runs the parked run again, and only an explicit `bots answer` starts it. The quarantine reason file names the cause, so the operator reads it first (spec.md section 6).
6. **The item row still reads answered after a quarantine.** Nothing in `bots status` or the needs-you list says that the resume was quarantined. The operator finds the reason in `quarantine/` and resends with `bots answer`. Showing the quarantine in the needs-you row is outside this phase.
7. **The second quarantine replaces the first one's files.** A resend reuses the request id, so a second quarantine writes the same names in `quarantine/`. Run records are keyed by run id and keep each attempt's outcome.
<!-- /ANCHOR:limitations -->

---

