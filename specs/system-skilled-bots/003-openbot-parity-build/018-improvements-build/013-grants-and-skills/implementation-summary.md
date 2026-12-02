---
title: "Implementation Summary"
description: "Built state of phase 13: an approved skill lands as a skill, and a standing grant for one bot and one kind always expires."
trigger_phrases:
  - "grants and skills implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills"
    last_updated_at: "2026-11-29T18:41:07Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Closed the unit at Z4"
    next_safe_action: "Merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-013-grants-and-skills"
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
| **Spec Folder** | 013-grants-and-skills |
| **Status** | Complete |
| **Completed** | 2026-12-02 |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The build is done and passed its review on 2026-12-02. An approved skill proposal lands in its skill folder within the 16 KiB budget, and an over-budget draft is refused by name and writes nothing. The operator gives one bot a standing grant for one action kind with `bots answer <item-id> <text> --scope always --expires <hours>`, lists grants with `bots grants list` and ends one with `bots grants revoke <grant-id>`. Every grant expires within 24 hours. A live grant answers a parked question only when the question has no options and its words name exactly the granted kind and no other. The screen offers the grant as row 2 of the approval prompt and opens a confirm line before it grants.

### Phase 13: grants-and-skills

Approvals that stick: an approved skill lands as a skill, and the operator can give one bot a standing grant for one action kind that always expires. The phase gives you a skill file the loader reads and a grant you can list and revoke.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts`, `skills.ts`, `answer.ts` | Modified | The step-seeded draft, the shared size rule, the install a confirm runs and its refusals, and `--scope always --expires` with `grant-expiry-required` and `grant-expiry-over-cap` |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts`, `approval-ladder.ts`, `needs-you.ts`, `runner.ts`, `action-kind.ts`, `request-queue.ts`, `request-drain.ts`, `run-record.ts`, `definition.ts` | Modified | The grant store, the ladder rung, the grant answer with its lock, the one-kind check with its mention rule and the end of the `runner.ts` and `request-queue.ts` import cycle |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-terminal.ts`, `channel-whatsapp.ts`, `channel-signal.ts`, `channel-slack.ts`, `channel-telegram.ts` | Modified | A chat confirm installs into the tree the proposal read |
| `.skilled/bin/bots.cjs` | Modified | `--scope always --expires`, `grants list` and `grants revoke`, each refused inside a bot run |
| `.skilled/crates/bots-tui/src/keys.rs`, `src/state.rs`, `src/model.rs`, `src/cli.rs`, `src/view/overlay.rs`, `tests/answer_flow.rs`, `tests/render_keys.rs` | Modified | The grant row of UI-30 with its confirm line and no letter key |
| `.skilled/skills/system-skilled-bots/runtime/tests/skill-proposal.vitest.ts`, `answer.vitest.ts`, `approval-ladder.vitest.ts`, `runner.vitest.ts`, `action-kind.vitest.ts`, `request-queue.vitest.ts`, `cli-run.vitest.ts`, `cli-chat.vitest.ts` | Modified | The IO-29 and IO-31 tests and one test for each review fix |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `refusals.md`, `answer-seam.md`, `cli-json.md`, `prompt-sections.md`, `runtime-architecture.md`, `versioning.md` | Modified | The grant record, the grant id, the two expiry refusals and the moved line citations |
| `specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/design/records.md`, `design/fixtures/README.md`, `design/fixtures/action-kinds.json` | Modified | The declaration rule now takes the strictest declared kind |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `assets/architecture-map.html`, the lib README, three execution and status references, two feature catalog pages and five playbook pages | Modified | Z5 and Z1: the built connections, the quoted lines and the moved citations |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/decision-record.md` | Built | The IO-31 record from Q040, the Q051 and Q057 rulings, the one-kind and excluded-word rulings and the definition of a form |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

