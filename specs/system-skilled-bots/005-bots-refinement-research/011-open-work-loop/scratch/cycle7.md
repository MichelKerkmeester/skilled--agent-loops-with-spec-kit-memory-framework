## Focused File Review: bots runtime logic and CLI commands (cycle 7, second pass)

Third pass over `.skilled/bin/bots.cjs` and the runtime library, this time against the three commits
since `03be0cd9913` and the states a crash or a concurrent call can leave in the queue. One P1: a
setup walk that already wrote `bots/config.json` still prints `bots: nothing changed`. Two P2s: a
quarantine reason file that outlives its request after a death between two removals, and the four
documentation sites the new `channel-roster-missing` sentence left behind. The two earlier P1s of
cycle 1 hold fixed: the pinned state root reaches the CLI and a finished resume no longer keeps a
quarantine copy.

### Review Scope

- Changed files: `.skilled/bin/bots.cjs` (+11/-1), `runtime/lib/request-queue.ts` (+17/-4),
  `runtime/lib/installer.ts` (+7/-1), `runtime/lib/definition.ts` (+7/-1),
  `runtime/lib/channel-link.ts` (+2/-2).
- Read in full: the five changed files' changed regions plus `finishRequest`, `quarantineRequest`,
  `requestQuarantined`, `requestAwaitingRequeue`, `quarantineByReason`, `reasonFile`,
  `enqueueRequest` (`request-queue.ts:180-265`, `:520-810`), `jobEnv` and `preflight`
  (`installer.ts:640-720`, `:1040-1090`), `readDefinition` (`definition.ts:485-505`),
  `rosterAdd`/`startLink` (`channel-link.ts:120-200`, `:390-410`), `runSetupVerb`/`setupVerb`
  (`bots.cjs:2380-2700`), `describeRefusal`/`describeOutcome`/`parseArgs` (`bots.cjs:35-40`,
  `:623-704`, `:870-890`, `:3860-3880`), `setupSteps.runSteps` (`setup-steps.ts:374-420`).
- Read to judge reach: `first-run-setup.ts:440-1120` (step table, `configStep`, `commitTriggerStep`,
  `fontStep`, `channelStep`), `run-context.ts:20-90` (exit codes, refusal causes),
  `state-root.ts:95-150`, `:800-875`, `runner.ts:1148-1200`, `request-drain.ts:700-800`,
  `answer.ts:380-580`, `status.ts:640-660`.
- Tests read: `tests/cli-setup.vitest.ts:78-215`, `:540-640`; `tests/cli-channel-setup.vitest.ts:400-470`;
  `tests/request-queue.vitest.ts:95-180`, `:260-280`; `tests/answer.vitest.ts:280-310`;
  `tests/first-run-setup.vitest.ts:1529-1545`.
- Not the same ground as cycle 1: this pass does not re-report the pinned-root refusal, the finished
  resume's re-run, the grant-answer crash, the declined-yes wording, the `run <id>` refusal shape, the
  missing-definition split or the `--` gap. Each is checked below for whether it is now fixed.

### Summary

- Overall assessment: REQUESTED_CHANGES
- Files reviewed: `.skilled/bin/bots.cjs`, `runtime/lib/request-queue.ts`, `runtime/lib/installer.ts`, `runtime/lib/definition.ts`, `runtime/lib/channel-link.ts`
- Baseline used: the sk-code code-review mode's floor, `sk-code-review/references/review-core.md` sections 2 to 8 (severity, reach, security and correctness minimums, default lens), the final-line and findings checkers in `sk-code-review/scripts/`
- Surface evidence used: the resolver placed all five files in surface `SKILLED`; checklists `code-quality-standards.md`, `universal-checklist.md` and `javascript-checklist.md` for `bots.cjs`, `code-quality-standards.md`, `universal-checklist.md`, `skill-authoring.md` and `typescript-checklist.md` for the four `.ts` files
- Quality gate evidence: absent, no `sk-code-quality` verdict was handed to this review
- Advisory score: 84/100
- Rule sources: code-quality-standards, universal-checklist, javascript-checklist, typescript-checklist, skill-authoring. Overrides: none. Refused: none. Ignored: none. Conflicts: none

