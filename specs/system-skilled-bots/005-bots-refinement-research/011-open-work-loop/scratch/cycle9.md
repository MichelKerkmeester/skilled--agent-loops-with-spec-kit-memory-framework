## Focused File Review: the /bots and /doctor:bots command routes, second pass (cycle 9)

Second pass over the same five routes, read against the CLI as it stands now. The five commits
after `0ee2ec01742` touched `.skilled/bin/bots.cjs` eight lines, `definition.ts` (a missing BOT.md
became `definition-missing` instead of `definition-unreadable`), `installer.ts` (`runner-unresolved`
now advises installing Skilled instead of passing `--repo`), `channel-link.ts`
(`channel-roster-missing` now names `bots channel roster add`) and gave the CLI two new refusal
sentences, one of them naming a flag no route passes. The command assets themselves were last
touched by `0ee2ec01742`, the commit before that range, so this pass checks the seam and not the
grammar: the grammar is green under the drift test.

Two P1s, both outcome paths: a `stop` that has nothing to stop is reported as a failure, and no
route forwards `--skilled-tree`, the flag the CLI's new worktree refusal names as its remedy, so
`run`, `drain` and `schedule install` fail in the workspace this repository's own rules mandate.
Two P2s: `command-metadata.json` states two argument hints the frontmatter contradicts, and the
schedule step still asserts a hold the `--full-access` path never prints.

**Review Scope**

Overall assessment: REQUESTED_CHANGES
Recommendation: REQUESTED_CHANGES
Files reviewed: `.skilled/commands/bots/create.md` (74 lines), `run.md` (74), `schedule.md` (78), `status.md` (72), the twelve assets under `.skilled/commands/bots/assets/`, `.skilled/commands/doctor/bots.md` (76) and the three assets under `.skilled/commands/doctor/assets/`, and `.skilled/skills/system-skilled-bots/command-metadata.json`
Read against: `.skilled/bin/bots.cjs` (`USAGE`, `VERB_SPECS`, `parseArgs`, `describeRefusal`, `describeOutcome`, `scheduleVerb`, `schedulePreviewVerb`, `stopVerb`, `skilledTreeFor`) and `runtime/lib/installer.ts`, `state-root.ts`, `run-context.ts`, `first-run-setup.ts`, `definition.ts`, `channel-link.ts`, plus `scripts/bot-check.cjs`
Baseline used: sk-code (`sk-code-review`), SKILLED surface
Surface evidence used: SKILLED surface packet (`sk-code-skilled`); the reviewed files are command and asset prose, so the checklists applied are the command-authoring and config checks rather than a language checklist
Quality gate evidence: absent
Advisory score: 76/100
Rule sources: hub:sk-code/shared/references/universal/code-quality-standards.md, hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md, hub:sk-code/sk-code-skilled/assets/checklists/command-authoring.md, hub:sk-code/sk-code-skilled/assets/checklists/config-checklist.md. Overrides: review.todo-tracking replace from hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md. Refused: none. Ignored: none. Conflicts: none

**Method.** Four passes, each named with what it read and what it ran.

- Read the diff of the five commits for every file that can print a line a route quotes:
  `.skilled/bin/bots.cjs:876-897` (`describeRefusal`), `:3860-3878` (`describeOutcome`),
  `installer.ts:574-590` and `:723-732`, `definition.ts:487-505`, `channel-link.ts:161` and `:398`.
  Then grepped the whole `.skilled/commands` tree for every string those changes touched
  (`skilled-tree`, `skilledTree`, `run-folder-refused`, `definition-missing`,
  `definition-unreadable`, `child-write-refused`, `identity-unknown`, `add an owner`). No asset
  quotes any of them, so the changed prose created no drift; what the range introduced is a flag,
  not a string.
