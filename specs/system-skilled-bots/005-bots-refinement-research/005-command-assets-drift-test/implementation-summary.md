---
title: "Implementation Summary"
description: "Build record for set C of the bots refinement. The /bots:run, /bots:create and /bots:schedule assets now match the CLI grammar and its outcomes, and a two-way comparator holds them there."
trigger_phrases:
  - "command assets drift test implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test"
    last_updated_at: "2026-12-10T13:28:06Z"
    last_updated_by: "implementation-pass"
    recent_action: "Built the asset fixes, the VERB_SPECS export and the comparator"
    next_safe_action: "Run the three route checks in a disposable checkout, which T032 to T034 record as blocked"
    blockers:
      - "T032, T033 and T034 need a live /bots:* route, which a dispatch without an AI CLI cannot execute"
    key_files:
      - ".skilled/commands/bots/assets/bots-run-auto.yaml"
      - ".skilled/commands/bots/assets/bots-run-confirm.yaml"
      - ".skilled/skills/system-skilled-bots/runtime/tests/command-assets.vitest.ts"
      - ".skilled/bin/bots.cjs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-command-assets-drift-test"
      parent_session_id: null
    completion_pct: 92
    open_questions: []
    answered_questions: []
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
| **Spec Folder** | 005-command-assets-drift-test |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
| **Status** | Complete |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Build set C of the bots refinement is in place. Each `/bots:*` route now names only CLI grammar that parses and states the outcome the CLI really produces, and one test reads those routes against the CLI in both directions.

