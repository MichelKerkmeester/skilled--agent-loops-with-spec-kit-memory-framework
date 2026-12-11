---
title: "Feature Specification: Phase 5: command-assets-drift-test"
description: "Build set C of the bots refinement. Makes the /bots:run, /bots:create and /bots:schedule command assets match the CLI grammar and its documented outcomes, and adds a two-way comparator that fails when a route and the CLI disagree."
trigger_phrases:
  - "command assets drift test"
  - "phase 5 command assets drift test"
  - "VERB_SPECS comparator"
  - "bots run assets drift"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 5: command-assets-drift-test

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/671-bots-refinement-research` |
| **Parent Spec** | ../spec.md |
| **Phase** | 5 of 10 |
| **Predecessor** | 004-notices-status-retention |
| **Successor** | 006-answer-send-safety |
| **Handoff Criteria** | The observable checks in tasks.md pass, the comparator is green with its waiver list, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 5** of the Build phases that implement the 20 combined bots recommendations and the terminal app polish observations specification. It is build set C in the combined synthesis. Priority is P1 because C3 and C8 are band 1 items, the class of repeated, wrong or lost input.

**Scope Boundary**: The change touches the `/bots:run`, `/bots:create` and `/bots:schedule` command assets, the run mode reference, one architecture paragraph and one CLI export. It changes no CLI behavior, no runtime module and no screen file.

**Dependencies**:
- No other build phase must land first. The parent phase map records no hand-off condition for this set, because the change sets touch separate files.
- The comparator imports `yaml` 2.9.1 and `vitest` 4.1.12, both already installed under the runtime `node_modules`.

**Deliverables**:
- The asset, reference and architecture edits listed in section 3.
- `VERB_SPECS` on the CLI export line.
- `runtime/tests/command-assets.vitest.ts` and its row in `runtime/tests/README.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The `/bots:run`, `/bots:create` and `/bots:schedule` assets copy the CLI grammar and its outcomes by hand. No test reads them, so each drift passed every check the repository runs. A request to forget a fact through `/bots:run` appends the sentence as a new fact, and the old fact stays, because the route models only the plain remember form (C3). A request for a successful chat reply or schedule preview shows a status line with no reply and no fire times (C8). A healthy drain that leaves one request for the next pass reports STATUS=FAIL (C9). An operator who asks `/bots:run answer` to always allow an action gets the answer recorded as once, and the bot asks again (C10). A `/bots:run channel listen` call runs a transport until it stops, so the session blocks until the tool times out (C12). On the template path, a bot id containing `../` reaches the write of the bot file (C17). A documented revoke or re-approve remedy has no route, and `/bots:run` refuses it (C18).

### Purpose
Each `/bots:*` route names only CLI grammar that parses and describes the outcome the CLI really produces. A vitest comparator fails when a route and the CLI disagree in either direction.