### Advisory Score Breakdown

| Dimension | Score | Max | Basis |
| --- | --- | --- | --- |
| Correctness | 20 | 30 | One CLI line reports a state the run it belongs to just contradicted. One crash window leaves a status row nothing clears. The refusal and pin changes themselves hold. |
| Security | 25 | 25 | No auth, injection or secret surface changed. Answers are still secret scanned before storage, and no new text carries a value. |
| Patterns | 18 | 20 | The `Result` idiom, `tmp/` staging and the comment discipline hold in every changed hunk. One comment now promises a cleanup that a death can half do. |
| Maintainability | 13 | 15 | `finishRequest`'s new docstring names the state it fixes, which is what the module needed. The setup line's intent is unstated and its guard is a `removing` flag rather than the record. |
| Performance | 8 | 10 | Nothing measured. The cleanup adds two `rmSync` calls per finished request, and `quarantineByReason` still lists the folder once, so no new cost worth naming. |
| **Total** | **84** | **100** | Advisory only. The verdict follows severity alone. |

## Findings

### P1 - High

1. A `bots setup` run that writes `bots/config.json` and then stops at the next question prints `bots: nothing changed`, so the CLI tells the operator the checkout is untouched in the same run that changed it
- Case: a checkout with no `bots/config.json` and an origin remote. The operator runs `bots setup` at a terminal, answers `yes` to the `config` step's `Type yes to run them: ` after `  write bots/config.json`, then answers `no` to the next question, which the shipped step table gives as `  bots schedule install drain` / `  bots enable drain` (`INSTALL-GUIDE.md:140-143`). `runSteps` writes the file in `configStep` (`first-run-setup.ts:600`) and writes the step into the setup record (`setup-steps.ts:396-410`), then returns `{kind:'waiting'}` for `job:drain`, and `runSetupVerb`'s waiting branch prints `bots: nothing changed` before its `setup-waiting` line.
- Command and output, observed. `npx tsx /tmp/c7/probe-setup.mts` drives the shipped `runSetupVerb` with a temp checkout, a temp state root and fake host and checker seams, which is how `tests/cli-setup.vitest.ts:540-640` drives the same walk:

```text
exit: 5
answers: ["config:yes","drain-job:no"]
stderr: "Type yes to run them: Type yes to run them: bots: nothing changed\nbots: setup-waiting: job:drain: setup-waiting\n"
stdout tail: "bots: bots/config.json will read:\n{\n  \"defaultIsolation\": \"worktree\"\n}\n  write bots/config.json\n  bots schedule install drain\n  bots enable drain\n"
bots/config.json exists: true
bots/config.json: {   "defaultIsolation": "worktree" }
state root folders: 13
```

  The file exists after the run that said nothing changed, and so does the identity tree the `state`
  step created. The same branch is at `bots.cjs:2489` for `bots channel setup`, where an earlier step
  can have written the roster or a secret before a later step's yes is declined; I did not drive that
  verb, so that second site is read, not reproduced.