- Ran the CLI for real from a throwaway git checkout and a throwaway state root
  (`/tmp/c9/repo.WnRTQ2`, `/tmp/c9/state.6PeaYm`), one verb at a time: `status`, `status --json`,
  `activity`, `activity --explain nightly`, `inbox`, `routines`, `schedule preview nightly`,
  `schedule preview ghost`, `enable`, `disable`, `pause`, `resume`, `enable ghost`,
  `enable listen:telegram`, `enable drain`, `schedule uninstall listen:telegram`, `stop`, `grants
  list`, `grants revoke`, `remember`, `enqueue`, `workflow check`, `drain`, and
  `setup --check --json` with and without `AI_SESSION_CHILD=1`.
- Built a linked worktree in a throwaway repository and drove the refusal through both paths that
  reach it, `bots run nightly --skilled-tree <worktree>` (exit 4, the new sentence) and `bots drain
  --skilled-tree <worktree>` (exit 1, reason only). Confirmed this checkout is itself a linked
  worktree (`git rev-parse --absolute-git-dir --git-common-dir`, two different paths).
- Ran the two checkers that can see this class: `tests/command-assets.vitest.ts` (7 passed) and
  `command-catalog-mirror-check.cjs`, which reports the two prose divergences finding 3 is about.
- Ran `bot-check.cjs` three ways to confirm the doctor route's exit mapping: clean (0), a bot
  missing its trigger (1, `FAIL: definition.missing-trigger: …`), a missing root (2,
  `FAIL: target-missing: …`). No verb that writes a bot, and no file in this repository changed.

**Advisory score breakdown.**

| Dimension | Score | Basis |
|---|---|---|
| Correctness | 19/30 | Every command the eight assets spell parses and the exit codes match the CLI's own footer for `run`, `status` and `doctor`, and the drain and `channel setup --check` carve-outs are exact. Two outcome paths are wrong: `stop`'s exit 4 and the unthreaded `--skilled-tree` |
| Security | 23/25 | No injection or auth surface. Operator text is single-quoted by instruction with the third-party rule stated. The one regression in the range is a capability the route cannot express, not a widening |
| Patterns | 15/20 | The `--repo` threading convention is set by both routes and broken by the new flag: the CLI now asks for a second path flag, and no route offers it. The metadata copy also departs from frontmatter |
| Maintainability | 11/15 | Router, workflow and presentation split holds across all five routes, and every presentation field is now traceable to a CLI line except the two in findings 1 and 4. The seam stays undocumented: nothing compares a presentation field with the line that fills it |
| Performance | 8/10 | One verb and one read per route, no per-item shelling out. `/bots:status` builds the index on first read, which the route declares |

---

## Findings

### P0 - Critical

None. No route can write outside its declared target: `/bots:create` still validates the bot id
before the copy, and the read-only routes run only their four read verbs.

### P1 - High

1. **`.skilled/commands/bots/assets/bots-run-auto.yaml:69` and `bots-run-confirm.yaml:80` send `stop`'s exit 4 to `STATUS=FAIL`, but exit 4 is how `bots stop` reports that nothing was running, which is the state the caller asked for.**

   - Case: an operator runs `/bots:run stop nightly` when the bot has no run in flight. `stopVerb`
     writes `bots: no-live-run: nightly has no run in flight` to stderr and returns
     `EXIT_CODES.refused` (`bots.cjs:3419-3422`, and `run-context.ts:44` fixes `refused: 4`). The
     route's exit sentence says `Exit 1, 2, 3 or 4 ends with STATUS=FAIL quoting the CLI output`,
     and the only two exceptions it names are a drain and a `channel setup --check`. The renderer
     therefore shows `/bots:run failed` with `- Step: [the step that ended the run]` and
     `ERROR="[named cause]"`, for a verb whose outcome is that the desired end state already held.
   - Evidence: the mapping at `bots-run-auto.yaml:69` and `bots-run-confirm.yaml:80`. The CLI's own
     usage defines exit 4 for this verb as a no-op, not a refusal,
     `bots.cjs:174-175`: `stop <bot>  end the bot's run in flight … exits 4 when nothing runs`. The
     observed run in a throwaway checkout: `bots stop nightly --repo <checkout>` →
     `bots: no-live-run: nightly has no run in flight`, exit 4, nothing written.
   - What the user sees go wrong: the one display that should read "nothing was running" reads
     `failed`, and the failure template then demands a step and a cause that do not exist, so the
     operator either gets an invented cause or an empty `ERROR=` field on a `STATUS=FAIL` line.
   - Why the drift test misses it: `command-assets.vitest.ts` compares grammar only. Nothing in it,
     in the assets or in any other check binds an exit code to a status, so a wrong mapping cannot
     fail it. The test passes today (7 tests) with this defect in place.
   - Smallest change: extend the same sentence with a third exception, in both files: `A stop that
     exits 4 because no run is in flight ends with STATUS=OK and quotes its line, because nothing
     was running to stop.` One clause per file, no step added.
   - Decision record: no recorded decision covers exit-code mapping to a status for `stop`. The
     route's own status vocabulary is OK, FAIL and CANCELLED, and OK is the only one that fits a
     request already satisfied.

