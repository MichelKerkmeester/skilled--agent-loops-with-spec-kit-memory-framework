---
title: "Implementation Plan: Phase 5: command-assets-drift-test"
description: "Plan for build set C. It edits the run, create and schedule command assets to match the CLI grammar, exports VERB_SPECS and adds a two-way comparator test that lands after the asset edits."
trigger_phrases:
  - "command assets drift test plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 5: command-assets-drift-test

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown and YAML command assets, the CommonJS CLI `.skilled/bin/bots.cjs` and one TypeScript vitest file |
| **Framework** | vitest 4.1.12 under `.skilled/skills/system-skilled-bots/runtime` |
| **Storage** | None. The comparator reads files and calls `parseArgs` |
| **Testing** | `npx vitest run --no-coverage` from the runtime folder, the whole runtime suite and `npm run typecheck` |

### Overview

Edit the two run workflows, the presentation contracts, `run.md`, the run mode reference and one architecture paragraph, so each route names only CLI grammar that parses and states the outcome the CLI produces. Export `VERB_SPECS` from the CLI, which adds one name and changes no behavior. Add one vitest comparator, written last so its first run is green. Its negative case proves that it fails when `--scope` leaves the answer step.

### Approach per item

The file list lives in spec.md section 3. This section says how each item changes the text.

- **C3.** One refusal step in each run workflow, placed after the "run exactly one verb" step and before the chat step. In the confirm workflow it also sits before the checkpoint, so the operator is not asked to approve a verb the route refuses. The step names each unmodeled form with its CLI command, such as `node .skilled/bin/bots.cjs remember --forget <entry-id>`. Writing the prefix lets the comparator count each named form as declared, so removing the step fails the reverse check for those flags. That link is intended: the test then fails for the reason the refusal exists.
- **C10.** Two inputs, `scope` and `expires`, in each run workflow and the presentation's resolution table. The answer step names `--scope {scope}` and `--expires {expires}` in the same sentence, each with "when given". The CLI validates the values, so the route passes them through without its own check.
- **C9.** One sentence in each run workflow's exit step. Drain exit 1 with its remain line ends STATUS=OK and quotes the line. The remain line goes to stderr (`.skilled/bin/bots.cjs:975`), so the step tells the executor to quote it from the CLI output, stdout and stderr together. The run success template's Exit line reads "requests remain for the next pass" for that case. The run mode reference's drain row gains the exit 1 meaning, which the user guide already states at `USER-GUIDE.md:2177`.
- **C8.** One `- Output: [the CLI stdout, quoted]` line in the run success block, placed after the Exit line. The same line sits in the schedule success block after the Full access line. The schedule status line then points at that field for the drain, daemon, tunnel and intake jobs, instead of saying "none". The status success block gets `- Output: [the CLI stdout and stderr, quoted]` after its Rows line, for O12.
- **C12.** Remove `listen` from the channel action lists: `run.md` line 15, the channel input in both run workflows and the channel row of the presentation. Then add a refusal step to each run workflow, before the channel step, for a `listen` subverb. The refusal names `/bots:schedule`, because its `listen:<channel>` job runs the listener. Removing the word alone would not stop the route from passing `listen` through `{channel_args}`, which is why the refusal is part of this item.
- **C17.** In each create workflow, a new step runs after the template check and before the recipe steps. It checks that `{bot_id}` holds only lowercase letters, digits and hyphens. Otherwise the run stops with STATUS=FAIL and names the value. The recipe step keeps only its parameter-value check. In the auto workflow the bot-id check moves from line 42 to a line above line 40. In the confirm workflow it moves from line 44 to a line above line 42.
- **C18.** `run.md` line 3 (argument hint) and line 13 (verb list) gain `grants`, `workflow approve` and `stop`. Both run workflows add the verbs to `inputs.verb`, two inputs (`grant_id` and `workflow_id`) and one step per form. Each step passes `--repo "{repo}"`. The presentation's resolution table, usage line and consolidated prompt gain the same verbs. The run mode reference gains rows for `bots stop <bot>` and `bots workflow approve <workflow-id>`. Its grants rows already exist at lines 49 and 50. The architecture paragraph gains one sentence that records secret, runs, setup, ui and intake as CLI or screen only.
- **O12.** Covered by the status success field in C8 above. The field closes O12 only because it includes stderr, since `bots routines` writes its read failures to stderr (`.skilled/bin/bots.cjs:3480` and `:3490`).

### Structural test design

The comparator is `runtime/tests/command-assets.vitest.ts`. It loads the YAML with the `yaml` package and checks the string steps. Its check functions take asset text and the verb table, so the negative case can feed them a changed copy in memory.

