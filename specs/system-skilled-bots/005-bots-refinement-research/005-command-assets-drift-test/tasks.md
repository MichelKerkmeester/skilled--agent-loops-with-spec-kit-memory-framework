---
title: "Tasks: Phase 5: command-assets-drift-test"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "command assets drift test tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 5: command-assets-drift-test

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

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

Paths are relative to the repository root. `A` is `.skilled/commands/bots/assets` and `R` is `.skilled/skills/system-skilled-bots/runtime`. The verify commands spell out the full paths, so each one runs as written.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Confirm the touched bot paths are clean before any edit (`.skilled/commands/bots`, `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots`). Verify: `git status --short -- .skilled/commands/bots .skilled/bin/bots.cjs .skilled/skills/system-skilled-bots` prints nothing.
- [ ] T002 [P] Record the runtime suite baseline before any edit (`.skilled/skills/system-skilled-bots/runtime`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage` ends with `Test Files` and `Tests` summary lines, and the failing test names, if any, are copied into implementation-summary.md.
- [ ] T003 Re-open the cited CLI lines that the edits depend on (`.skilled/bin/bots.cjs`) and note any drift in implementation-summary.md. Verify: `rg -n "VERB_SPECS = \{|^module.exports|remain in the watched folder" .skilled/bin/bots.cjs` prints lines starting with `275:`, `975:` and `4147:`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T004 Add the refusal step for the unmodeled chat and remember forms after the "run exactly one verb" step and before the chat step (`.skilled/commands/bots/assets/bots-run-auto.yaml`). Verify: `rg -n -- "--forget" .skilled/commands/bots/assets/bots-run-auto.yaml` prints the refusal line, and that line contains `STATUS=FAIL`.
- [ ] T005 Add the same refusal step to the confirm workflow, placed before the checkpoint (`.skilled/commands/bots/assets/bots-run-confirm.yaml`). Verify: `rg -n -- "--forget" .skilled/commands/bots/assets/bots-run-confirm.yaml` prints the refusal line, and its line number is lower than the `checkpoint:` line number that `rg -n "checkpoint:" .skilled/commands/bots/assets/bots-run-confirm.yaml` prints.
- [ ] T006 Add the `scope` and `expires` inputs and the answer step that appends `--scope {scope}` and `--expires {expires}` when given (`.skilled/commands/bots/assets/bots-run-auto.yaml`). Verify: `rg -n -- "--scope \{scope\}" .skilled/commands/bots/assets/bots-run-auto.yaml` prints the answer step line, and that line says "when given".
- [ ] T007 Add the same `scope` and `expires` inputs and answer step to the confirm workflow (`.skilled/commands/bots/assets/bots-run-confirm.yaml`). Verify: `rg -n -- "--scope \{scope\}" .skilled/commands/bots/assets/bots-run-confirm.yaml` prints the answer step line, and that line says "when given".
- [ ] T008 Add `scope` and `expires` rows to the run presentation's resolution table and to its consolidated prompt (`.skilled/commands/bots/assets/bots-run-presentation.txt`). Verify: `rg -c "scope|expires" .skilled/commands/bots/assets/bots-run-presentation.txt` prints 4 or more.
- [ ] T009 Add the Output field after the Exit line in the run success block (`.skilled/commands/bots/assets/bots-run-presentation.txt`). Verify: `rg -n -A 8 "run complete" .skilled/commands/bots/assets/bots-run-presentation.txt` shows `- Output:` between the `- Exit:` line and `STATUS=OK`.
- [ ] T010 Add the Output field after the Full access line in the schedule success block, and point the status line at it (`.skilled/commands/bots/assets/bots-schedule-presentation.txt`). Verify: `rg -n "Output" .skilled/commands/bots/assets/bots-schedule-presentation.txt` prints the new success line, and the status line names it.
- [ ] T011 Add the drain exit 1 rule to the auto workflow's exit step, quoting the remain line from the CLI output and ending STATUS=OK (`.skilled/commands/bots/assets/bots-run-auto.yaml`). Verify: `rg -n "remain" .skilled/commands/bots/assets/bots-run-auto.yaml` prints the exit step line, and that line contains `STATUS=OK`.
- [ ] T012 Add the same drain exit 1 rule to the confirm workflow's exit step (`.skilled/commands/bots/assets/bots-run-confirm.yaml`). Verify: `rg -n "remain" .skilled/commands/bots/assets/bots-run-confirm.yaml` prints the exit step line, and that line contains `STATUS=OK`.
- [ ] T013 Remove `listen` from the channel input in both run workflows, and add the refusal step for a `listen` subverb before the channel step (`.skilled/commands/bots/assets/bots-run-auto.yaml` and `.skilled/commands/bots/assets/bots-run-confirm.yaml`). Verify: `rg -n "listen" .skilled/commands/bots/assets/bots-run-auto.yaml .skilled/commands/bots/assets/bots-run-confirm.yaml` prints only the refusal lines, and each names `/bots:schedule`.
- [ ] T014 Remove `listen` from the channel action list in `run.md` (line 15) and from the channel row of the run presentation (`.skilled/commands/bots/run.md` and `.skilled/commands/bots/assets/bots-run-presentation.txt`). Verify: `rg -n "listen" .skilled/commands/bots/run.md .skilled/commands/bots/assets/bots-run-presentation.txt` prints no line that lists `listen` as a channel action.
- [ ] T015 Move the bot-id check into a new step above the recipe steps in the auto create workflow (`.skilled/commands/bots/assets/bots-create-auto.yaml`). Verify: `rg -n "bot_id\} holds|recipe\} is given" .skilled/commands/bots/assets/bots-create-auto.yaml` prints the bot-id line above every recipe line.
- [ ] T016 Move the bot-id check into a new step above the recipe steps in the confirm create workflow (`.skilled/commands/bots/assets/bots-create-confirm.yaml`). Verify: `rg -n "bot_id\} holds|recipe\} is given" .skilled/commands/bots/assets/bots-create-confirm.yaml` prints the bot-id line above every recipe line.
- [ ] T017 Add grants, workflow approve and stop to the argument hint (line 3) and the verb list (line 13) of `run.md` (`.skilled/commands/bots/run.md`). Verify: `rg -n "grants|workflow approve|stop" .skilled/commands/bots/run.md` prints the argument hint line and the verb list line, among other lines that already held `stop`.
- [ ] T018 Add the three new forms, their `grant_id` and `workflow_id` inputs and one `--repo` step per form to the auto run workflow (`.skilled/commands/bots/assets/bots-run-auto.yaml`). Verify: `rg -n "grants list|grants revoke|workflow approve|stop \{bot_id\}" .skilled/commands/bots/assets/bots-run-auto.yaml` prints one step line per form, and each line contains `--repo`.
- [ ] T019 Add the same three forms, inputs and steps to the confirm run workflow, after its checkpoint (`.skilled/commands/bots/assets/bots-run-confirm.yaml`). Verify: `rg -n "grants list|grants revoke|workflow approve|stop \{bot_id\}" .skilled/commands/bots/assets/bots-run-confirm.yaml` prints one step line per form, and each line contains `--repo`.
- [ ] T020 Add the three new forms to the run presentation's resolution table, usage line and consolidated prompt (`.skilled/commands/bots/assets/bots-run-presentation.txt`). Verify: `rg -c "workflow approve" .skilled/commands/bots/assets/bots-run-presentation.txt` prints 2 or more.
- [ ] T021 Add the `bots stop` and `bots workflow approve` rows and the drain exit 1 meaning to the run mode reference's verb table (`.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md`). Verify: `rg -n "bots stop|bots workflow approve|exit 1" .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md` prints the two new rows and the drain row.
- [ ] T022 Add grants, workflow approve and stop to the run mode's verb list at line 55 (confirmed in spec.md section 7) (`.skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md`). Verify: `rg -n "grants|workflow approve|bots stop" .skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md` prints the verb list line.
- [ ] T023 Add the Output field that quotes stdout and stderr after the Rows line of the status success block (confirmed in spec.md section 7) (`.skilled/commands/bots/assets/bots-status-presentation.txt`). Verify: `rg -n "stdout and stderr" .skilled/commands/bots/assets/bots-status-presentation.txt` prints one line inside the success block.
- [ ] T024 Add the one-sentence CLI or screen only record under the architecture verb table (`.skilled/skills/system-skilled-bots/ARCHITECTURE.md`). Verify: `rg -n "CLI or screen only" .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints one line that names secret, runs, setup, ui and intake.
- [ ] T025 Export `VERB_SPECS` on the `module.exports` line of the CLI (`.skilled/bin/bots.cjs`), changing no other line. Verify: `node -e "console.log(typeof require('./.skilled/bin/bots.cjs').VERB_SPECS)"` prints `object`, and `git diff --stat -- .skilled/bin/bots.cjs` prints `1 insertion(+), 1 deletion(-)`.
- [ ] T026 Write `command-assets.vitest.ts` with the forward check, the reverse check, the owner map, the CLI-only list, the waiver list written from the inventory and the negative, stale-waiver and unowned-verb cases (`.skilled/skills/system-skilled-bots/runtime/tests/command-assets.vitest.ts`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/command-assets.vitest.ts` prints `Test Files  1 passed` with no failed case.
- [ ] T027 Add the new file's row to the test folder's README (`.skilled/skills/system-skilled-bots/runtime/tests/README.md`). Verify: `rg -n "command-assets" .skilled/skills/system-skilled-bots/runtime/tests/README.md` prints one line.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T028 Run the comparator on the edited assets (`.skilled/skills/system-skilled-bots/runtime/tests/command-assets.vitest.ts`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/command-assets.vitest.ts` prints `Test Files  1 passed` and no failed case.
- [ ] T029 Confirm the negative case that removes `--scope` from the answer step fails as designed (`.skilled/skills/system-skilled-bots/runtime/tests/command-assets.vitest.ts`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/command-assets.vitest.ts -t "scope"` prints `1 passed` for the negative case.
- [ ] T030 Run the typecheck (`.skilled/skills/system-skilled-bots/runtime`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npm run typecheck` exits 0 and prints no `error TS` line.
- [ ] T031 Run the full runtime suite and compare it with the T002 baseline (`.skilled/skills/system-skilled-bots/runtime`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage` prints the same failing test names as implementation-summary.md, and no new name.
- [ ] T032 Run the drain manual check in a disposable checkout whose chain leaves one request (C8, C9). Verify: `/bots:run drain` ends with `STATUS=OK` and quotes the line that starts with `bots: 1 request(s) remain`.
- [ ] T033 Run the create and channel manual checks in a disposable checkout (C12, C17). Verify: `/bots:create` with the bot id `../x` ends with `STATUS=FAIL` before any file is written, and `/bots:run channel listen telegram` ends with `STATUS=FAIL` before the verb runs.
- [ ] T034 Run the remember manual check in a disposable checkout (C3). Verify: a `/bots:run` request to forget a fact ends with `STATUS=FAIL` and names `bots remember --forget <entry-id>`. It leaves `bots remember --list` output unchanged.
- [ ] T035 Check the added lines for em dashes (repository root). Verify: `git diff -U0 | rg -P "\x{2014}"` prints nothing.
- [ ] T036 Validate this packet (repository root). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test --strict` prints `RESULT: PASSED`.
- [ ] T037 Record the results, the DQI of each markdown file and the manual check outputs in implementation-summary.md (this folder). Verify: `rg -o "\[YOUR_VALUE_HE[R]E:" specs/system-skilled-bots/005-bots-refinement-research/005-command-assets-drift-test/*.md | wc -l` prints 0.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed (T032 to T034)
- [x] Open questions in spec.md section 7 answered by the operator
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Source**: `specs/system-skilled-bots/005-bots-refinement-research/research/combined-synthesis.md`, sections 3 and 4
<!-- /ANCHOR:cross-refs -->

---