2. **No route forwards `--skilled-tree`, the flag the CLI's new worktree refusal names as its remedy, so `run`, `drain` and `schedule install` fail in the workspace this repository's rules mandate.**

   - Case: an operator works in a linked git worktree, which is what this repository's agent rules
     ask for, and what this checkout is. `/bots:run run nightly` runs
     `node .skilled/bin/bots.cjs run nightly --repo "<cwd>"` (`bots-run-auto.yaml:56`).
     `skilledTreeFor` falls back to the tree of the running CLI (`bots.cjs:777-782`, default
     `bots.cjs:28`), which is the worktree, and `resolveRunFolder` refuses it
     (`state-root.ts:856`), which `runner.ts:1178-1180` turns into a `refused` outcome and
     `describeRefusal` prints as `bots: run-folder-refused: the Skilled tree is a linked worktree;
     pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json`
     (`bots.cjs:881-883`). Neither `/bots:run` nor `/bots:schedule` has that flag: it is absent from
     `run.md:3`, `bots-run-presentation.txt:60`, `schedule.md:3` and
     `bots-schedule-presentation.txt:40`, and from both Auto Resolution Tables, so the route cannot
     pass the remedy the CLI just named. `schedule install` refuses the same way one layer up,
     `installer.ts:723-725`, reason `skilled-tree-refused`, with the same two remedies in its detail.
   - Evidence, observed twice. `bots run nightly --repo <checkout> --skilled-tree /tmp/c9/wt` (a real
     linked worktree) → the sentence above, exit 4.
     `bots drain --repo <checkout> --skilled-tree /tmp/c9/wt` → `bots: drain-stopped:
     run-folder-refused: skilled-tree-is-worktree`, exit 1, with no remedy in the line at all, which
     the run route then maps to `STATUS=FAIL` under its drain exception's converse. This checkout is
     a linked worktree: `git rev-parse --absolute-git-dir --git-common-dir` returns
     `…/Skilled/.git/worktrees/671-bots-refinement-research` and `…/Skilled/.git`.
   - What the user sees go wrong: in a worktree, the route's headline verb and its schedule install
     always end in `failed`. For `run` and `install` the quoted CLI line carries the remedy, and the
     operator must leave the route to use it; for `drain` the line carries no remedy, so the route's
     `failed` block has no next step to offer and the presentation contract forbids inventing one.
   - Why the drift test misses it: `COMMON_OPTIONS` is `['repo', 'skilled-tree']` and the reverse
     check skips every common option (`command-assets.vitest.ts:54`, `:252`), so no step has to
     declare it. The forward check only asserts that each spelled command parses, and
     `run nightly --repo x` parses. A missing common option is invisible to both directions, exactly
     as the missing `--repo` was in the first pass.
   - Smallest change: add one optional `skilled_tree` row to `inputs` in both workflows and to both
     presentation tables, `[--skilled-tree <path>]` to both usage lines, and
     `--skilled-tree "{skilled_tree}"` to the three commands that write a run folder: the `run`
     step, the `drain` step and `schedule install`, threaded exactly as `--repo` already is. The
     preview, `enable`, `disable`, `pause`, `resume` and the read verbs do not touch a run folder
     and need nothing.
   - Decision record: nothing in either decision record fixes the command form. The refusal and its
     sentence are new in `58937005fb4`, which changed the CLI after the assets were last written,
     so this is a gap the range opened rather than a decision it recorded.

