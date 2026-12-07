# Iteration 001 - correctness and traceability: parser, help, refusals and the setup text

## Dispatcher

- Mode: review, dimension pass 1 of 2, fan-out lineage `deepseek` (run `fanout-deepseek-1796352779668-mi7o2a`, generation 1, lineageMode `new`).
- Dimensions reviewed: `correctness` and `traceability`. One pass covers both because every UX claim under review is a claim about what a parser, a help line or a printed refusal says, so the two cannot be separated without reading the same lines twice.
- Review target type: files. Scope is the 5 pre-bound files listed in `review-scope-files.txt`; `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts`, `state-root.ts`, `run-context.ts`, the doctor git route and the git-hook installer were read as contradicting evidence only, never promoted into scope.
- Operator review focus: how this iteration addressed it is recorded under **Focus check** below. No `steer.md` exists in the lineage directory at iteration start (read attempt: file absent), so no lead ruling constrains this pass.

BINDING: target=system-skilled-bots CLI UX: the bots CLI (.skilled/bin/bots.cjs) and the runtime text it prints
BINDING: maxIterations=2
BINDING: convergence=0.1
BINDING: mode=review
BINDING: dimensions=correctness,security,traceability,maintainability
BINDING: specFolder=specs/system-skilled-bots/004-continuous-improvement

**Focus check.** The operator focus names five defect shapes: refusal text with no next step, help against parser, inconsistent flags for one idea, wrong or inconsistent exit codes, and setup or first-run steps that dead-end or name a command that does not exist. This pass covers the parser-versus-help question and the exit-code question for the CLI itself, and the one setup step whose printed command does not do what it claims. Findings 1, 4 and 6 come from that focus directly; finding 2 from a command run that showed three exit codes for one condition; finding 3 and 5 from comparing two verbs that validate the same idea differently.

## Files Reviewed

| File | Lines read |
|------|-----------|
| `.skilled/bin/bots.cjs` | 1-3554 (usage banner 33-179, option tables 196-300, parsers 300-700, verbs 700-2700, first-run and channel verbs 2100-2600, dispatch and entry point 2800-3554) |
| `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` | 440-520, 620-1000, 1000-1130 |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | 1-200, 300-517 |
| `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts` | 150-200, 580-790 (as contradicting evidence for the secret-name finding) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts` | 230-340, 560-900 |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` (evidence) | 320-380 |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` (evidence) | 387, 505-530 |
| `.skilled/commands/doctor/git.md` (evidence) | 3, 44-95 |
| `.skilled/commands/doctor/assets/doctor-git-setup.yaml` (evidence) | 1-60 |
| `.skilled/commands/doctor/scripts/git-setup-check.cjs` (evidence) | 380-430 |
| `.skilled/scripts/install-git-hooks.sh` (evidence) | 1-30 |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md` (evidence) | 43-71 |
| `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` (evidence) | 140-180, 380-420 |

## Findings

### P0 Findings

None. No correctness failure, security vulnerability or spec contradiction at P0 severity was confirmed in this pass.

### P1 Findings

