## Focused File Review: the /bots slash commands, their assets, and their runtime mirrors

Overall assessment: REQUESTED_CHANGES
Recommendation: REQUESTED_CHANGES
Files reviewed: `.skilled/commands/bots/run.md` (74 lines), `create.md` (74), `schedule.md` (78), `status.md` (72), the twelve assets under `.skilled/commands/bots/assets/`, `.skilled/commands/doctor/bots.md` (76) and its three assets, against `.skilled/bin/bots.cjs` (4150 lines) and the runtime modules the assets name; the mirrors under `.claude/commands`, `.opencode/commands`, `.cursor/commands` and the generated prompt entries in `.codex/prompts`, `.pi/prompts`, `.vibe/prompts` and `.dsh/prompts`
Baseline used: sk-code (`sk-code-review`)
Surface evidence used: SKILLED
Quality gate evidence: absent
Advisory score: 72/100
Rule sources: hub:sk-code/shared/references/universal/code-quality-standards.md, hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md, hub:sk-code/sk-code-skilled/assets/checklists/command-authoring.md, hub:sk-code/sk-code-skilled/assets/checklists/config-checklist.md. Overrides: review.todo-tracking replace from hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md. Refused: none. Ignored: none. Conflicts: none

**Scope.** Four classes the brief names: a route that calls a verb, flag or argument form the CLI refuses, an exit code mapped to the wrong STATUS, a step order that writes before it checks, a presentation line that misreports what happened, and a mirror that drifted from its source. Grammar is taken as settled by `tests/command-assets.vitest.ts`, so only the things that test cannot see are hunted here.

**Method.** Six passes, each named with what it read.

- Read `VERB_SPECS`, `USAGE`, `parseArgs`, `checkEnqueue`, `checkChat`, `parseChannel` and the handler of every verb the four routes own, then matched each route step and each presentation claim against the writes that produce the output it quotes (`bots.cjs:34-200`, `:276-330`, `:611-760`).
- Ran the drift test as the baseline: `npx vitest run tests/command-assets.vitest.ts` inside `runtime/`, 7 tests passed, so no route names a verb, flag or positional form the CLI refuses.
- Ran the repository's own mirror checker, `sync-runtime-mirrors.cjs --check`, exit 0, `271 mirrors across 10 trees are in sync`, and resolved all 20 generated prompt pointers by hand.
- Ran `bots setup --check --json --repo <root>` twice, once with `AI_SESSION_CHILD=1` and once without, to read the real document and the real exit code the `/doctor:bots` setup leg consumes. Exit 2 with `bots: child-write-refused: setup runs no write inside a bot run` in a child, exit 1 with `{"version":1,"scope":"first-run","steps":[...],"next":"bots setup"}` outside one.
- Read `decision-record.md` and the research synthesis for a recorded decision covering each finding.
- No verb that writes was run, and no file was changed except this report.

**Advisory score breakdown.**

| Dimension | Score | Basis |
|---|---|---|
| Correctness | 18/30 | Exit-code mappings match the CLI for `run`, `status` and `doctor`, and the drain exception is exact. Two P1 defects sit in the schedule result path, and one exit-1 carve-out is missing for a check form the route recommends |
| Security | 21/25 | No injection or auth surface. Operator text is single-quoted by instruction with the third-party rule stated, and `--as`, `--scope` and `--expires` are passed through for the CLI to validate |
| Patterns | 14/20 | The YAML-router pattern holds across all five routes. `/bots:schedule` departs from its two siblings on how a resolved `--repo` reaches the CLI, and one checkpoint uses a schema no other asset in the repository uses |
| Maintainability | 10/15 | The router, workflow and presentation split is documented and consistent. The weak seam is that no presentation field is bound to the CLI line that fills it |
| Performance | 9/10 | Each route runs one verb and one read. No route shells out per item |

---

## Findings

### P0 - Critical

None. No route can write outside its declared target, and the `../` guard in the create route stops before the copy.

### P1 - High