### P2 - Suggestion

3. **`.skilled/skills/system-skilled-bots/command-metadata.json:53` and `:156` state a `/bots:run` and a `/bots:status` argument hint that the command frontmatter contradicts.**

   - Case: a hub or a generator reads the metadata instead of the frontmatter. `/bots:run`'s entry
     lists `<bot-id|drain|enqueue <bot-id> --source <name> --key <key>|answer|chat|channel|remember|
     skill propose>`, while `run.md:3` also carries `grants list`, `grants revoke <grant-id>`,
     `workflow approve <workflow-id>` and `stop`. `/bots:status`'s entry reads
     `[status|activity|inbox|routines] [--json] [--all] [--explain <bot>] [--repo <path>]`, which
     claims `--all` and `--explain` apply to every view, while `status.md:3` separates them:
     `[status|inbox] [--json] [--all] | [activity|routines] [--json] [--explain <bot>]`. The CLI
     takes `--all` on `status` and `inbox` only (`bots.cjs:294`, `:282`) and `--explain` on
     `activity` only (`bots.cjs:295`).
   - Evidence: the repository declares the contract itself.
     `command-catalog-mirror-check.cjs:337-342` compares `entry.argumentHint` with the frontmatter
     and reports a mismatch, and its run against this tree prints both:
     `? /bots:run argumentHint differs from frontmatter` and `? /bots:status argumentHint differs
     from frontmatter`, exit 0 with `STATUS=OK`, because prose divergence is a warning until
     `--strict`.
   - What the user sees go wrong: an operator or a router working from the metadata never learns
     that `stop`, `grants` and `workflow approve` exist on the run route, and a regenerated
     `status.md` frontmatter would advertise two flags on two views that refuse them.
   - Why nothing else catches it: the drift test never reads `command-metadata.json`, and the
     checker's own exit status is 0 for this class.
   - Smallest change: paste the two frontmatter strings into the two entries. Two value edits, no
     other field touched.

4. **`.skilled/commands/bots/assets/bots-schedule-auto.yaml:45` and `bots-schedule-confirm.yaml:56` order the renderer to assert a hold on the one install path that prints none, and `bots-schedule-presentation.txt:100` then sends the operator to lift it.**

   - Case: an operator runs `/bots:schedule install <non-cron-bot> --full-access`. A bot whose
     trigger is not cron has no job to write, so the install records the grant and stops
     (`installer.ts:1222-1270`, guarded by `fullAccess` at `:813`), and the CLI prints
     `bots: <bot-id> has a <triggerKind> trigger, so full access is recorded and no schedule is
     installed` (`bots.cjs:3007-3010`) with no hold line. The workflow step still says `A first
     install is held disabled. Say so in the result`, so the result asserts a hold, and the
     next-step row `A first install completed | /bots:schedule enable <bot-id|listen:<channel>>
     | Lift the hold` sends the operator to `enable`, which answers `bots: <bot-id> no longer
     disabled` for a job that does not exist. The template field at
     `bots-schedule-presentation.txt:67` already permits `not reported by <action>`; the step and
     the next-step row contradict it, and the workflow owns behaviour.
   - Evidence: the step at `bots-schedule-auto.yaml:45` and `bots-schedule-confirm.yaml:56`, the
     sole hold printer `bots.cjs:3014-3015` under `if (hold !== null)`, the recorded-only return at
     `installer.ts:1257-1270`, and the next-step row at `bots-schedule-presentation.txt:100`.
   - What the user sees go wrong: the route reports `Held disabled: yes` about a job it never
     installed, then hands over a command that reports a hold was lifted. Both lines are false on a
     queue or manual bot, and the operator reads them before the CLI output that contradicts them.
   - Reach, stated honestly: `--full-access` needs a tty (`bots.cjs:3978-3979`, exit 2), so this
     fires only where the route's Bash has a terminal. The contract allows the flag, which is why it
     is reported, but an agent whose Bash has no tty gets `--full-access needs a tty` and never
     reaches the path.
   - Difference from the first pass: the first pass fixed the template field that required the hold.
     This is the workflow step and the next-step row that still command it, so the assertion moved
     rather than disappeared.
   - Smallest change: qualify the step in both files, `A first install of a scheduled job is held
     disabled, and a --full-access install of a trigger that is not cron installs no job and reports
     no hold, so say that instead`, then add `for a scheduled job` to the next-step row's condition.