<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node -e "console.log(Object.keys(require('./.skilled/bin/bots.cjs')).join(' '))"
parseArgs USAGE chatOpeningLine runChannelVerb runSetupVerb uiBuildOffer uiDownloadOffer uiOpenWindow CHANNEL_TRANSPORTS setupBarRefusal confirmChange runIntakeVerb intakeBarRefusal grantsBarRefusal DEFAULT_INTAKE_PORT INTAKE_PROVIDERS secretPromptBytes
```

The export list has no `VERB_SPECS`, so a test cannot read the verb table until the one-name export in section 3 lands. The command ran from the repository root at commit `df6c66b8245`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Refuse each chat and remember form that the `/bots:run` route does not model (list, search, transcript, reset, delete, prune, rename and forget) with STATUS=FAIL, naming the CLI form to run, in both run workflows, before the verb runs (C3).
- Add `scope` and `expires` inputs to the answer step of both run workflows and the run presentation. The step appends `--scope {scope}` and `--expires {expires}` only when the operator gives each one (C10).
- Make a drain exit 1 with its remain line end STATUS=OK and quote that line, in the exit step of both run workflows. The CLI exit stays 1, and the run mode reference states what exit 1 means for drain (C9).
- Add an output field to the run and schedule success templates, and point the schedule template's status line at it. Add the same field to the status success template, quoting stdout and stderr, for the O12 read failures (C8, O12).
- Remove `listen` from the `/bots:run` channel actions in `run.md`, both run workflows and the run presentation, and refuse a `channel listen` request in both workflows (C12).
- Add grants, `workflow approve` and `stop` to `/bots:run`, and record secret, runs, setup, ui and intake as CLI or screen only in the architecture table (C18).
- Move the bot-id check in both create workflows ahead of the recipe and template branch (C17).
- Export `VERB_SPECS` from the CLI and add one vitest file that checks each route's CLI steps against the CLI in both directions (the structural test).

### Out of Scope
- CLI behavior changes. The drain exit stays 1 at `.skilled/bin/bots.cjs:976`, because scripts key on it. The only CLI edit is the export line.
- Changes owned by other build sets, such as C1, C2, C4 to C7, C11, C13 to C16, C19 and C20. Their files stay untouched.
- Live runs of `/bots:run` or `/bots:schedule` on a host. The manual checks in tasks.md run in a disposable checkout.
- The conflict between the `:auto` schedule workflow's `approvals: none` and the scheduling mode's "Confirm before an install" (O7). The operator decides which text governs.
- A new schema for workflow steps. The comparator reads the existing YAML strings.

### Files to Change

Paths are relative to the repository root. Rows marked flagged go beyond the brief's file list, and the operator confirmed them in section 7.

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/bots/assets/bots-run-auto.yaml` | Modify | Refusal step (C3), `scope` and `expires` inputs and answer step (C10), drain exit rule (C9), `listen` removed and refused (C12), grants, workflow approve and stop (C18) |
| `.skilled/commands/bots/assets/bots-run-confirm.yaml` | Modify | The same five changes in the confirm workflow, with the refusal placed before the checkpoint |
| `.skilled/commands/bots/assets/bots-run-presentation.txt` | Modify | Output field on the success block (C8), resolution rows for `scope`, `expires` and the three new verbs (C10, C18), usage line (C18), `listen` removed from the channel row (C12) |
| `.skilled/commands/bots/assets/bots-schedule-presentation.txt` | Modify | Output field on the success block, and the status line points at it (C8) |
| `.skilled/commands/bots/assets/bots-status-presentation.txt` | Modify (flagged) | Output field on the success block that quotes stdout and stderr (O12) |
| `.skilled/commands/bots/assets/bots-create-auto.yaml` | Modify | Bot-id check moved ahead of the recipe and template branch (C17) |
| `.skilled/commands/bots/assets/bots-create-confirm.yaml` | Modify | Bot-id check moved ahead of the recipe and template branch (C17) |
| `.skilled/commands/bots/run.md` | Modify | Argument hint and verb list gain grants, workflow approve and stop (C18), `listen` removed from the channel actions (C12) |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md` | Modify | Drain row states what exit 1 means (C9), rows for `bots stop` and `bots workflow approve` (C18) |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md` | Modify (flagged) | Verb list at line 55 gains grants, workflow approve and stop, so the route runs only verbs the run mode lists (C18) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | Modify | One sentence under the verb table records secret, runs, setup, ui and intake as CLI or screen only (C18) |
| `.skilled/bin/bots.cjs` | Modify | `VERB_SPECS` added to the `module.exports` line, with no behavior change |
| `.skilled/skills/system-skilled-bots/runtime/tests/command-assets.vitest.ts` | Create | Two-direction comparator, waiver list, negative case and stale-waiver case |
| `.skilled/skills/system-skilled-bots/runtime/tests/README.md` | Modify (flagged) | One row for the new file |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Both run workflows refuse each chat and remember form the route does not model. The refusal uses STATUS=FAIL and names the CLI form to run. It sits before the verb step, and in the confirm workflow before the checkpoint. | `rg -n -- "--transcript\|--forget" .skilled/commands/bots/assets/bots-run-auto.yaml .skilled/commands/bots/assets/bots-run-confirm.yaml` prints the refusal lines in both files, and each one contains `STATUS=FAIL` and a `node .skilled/bin/bots.cjs` command. |
| REQ-002 | The answer step appends `--scope {scope}` and `--expires {expires}` only when the operator gives them, and both run workflows declare the two inputs. | `rg -n "scope\|expires" <both run workflows>` prints the two inputs and the answer step line in each file, and the step says "when given". |
| REQ-003 | In both run workflows a drain that exits 1 with its remain line ends STATUS=OK and quotes that line. Every other exit keeps its meaning, and the CLI exit does not change. | `git diff -- .skilled/bin/bots.cjs` changes only the export line. A manual `/bots:run drain` on a checkout that leaves one request ends STATUS=OK and quotes the line that names the request left for the next pass. |
| REQ-004 | `listen` is no longer a `/bots:run` channel action, and a `channel listen` request stops with STATUS=FAIL before the verb runs. | `rg -n "listen" .skilled/commands/bots/run.md .skilled/commands/bots/assets/bots-run-*.yaml .skilled/commands/bots/assets/bots-run-presentation.txt` prints only the refusal line, which names `/bots:schedule`. |
| REQ-005 | `/bots:run` routes `grants list`, `grants revoke`, `workflow approve` and `stop`, and the run mode reference names `bots stop` and `bots workflow approve` in its verb table. | The comparator reports every owned verb (REQ-008), and `rg -n "workflow approve\|bots stop" <run.md and the run mode reference>` prints the new rows. |
| REQ-006 | Both create workflows check `{bot_id}` before the recipe or template branch, and stop with STATUS=FAIL, naming the value, when it holds anything but lowercase letters, digits and hyphens. | In each file the bot-id step has a lower line number than the first recipe step. `rg -n "bot_id\} holds\|recipe\} is given" <create workflow>` prints the bot-id line above every recipe line. |
| REQ-007 | The run and schedule success blocks carry `- Output: [the CLI stdout, quoted]`, and the schedule status line names that field for the non-bot jobs. | `sed -n` over each success block shows the Output line between the Exit or Full access line and STATUS=OK, and `rg -n "Output" .skilled/commands/bots/assets/bots-schedule-presentation.txt` shows the status line that points at it. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-008 | One vitest file checks each `/bots:*` route against the CLI in both directions, and its waiver list gives a reason for every entry. | `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/command-assets.vitest.ts` prints `Test Files  1 passed`, and a waiver for an option that a route now declares fails its own case. |
| REQ-009 | `VERB_SPECS` is on the CLI export list, and the architecture paragraph records secret, runs, setup, ui and intake as CLI or screen only. | `node -e "console.log(typeof require('./.skilled/bin/bots.cjs').VERB_SPECS)"` prints `object`, and `rg -n "CLI or screen only" .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints one line. |
| REQ-010 | The status success block carries an Output field that quotes stdout and stderr. This closes O12 only with the stderr wording (decided in section 7). | `rg -n "stdout and stderr" .skilled/commands/bots/assets/bots-status-presentation.txt` prints one line inside the success block. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: REQ-001 to REQ-007 hold in the edited files, and the manual `/bots:run drain` check prints STATUS=OK with the remain line quoted.
- **SC-002**: The comparator passes on the edited assets with its waiver list, and its negative case fails when `--scope` is removed from the answer step.
- **SC-003**: `validate.sh --strict` prints `RESULT: PASSED` for this folder, and each markdown file in it scores at least 75 on `extract_structure.py`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `runtime/node_modules` holds `vitest` 4.1.12 and `yaml` 2.9.1, which the comparator imports | Without them the comparator cannot run, and the phase stays unverified | Report the missing package as the failure reason. Do not install packages into the runtime without the operator's approval. |
| Risk | The comparator turns prose into the wrong argv, so it passes or fails for the wrong reason | High | Extract only the command text from `node .skilled/bin/bots.cjs` to the end of its sentence, and check that extraction against the answer and schedule steps in a fixture. Fail any asset whose extracted command count differs from its count of the command prefix, so a parser change cannot pass with nothing checked. |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Status: the brief asks for `Planned`, and the eight sibling phases that are not yet built say `Draft`. The phase-map sync lists `draft` as an ambiguous status and does not list `planned` (`.skilled/skills/system-spec-kit/runtime/cli/spec/sync-phase-map-status.ts:120-124`), so a Planned child may write its status into the parent map. Keep `Planned`, or change it to `Draft`? Decision: keep Planned, operator accepted the recommended default.
- C12: removing `listen` from the list does not stop the route from passing it through `{channel_args}`. This plan also refuses it in both run workflows and names `/bots:schedule` as the place the listener runs. Confirm the refusal and its wording. Decision: accept the refusal in both run workflows, with its wording that names `/bots:schedule`, operator accepted the recommended default.
- O12: the read failure lines are on stderr (`.skilled/bin/bots.cjs:3480` and `:3490`), so the stdout-only wording in the brief does not close O12. This plan uses stdout and stderr for the status template alone, and leaves the run and schedule templates on stdout. Confirm that split. Decision: accept the stdout and stderr status field, with the run and schedule templates on stdout, operator accepted the recommended default.
- C18: `intake` has no owning command, and the brief lists four CLI-only verbs. This plan adds `intake` to the CLI-only list, because the reverse check fails on it otherwise. Confirm. Decision: accept intake as a CLI-only verb, operator accepted the recommended default.
- C18: the run mode's `SKILL.md` line 55 lists the verbs the run mode runs, and the brief does not name that file. This plan adds grants, `workflow approve` and `stop` there too. Confirm. Decision: accept the SKILL.md line 55 addition, operator accepted the recommended default.
- Waivers: a hand count from `VERB_SPECS` and the routes gives about 35 waivers, most on pass-through routes such as channel, status and inbox. Accept the strict rule, or let a pass-through route declare every option of its verb? The inventory task records the exact count. Decision: accept the strict waiver rule, which is the option the plan builds, operator accepted the recommended default.
<!-- /ANCHOR:questions -->
