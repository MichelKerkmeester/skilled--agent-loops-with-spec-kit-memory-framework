---
title: "Implementation Summary"
description: "Partial state of phase 13: the decision record and the skill install are built."
trigger_phrases:
  - "grants and skills implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills"
    last_updated_at: "2026-11-29T18:41:07Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017, 018.001, 018.008, 018.009 and 018.012 are merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-013-grants-and-skills"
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
| **Spec Folder** | 013-grants-and-skills |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

T000 to T002 and the `answer.ts` brief of T003 are built from base `384f58ee723`, with the eight pre-review fixes of 2026-12-01 applied. The rest waits on its holds.

### Phase 13: grants-and-skills

Approvals that stick: an approved skill lands as a skill, and the operator can give one bot a standing grant for one action kind that always expires. The phase gives you a skill file the loader reads and a grant you can list and revoke.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts`, `skills.ts`, `answer.ts` | Built | The step-seeded draft, the shared size rule, the install a confirm runs and its refusals: `skill-too-large`, `skill-target-unsafe`, `skill-exists`, `proposal-stale`, `proposal-hidden-character`, `proposal-secret` and `skill-unwritten` |
| `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts`, `needs-you.ts`, `runner.ts`, `state-root.ts` | Planned | The grant store and the ladder rung |
| `.skilled/bin/bots.cjs` | Planned | `--scope always --expires`, `grants list` and `grants revoke` |
| `.skilled/crates/bots-tui/src/keys.rs`, `src/state.rs`, `src/model.rs`, `src/cli.rs`, `src/view/overlay.rs`, `tests/answer_flow.rs` | Planned | The grant row of UI-30 and its confirm line |
| `.skilled/skills/system-skilled-bots/runtime/tests/skill-proposal.vitest.ts`, `answer.vitest.ts` | Built | The IO-29 tests, the pre-review cases included |
| `.skilled/skills/system-skilled-bots/runtime/tests/approval-ladder.vitest.ts` | Planned | The IO-31 tests |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `refusals.md` | Planned | The grant record and the two expiry refusals |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/decision-record.md` | Built | The IO-31 record T001 wrote from the recorded answer, and the Q051 ruling on existing skill names |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: 384f58ee72311c20d31817b734388c1efbc9a53f

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | IO-31 is built in full, D2 to D4 are replaced and REQ-004 has no `Waived` branch | Operator answer "Bot + kind, with expiry" of 2026-11-29 (Q040), which overrides `006-approval-grants/spec.md:204` |
| 2 | REQ-005 to REQ-008 are added, one per part of the answer the plan did not test | The answer needs an expiry on every grant, a cap, list and revoke verbs refused inside a bot run and a numbered grant option in the approval prompt |
| 3 | The grant verbs, `--scope always --expires`, the two refusals and the 24-hour cap are the orchestrator's defaults, and the grant is a numbered option in the approval prompt | The operator chose the scope (Q040) and the numbered prompt (Q042), not these names. `bots grants list\|revoke` follows `006-approval-grants/spec.md:204` |
| 4 | REQ-003's check joins S1 | A child goal holds three to seven criteria |
| 5 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 6 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 7 | The run's recorded steps (D1) are read from the run's observability stream, one numbered line per row as `<event> (<status>)`, and a run with no readable stream says it recorded no steps | No run record field holds steps. The stream named by `evidence.observabilityStream` is the one ordered list of what a run did, and the old stub pointed at the ledger, which holds only dispatch failure rows |
| 8 | The draft is installed by the answer's settle step, after a budget check in its precheck step, so an over-budget confirm refuses `skill-too-large` with the item still open | REQ-002 says an over-budget draft "writes nothing". The precheck runs before the answer is written, and the install checks the budget again before its first write. A write that fails after the answer leaves the item answered with no skill, and the same answer sent again retries the install |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The draft lands in its skill folder and the loader reads it | An over-budget draft is refused by name, and the draft body holds the run's recorded steps rather than a stub line |
| The decision record is written from the recorded answer, not a new question | The answer "Bot + kind, with expiry" (Q040) overrides the scope `006-approval-grants/spec.md:204` recorded as too wide |
| One bot, one action kind and an expiry on every grant | There is no grant without an expiry, and the 24-hour cap is the orchestrator's default, so the record marks it revisable |
| A grant store, a ladder rung, the two grant verbs and the grant row with its confirm line and no letter key. It follows the approved parity key map and interaction spec of `016.004` | The names and the refusals `grant-expiry-required` and `grant-expiry-over-cap` are the orchestrator's defaults, revisable in the record |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| T000 setup on `384f58ee723` | `node .skilled/bin/bots.cjs answer x yes --scope always 2>&1 \| head -1` still prints `bots: grant-scope-unsupported: ...`, `sed -n 204p .../006-approval-grants/spec.md` still holds "Bot plus kind is too wide", and the key map's Approved row reads `Met` (`rg -c` prints `1`). 018.017, 018.001 and 018.008 read Complete in the 018 map |
| T001 decision record | `rg -c -i '^\| \*\*Scope\*\* \|' decision-record.md` prints `1` |
| T002 skill install | `vt skill-proposal.vitest.ts IO-29` prints `1`, `vt skill-proposal.vitest.ts "IO-29 budget"` prints `1`, `npx vitest run tests/skill-proposal.vitest.ts tests/skills.vitest.ts` passes 25 of 25 and `npm run typecheck` exits 0. Dropping the size check or the step seeding each fails one IO-29 test |
| T003, the `answer.ts` brief | `vt answer.vitest.ts IO-29` prints `1`, and `npx vitest run tests/answer.vitest.ts tests/skill-proposal.vitest.ts tests/cli-run.vitest.ts` passes 95 of 95. Skipping the draft check before the answer is written fails the over-budget IO-29 test. The `bots.cjs` brief waits for the surface set |
| Runtime gate after the open tasks | `suite-lock.sh $RT npm test` exits 0 with 61 files and 1088 tests passed, against the base's 61 and 1080. `npm run typecheck` exits 0 |
| Pre-review fixes of 2026-12-01 | One commit each, each with a test that fails when its fix is reverted: P2-4 guarded temp cleanup, P1-1 `skill-target-unsafe`, P1-2 `skill-exists` (Q051), P1-3 `proposal-stale` on a changed install, P2-5 the answer-time recheck and the C0 set, P2-7 three mutant-killing tests. P2-6, the five chat transports passing `skilledTree`, waits for the surface turn after 018.012 merges |
| Runtime gate after the fixes | `suite-lock.sh $RT npm test` exits 0 with 61 files and 1099 tests passed, against the base's 61 and 1080. `npm run typecheck` exits 0 |
| Goal criteria and acceptance rows | Not run yet. The build is partial: the surface set and the 018.009 and 018.011 merges hold the rest |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The grant verbs, the `--expires` flag and the 24-hour cap are the orchestrator's defaults.** The operator chose the scope, not these names, and T001 records them as revisable in `decision-record.md`. The operator's answer at Q040 would confirm the scope, and the record's own rows would confirm the names.
3. **The two refusals are the orchestrator's defaults.** T001 records them as revisable in `decision-record.md`.
4. **The W30 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---