- Path: `.skilled/bin/bots.cjs:2687` (`if (mode === 'setup') stderr.write('bots: nothing changed\n');`) and `.skilled/bin/bots.cjs:2489`.
- Why the tests miss it: the only case that declines a question in the first-run walk is `tests/cli-setup.vitest.ts:143-161`, and it declines `config`, which is the first question the walk asks after `state`; its assertion is `snapshot(world.checkout)` unchanged, so a decline that follows an applied step is untested. `tests/cli-channel-setup.vitest.ts:451-470` declines `tool:signal-cli`, which is the first step for the `signal` channel, and asserts only the text. `tests/first-run-setup.vitest.ts:1529-1545` declines a `--remove` plan, where `removeFirstRun` prints its own `bots: nothing changed` (`first-run-setup.ts:1369`) and the CLI's `mode === 'setup'` guard keeps this branch out of the run entirely. Every existing case therefore stops before the first write or accepts it, and none asserts the line against the files the walk wrote.
- Smallest change: drop the line and let the `setup-waiting` line carry the outcome, which is exactly what `USER-GUIDE.md:1679` documents for a run that stops ("A run that stops on a step prints ... `bots: setup-waiting: <step>: <detail>` and exits 5"), or keep it behind a read of the record: `readSetupRecord(stateRoot, identity)` and print only when the scope holds no `done` entry. The same commit must correct the exact transcript at `INSTALL-GUIDE.md:122-131`, which today shows the stopping run ending on `bots: setup-waiting: config: setup-waiting` with no such line, and the two per-step rows at `INSTALL-GUIDE.md:140-141` whose `A no does` cell reads only `waiting`, detail `setup-waiting`.
- Decision records: no conflict. `004-continuous-improvement/decision-record.md` ADR-006 keeps every exit code and asks for refusal text that says what to do; this line says something untrue instead. Nothing in `005-bots-refinement-research/decision-record.md` settles the line, and no ADR fixes the setup transcript's wording.

### P2 - Suggestion

2. `finishRequest` removes a quarantined request and its reason file with two separate deletions, so a death between them leaves a quarantine row nothing ever clears
- Case: any run that finishes a request whose id also has a quarantine copy, which is the requeued-resume path this function was changed for. `finishRequest` (`request-queue.ts:623-631`) removes `quarantine/<id>.json` at `:627` and `quarantine/<id>.json.reason.json` at `:628`. A kill between the two, or a full disk on the second call, leaves the reason file with no request beside it, and no path removes a reason file whose request is gone: `quarantineByReason` (`:789-809`) groups every `*.reason.json` it finds in the folder, and `status.ts:649` prints each group as the documented `quarantined <identity> <reason> <count> <ids>` line (`USER-GUIDE.md:2177`).
- Command and output, observed. `npx tsx /tmp/c7/probe-quarantine.mts` enqueues, claims and quarantines one request through the shipped functions, then removes only the file that `:627` removes first, which is the state the death leaves:

```text
1 claimed: true
2 quarantined: true
3 reasons before: [{"name":"rq-835f8bcd...json","requestId":"rq-835f8bcd...","reason":"retry-bound",...}]
4 quarantine folder after: [{"reason":"retry-bound","count":1,"requestIds":["rq-835f8bcd..."]}]
5 requestQuarantined: false
6 awaiting requeue: false
7 status exit: 0
7 status stdout: "...no bots and no open needs-you items\nquarantined\tacme/demo\tretry-bound\t1\trq-835f8bcd...\n..."
```

  The same shape is reachable without a crash, on the lost race ADR-008 accepts.
  `npx tsx /tmp/c7/probe-race.mts` claims, has a second pass release the claim, then quarantines:

```text
2 released by the other pass: {"ok":true,...}
3 quarantine after the lost race: {"ok":false,"reason":"request-vanished"}
4 reasons left behind: [{"name":"rq-746ea8c...json","reason":"retry-bound",...}]
5 groups: [{"reason":"retry-bound","count":1,"requestIds":["rq-746ea8c..."]}]
6 request is in the inbox: true
7 request is quarantined: false
9 status stdout: "...quarantined\tacme/demo\tretry-bound\t1\trq-746ea8c...\n..."
```

  Here the request sits in `inbox/` and will run, while `bots status` reports it as quarantined. The
  new cleanup does heal that row when the request next finishes, so the lost race is a wrong line for
  as long as the request waits; the death between `:627` and `:628` is the permanent one.
