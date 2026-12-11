# Focused File Review: the bots CLI user experience (cycle 4)

**Review scope**: every verb of `.skilled/bin/bots.cjs` exercised for real from throwaway git checkouts under a throwaway state root, with `runtime/lib/first-run-setup.ts`, `setup-steps.ts`, `secrets.ts` and `channel-setup.ts` read end to end and the setup prompts driven through the verb's own `io.readLine` seam. Read-only: no repository file was changed (`git status --porcelain` empty at the end, last command in this report).

- Overall assessment: REQUESTED_CHANGES
- Files reviewed: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`, `setup-steps.ts`, `secrets.ts`, `channel-setup.ts`, plus the refusal sources each finding names (`installer.ts`, `channel-link.ts`, `definition.ts`, `runner.ts`)
- Baseline used: `sk-code` hub, SKILLED surface, with the `sk-code-review` mode (`.skilled/skills/sk-code/sk-code-review/SKILL.md`) and `references/review-core.md` sections 2 to 8
- Surface evidence used: SKILLED surface packet (`sk-code-skilled`), resolved by `quality-gate.cjs --explain` for all five files, status `advisory`
- Quality gate evidence: absent
- Rule sources: hub:sk-code/shared/references/universal/code-quality-standards.md, hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md, hub:sk-code/sk-code-skilled/assets/checklists/javascript-checklist.md, hub:sk-code/sk-code-skilled/assets/checklists/skill-authoring.md, hub:sk-code/sk-code-skilled/assets/checklists/typescript-checklist.md. Overrides: review.todo-tracking replace from hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md. Refused: none. Ignored: none. Conflicts: none
- Advisory score: 91/100

## How the runs were made

Every command below ran from a scratch checkout with `env -u AI_SESSION_CHILD`, so no refusal came from the child bar by accident.

```bash
B=.skilled/bin/bots.cjs          # run as: env -u AI_SESSION_CHILD node "$B" <args>
W=$(mktemp -d); export SKILLED_BOTS_STATE_ROOT="$W/state"
# three throwaway git repos:
#   $W/repo   bots/config.json = {"identity":"acme/widget","stateRoot":"$W/state"}
#   $W/bare   bots/config.json = {"identity":"acme/gadget"}, no .skilled folder
#   $W/noid   no bots/config.json and no origin remote
```

## Findings

### P1 - High

1. **`bots setup` and `bots schedule install` refuse with a remedy the operator cannot carry out, and setup's own next step is that command**
- Case: an operator points the CLI at a checkout other than the one that holds `.skilled`, which the usage line offers on every verb (`usage: bots <verb> [id] [--repo <path>] [--skilled-tree <path>]`, `bots.cjs:35`). `bots setup --repo <that checkout>` prints `bots schedule install drain`, `bots enable drain` as its pending plan and, with a terminal, runs the install in process. Both the printed command and the setup run end on one refusal whose advice names the two flags that cannot clear it.

```text
$ bots schedule install drain --repo $W/bare
bots: runner-unresolved: /private/tmp/cycle4-repro..../bare/.skilled/bin/bots.cjs not found; run bots from a checkout that holds .skilled/bin/bots.cjs or pass --repo <checkout>
exit 4

$ bots setup --repo $W/bare        # with a terminal, answering yes to every prompt
  bots schedule install drain
  bots enable drain
Type yes to run them: yes
bots: setup-step-failed: job:drain: runner-unresolved: /private/tmp/cycle4-repro..../bare/.skilled/bin/bots.cjs not found; run bots from a checkout that holds .skilled/bin/bots.cjs or pass --repo <checkout>
exit 1