- **Forward.** For each `node .skilled/bin/bots.cjs` occurrence in a step, take the command text up to the end of its sentence and drop quotes, brackets and commas. Replace each `{name}` and `<name>` with a fixed placeholder value. Pass the argv to the exported `parseArgs`. Fail on a grammar error: an unknown verb, an unknown option, a flag the verb does not take or a positional argument the verb does not take. The forward check does not judge values. Two value-rule refusals, `intake-port-invalid` and `intake-poll-team-invalid`, come from the schedule step's generic bot id, so the test accepts exactly those two prefixes and no others.
- **Reverse.** Every `VERB_SPECS` verb is either on the CLI-only list (secret, runs, setup, ui and intake) or owned by at least one workflow. For each owned verb, every option except the common `repo` and `skilled-tree` must be declared (a step of that verb names it) or appear on the waiver list with a reason. A waiver for an option that a route now declares fails, and so does a waiver for an option the verb does not have.
- **Owner map.** A constant maps each owned verb to its workflows. The test fails when a CLI-only verb also has an owner. It fails when an owner names a verb that `VERB_SPECS` lacks. It also fails when a verb has neither an owner nor a CLI-only entry.
- **Extraction guard.** The number of commands extracted from an asset must equal the number of `node .skilled/bin/bots.cjs` occurrences in its steps. This prevents a parser change from passing with nothing checked.
- **Cases.** The file holds the happy path for forward and reverse, the negative case with `--scope` removed from the answer step (it expects a failure that names `answer --scope`), the stale-waiver case and the unowned-verb case.

<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified
- [x] Open questions in spec.md section 7 answered by the operator

### Definition of Done
- [ ] All acceptance criteria met (REQ-001 to REQ-010), each with the evidence its row names
- [ ] `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/command-assets.vitest.ts` prints `Test Files  1 passed` with no failed case
- [ ] `npm run typecheck` in the same folder exits 0 and prints no `error TS` line
- [ ] `npx vitest run --no-coverage` in the same folder prints the same failing test names as the T002 baseline
- [ ] The manual checks in tasks.md T032 to T034 print the expected output
- [ ] `git diff -U0 | rg -P "\x{2014}"` prints nothing, and the added prose was read for semicolons and serial commas
- [ ] Docs updated (spec, plan, tasks, implementation summary)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern

Other: a contract test over the command assets.

### Key Components

- **Run workflows** (`bots-run-auto.yaml` and `bots-run-confirm.yaml`): the routes the comparator reads. After C18 they own the run verb set.
- **Presentation contracts** (`bots-run-presentation.txt`, `bots-schedule-presentation.txt` and `bots-status-presentation.txt`): the success and failure templates that the Output fields belong to.
- **CLI grammar** (`VERB_SPECS` and `parseArgs` in `.skilled/bin/bots.cjs`): the table the comparator checks against. Its only change is one export. Without the comparator, a drift between a route and the grammar passes every check, which is how C3, C10 and C18 arose.
- **Comparator** (`runtime/tests/command-assets.vitest.ts`): the forward and reverse checks, the owner map, the CLI-only list and the waiver list.

### Data Flow

The test reads each owning workflow with `yaml` and extracts the CLI commands from its string steps. The forward check passes each command through `parseArgs`. The reverse check collects the flags each verb's steps name and compares them with the options in `VERB_SPECS` and the waiver list. It also checks the owner map against the verb table.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Its checkboxes hold the phase state.

- **Setup** re-reads each cited line, records the runtime suite baseline and confirms the touched paths are clean.
- **Implementation** edits the assets, the run mode reference, `ARCHITECTURE.md` and the CLI export, then writes the comparator and its README row last.
- **Verification** runs the comparator, the typecheck and the suite against the baseline, performs the manual checks, then runs `validate.sh --strict`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

- **Comparator.** The new file runs the forward and reverse checks on the edited assets, the negative case with `--scope` removed, the stale-waiver case and the unowned-verb case. Run it from the runtime folder. The expected output is one file passed and no failed case.
- **Coverage floor.** Changed behavior gets one happy path and one edge case for each public check: forward, reverse, the waiver list and the owner map. No other test is added, because the assets have no behavior beyond their checks.
- **Full runtime suite.** Run `npx vitest run --no-coverage` once before any edit and once after. The failing set must match the baseline. The suite-shape test stays green, because the new file falls into the process project through the default glob, and `LIGHT_FILES` stays unchanged.
- **Typecheck.** `npm run typecheck` in the runtime folder.
- **Prose-only items.** C8, C9, C12 and C17 have no automated check, so each gets a manual check in a disposable checkout, listed as tasks T032 to T034:
  - C9 and C8: `/bots:run drain` on a checkout whose chain leaves one request ends STATUS=OK and quotes the remain line.
  - C8: `/bots:schedule preview` on a cron bot quotes its zone and fire times in the Output field.
  - C12: `/bots:run channel listen telegram` stops with STATUS=FAIL before the verb runs.
  - C17: `/bots:create` with a bot id of `../x` stops before any file is written.
  - C3: a request to forget a fact through `/bots:run` stops with STATUS=FAIL and names `bots remember --forget <entry-id>`. It writes nothing.
- **Prose hygiene.** The added lines carry no em dash, and each one was read for semicolons and serial commas.

<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

- `vitest` 4.1.12 and `yaml` 2.9.1, installed under `.skilled/skills/system-skilled-bots/runtime/node_modules`. This phase adds no package.
- `.skilled/skills/system-spec-kit/node_modules/.bin/tsc`, which `npm run typecheck` calls.
- A disposable checkout with a drain job installed, for the manual checks. The planning pass did not run them.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a comparator case or a suite test fails that the T002 baseline does not show, or a manual check prints something other than its expected output.

Steps: restore each file in spec.md section 3 to HEAD with `git restore --source=HEAD -- <path>`, one path at a time, then delete `runtime/tests/command-assets.vitest.ts`.

Leave alone: the 420 entries already staged under the parent folder. They belong to earlier research files. Do not run `git reset`, `git stash` or a commit during a rollback.
<!-- /ANCHOR:rollback -->

---