- Path: `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:626-628` (with the reader at `:789-809` and `status.ts:649`).
- Why the tests miss it: `tests/answer.vitest.ts:295` and `tests/request-queue.vitest.ts:271` call `finishRequest` and assert its happy path; `tests/request-queue.vitest.ts:104-105` asserts the refusal when the claimed file is already gone. No case kills the process between two `rmSync` calls, and none reads the quarantine folder after a partial cleanup. The reader's current behaviour is pinned on purpose: `tests/request-queue.vitest.ts:135-157` and `:159-169` write reason files with no request file beside them and expect a group, so a reader-side guard must touch those two fixtures.
- Smallest change: keep a reason only while its request is there. `quarantineByReason` already lists the folder at `:791`; hold that listing in a set and skip a `*.reason.json` whose `<id>.json` is not in it, then write the request file beside the reason in the two fixtures above so they still assert what they are named for, a torn reason and a sorted group. Do not swap the two removals instead: a leftover request file in `quarantine/` with no reason reads as "queue it again" through `requestAwaitingRequeue` (`:765`) once retention prunes the done copy, which is the double-run state cycle 1 reported.
- Decision records: no conflict. `004-continuous-improvement/decision-record.md` ADR-008 accepts that a pass which loses the quarantine move skips it instead of ending, and asks nothing about the reason file it wrote first; the reader-side guard keeps that acceptance and only stops the wrong row.

3. The new `channel-roster-missing` sentence is in the binary and in two tests, and the four documentation sites that quote the line still show the old one
- Case: an operator with no roster runs `bots channel link telegram`, or adds a member before an owner as `bots channel roster add <name>` does. `channel-link.ts:164` and `:401` now return `add an owner first: run bots channel roster add <name> --role owner`, so the printed line is longer than every place that quotes it. `USER-GUIDE.md:1567` is a fenced exact-output block, `USER-GUIDE.md:2760` is the row of the refusal table whose first cell is the printed line an operator greps for, and `manual-testing-playbook/conversations/channel-link-and-reply.md:102` and `:137` are expected-output lines of two scenario turns, so a manual run of either turn now reads FAIL against a behaviour that is right.
- Command and output, observed, from `/tmp/c7/repo` with a fresh state root:

```text
$ env AI_SESSION_CHILD... SKILLED_BOTS_STATE_ROOT=$S bots channel link telegram
bots: channel-roster-missing: add an owner first: run bots channel roster add <name> --role owner
exit=4
$ SKILLED_BOTS_STATE_ROOT=$S bots channel roster add bob
bots: channel-roster-missing: add an owner first: run bots channel roster add <name> --role owner
exit=4
```

- Path: `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:164`, `:401`; the stale sites are `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1567`, `:2760` and `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-link-and-reply.md:102`, `:137`.
- Why the tests miss it: `tests/cli-channel.vitest.ts:305` and `:326` assert the new sentence, so the binary side is pinned; nothing reads a guide or a playbook line against the binary. `tests/command-assets.vitest.ts` compares the command assets with the CLI and no guide is a command asset.
- Smallest change: the four text sites in one commit, to the sentence the binary now prints. The advice itself is correct: I ran `bots channel roster add alice --role owner` and it exits 0 and writes `owner alice`, and the refusing `rosterAdd` branch at `:164` is the member role only, so the command it names is the one that clears it.
- Decision records: no conflict. `005-bots-refinement-research/decision-record.md` Q006 and ADR-006 ask refusal text to name the next command, which this sentence does.

## Adversarial self-check

| Finding | Hunter severity | Skeptic challenge | Referee verdict | Final severity |
| --- | --- | --- | --- | --- |
| 1, `bots setup` says nothing changed after writing `bots/config.json` | P1 | Is the line's subject the checkout rather than the state root, and did the checkout really change? Yes: `bots/config.json` exists in the checkout only because this run wrote it, and no reading of the line makes "nothing" true for it. Is a declined second question ordinary? `INSTALL-GUIDE.md:140-143` makes `job:drain` the second question of the walk. | Confirmed. A false statement about machine state, printed on an operator path, contradicting the shipped transcript. | P1 |
| 2, a quarantine reason outlives its request and status reports it forever | P1 | The window is between two adjacent `rmSync` calls, and the alternative orders are worse. Does a crash there meet the reach rule? A kill is outside any caller's control and the state is permanent, but the harm is one wrong status row. | Downgraded one step: permanent, provable, but cosmetic and its own fix touches two pinned fixtures. | P2 |
| 3, the roster sentence's four documentation sites | P2 | Is a stale guide line this change's to fix? The line is quoted verbatim in a refusal table and in two playbook expectations, and this change made it wrong. | Confirmed at P2: the playbook turns will misreport a correct behaviour. | P2 |

