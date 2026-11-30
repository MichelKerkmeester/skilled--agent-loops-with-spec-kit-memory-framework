---
title: "Implementation Summary"
description: "Planned state of phase 8: nothing is built yet."
trigger_phrases:
  - "record provenance implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance"
    last_updated_at: "2026-11-29T18:41:03Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-008-record-provenance"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 008-record-provenance |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 8: record-provenance

Records will name the surface, run, event and workflow they came from, and the runs and lost events an operator reads by hand today will get a verb and a line. A chat answer and a terminal answer will differ, a stored fact will trace back to its run and a run row will print its duration.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts`, `answer.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts`, `channel-terminal.ts`, `run-record.ts`, `request-drain.ts`, `status.ts`, `status-index.ts`, `request-queue.ts`, `memory.ts`, `runner.ts`, new `run-history.ts` | Planned | The new fields and the run history read |
| `.skilled/bin/bots.cjs` | Planned | The `runs` verb |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts`, `run-record.vitest.ts`, `status.vitest.ts`, `status-index.vitest.ts`, `memory.vitest.ts`, `request-queue.vitest.ts`, new `run-history.vitest.ts` | Planned | One named test per row |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` sections 2, 4 and 7, `cli-json.md` | Planned | The new fields and the verb's output |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Planned | The new `run-history.ts` and the fields |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: afe33607c635d14e5f25215c5c313c38866d63d3

### Setup

T000 ran on 2026-11-30 in the unit's worktree, cut from `system-skilled-bots` at the base above. 018.017 has merged there as `aa8a3bbb016`. Both Measured Behavior checks still show the gap: `rg -c quarantin $RT/lib/status.ts` and `rg -c surface $RT/lib/needs-you.ts` each exit 1.

018.004 merged on `system-skilled-bots` as `006520b8a36` and reached this worktree as `4ffd7620fba`, which freed the `runner.ts` and `request-drain.ts` briefs of T002. Both are built. Under the parallel rules of the build spec, these tasks still wait:

| Parked | What frees it |
|--------|---------------|
| The telegram, slack, signal and whatsapp briefs of T001 | 018.007 merged |
| T005, which writes `status.ts` | 018.007 merged |
| T006, T007, Z1 and Z5 | The surface set |

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 2 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 3 | The `request-drain.ts` brief of T002 waits with the `runner.ts` brief, though the hold table runs it at open | Its one edit passes the event key on the queued run request, an object literal typed by `RunRequest` in `runner.ts`. Until `runner.ts` declares the field, `npm run typecheck` refuses the extra property. The orchestrator moved the brief to the parked cell of the hold table on `system-skilled-bots` as `9f9968b1d35` |
| 4 | REQ-004 is built in `answer.ts` and `memory.ts`, and the `runner.ts` brief carries no IO-22 change | The runner already writes the proposing run's id as the memory proposal item's `runId`, so the answer that confirms the proposal stores that id on the entry it appends |
| 5 | A bare `channel` surface still answers and stores no surface | The four chat transports pass `channel` until their parked briefs land. The answer checks it against the roster as before and never guesses a channel name |
| 6 | A memory append refuses a text whose last ` \| ` part reads as a run field, when the entry carries no run id | Such a line would read back with a run id it never had. `memory-entry-invalid` with detail `text` names it. The guard covers new appends only: a line written before the field whose text ends in ` \| run:<id>` now reads with that run id and the shorter text, because a positional optional sixth field cannot tell the two apart. The repair is `bots remember --forget <entry-id>`, then remember the fact again |
| 7 | The run record's `workflow` group holds `workflowId` and `step` | The row names the workflow and the step. 011 sets the group and owns `run-record.ts` after this child, so it may refine the shape. `request.workflowId` already names the bot a request runs, so `workflow.workflowId` would name a different thing under the same key, and 011 owns any rename before `records.md` section 4 prints the shape |
| 8 | The count `status --unregister` hides is read from the status index, with the installed bots passed in | `identityRowCount` counts one row per bot that ran or is installed and one per unanswered item, and 0 for an identity already retired, so a second retirement claims nothing. T005 passes the installed non-drain bot ids from `installedFor` and reads the count before `retireIdentity`, once 018.007 merges |
| 9 | The surface is stored on the answer only | D1 and REQ-001 say so. D6 lists what the run record gains and names no surface. A run reaches the answer through `exit.needsYouItemId` or `request.resumedItemId`. `stampAnsweredBy` in `answer.ts` is where a run record stamp would land if the operator amends D6 |
| 10 | The quarantine sort pin adds a hand-named case beyond the pre-review's fix | `quarantineByReason` reads reason files in file name order, and real request ids are hashes, so reordering the quarantine calls did not kill a reversed list. Three files named `rq-a`, `rq-b` and `rq-c` with reasons out of order make the sorted order differ from both the listing and its reverse |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Optional `surface` on a stored answer | It reads `terminal` or `channel:<name>`, and the screen answers through the CLI and reads `terminal` |
| `bots runs` is a pure read over `run-history.ts` | It reads the history newest first |
| `status` lists quarantined requests by reason | The intake's 2xx half is 010's |
| Optional `runId` as a sixth memory field | A five-field line still reads |
| `durationMinutes` on a status row | It is null when none was measured |
| Nullable `workflow` and `request.eventKey` on the run record | `workflow` stays null until 011 sets it |
| `status --unregister` prints the count of rows it hid | The operator reads how many rows the flag hid |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | Not run. Each fails today, because nothing is built. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W25 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---