1. **The first-run commit-trigger step tells the operator to run `/doctor:git setup` to install the post-commit hook, and that route is contract-bound to install nothing** -- .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:837 -- The step sets `gitHookTrigger: true` in `bots/config.json` and then prints `bots: run /doctor:git setup to install the post-commit hook that queues these bots`. `setup` is the read-only leg of the doctor git route: the route document says it runs "one read-only pass over every sk-git check, a result per check, and a repair command for each failure, with nothing written", and the route's own step asset carries the invariant "This route MUST NOT install hooks". The installer the message actually needs is `.skilled/scripts/install-git-hooks.sh`, which the battery only prints as a `repair:` line when its hook check fails. So a run that follows the printed instruction installs no hook: the config claims the trigger is on, the post-commit leg never runs, and every commit silently queues no bot. The step's own doc comment states the same wrong belief ("names the doctor route that installs the hook"), so the text and the design agree with each other and disagree with the route they name.
   - Finding class: `behavior-contract` (a printed next step that does not perform the action it is printed for).
   - Scope proof: the printed line is in scope at `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:837` (and repeated in `INSTALL-GUIDE.md:143`); the contradicting route contract is read-only context at `.skilled/commands/doctor/git.md:89` and `.skilled/commands/doctor/assets/doctor-git-setup.yaml:28`; the real installer is `.skilled/scripts/install-git-hooks.sh:13`.
   - Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`, `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md`, `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`.
   - Case: an operator has a bot whose `BOT.md` starts on a git hook and runs `bots setup` to completion. The commit-trigger step is offered, they type yes, `gitHookTrigger` becomes true, and the run prints `bots: run /doctor:git setup to install the post-commit hook that queues these bots`. They run that command; it reports PASS/FAIL rows and writes nothing. They commit; the post-commit leg finds no hook, so no request is queued, no error is printed, and the feature they just enabled is silently off.

```json
{
  "type": "behavioral-contract",
  "claim": "The first-run commit-trigger step's closing line names /doctor:git setup as the installer of the post-commit hook, but that doctor route is required to write nothing, so an operator who follows the line installs no hook and the git-hook bot is never queued.",
  "evidenceRefs": [
    ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:837",
    ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:804",
    ".skilled/commands/doctor/git.md:89",
    ".skilled/commands/doctor/assets/doctor-git-setup.yaml:28",
    ".skilled/commands/doctor/scripts/git-setup-check.cjs:420",
    ".skilled/scripts/install-git-hooks.sh:13",
    ".skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:143"
  ],
  "counterevidenceSought": "Checked whether the doctor git route has a mutating setup branch (its step asset states the invariant 'This route MUST NOT install hooks, set trust, write git config or .sk-git/'), whether the battery installs the hook itself (it prints 'repair: bash .../install-git-hooks.sh' only), whether the setup step spawns the installer anywhere (the step body only writes the config key and prints the line), and whether another first-run step installs hooks (none names the installer). The only mitigation found is that the read-only route prints the repair command, so a diligent operator reaches the installer one hop later.",
  "alternativeExplanation": "The line may be intended as 'run the doctor route, then run the repair command it prints', making the wrong verb a deliberate two-step shorthand rather than a claim about what the named command installs.",
  "finalSeverity": "P1",
  "confidence": 0.8,
  "downgradeTrigger": "Downgrade to P2 if a governing doc states that /doctor:git setup installs hooks, or if the setup step is changed to name the installer command (or to run it) so the printed instruction performs the action."
}
```

### P2 Findings

2. **`bots setup --check` reports the commit-trigger step done while the hook it depends on is absent, so the setup check can never see the half-installed state** -- .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:816 -- The step's `check` reads only `bots/config.json` and returns `done` when `gitHookTrigger === true`; nothing in it looks for a hook in `.git/hooks`, `core.hooksPath` or the installer's status form. A repository can therefore report `commit-trigger done` with no hook installed at all, which is exactly the state finding 1 leaves behind. The check is what `/doctor:bots` runs through `bots setup --check --json`, so the doctor leg reports the whole first run settled on a repository whose git-hook bots cannot fire.
   - Finding class: `check-coverage` (a check whose state does not cover the dependency its own step created).
   - Scope proof: the check body is in scope at `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:813-818`; the hook surface it omits is read-only context at `.skilled/scripts/install-git-hooks.sh:5` and `.skilled/commands/doctor/scripts/git-setup-check.cjs:420`.
   - Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`, `.skilled/commands/doctor/bots.md`.
   - Case: an operator runs `bots setup --check --json` on a repository where `bots/config.json` sets `gitHookTrigger: true` and no post-commit hook is installed. The document reports `commit-trigger` with `state: "done"`, `next` can become `null` once the other steps settle, and exit is 0. Commits still queue nothing.