- **A refused form stops before the verb runs.** Both run workflows carry one refusal step that names the CLI form to run for each unmodeled chat and remember request, so a request to forget a fact answers with `bots remember --forget <entry-id>` instead of appending the sentence as a new fact. In the confirm workflow the refusal sits above the checkpoint, so the operator is never asked to approve a call the route refuses.
- **A standing grant is reachable.** The answer step of both run workflows takes `scope` and `expires` and appends `--scope` and `--expires` when the operator gives them. The CLI validates both values, so the route passes them through.
- **A healthy drain reports success.** The exit step of both run workflows ends STATUS=OK and quotes the remain line for a drain that exits 1 with requests left for the next pass. Every other exit keeps its meaning and the CLI exit stays 1.
- **The listener left the run route.** `listen` is gone from the channel actions of `run.md`, from both channel inputs and from the presentation row. A `channel listen` request stops with STATUS=FAIL before the verb runs and names `/bots:schedule`, whose listener job owns it.
- **The grant and run remedies have a route.** `grants list`, `grants revoke`, `workflow approve` and `stop` are route verbs, with their inputs, one `--repo` step each, and a presentation row, a usage entry and a prompt line. The run mode reference names `bots stop` and `bots workflow approve`, and `ARCHITECTURE.md` records `secret`, `runs`, `setup`, `ui` and `intake` as CLI or screen only.
- **The bot id is checked before the branch.** Both create workflows check `{bot_id}` against the id grammar ahead of the recipe and template branch, so an id holding `../` never reaches the write of the bot file.
- **A success shows what the CLI printed.** The run and schedule success templates gained an Output field, the schedule status line points at it for the jobs that draw no row, and the status success template quotes stdout and stderr together for the read failures that land on stderr.
- **The comparator is new.** `runtime/tests/command-assets.vitest.ts` reads every CLI call out of the eight workflow assets and parses it through the exported `parseArgs`, then holds every option of an owned verb to a step that names it or a waiver with its reason. It fails on a stale waiver and on a CLI verb with neither an owner nor a CLI-only record.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/bots/assets/bots-run-auto.yaml` | Modified | Refusal step, `scope` and `expires` inputs and answer step, drain exit rule, `listen` removed and refused, the four new verb steps |
| `.skilled/commands/bots/assets/bots-run-confirm.yaml` | Modified | The same five changes, with both refusal steps above the checkpoint |
| `.skilled/commands/bots/assets/bots-run-presentation.txt` | Modified | Output field, `scope`, `expires`, `grant_id` and `workflow_id` rows, usage line, `listen` removed from the channel row |
| `.skilled/commands/bots/assets/bots-schedule-presentation.txt` | Modified | Output field, and the status line points at it |
| `.skilled/commands/bots/assets/bots-status-presentation.txt` | Modified | Output field that quotes stdout and stderr |
| `.skilled/commands/bots/assets/bots-create-auto.yaml` | Modified | Bot-id check moved above the recipe branch |
| `.skilled/commands/bots/assets/bots-create-confirm.yaml` | Modified | Bot-id check moved above the recipe branch |
| `.skilled/commands/bots/run.md` | Modified | Argument hint and verb list gained the new verbs, `listen` removed from the channel actions |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md` | Modified | Drain row states the exit 1 meaning, rows for `bots stop` and `bots workflow approve` |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md` | Modified | Verb list gained grants, `workflow approve` and `stop` |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | Modified | One sentence records the five CLI or screen only verbs |
| `.skilled/bin/bots.cjs` | Modified | `VERB_SPECS` added to the export list, with no behavior change |
| `.skilled/skills/system-skilled-bots/runtime/tests/command-assets.vitest.ts` | Created | The two-way comparator with its waiver list and four cases |
| `.skilled/skills/system-skilled-bots/runtime/tests/README.md` | Modified | One section and one row for the new file |
| `description.json` | Regenerated | Its description follows the spec synopsis the validator derives, and its level is the declared one |
| `graph-metadata.json` | Regenerated | Re-derived so the stored source fingerprint matches the four docs |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The order is the one `tasks.md` records. The baseline suite ran before any edit, then the assets changed, then the CLI export, then the comparator last so its first run would start green.

The comparator did not start green, and both failures were real. The first was a reverse check that could not see an option written inside brackets, so `schedule --port`, `schedule --team`, `activity --json` and `routines --json` read as undeclared. The second was the answer step, whose prose repeated `--scope` after the command, so removing the flag from the command still left the word and the negative case could not fail. The declaration strip now reads brackets and semicolons, and the answer step says "adding both when given", which leaves the command as the one place that names each flag.

The CLI export landed as one line. The file already carried three hunks from an earlier phase, so the task's `1 insertion(+), 1 deletion(-)` diff stat cannot hold in this shared worktree. The export line is the only line this phase touched.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The comparator lands after the asset edits | Its first run then starts green, so a later red run shows a real drift |
| Refusal steps name each CLI form with the command prefix | The reverse check counts a named form as declared, so deleting the refusal fails the test for those flags |
| The forward check judges grammar, not values | `parseArgs` also enforces value rules, and a generic bot id cannot satisfy the intake-only flags |
| Two value-refusal prefixes are allowed, and no others | `schedule install` takes a generic bot id in the asset, so the two intake refusals are the value rule the step leaves to the operator |
| The waiver list holds 32 entries | The inventory came out below the planning estimate of about 35, because the refusal steps declare the chat and remember forms they name |
| The status template quotes stdout and stderr | The read failures are written to stderr, so a stdout-only field does not close O12 |
| The drain exit rule lives in the exit step | The exit step already owns the meaning of every code, so the exception sits beside the meaning it changes |
| The status was Planned at planning time and is Complete now | The planning pass accepted the brief's status, and completion moves it |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Baseline suite, before any edit | `Test Files  1 failed \| 101 passed (102)` and `Tests  1 failed \| 1945 passed (1946)`. The failure is `tests/cli-run.vitest.ts > bots activity and inbox > payload types`, which reports three rows with no delivery |
| `npx vitest run --no-coverage tests/command-assets.vitest.ts` | `Test Files  1 passed (1)` and `Tests  7 passed (7)` |
| `npx vitest run --no-coverage tests/command-assets.vitest.ts -t "scope"` | `Tests  1 passed \| 6 skipped (7)`, so the negative case is the one that ran |
| `npm run typecheck` | Exited 0 and printed no `error TS` line |
| Full suite, after the edits | `Test Files  1 failed \| 102 passed (103)` and `Tests  1 failed \| 1952 passed (1953)`. The one failure is the baseline test, unchanged, and the delta is the seven new tests |
| `node -e "console.log(typeof require('./.skilled/bin/bots.cjs').VERB_SPECS)"` | `object` |
| `git diff -U0 \| rg -P "\x{2014}"` | Printed nothing |
| `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test --strict` | `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED` |
| Document quality, `extract_structure.py` | `spec.md` 87, `plan.md` 87, `tasks.md` 75 and this file 79 |
| `rg -o "\[YOUR_VALUE_HE[R]E:" <packet>/*.md \| wc -l` | 0 |
| Route checks T032, T033 and T034 | Not run. This dispatch cannot start a `/bots:*` route, so the three carry a blocked mark with the evidence that stands in for them |

### Baseline drift

The full suite result is compared against the run recorded before the first edit. Both runs fail the same single test and no other, and the new file adds seven passing tests.
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Three route checks did not run.** T032, T033 and T034 need a live `/bots:run` or `/bots:create` call in a disposable checkout, which a dispatch without an AI CLI cannot start. The CLI fact behind the drain rule is confirmed by `tests/queued-run.vitest.ts:278-279`, and the other two rest on the asset line order that T013, T015 and T016 record.
2. **The worktree was not clean at the start.** T001 found 29 modified paths from earlier phases, none under `.skilled/commands/bots`. The scoped diff for this phase is the fourteen files above.
3. **The CLI diff stat cannot match the task text.** `bots.cjs` already held unrelated edits, so the export line is shown by its own scoped diff rather than by the file total.
4. **The waiver list is a judgment.** A route that hands its argv to the CLI cannot spell out one flag per form, so 32 options carry a written reason. A waiver turns red once a step declares the option, which is what keeps the list from outliving the gap it excuses.
5. **The comparator reads prose.** It extracts from `node .skilled/bin/bots.cjs` to the first clause break. A future step that writes a command past a comma or an `and` would read as a shorter command, and the extraction guard would report it rather than pass silently.
<!-- /ANCHOR:limitations -->

---