T000 to T007 and Z1 to Z5 are built, verified and committed. The pre-review ran in two rounds and the review in eight, and every finding is fixed in its own commit. The unit closes at `HANDOFF CLOSE`. The operator accepted the unrated vocabulary class as a documented residual on 2026-12-02, so the merge condition in ADR-001 is met, and the coordinator merges the unit and sets its row in the 018 map.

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
| 9 | Z4 leaves the 018 map status to the merge | The coordinator sets each unit's row in `018-improvements-build/spec.md` when it merges the unit, and this unit commits no parent file |
| 10 | The goal's review criterion is the Q049 either form | Goal criterion 6 already accepts a Fable medium or an Opus high pass row (Q049). Every review of this unit ran on Fable 5.2 medium, so the Fable form in AC-014 and S6 holds as well |
| 11 | The round eight P2-1 test lines differ from the review's | The review's gap question `grant the new contractor read access` holds four gap words and its `announced` question names `release`, a post word, so neither failed its mutant when run. The committed lines use a three-word gap and a `launch` question, and each fails its mutant |
| 12 | CHK-030 and CHK-031 read `Base..HEAD` | That range also holds the units merged into this branch, and it still lists no `package.json` and no license file |

### Review rounds

Z2 round one ran on Fable 5.2 medium over `3e2c50b5f88...b16d2e67b29` and returned revise with 2 P1 and 5 P2. Rounds two to eight each re-read the fixes on Fable 5.2 medium. Round two passed with 4 P2. Round three passed with 2 P2, and the operator's ruling "Fix, treat it as P1" turned it into revise. Rounds four to seven each returned revise with 1 P1, as each found further forms that named a second kind beside a granted one. The coordinator settled where a form ends with three auto-decisions, the prefix match, the round five vocabulary and the definition of a form, and ADR-001 records each as a coordinator auto-decision and not an operator answer. Round eight, a full re-review of `bf64c449624`, passed with 1 P2, which `29b32cc5b08` fixed. Every row is in `evidence/review.md`.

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
| A standing grant answers only a question whose words name exactly the granted kind | The operator ruled "Exactly one kind", "Exclude them from grants" and "Refuse grants on 'other'" (Q057). The definition of a form is the coordinator's auto-decision |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cd .skilled/skills/system-skilled-bots/runtime && npm run typecheck` | Exit 0 |
| `bash .skilled/skills/.state/openbot-build/suite-lock.sh <runtime> npm test` | Exit 0 at `29b32cc5b08`: 67 files and 1354 tests passed, against 61 files and 1080 tests on the base |
| `rows_tested IO-29 IO-31 UI-30` and the filtered run of IO-29 and IO-31 | No `no test for` line, and the filtered run prints `1` with 53 tests passed in 5 files |
| The crate's format, lint and tests | Each exits 0, with 466 tests passed. `ct io_31_` prints `1` and `ct ui_30_` prints `2` |
| The child-write bar | S4 prints `6` and V-007 prints `4` |
| `validate-playbook-package.cjs --package system-skilled-bots` | `PASS` with `scenarios=58` and `violations=0` |
| The contracts and the map | `refusals.md` names both grant refusals, and no `[planned: grants-and-skills]` tag is left |
| The review | Round eight returned pass with 1 P2. `29b32cc5b08` fixed it with four test lines, and each fails its mutant when the code is changed back. `rg -c '\| fail \|$' evidence/review.md` prints nothing |
| `validate.sh <this folder> --strict` | `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A grant answers by its word lists, a documented residual.** A second action named by a word the definition of a form does not build, such as `renew`, `merge`, `deploy` or `log in as`, joins the unrated vocabulary class, and a live grant still answers such a question. Under a `send` grant `Send the report and deploy the build?` is answered. The operator accepted this as a documented residual on 2026-12-02, answering "Accept it, documented (Recommended)". Grants are opt-in, per bot and per kind, and the user guide tells operators to give one only where that is acceptable.
2. **A mention sends some ordinary questions to the operator.** The mention check is wider than the classifier, so `Pay the cancellation fee?` or `Send the Postgres backup report to the team?` still asks under a matching grant. This is the safe direction, and the coordinator accepted it.
3. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. At Z4 this unit's own commits outside the spec folders add 4,110 lines and remove 761: about 2,139 added in the runtime modules, `bots.cjs` and the crate sources and 1,766 in tests, which fits Level 3.
4. **The grant verbs, the `--expires` flag, the 24-hour cap and the two refusals are the orchestrator's defaults.** The operator chose the scope at Q040, not these names, and `decision-record.md` records them as revisable.
5. **The W30 bound of 3 Vibe workers at once is the plan's allocation.** The wave's elapsed time was not measured, so the bound is neither confirmed nor refuted.
<!-- /ANCHOR:limitations -->

---