---

## Positive Highlights

- The two carve-outs added to the run route's exit sentence are exact and hard to get right: the
  drain's `N request(s) remain …` exit 1 and `channel setup --check`'s exit 1 are both real and both
  now render as `STATUS=OK`, with the reason for each stated rather than implied.
- `/doctor:bots` maps all three checker exits correctly, and I confirmed each by running the
  checker: `target-missing` exits 2 with a `FAIL:` line, a bot missing its trigger exits 1 with
  `FAIL: definition.missing-trigger`, and the clean sweep exits 0. Its example invariant id is a
  real one.
- The setup leg's child refusal is handled the way the constraint requires without the route
  pretending to have run it: with `AI_SESSION_CHILD=1` the verb exits 2 with
  `bots: child-write-refused: setup runs no write inside a bot run`, and the workflow says to quote
  it and mark the leg not run, which is what a reader then sees.
- The `--recipe` path is checkable end to end against the shipped gallery: `parameters` in order
  with `prompt` and `required`, `defaults` keyed by name, `commands` holding `{{name}}` tokens, so
  every instruction the create workflow gives about filling a recipe has a field behind it.
- The mirrors are still clean after the range: `sync-runtime-mirrors.cjs --check` reports
  `271 mirrors across 10 trees are in sync`, exit 0, so no runtime loads a stale copy of any of
  these five commands.

---

## Observations

Below the reporting bar. Each is real, verified and either not the asset's to fix or has no reach
through these routes.

- **The checker prints an unresolved relative path in its own INFO line, and the doctor route's
  contract is to show it as printed.** `bot-check.cjs <absolute-root>` printed
  `INFO: no-definitions: no bots/<id>/BOT.md under ../../../../tmp/c9/repo.WnRTQ2/bots`, a path
  relative to a folder inside `.skilled/skills`. The asset is right to pass it through
  (`doctor-bots-auto.yaml:36`, `Show every PASS, FAIL, WARN and INFO line as printed`), so the fix
  belongs in `bot-check.cjs`, outside this cycle's file set.
- **`drain`'s worktree line carries no remedy while `run`'s does.** `bots drain` printed
  `bots: drain-stopped: run-folder-refused: skilled-tree-is-worktree` with no
  `pass --skilled-tree …` sentence, which `describeRefusal` adds for `run` (`bots.cjs:881-883`) and
  which the drain path does not go through. That is a CLI gap; the route can only quote what it
  gets, and finding 2 is the part the route owns.
- **`schedule uninstall` reports a removal for a job that was never installed.** With nothing
  installed, `bots schedule uninstall listen:telegram` printed `delete 0
  com.skilled.bots.example_2fconsumer.listen-telegram`, `bots: removed …`, exit 0. The schedule
  route's success template then quotes a removal that did not happen. Verb behaviour, not asset
  text.
- **`bots status` and `bots activity` disagree about an installed bot with no run.** `status`
  printed `no bots and no open needs-you items` while `activity` listed the same bot as
  `scheduled`. Verb behaviour, and the status route quotes both faithfully.
- **One diagnostic mismatch in my own harness, recorded so nobody reads it as a CLI failure.**
  Two early invocations passed `status --json` and `schedule preview nightly` as single words
  because zsh does not word-split an unquoted variable, and the CLI answered `unknown verb:
  status --json`, exit 2. Re-run as separate arguments, both returned 0. Nothing in the report
  depends on the mis-invocation.