3. **The standing-grant refusal collapses "flag not given", "not a number" and "zero" into the bare reason `grant-expiry-required`, and the over-cap refusal names no cap** -- .skilled/bin/bots.cjs:906 -- The usage line documents `--expires <hours>` as "1 to 24, which it needs", but `answerVerb` forwards `undefined` and a non-numeric value as forms the runtime cannot tell apart, and `checkActorOptions` validates only the scope pairing, never the number. The runtime then returns `grant-expiry-required` with no detail for all three, so the printed line is `bots: grant-expiry-required` after exit 4 — no flag name, no range, no next step. Over the cap the line is `bots: grant-expiry-over-cap: 25`, which names neither the 24-hour ceiling nor what to change.
   - Finding class: `refusal-clarity` (one reason code covering three causes, printed with no remedy).
   - Scope proof: the forwarding line and its comment are in scope at `.skilled/bin/bots.cjs:906-907`, the unvalidated pairing at `.skilled/bin/bots.cjs:347`, the documented range at `.skilled/bin/bots.cjs:82`; the runtime reason is read-only context at `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:345-346`.
   - Affected surface hints: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md`.
   - Case: an operator runs `bots answer item-1 yes --scope always --expires 0` (or `--expires abc`, or omits the flag). Every form exits 4 with the single line `bots: grant-expiry-required`, which reads as "you did not pass --expires" even when they did; the one message that would fix it names neither the flag nor 1 to 24.

4. **A well-formed id that names nothing exits three different ways across three verbs: `remember --forget` 2, `grants revoke` 4 and `secret forget` 0** -- .skilled/bin/bots.cjs:1373 -- All three verbs take an id the operator read from a listing and must answer "no such id". `rememberVerb` prints `bots: memory-entry-unknown: <id>` and returns 2 (the usage code, per the banner's exit table); `grantsVerb` returns the runtime's `grant-unknown` refusal through `EXIT_CODES.refused` (4); `secretVerb` prints `bots: secret <name> was not held` and returns 0. A script that classifies a "not found" cannot do it once across the CLI, and the exit table documents 2 as usage and 4 as refused, so one of the three codes is wrong for this cause whichever classification is intended.
   - Finding class: `exit-code-drift` (one condition, three codes, across verbs).
   - Scope proof: all three return sites are in scope at `.skilled/bin/bots.cjs:1372-1375`, `.skilled/bin/bots.cjs:940-944` and `.skilled/bin/bots.cjs:2522-2528`; the grant reasons are read-only context at `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:517-522`.
   - Affected surface hints: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md`.
   - Case: three observed runs on this host: `bots remember --forget deadbeef` prints `bots: memory-entry-unknown: deadbeef` and exits 2; `bots grants revoke mybot.pay` prints `bots: grant-unknown: mybot.pay` and exits 4; `bots secret forget nope` prints `bots: secret nope was not held` and exits 0.

5. **`--port` means two different ranges on the two verbs that start an intake listener: 1024-65535 for an installed intake, 1-65535 for `intake listen`, and only the installed form states a range** -- .skilled/bin/bots.cjs:640 -- The usage banner documents `schedule install intake:<provider> --port <n>` as "from 1024 to 65535"; the same `--port` on `intake listen` is documented only as "defaults to 47800", and its parser accepts `1` through `65535`, so `bots intake listen clickup --port 80` parses and starts a bind below the privilege floor. The same idea therefore has two valid ranges depending on which verb the operator used, and the range that is enforced by the installed job is the one the listener verb does not state.
   - Finding class: `flag-contract-drift` (one flag, two ranges, one documented).
   - Scope proof: the `intake listen` parser is in scope at `.skilled/bin/bots.cjs:640`, the installed-intake parser and its constant at `.skilled/bin/bots.cjs:601` and `.skilled/bin/bots.cjs:212`, the help lines at `.skilled/bin/bots.cjs:62-66` and `.skilled/bin/bots.cjs:118-121`.
   - Affected surface hints: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md`.
   - Case: an operator runs `bots intake listen clickup --port 80`. `parseArgs` returns `{verb: "intake", args: ["listen", "clickup"], options: {port: "80"}}` (verified in process against the exported parser), so there is no usage refusal; the bind then fails or needs a privileged port, while the same number on `bots schedule install intake:clickup --port 80` is refused up front with `intake-port-invalid: --port takes a whole number from 1024 to 65535`.

6. **`bots channel setup|link --secret <name>` accepts a vault name the vault refuses, so the operator types the value before the name is rejected, at a different exit code than `bots secret set` gives** -- .skilled/bin/bots.cjs:250 -- The `channel` verb lists `secret` as an option but `parseChannel` never applies the secret-name grammar, so `--secret Bad_Name` parses; the step then prompts for the value with echo off, and only `setSecret` refuses the name, which fails the step and exits 1 with `setup-step-failed: secret:<name>: secret-name-invalid`. `bots secret set Bad_Name` refuses the same name before reading anything, at exit 2 with `bots: secret-name-invalid: Bad_Name`. The help line describes `--secret` as "names the vault secret it reads" without the grammar either verb enforces.
   - Finding class: `validation-order` (a value checked after the operator has spent the prompt, at an inconsistent code).
   - Scope proof: the option table is in scope at `.skilled/bin/bots.cjs:250`, the setup sub-parser that omits the check at `.skilled/bin/bots.cjs:505-516`, the parse-time check on the secret verb at `.skilled/bin/bots.cjs:2459-2462`; the prompt-then-store order is in scope at `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:269-277`, and the grammar is read-only context at `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:150-160`.
   - Affected surface hints: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts`.
   - Case: an operator runs `bots channel setup telegram --secret Bad_Name`. The parser returns the request unchanged (verified in process against the exported parser), the run asks for the value with echo off, the operator pastes a real token, and only then is the name refused; the token is discarded and the run exits 1. The same name on `bots secret set Bad_Name` is refused before any read, at exit 2.