## What holds up

- The pinned-root fix is right for the case it names. With `SKILLED_BOTS_STATE_ROOT=/tmp/c7-pin-...` (a directory whose last segment is not the tool folder) and no installed job, `bots enqueue` exits 0 and writes the request under the pin (observed: `STATE/acme%2Fdemo/requests/inbox`), where cycle 1 saw it land under `dirname(pin)/system-skilled-bots`. The fallback also leaves a job's own pins alone when a job exists, because `pinnedFromPlist` and `jobFileEnv` answer first (`installer.ts:1078`).
- `finishRequest`'s new cleanup is the right shape for cycle 1's P1. Removing the quarantine request and its reason when the copy queued from it finishes is what makes `requestAwaitingRequeue` (`:765`) answer "no" after retention prunes the done file, and the docstring now states the sequence instead of the folder. My probe confirmed the pair goes.
- `readDefinition`'s `ENOENT` split matches the guide that documents it (`USER-GUIDE.md:2786`: "For a missing bot definition the reason is `definition-missing`; other BOT.md read failures are `definition-unreadable`"), and both verbs now agree: `bots run demo` prints `demo refused before dispatch (definition-missing): <path>`, `bots schedule preview demo` prints `read failed: demo BOT.md: definition-missing`, both exit 4.
- The `runner-unresolved` rewrite states the real prerequisite and the guide carries the new text (`INSTALL-GUIDE.md:715`): `bots: runner-unresolved: <path> is missing; install Skilled in that checkout or link its .skilled folder, then run this again`, exit 4. It no longer names `--repo` or `--skilled-tree`, which cycle 4 showed could not clear it.
- The new `USAGE` line's claim holds for the verb that takes free text: `bots answer nu-abc -- "- no, use the other file"` reaches `item-unknown` at exit 4, while the same text without `--` is `bots: unknown option: - no, use the other file` at exit 2. `enqueue`, `run` and `chat` refuse extra positionals, so the line is guidance rather than a promise they take text.
- The channel-link advice is the command that clears it, checked by running it: `bots channel roster add alice --role owner` exits 0 and `bots channel roster list` then prints `owner alice`.

## Observations (below the reporting bar)

- The no-job fallback carries the state-root pin but not the identity pin. With `SKILLED_BOTS_STATE_ROOT=$S SKILLED_BOTS_IDENTITY=acme/other` and no job, `bots enqueue demo --source test --event-id evt-b` exits 0 and lands under `$S/acme%2Fdemo`, while `preflight` reads the shell's own env (`installer.ts:640`) and `pinsOf` (`:1027-1037`) would pin `acme/other` into the job an install from that shell writes. `SKILLED_BOTS_IDENTITY` appears in no guide, so a shell that exports it is outside the stated contract, and the environment variable exists to be set by a job.
- A malformed `BOT.md` is reported as `run-folder-refused` when the run folder is also refused, because `resolveRunFolder` (`runner.ts:1178`) runs before the parse refusal and after the byte read. Observed here only, where the Skilled tree is a linked worktree: `bots: run-folder-refused: the Skilled tree is a linked worktree; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json`. Both refusals are true and the cheap one wins; the new text at `bots.cjs:881-883` is correct about the flag that clears it, since `resolveRunFolder` takes `context.skilledTree`.
- `installer.ts:810` maps every definition read failure to `definition-malformed` with the read's reason as its detail, so a bot with no `BOT.md` reads `definition-malformed: definition-missing`. That is one word contradicting the next, and the reason split this cycle added makes the pair visible; no verb I could reach in a vendored checkout printed it, so I am not raising it.
- `answer.ts:512-518` drops a `--no-resume` copy from `inbox/` only. A resume that a drain has already claimed keeps running, which matches the option's documented scope ("the resume an earlier answer queued"), and the quarantine copy the answer requeued from is left in place, so a later ordinary answer can still queue that resume again.

## Removal/Iteration Plan

