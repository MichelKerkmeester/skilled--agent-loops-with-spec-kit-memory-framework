---
title: "Implementation Summary"
description: "Built state of phase 8: answers name their surface, memory entries their run, run records their event and workflow, and bots runs and status list the runs and lost events."
trigger_phrases:
  - "record provenance implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance"
    last_updated_at: "2026-12-01T03:00:00Z"
    last_updated_by: "018-008-unit-orchestrator"
    recent_action: "Closed the phase after the round one fixes"
    next_safe_action: "Re-review the round one fixes, then merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-008-record-provenance"
      parent_session_id: null
    completion_pct: 100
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
| **Status** | Complete |
| **Completed** | 2026-12-01 |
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
| `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts`, `answer.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts`, `channel-terminal.ts`, `run-record.ts`, `request-drain.ts`, `status.ts`, `status-index.ts`, `request-queue.ts`, `memory.ts`, `runner.ts`, new `run-history.ts` | Modified | The new fields and the run history read |
| `.skilled/bin/bots.cjs` | Modified | The `runs` verb and the count `status --unregister` prints |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts`, `run-record.vitest.ts`, `status.vitest.ts`, `status-index.vitest.ts`, `memory.vitest.ts`, `request-queue.vitest.ts`, new `run-history.vitest.ts`, `channel-transports.vitest.ts`, `channel-conformance.vitest.ts` | Modified | One named test per row |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` sections 2, 4 and 7, `cli-json.md` | Modified | The new fields and the verb's output |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Modified | The new `run-history.ts` and the fields |
| `ARCHITECTURE.md`, `assets/architecture-map.html` | Modified | Z5: every record provenance connection moves to built, the CLI verb table gains `bots runs` |
| Z1 pages: the hub `README.md`, `runtime/tests/README.md`, the status mode's `SKILL.md`, `README.md` and `references/status-and-inbox.md`, the execution mode's `references/messaging-channels.md` and `references/run-queue-and-answer.md`, five feature catalog pages, one memory playbook scenario, the contract pages `answer-seam.md`, `refusals.md`, `runtime-architecture.md`, `versioning.md` and `prompt-sections.md`, and two Fields rows of the screen contract | Modified | Each page that quoted a changed line, flag or key, see deviations 11 to 13 |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: afe33607c635d14e5f25215c5c313c38866d63d3

### Setup

T000 ran on 2026-11-30 in the unit's worktree, cut from `system-skilled-bots` at the base above. 018.017 has merged there as `aa8a3bbb016`. Both Measured Behavior checks still show the gap: `rg -c quarantin $RT/lib/status.ts` and `rg -c surface $RT/lib/needs-you.ts` each exit 1.