1. **`.skilled/commands/bots/assets/bots-schedule-auto.yaml:42` and `bots-schedule-confirm.yaml:53` spell all six verbs without `--repo`, so the resolved checkout never reaches the CLI.**
   - Case: an operator runs `/bots:schedule preview nightly --repo ~/work/other-repo`. The route resolves `repo`, and its one command step opens with the words `Run exactly one verb with --repo "{repo}":` and then lists `schedule preview {bot_id}`, `schedule install {bot_id}`, `schedule uninstall {bot_id}`, `enable`, `disable`, `pause` and `resume`, none of which carries the flag. A renderer that runs one listed command as written leaves `--repo` off, and `checkoutRootFrom` then resolves `process.cwd()` (`bots.cjs:769-773`). `schedule preview` prints the fire times of whatever bot id exists in the current working directory, and `schedule install` installs the launchd agent against the current directory's identity.
   - Evidence: the schedule step, `bots-schedule-auto.yaml:42` and `bots-schedule-confirm.yaml:53`. The two sibling routes that also take `--repo` carry it inside every command they spell out, `bots-run-auto.yaml:56-58` and `bots-status-auto.yaml:38-39`. The default that makes the omission bite is `bots.cjs:770`, `const start = path.resolve(repoOption || process.cwd())`.
   - Why the drift test misses it: `repo` is one of the two `COMMON_OPTIONS` the reverse check skips (`command-assets.vitest.ts:50`, and `if (COMMON_OPTIONS.includes(option)) continue;` at `:252`), so no step has to declare it. The forward check only asserts that each command parses, and `schedule preview example-bot` parses cleanly. A missing common option is invisible to both directions.
   - Smallest change: append ` --repo "{repo}"` to each of the six commands in both files, the shape `bots-run-auto.yaml:56` already uses. Six string edits per file, no other step touched.
   - Decision record: `Q009` fixes only that `:auto` is its own approval. Nothing in `decision-record.md` or `005`'s `decision-record.md` fixes the command form, tested over both files for `--repo`, `repo`, and the schedule asset names.

2. **`.skilled/commands/bots/assets/bots-schedule-presentation.txt:67` requires a `Held disabled` value that only `schedule install` on a cron bot ever prints.**
   - Case: an operator runs `/bots:schedule preview nightly`. The CLI prints `bots: nightly fires <phrase> (<expression>) in <zone>` and five slot lines, and says nothing about a hold (`bots.cjs:3059-3060`). The success template still requires `- Held disabled: [yes|no]`, so the renderer must supply a value the command did not report, and `no` is the fill a reader expects. For a job whose first install is held until `bots enable nightly`, that answer is false on the one question the operator asked of a preview: will it fire. The same hole opens on `enable`, `disable`, `pause` and `resume`, which print one line each (`bots.cjs:4105`), on `uninstall`, which prints `bots: removed ...` (`:2991`), and on a non-cron bot, where install prints `... has a queue trigger, so full access is recorded and no schedule is installed` and no hold at all (`bots.cjs:3004-3006`, reached by any bot made from the shipped `artifact-hand-off`, `ci-queue-worker`, `clickup-code-review` or `review-then-fix` recipe). The sibling field on line 70 has the same problem for those installs, because no status row exists yet either.
   - Evidence: the required field at `bots-schedule-presentation.txt:67`, the one printer that satisfies it at `bots.cjs:3011-3012` under `if (hold !== null)`, and the four printers that do not, `:2991`, `:3004-3006`, `:3059-3060`, `:4105`.
   - Why the drift test misses it: the test reads `execution.steps` of four workflow assets (`stepTexts`, `command-assets.vitest.ts:159-162`) and never opens a `*-presentation.txt`, so no presentation field is compared with the CLI line that is supposed to fill it.
   - Smallest change: make the field conditional in the one template, `- Held disabled: [the hold line the CLI printed, or "not reported by <action>"]`, and give line 70 the same shape for a job with no row yet.
   - Decision record: the research synthesis flagged this template's status-row line as `C8` and recorded it as holding (`research/combined-synthesis.md:482-483`), which addressed the missing `Output` field. No recorded decision requires a per-action constant field, so narrowing it to the actions that print one conflicts with nothing.

### P2 - Suggestion

3. **`.skilled/commands/bots/assets/bots-run-auto.yaml:69` reports a completed `channel setup --check` as `STATUS=FAIL`.**
   - Case: the run presentation tells the renderer to use `--check` when there is no terminal (`bots-run-presentation.txt:24`), and the channel step passes it through unchanged (`bots-run-auto.yaml:61`, `bots-run-confirm.yaml:72`). `bots channel setup <channel> --check` exits 1 whenever any step is left (`bots.cjs:2456` returns `checked.value.exit`, set from `checkExit` at `channel-setup.ts:1128`, which returns `SETUP_EXIT.failed` at `setup-steps.ts:485`), which is the state of every first check. The mapping sends exit 1 to `STATUS=FAIL` with the failure template, and its only carve-out is a drain, so `/bots:run channel setup telegram --check` ends in `/bots:run failed` for a read-only report that asked nothing and changed nothing.
   - Evidence: the mapping at `bots-run-auto.yaml:69` and `bots-run-confirm.yaml:80`, the recommendation at `bots-run-presentation.txt:24`, and the exit path `bots.cjs:2456`.
   - Why the drift test misses it: the test compares grammar only. Nothing in the test, the assets or any other check binds an exit code to a status, so a wrong mapping cannot fail it.
   - Smallest change: add the second exception in the same sentence as the drain one, `The exception is a channel setup --check, whose exit 1 means a step is left: STATUS=OK, quoting the rows`. One clause in each of the two files.
   - Decision record: no decision covers exit-code mapping. Ranked P2 rather than P1 because the failure template still quotes the CLI rows, so the operator sees what is missing under a wrong label.