$ bots schedule install drain --skilled-tree <the checkout that does hold .skilled>
bots: runner-unresolved: /private/tmp/cycle4-repro..../bare/.skilled/bin/bots.cjs not found; run bots from a checkout that holds .skilled/bin/bots.cjs or pass --repo <checkout>
exit 4
```

  The advice fails three ways. `--repo` is the flag that selected this checkout, so passing it again reproduces the same line. `--skilled-tree` is the flag the usage line gives for naming a tree, and it changes nothing, because `detectSkilledTree(checkoutRoot)` (`installer.ts:569`) reads only `<checkout>/.skilled/bin/bots.cjs` and takes no tree argument. And "run bots from a checkout that holds `.skilled/bin/bots.cjs`" is already true: the operator is running that CLI. The real prerequisite, that the target checkout must carry `.skilled`, is never stated.
- Code: the detail is built at `runtime/lib/installer.ts:577` and surfaced unchanged by `bots.cjs:2979-2981` (`installerRefusal`) and by the drain step at `first-run-setup.ts:782-787` through `refusalText`.
- Why the current tests miss it: `installer.vitest.ts:1745-1753` is named "refuses an unresolved runner with the path tried and the fix" and asserts only that the detail contains the path and `--repo <checkout>`. The suite therefore pins the advice that is the defect and asserts nothing about `--skilled-tree`. `cli-setup.vitest.ts:143` covers the no-tty plan and `:336` covers a full fake setup where the job install succeeds, so no test ever runs the drain step against a checkout without `.skilled`.
- Smallest change: one string at `installer.ts:577`, for example `` `${repoRunnerPath} is missing; install Skilled in that checkout or link its .skilled folder, then run this again` ``, plus the matching `installer.vitest.ts:1753` assertion and the row the guides would need in `INSTALL-GUIDE.md` section 8 (that table has `interpreter-unresolved` and `skilled-tree-refused` and no row for this variant). Nothing about exit codes changes.
- Decision records: no conflict. `decision-record.md` in this packet records packet placement and scope only. `004-continuous-improvement/decision-record.md` ADR-006 keeps every verb's exit code as documented and asks for refusal text that says what to do, which this is.

### P2 - Suggestion

2. **`bots run <id>` prints a refusal shape that drops the sentence every other verb prints, and repeats the reason code**
- Case: any refused run write. The same condition that `bots pause`, `bots disable` or `bots chat` answer with one actionable sentence is answered by `bots run` with a bare code, twice, because `describeOutcome` renders the run outcome instead of going through `describeRefusal`.

```text
$ bots run nosuchbot        # in $W/noid, no identity
bots: nosuchbot refused before dispatch (identity-unknown): identity-unknown
exit 4

$ bots pause nosuchbot
bots: identity-unknown: this repository has no identity; set "identity": "owner/name" in bots/config.json, or add an origin remote
exit 4

$ bots run badbot           # a bot with isolation: worktree in a checkout whose .skilled is a linked worktree
bots: badbot refused before dispatch (run-folder-refused): skilled-tree-is-worktree
exit 4