- **Three claims I checked and found accurate**, recorded so a later cycle does not re-open them:
  `--expires` really needs `--scope always` (`bots.cjs:390`), `--port` on any id other than
  `schedule install intake:<provider>` really exits 2 through `parseArgs` (`bots.cjs:681-682`), and
  the doctor route's font row really reads `~/Library/Fonts` and `/Library/Fonts` and returns
  `unavailable` off macOS (`first-run-setup.ts:1022-1045`).

---

## Adversarial self-check

Required for both P1 findings. Each row records the strongest challenge I could build against my
own finding and what decided it.

| Finding | Hunter | Skeptic challenge | Referee | Final |
|---|---|---|---|---|
| 1, `stop` exit 4 shown as FAIL | P1, the route reports a satisfied request as a failure | Exit 4 is the CLI's generic refusal code, and a stop by a person who expected a run in flight is arguably a surprise worth a red label. The operator also asked to stop something specific | Kept. `stop`'s usage text names exit 4 as "nothing runs", not a refusal, and the route's own failure template has no cause to print. The truthful display is a different block, not a different word in the same block. Confidence the defect exists: high, observed exit and line. Confidence a user hits it: medium, since only a stop with no run reaches it | P1 |
| 2, no route forwards `--skilled-tree` | P1, the route's headline verbs cannot succeed in the mandated workspace | The CLI's quoted line names both remedies, and `"skilledTree"` in `bots/config.json` is a fix the operator can apply without any flag, so the route hands over a workable path | Kept. The quoted remedy is a reason to rank it below a silent wrong command, not to drop it: the route's flag table asserts the run form is complete, and for `drain` no remedy is printed at all. Confidence the refusal fires: high, observed from a real worktree. Confidence every worktree operator hits it: high, since the default skilled tree is the running CLI's own tree | P1 |

No finding was dropped on the way. One candidate was downgraded to an observation: the checker's
relative path in its INFO line, because the asset is required to reproduce it verbatim and the fix
is in another file.

---

## Removal/Iteration Plan

Nothing to remove. All four findings are edits inside files the routes already own, one of them two
copied strings, and none adds a file, a flag or a step beyond the one pass-through flag finding 2
requires.

- Fix batch, in this order: finding 1 (one clause in two files), finding 2 (one input row, one usage
  fragment and three command fragments per route), finding 3 (two value edits), finding 4 (one
  sentence in two files plus one row's condition).
- Optional hardening, one line each: add the doctor's two workflow assets to the drift test's
  `WORKFLOWS`, since they are the only CLI call in this command set with no comparator, and teach
  the test to compare a presentation field with the CLI line that fills it, which is the seam four
  of the five findings across two passes have lived in.

---

## Next Steps

- Apply findings 1 and 2 as one change to the run route, then re-read the run presentation's exit
  sentence and its usage line together, because both defects are about an outcome the sentence does
  not classify.
- Re-run `npx vitest run tests/command-assets.vitest.ts` after finding 2. It will still pass,
  because the reverse check skips common options, so the check after the edit is a human read of the
  three command steps.
- Re-run `node .skilled/commands/doctor/scripts/command-catalog-mirror-check.cjs` after finding 3.
  This one can fail the edit: the two divergences it prints today should both disappear.
- Decide whether `--skilled-tree` belongs in every route that takes `--repo`, or in one shared
  sentence that names `"skilledTree"` in `bots/config.json` as the route-level remedy, so a
  worktree operator is not left to leave the route.

Not checked: no verb that writes a bot definition or dispatches a run was executed, so `bots run`'s success path, `chat --message`, `answer` and `schedule install`'s success output were read from the CLI and runtime source and not observed; `bots setup` was not run, so its "typed yes before each change" sentence is read from `first-run-setup.ts` and not seen at a prompt; `schedule install` was never invoked against the real scheduler, so the hold lines are read from `installer.ts:1394-1425` and `bots.cjs:3014-3015`; the five `.md` command bodies were reviewed as text, not through a runtime's command loader; and the `--full-access` path in finding 4 was not executed because a throwaway tty run could still reach the real launchd, so its reach is inferred from `bots.cjs:3978-3979` and `installer.ts:813`.

Review status: REQUESTED_CHANGES