4. **`.skilled/commands/bots/status.md:3` and `bots-status-presentation.txt:34` omit `--explain <bot>` from the one usage line a user is shown.**
   - Case: `/bots:status activity --explain nightly` is accepted by the route's own flags table (`bots-status-presentation.txt:16`), by a workflow step (`bots-status-auto.yaml:39`) and by the CLI (`bots.cjs:170`, `:295`, `:3265`), but the frontmatter hint and the fail-fast `Usage:` line both list only `--json` for the `activity` and `routines` branch. A user who mistypes any `/bots:status` argument is shown the fail-fast display and reads a usage line that hides a supported flag, which is the only help they get at that moment.
   - Evidence: `status.md:3` and `bots-status-presentation.txt:34` against `bots-status-presentation.txt:16` and `bots.cjs:170`.
   - Why the drift test misses it: it parses only the YAML workflow assets. `.md` frontmatter and `*-presentation.txt` are never read, so a usage string cannot drift-fail.
   - Smallest change: add `[--explain <bot>]` to the activity branch of both strings.
   - Decision record: no conflict, no decision names the status hint.

5. **A cancel has no result display: five confirm workflows can end `STATUS=CANCELLED` and no presentation defines that block.**
   - Case: no suffix selects the confirm workflow, so cancelling at the checkpoint is the common interactive path. The bound YAML then ends with `STATUS=CANCELLED` (`bots-run-confirm.yaml:85`, `bots-create-confirm.yaml:63`, `bots-schedule-confirm.yaml:63`, `bots-status-confirm.yaml:59`, `doctor-bots-confirm.yaml:57`), while each presentation's results section stops at Success and Failure (`bots-run-presentation.txt:78-101`, `bots-create-presentation.txt:67-94`, `bots-schedule-presentation.txt:59-83`, `bots-status-presentation.txt:51-72`, `doctor-bots-presentation.txt:49-104`) and each router forbids inventing visible wording. The renderer must improvise a block outside the contract, so the same cancel reads differently on every run, and for `/bots:create` the create YAML's own sentence, `so the result names that path for the operator to keep or delete`, has no slot in the results section where it can be honoured.
   - Evidence: the five `output:` blocks and the five results sections cited above.
   - Why the drift test misses it: it reads `execution.steps` of four assets and nothing else. It never sees an `output:` block and never opens a presentation.
   - Smallest change: one `### Cancelled` block per presentation, three lines: the `/bots:<cmd> cancelled` header, the resolved inputs, and the file left on disk where one is.
   - Decision record: no conflict. The decision record covers mode selection (`Q009`) and not the cancel display.

---

## Observations

Below the reporting bar. Each is real but either has no reach to a user or was verified as clean, and each is recorded so the next cycle does not re-derive it.

- **The mirrors are clean, and this is confirmed by the repository's own checker.** `.claude/commands/bots/*.md` and `.claude/commands/doctor/bots.md` are per-command symlinks, `.opencode/commands/bots` and `.opencode/commands/doctor` are directory symlinks, `.cursor/commands/bots-*.md` are symlinks, and the 20 entries in `.codex/prompts`, `.pi/prompts`, `.vibe/prompts` and `.dsh/prompts` are generated pointer stubs. All 20 pointers resolve to an existing `.skilled/commands` file, and `node .skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/sync-runtime-mirrors.cjs --check` exits 0 with `271 mirrors across 10 trees are in sync`. No mirror can drift, because none carries a copy of the command body.
- **The `/doctor:bots` workflow assets are outside the drift test.** `WORKFLOWS` lists the eight `/bots` assets only (`command-assets.vitest.ts:52-56`), so the doctor route's single CLI call is unguarded. It is correct today: `setup --check --json --repo <root>` parses against `VERB_SPECS` and I ran it. Worth adding to the list, since it is the one CLI call in the command set with no comparator.
- **One checkpoint uses a schema no other asset in the repository uses.** `bots-create-confirm.yaml:49-54` uses `show:`, `options:` as a plain string list and `wait: true`, while `bots-run-confirm.yaml:56-64`, `bots-status-confirm.yaml:40-48`, `bots-schedule-confirm.yaml:44-52` and `doctor-bots-confirm.yaml:38-46` use `question:`, `options[].label` and `wait_for: user_reply`. Across `.skilled/commands`, `question:` appears 123 times and `wait: true` once. Nothing parses these files, so nothing fails, but a reader or a future validator keyed on the house shape sees no question text in the create checkpoint.
- **The schedule step says an intake job draws no status line, and a failing one does.** `bots-schedule-auto.yaml:47` and its confirm twin tell the renderer to skip the status read for `intake:<provider>`. An intake job draws no row, but a failing one pushes a note line into the same read (`status.ts:624-635`, `notes.push(... is loaded and its last run exited with code ...)`), and the cycle log already records that note as a scenario (`cycles.md`, the BOT-195 row). The clause is right about rows and wrong about lines.
- **`item_id` is documented as read from a verb the route's own invariant forbids.** `bots-run-presentation.txt:17` says `Required for answer, read from bots inbox`, while `bots-run-auto.yaml:22` promises the route runs only the verbs its steps name, and no step names `inbox`. In practice the operator supplies the id, so nothing breaks.
- **The `bots setup --check` child bar covers the doctor route's read-only leg.** Observed, not inferred: with `AI_SESSION_CHILD=1` in the environment the command exits 2 with `bots: child-write-refused: setup runs no write inside a bot run` before `--check` is parsed, so the doctor route's `child-write-refused` branch is the one a headless run always takes. The route handles it, and says so, so this is a note about reach and not a defect.
- **Three claims I checked and found accurate**, recorded so a later cycle does not re-open them: `--event-id <id>` really does derive the dedupe key `<source>:<id>` (`request-record.ts:146-152`), the grant id really is `<bot>.<kind>` (`state-root.ts:383-385`), and `drain` exiting 1 with `N request(s) remain in the watched folder for the next pass` on stderr is a healthy pass the route already reads as `STATUS=OK` (`bots.cjs:975-977`, `bots-run-auto.yaml:69`).