$ bots schedule install drain
bots: skilled-tree-refused: skilled-tree-is-worktree: /path/to/tree; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json
exit 4
```

  The second pair is the sharper one: one condition, two lines, and only the `schedule` line names the path and the fix. `(identity-unknown): identity-unknown` says the same word twice and never names the file to edit.
- Code: `bots.cjs:3865-3867` (`describeOutcome`, the `refused` branch), fed by `runner.ts:1157` and `runner.ts:1180`, which pass the stage's own reason as `detail`.
- Why the current tests miss it: `cli-run.vitest.ts:76` asserts only `toContain('refused before dispatch')`, so any text after the cause passes. `cli-run.vitest.ts:895` and `:1496` pin whole lines for the child bar, and no test asserts a whole run refusal line. Nothing asserts the identity sentence at all: `grep "this repository has no identity"` over `runtime/tests/*.ts` finds no hit.
- Smallest change: give the `refused` branch the same prose map `describeRefusal` uses (`bots.cjs:876-882`), so a cause with a known remedy prints that sentence and an unknown one keeps today's text. Two causes need an entry, `identity-unknown` and `run-folder-refused` with detail `skilled-tree-is-worktree`. No exit code changes.
- Decision records: no conflict. ADR-006 keeps the codes and fixed refusal text; this changes text only. `INSTALL-GUIDE.md:297` quotes the doubled identity line, so that line and the two `USER-GUIDE.md` rows quoting the shape move with it.

3. **A declined yes at a first-run or channel setup step prints a line that says nothing about the outcome and nothing about what to do**
- Case: the first interactive prompt of `bots setup`. The prompt asks for the exact word `yes` (`bots.cjs:2307`), so `y`, an empty line or a stray key all land here. The run then ends with one stderr line whose step name and detail are the same code, and no statement that nothing was written.

```text
$ printf 'y\n' | script -q /dev/null node "$B" setup     # real pty
  write bots/config.json
Type yes to run them: bots: setup-waiting: config: setup-waiting
exit 5

# the same, driven through the verb's own readLine seam with the answer "y"
err| Type yes to run them:
err| bots: setup-waiting: config: setup-waiting
exit=5

# the recipes prompt takes a name, so the near-universal "no" becomes a recipe
err| Recipe [nightly-report]:
err| bots: setup-waiting: bot: no recipe named no
exit=5
```

  Every other no-write path in the same verb says what happened: the no-tty path ends `bots: setup-needs-tty: nothing changed` (`bots.cjs:2672`) and a declined `--remove` prints `bots: nothing changed` before the waiting line (`INSTALL-GUIDE.md:644`). The config and bot steps do not.
- Code: `bots.cjs:2683` for `runSetupVerb` and `bots.cjs:2486` for the channel verb, with the detail produced at `first-run-setup.ts:594`, `:693`, `:784`, `:840` and `channel-setup.ts:227`, `:420`, `:452`, `:597`, `:773`.
- Why the current tests miss it: `cli-setup.vitest.ts:143` and `:170` cover the no-tty plan and the no-tty `--remove`, and `first-run-setup.vitest.ts:1335` stubs `detail: 'setup-waiting'` instead of asserting a printed line. No test drives a declined confirm through a first-run step, so the missing sentence is invisible.
- Smallest change: one line beside each of `bots.cjs:2683` and `bots.cjs:2486`, writing `bots: nothing changed\n` to stderr before the waiting line whenever the outcome is `waiting` in a writing mode. The existing lines and the five exit codes stay as documented.
- Decision records: no conflict. ADR-006 fixes refusal text and keeps codes; `INSTALL-GUIDE.md:644` already documents this pairing for `--remove`, so this generalizes a documented behaviour rather than inventing one.

4. **`bots channel link <channel>` refuses with "add an owner first" and names no command, on the one verb that needs it**
- Case: the first channel link in any repository. The roster is empty, and the refusal names neither the command that writes an owner nor the file behind it, while the empty roster list printed by the neighbouring verb does name it.

```text
$ bots channel link telegram
bots: channel-roster-missing: add an owner first
exit 4

$ bots channel roster list
bots: no roster
A name appears here once you add it with bots channel roster add <name> --role owner.
exit 0
```

  `EMPTY_TEACHING.roster` (`bots.cjs:260`) already carries the sentence, so the two verbs disagree about how much a reader is told.
- Code: `runtime/lib/channel-link.ts:164` and `:401`, both `detail: 'add an owner first'`.
- Why the current tests miss it: `cli-channel.vitest.ts:304` asserts `toContain('channel-roster-missing')` and `:323` asserts `startsWith('bots: channel-roster-missing')`, so the detail can be anything. `channel-link.vitest.ts:281` asserts the reason and never the detail.
- Smallest change: the detail string at those two sites, for example `add an owner first: run bots channel roster add <name> --role owner`. `answer.ts:366` builds a different sentence for its own `channel-roster-missing` and keeps it.
- Decision records: no conflict.

5. **A missing `BOT.md` is `definition-unreadable` from `bots schedule preview` and `definition-missing` from `bots run`, and only one of them says which file**
- Case: a typo in the id, the most common argument mistake on a verb that takes one.

```text
$ bots schedule preview nosuchbot
bots: read failed: nosuchbot BOT.md: definition-unreadable
exit 4

$ bots run nosuchbot
bots: nosuchbot refused before dispatch (definition-missing): /path/bots/nosuchbot/BOT.md
exit 4
```

  "Unreadable" reads as a permissions or encoding fault while the file simply is not there, and the line gives a bare filename where the run line gives an absolute path.
- Code: `bots.cjs:3043` renders `read.reason`, and the reason comes from `runtime/lib/definition.ts:498`, which maps every `readFileSync` failure, `ENOENT` included, to `definition-unreadable`.
- Why the current tests miss it: `definition.vitest.ts:132` asserts `definition-unreadable` for the absent fixture `absent.md`, so the name is pinned at the layer that produces it, and no CLI test covers `schedule preview` with an unknown id. `USER-GUIDE.md:2721` and `:2785` document the two words separately without saying they are the same absence.
- Smallest change: one condition in the preview verb, printing `bots: no bot <id> at <path>` when `read.detail === 'ENOENT'` (or mapping `ENOENT` to `definition-missing` at `definition.ts:498`). Keep the printed reason for every other read failure.
- Decision records: no conflict.

## Observations (below the reporting bar)

- **The `--json` object contract stops at the pre-runtime bars.** `AI_SESSION_CHILD=1 bots status --json --rebuild` prints `bots: child-write-refused: status runs no write inside a bot run` and exits 2, and the same holds for `status --json --unregister`, `workflow approve <id> --json` and `setup --check --json`. `INSTALL-GUIDE.md` section 8 promises that under `--json` a refusal is one JSON object on stderr and no prose line, and `reason`/`class` would both be available (`class` null, like any reason outside `REFUSAL_CAUSES`). Not raised as a finding: `cycle3.md:91` observed the `setup --check --json` case and judged the doctor route's handling adequate, and ADR-006 keeps the bare child line. Reading it as a defect is the operator's call.
- **`bots secret set <name>` on an empty pipe prints `bots: secret-no-input: <name>`.** The line names the secret and nothing else, while the neighbouring `--store keychain` refusal names the flag to change. The usage text says the value comes from a prompt or one piped line, which is the half the refusal omits.
- **`bots enqueue <id> --source ''` prints the bare `bots: source-invalid`.** `--type` and `--store` both list their accepted values in the refusal, and this one does not.
- **`bots chat <typo> --list` says `bots: bot-unknown: <id>` while `pause` and `disable` say `no bot <id> at <path>`.** Same condition, three shapes across the CLI (`run`, `bot-unknown`, `no bot ... at`), which is the family finding 2 opens.
- **`bots runs show <bad-id>` says `run-unknown: <id>` and `bots skill propose <bad-id>` says `run-record-missing: <id>`.** Two names for one absence, both exit 4.
- **`bots setup --check` prints the rows only.** The `--json` document carries `"next":"bots setup"` (`setup-steps.ts:464-483`) and the prose form drops it, so the human form names no resume command. `checkExit` returning 1 for "work left to do" (`setup-steps.ts:484`) is documented in its own comment and in `USER-GUIDE.md`, so it is not raised here as an exit-code finding, and ADR-006 keeps the codes anyway.
- **`bots remember --forget 12` says `--forget takes an entry id` and never the 8-hex shape.** Documented as exit 2 in `skilled-bot-execution/references/run-queue-and-answer.md:57`, which also does not give the shape.

## What holds up

- The refusal taxonomy is better than most CLIs of this size. `--expires abc` answers `grant-expiry-required: --scope always needs --expires <hours>, a whole number from 1 to 24`, `--expires 25` answers `grant-expiry-over-cap: 25 hours passes the 24-hour cap, pass --expires 1 to 24`, and `channel send` names `bots channel link telegram`.
- The option parser refuses rather than ignores. `bots inbox --with status` answers `--with needs --json`, `bots grants revoke --json` answers `grants revoke takes no --json`, and `bots schedule install intake:clickup --port 80` answers `intake-port-invalid: --port takes a whole number from 1024 to 65535` (exit 2 throughout).
- Every empty read teaches. `status`, `inbox`, `routines`, `runs`, `grants list`, `channel list` and `channel roster list` each print one line naming the command that would fill the list, and all exit 0.
- `docs` `helpers` `exit codes` `usage`: no verb's help line disagreed with the parser in any probe. `--port` for `intake listen` accepts 1 to 65535 while `schedule install intake:<provider>` starts at 1024, and both places say so (checked against `cycle2-b.md:79`).
- Exit codes held for every probe: usage 2, refused 4, awaiting decision 5, run failure 1. No probe produced a code its own documented kind does not name.

## Adversarial self-check (P0/P1 only)

| Finding | Hunter severity | Skeptic challenge | Referee verdict | Final severity |
| --- | --- | --- | --- | --- |
| `runner-unresolved` advice cannot be followed | P1 | The condition is legitimate, since a checkout without `.skilled` cannot host a job, and the guides tell operators to install Skilled into the repository. Only the advice is wrong. | Confirmed. The advice names the flag that selected the failing checkout and omits the flag the usage line advertises for the tree, and setup prints that command as its next step. | P1 |
| `bots run` refusal drops the sentence | P1 | Two of the lines are documented verbatim (`INSTALL-GUIDE.md:297`, `USER-GUIDE.md:2721`), so the shape is intended, and the guide's section 8 holds the fix per cause. | Downgraded. The documented shape and the guide's per-cause table make this a text defect, not a contract violation. | P2 |
| `--json` bars print prose | P1 | `cycle3.md:91` judged the `setup --check --json` case a reach note and said the route handles it, and ADR-006 keeps the bare child line. The remaining forms, `status --json --rebuild` and `workflow approve --json`, have no route that handles them, but no script in the repository reads them either. | Downgraded to an observation so the operator can decide against ADR-006 and a prior cycle's note. | Observation |

Plausibility check on the one P1: the reach is a named caller, the operator following the usage line's `--repo` on a checkout that has no `.skilled`, and setup walks into it without being asked to.

## Removal/Iteration Plan

1. Fix finding 1 in one commit: the `installer.ts:577` detail, the `installer.vitest.ts:1753` assertion and one `INSTALL-GUIDE.md` section 8 row.
2. Fix findings 2 and 5 together, since both are refused-before-dispatch text: one prose map in `bots.cjs` for the run line and one `ENOENT` branch in the preview verb. Update `INSTALL-GUIDE.md:297`, `USER-GUIDE.md:2721` and `:2785` in the same commit.
3. Fix findings 3 and 4 in one commit each, each with the one test that fails on the old text.
4. Take the `--json` observation to the operator against ADR-006 before any change.

## Next steps

- The five findings are independent, each is one commit and none changes an exit code.
- Two of them (1 and 3) sit on the first-run path, so they are worth landing before the next docs pass quotes those lines again.

## Coverage limits

- No Windows or Linux host was used, so the systemd seams of `installer.ts` were read and not run.
- `bots ui` was not run, because it builds a crate and opens a window, and `bots ui --download` would install a binary.
- No bot with a real executor was run, so no `completed` or `failed` run line was produced. Every refusal line was produced by a real invocation.
- No channel transport was exercised end to end, so `channel drain`, `channel listen` and the intake listener's bind failure were not observed.

Not checked: no Linux or Windows host (the systemd seams were read, not run), no `bots ui` or `bots ui --download`, no bot run under a real executor so no completed or failed line, no channel transport or intake bind failure, and no `AGENT_IO_RESULT` envelope because none was requested.

Review status: REQUESTED_CHANGES