No safe removals. All three findings are one edit each: one branch in `runSetupVerb`, one skip clause in `quarantineByReason` with two fixtures, and four text sites. Nothing here changes an exit code, a folder layout or a retention bound, so no decision record needs reopening.

## Next steps

1. Remove or gate the `bots: nothing changed` line for a setup walk (`bots.cjs:2687`), add the case that fails first (a walk that accepts `config` and declines `job:drain`, asserting stderr does not say nothing changed while `bots/config.json` exists), and correct `INSTALL-GUIDE.md:122-131`.
2. Add the reader-side guard to `quarantineByReason`, then a case that calls `finishRequest`'s two removals apart and reads `bots status` afterwards.
3. Correct the four `channel-roster-missing` sites in one commit.
4. Take the identity-pin observation to the operator against ADR-006 before any change, because carrying a second pin changes what a shell can decide about a job.

## Evidence and commands

Every command below ran from this checkout, with `AI_SESSION_CHILD` unset for the CLI probes and a
temp state root, a temp checkout with a `github.com/acme/demo` origin, and no write to any repository
file. `git status --porcelain` was empty before the report was written, and lists this report and nothing else after it.

- `git log --oneline 03be0cd9913..HEAD -- .skilled/skills/system-skilled-bots/runtime/lib .skilled/bin/bots.cjs` gives three commits: `58937005fb4`, `5ca8df512e9`, `d449701e6a4`. Exit 0.
- `git diff 03be0cd9913..HEAD -- <the same paths>` gives 5 files, +40/-12. Exit 0.
- `node sk-code/sk-code-quality/scripts/quality-gate.cjs --explain <the five files>` prints `"status": "advisory"`, `"exit_code": 2`, surface `SKILLED` for all five. Exit 2, advisory.
- `npx vitest run --no-coverage tests/request-queue.vitest.ts tests/cli-setup.vitest.ts tests/answer.vitest.ts` gives `Test Files 3 passed (3)`, `Tests 98 passed (98)`. Exit 0.
- `npx tsx /tmp/c7/probe-setup.mts` drives `runSetupVerb` over a temp checkout: exit 5, `bots: nothing changed` on stderr, `bots/config.json` written. Exit 0.
- `npx tsx /tmp/c7/probe-quarantine.mts` enqueues, claims, quarantines and then removes only the request file: `quarantineByReason` still groups it, `bots status` prints `quarantined acme/demo retry-bound 1 rq-...`. Exit 0.
- `npx tsx /tmp/c7/probe-race.mts` claims, releases, then quarantines: `{"ok":false,"reason":"request-vanished"}` with the reason file left, request in `inbox/`, and the same status row. Exit 0.
- `env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT=$S node .skilled/bin/bots.cjs enqueue demo --source test --event-id evt-a` (temp repo `demo`, no job) exits 0 and writes `rq-...json` under `$S/acme%2Fdemo/requests/inbox`, which is the pin.
- The same with `SKILLED_BOTS_IDENTITY=acme/other` exits 0 and lands under `$S/acme%2Fdemo` too.
- `bots answer nu-abc -- "- no, use the other file"` exits 4 with `bots: item-unknown: nu-abc`; the same text without `--` exits 2 with `bots: unknown option`.
- `bots channel link telegram` and `bots channel roster add bob`, each with a fresh state root, both exit 4 with the new sentence; `bots channel roster add alice --role owner` exits 0 and `bots channel roster list` prints `owner alice`.
- `bots run demo`, `bots schedule preview demo` and `bots schedule install ghost` in a checkout with no `.skilled` exit 4 each, with the texts quoted above.
- `node sk-code/sk-code-review/scripts/check-review-final-line.js` and `check-review-findings.js` over this report both print `OK`.

Not checked: the desktop screen (`runtime/bots-tui`), the intake listener, the channel transports beside their roster and link refusals, `installer.ts` outside `jobEnv`/`preflight`/`detectSkilledTree`, and no full-suite run, so this review speaks for the three commits and the queue's crash states rather than the whole runtime. The `bots channel setup` half of finding 1 is read, not driven.

Review status: REQUESTED_CHANGES