## Traceability Checks

| Protocol | Status | Evidence | Note |
|----------|--------|----------|------|
| `spec_code` | partial | `.skilled/bin/bots.cjs:248-252`, `.skilled/bin/bots.cjs:601-640`, `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:813-837` | Every documented verb form parses to the ids and options the references name; six claims about that surface drift (findings 1-6), and two of them are documented behavior the code contradicts (`--port` range, `--secret` validation). |
| `checklist_evidence` | notApplicable | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:90` | No `checklist.md` governs a CLI target; there is no checklist row to evidence, so the protocol is recorded `applicable: false` rather than a silent pass. |
| `skill_agent` | pass | `.skilled/bin/bots.cjs:22-30`, `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:68` | The CLI loads the runtime modules by relative path under the owning `system-skilled-bots` skill, and the setup text names commands that live in that skill's mode packets (`bots setup`, `bots schedule install drain`, `bots enable drain`). |
| `feature_catalog_code` | partial | `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:70`, `.skilled/skills/system-skilled-bots/feature-catalog/foundations/first-run-setup.md:28` | The catalog says setup "ends by naming the next commands" and that the check exits 0 only when every step settles, both of which the code matches; the commit-trigger row it describes is the one finding 1 shows to be wrong about the installer. |
| `playbook_capability` | notApplicable | `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1` | The playbook's pages name CLI capability flows, not the CLI's own text; no page carries a claim about the refusal lines under review, so the protocol is `applicable: false`. |

## Integration Evidence

Named surfaces read for this pass, because they decide what the printed text must do:

- `.skilled/commands/doctor/git.md` — the router's target table (53) and the `setup` contract line (89).
- `.skilled/commands/doctor/assets/doctor-git-setup.yaml` — the invariant that the route installs nothing (28) and the read-only purpose (5-6).
- `.skilled/commands/doctor/scripts/git-setup-check.cjs` — the repair line that names the real installer (420).
- `.skilled/scripts/install-git-hooks.sh` — the installer whose hook list includes post-commit (3-13).
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` — the standing-grant expiry checks (345-346).
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` — `grant-id-invalid`/`grant-unknown` (517-522).
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts` — the secret-name grammar and its refusal (150-160).
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md` — the documented exit table for `answer`, `remember` and `grants` (43-55, 71).
- `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` — the first-run step table (143) and the setup check contract (175).

## Edge Cases

- **A pre-bound scope, not a discovered one.** `step_scope_discovery` was pre-bound, so the 5 files are taken as given; the runtime modules read as contradicting evidence were never promoted into scope, and no finding's file is outside the pre-bound list except the two runtime evidence files named in a scope proof as the contradiction.
- **The stdin-side effects of running verbs.** The exit codes in findings 3, 4 and 6 were observed on this host with the child-dispatch marker cleared (`env -u AI_SESSION_CHILD`), because with `AI_SESSION_CHILD=1` set the CLI's own child bars answer first at exit 2 and would have masked the codes under test. The runs used ids that exist on no state root, so no item, grant, memory line or secret was created or changed; `bots answer` refuses on the expiry check before it reads or locks an item.
- **The graph convergence event is not in the ledger.** `step_graph_convergence` both computes the decision and appends a `deep_review.graph_convergence_evaluated` row. The decision was computed for this iteration (`CONTINUE`, `noStopCandidate`, counters stuck=0, failures=0), but the row was not appended: its schema requires a `convergence-signals` object with a `noveltyRatio` this loop does not compute, and inventing that value would be worse than its absence. The decision and its counters are recorded in this iteration's state record and delta instead, and the omission is carried into the strategy so the next iteration does not repeat it.
- **`steer.md` is absent.** The first read attempt failed because the file does not exist; recorded, not treated as missing evidence for any claim.

## Confirmed-Clean Surfaces

- Every verb form in the usage banner parses: `run`, `disable`, `enable`, `pause`, `resume`, `inbox` (with `--with`), `enqueue` (both forms), `drain`, `schedule` (all three actions), `answer`, `grants`, `skill propose`, `chat`, `remember` (all three forms), `channel` (all subverbs), `secret` (all subverbs), `status`, `activity`, `routines`, `runs`, `workflow check|approve`, `ui`, `setup`, `intake listen`.
- `--help` is accepted by every verb and subcommand and exits 0 with the banner; `-h` does the same.
- The option tables refuse a misplaced option by name (`<verb> takes no --<option>`), and the refusals name the option rather than the position.
- The exit table's 0/1/2/3/4/5 mapping matches `EXIT_CODES` in `run-context.ts:39-46`, and the child-dispatch bars return 2 as `run-queue-and-answer.md:71` documents.
- `schedule uninstall --full-access` is refused at the entry point with `schedule uninstall takes no --full-access`, so the parser's acceptance of the flag is closed before any runtime work.
- `chat --list` refuses `--message`, `--transcript` and `--conversation` by name, as `run-queue-and-answer.md:54` documents.

## Ruled Out

- **A secret value reaching an argv.** The keychain write sends the value on stdin through `security -q -i`, the file backend writes it to a 0600 file, and no spawn in `secrets.ts` carries the value in argv; the piped read and the prompt read both refuse an empty value. (`secrets.ts:584-601`, `secrets.ts:696-712`)
- **A setup step whose command does not exist.** Every command the four libs print names a verb the parser accepts: `bots setup`, `bots run <id>`, `bots status`, `bots secret set|forget`, `bots channel setup|link|unlink|roster add`, `bots schedule install|uninstall`, `bots enable`, `bots run /doctor:git setup` (the command exists; finding 1 is about what it does, not whether it exists).
- **A help line that offers a flag the parser rejects.** The reverse was checked for every verb: each flag in a usage line is in that verb's option list and in `KNOWN_OPTIONS`, and the two forms the parser accepts but the banner does not describe (`schedule uninstall --full-access`, `intake listen --port` below 1024) are recorded as findings 5 and its neighbours rather than as missing help.
- **A wrong recursion-guard code.** The banner's `3 recursion guard` matches `EXIT_CODES.recursionGuard` and is reachable only through `runner.exitCodeFor`, never through the child bars, which are documented at exit 2.

## Next Focus

- Dimension: security and maintainability.
- Focus area: `secrets.ts` (vault backends, index, stores), `channel-setup.ts` (secret prompts, probe text, tunnel and link waits) and `first-run-setup.ts` (stage-one install and the screen offer), plus the remaining setup text in `setup-steps.ts`.
- Reason: this pass took the parser and exit-code half of the operator focus; the four runtime libs' secret and setup text is the half not yet read for security and for what a follow-on change would cost.
- Rotation status: `correctness` and `traceability` complete for the CLI surface; `security` and `maintainability` untouched.
- Blocked/productive carry-forward: productive — the parser read settled every syntax question in one pass, so the second pass can spend its budget on the setup text.
- Required evidence: a file and line for each claim, plus the printed line or the store path it affects; a secret-handling claim needs the write path, not just the message.
- Recovery note: none; the first pass completed without a blocked approach.

Review verdict: CONDITIONAL