---

## Adversarial self-check

Required for the two P1 findings. Each row records the strongest challenge I could build against my own finding and what decided it.

| Finding | Hunter | Skeptic challenge | Referee | Final |
|---|---|---|---|---|
| 1, schedule drops `--repo` | P1, an install or preview can address the wrong repository | The same sentence that lists the commands says `with --repo "{repo}"`, so a renderer reading the whole step does pass it, and the presentation's `repo` row says it too. The reach needs a renderer that takes the list as literal command text | Kept. The list is the canonical form every other route writes inline, and the two sibling routes prove the convention. A wrong-identity launchd install is worth one edit even at partial reach. Confidence the defect exists: high. Confidence a user hits it: medium, hence the case line names the renderer that drops it | P1 |
| 2, `Held disabled` has no printer but install | P1, the result states a hold the CLI never reported | A careful renderer writes `no` meaning "this action did not hold anything", which is true of every action but install. The operator still reads the CLI output quoted one line below | Kept. The template gives no such gloss, and the field sits above the output, so the first number a preview reports is about a state it never read. The `recordedOnly` path makes it unfillable even by inference | P1 |

Two findings were dropped on the way: a claim that the `--port` note misstates its exit was wrong (`bots.cjs:681-682` returns 2 as the asset says), and a claim that a schedule step should validate `sink` values was dropped because no shipped recipe has an optional parameter without a default, so no user reaches it.

---

## Removal/Iteration Plan

Nothing to remove. All five findings are edits inside files the routes already own, and none adds a file, a flag or a step.

- Cycle 3 fix batch, in this order: finding 1 (six commands, two files), finding 2 (one template line and its sibling), finding 3 (one clause, two files), finding 4 (two strings), finding 5 (five short blocks).
- Optional hardening, one line each: add `bots-doctor-auto.yaml` and its confirm twin to the drift test's `WORKFLOWS`, which is what would have caught finding 3's class had it covered exit codes, and align `bots-create-confirm.yaml`'s checkpoint with the house schema.

---

## Next Steps

- Apply finding 1 and finding 2 as one schedule result-path change, then re-read `bots-schedule-presentation.txt` against `bots.cjs:2984-3062` as a whole, because both defects live in the seam between the install printer and the template.
- Re-run `npx vitest run tests/command-assets.vitest.ts` after finding 1. It will still pass, which is the point: the fix is invisible to it, so the check is a human read of the two files.
- Decide whether the `CANCELLED` display earns a shared block in all five presentations or a single sentence in the command-authoring checklist that forbids a YAML `output:` value with no template.
- Record the two observations worth a ticket: the doctor assets missing from the drift test's workflow list, and the create checkpoint schema.

Not checked: no verb that writes was run, so the schedule install, enable and uninstall output and the run route's live render were read from the CLI source and not observed; this checkout has no `bots/` folder, so no `schedule preview` or `status` row could be captured live; the five `.md` command bodies were reviewed as text, not through a runtime's command loader, so frontmatter rendering in Claude, Cursor and the four prompt trees is unchecked beyond the pointer paths and the mirror checker.

Review status: REQUESTED_CHANGES