018.004 merged on `system-skilled-bots` as `006520b8a36` and reached this worktree as `4ffd7620fba`, which freed the `runner.ts` and `request-drain.ts` briefs of T002. Both are built. 018.007 merged as `77a99e0e7b2` and reached this worktree as `0de205e0022`, which freed the four chat transport briefs of T001 and T005, and the coordinator handed this child the surface set for T006, T007, Z1 and Z5. All are built, and no task is parked.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 2 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 3 | The `request-drain.ts` brief of T002 waits with the `runner.ts` brief, though the hold table runs it at open | Its one edit passes the event key on the queued run request, an object literal typed by `RunRequest` in `runner.ts`. Until `runner.ts` declares the field, `npm run typecheck` refuses the extra property. The orchestrator moved the brief to the parked cell of the hold table on `system-skilled-bots` as `9f9968b1d35` |
| 4 | REQ-004 is built in `answer.ts` and `memory.ts`, and the `runner.ts` brief carries no IO-22 change | The runner already writes the proposing run's id as the memory proposal item's `runId`, so the answer that confirms the proposal stores that id on the entry it appends |
| 5 | A bare `channel` surface still answers and stores no surface | Every chat transport now passes `channel:<name>`, and a test fails when one goes back to `channel`. Any other caller that passes bare `channel` is checked against the roster as before, and the answer never guesses a channel name |
| 6 | A memory append refuses a text whose last ` \| ` part reads as a run field, when the entry carries no run id | Such a line would read back with a run id it never had. `memory-entry-invalid` with detail `text` names it. The guard covers new appends only: a line written before the field whose text ends in ` \| run:<id>` now reads with that run id and the shorter text, because a positional optional sixth field cannot tell the two apart. The repair is `bots remember --forget <entry-id>`, then remember the fact again |
| 7 | The run record's `workflow` group holds `workflowId` and `step` | The row names the workflow and the step. 011 sets the group and owns `run-record.ts` after this child, so it may refine the shape. `request.workflowId` already names the bot a request runs, so `workflow.workflowId` would name a different thing under the same key, and 011 owns any rename before `records.md` section 4 prints the shape |
| 8 | The count `status --unregister` hides is read from the status index, with the installed bots passed in | `identityRowCount` counts one row per bot that ran or is installed and one per unanswered item, and 0 for an identity already retired, so a second retirement claims nothing. T005 passes the installed non-drain bot ids from `installedFor` and reads the count before `retireIdentity`, once 018.007 merges |
| 9 | The surface is stored on the answer only | D1 and REQ-001 say so. D6 lists what the run record gains and names no surface. A run reaches the answer through `exit.needsYouItemId` or `request.resumedItemId`. `stampAnsweredBy` in `answer.ts` is where a run record stamp would land if the operator amends D6 |
| 10 | The quarantine sort pin adds a hand-named case beyond the pre-review's fix | `quarantineByReason` reads reason files in file name order, and real request ids are hashes, so reordering the quarantine calls did not kill a reversed list. Three files named `rq-a`, `rq-b` and `rq-c` with reasons out of order make the sorted order differ from both the listing and its reverse |
| 11 | Z1 audited every line citation into a runtime file this child changed, not only the ones its edits moved | A script moved 193 citations in `ARCHITECTURE.md` and `$P/contracts/` with their lines from `77a99e0e7b2`, the 007 head, and a second run moves none. Many were already wrong at that head: twelve pointed at a blank line, a brace or a bare comment line, and others at an unrelated line. Five audit briefs then read each of the 314 citations against its sentence and fixed 116, changing only the cited line, and in two `prompt-sections.md` citations the cited file from `runner.ts` to `dispatch.ts`; no prose changed. The screen contract and `design/architecture.md` under `003-terminal-screen` pin their lines to a named commit and were left as they are |
| 12 | The status mode keeps its four read verbs, and `bots runs` is named for the operator | The mode's Bash grant and the `/bots:status` command's grant cover only `status`, `activity`, `inbox` and `routines`. Widening a grant is outside this child's files, so `status-and-inbox.md` names `bots runs` as the operator's command. `ROUTER.md` is unchanged, because a router edit moves the hub's compiled activation hash |
| 13 | Z1 wrote pages outside the Files to Change table | The table names only the contracts and `lib/README.md`. Each added page quoted a changed line, flag or key, and the screen contract gains two Fields rows because `cli-json.md` sends a change to a screen verb there first. CHK-022's path list grows by these pages |
| 14 | A stale-index count case joins IO-34 | Reverting the `refreshStale` call before the count passed every IO-34 case, so a run that landed after the index was built went uncounted. The new case fails when that call is removed |
| 15 | Two round one commits do not map one finding to one commit | The WF-11 test of r1-2 landed in `e67d579069a` beside the r1-3 case, two commits before its fix `2e66227de7f`, after a malformed patch failed to split the test file. The r1-5 and r1-7 doc fixes share `16a6d50d62f`, because the spec remint gate refused a commit staging one of two edited documents under one parent. Neither commit was rewritten, and `evidence/review.md` names both |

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
| Goal criteria and acceptance rows | Every goal criterion is checked and every acceptance row reads `Met` with its evidence |
| Reviews | The Fable medium pre-review and the Opus high round one under Q049, with every finding's commit and revert proof in `evidence/review.md`. V-S6 prints `17` and the fail count prints nothing |
| `npm test` in `runtime/`, through `suite-lock.sh` | 61 files and 1080 tests pass, `npm_exit=0`, on the head after the round one fixes |
| `npm run typecheck` in `runtime/` | exit 0 |
| The row checks `vt answer.vitest.ts IO-14`, `vt channel-conformance.vitest.ts IO-14`, `vt status.vitest.ts WF-11`, `vt status.vitest.ts IO-23`, `vt status.vitest.ts IO-34`, `vt run-history.vitest.ts IO-15` | each prints `1` |
| Revert proofs for the transport surfaces, the duration part, the quarantine lines, the unregister count and its refresh, the CLI count line and the `runs` dispatch | each mutant fails its filtered test and the file is restored byte for byte |
| `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs runs 2>&1 \| head -1 \| rg -c -e 'unknown verb' -e 'child-write-refused'` | prints nothing, so a bot run may read the run history |
| `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` | `PASS` with `scenarios=58` and `violations=0` |
| `python3 .skilled/skills/sk-doc/sk-create-feature-catalog/scripts/validate_catalog_package.py --package system-skilled-bots` | `PASS`, 0 fail and 0 warn |
| `rg -c -F '[planned: record-provenance]'` over `ARCHITECTURE.md` and `assets/architecture-map.html` | prints nothing |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W25 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---
