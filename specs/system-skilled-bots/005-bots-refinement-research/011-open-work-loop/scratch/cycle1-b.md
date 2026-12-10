# Cycle 1 part B: bots CLI commands, state-root.ts and repo-config.ts

One P1 finding. The lead you asked me to check first is a real failure, not intended behaviour: a shell
that pins `SKILLED_BOTS_STATE_ROOT` gets that pin dropped by the no-job fallback in `jobEnv`, so the CLI
resolves `dirname(pin)/system-skilled-bots` while an install from the same shell resolves the pin itself.
The effect a user meets is that `bots schedule install` is refused with a message about installed jobs
that do not exist, and any request queued before the install is never drained.

## Summary

- Overall assessment: REQUESTED_CHANGES
- Files reviewed: `.skilled/bin/bots.cjs` (4149 lines), `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` (869), `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` (298)
- Baseline used: the sk-code review mode's floor, `sk-code-review/references/review-core.md` sections 2 to 8 (severity, reach, security and correctness minimums, default lens)
- Surface evidence used: resolver placed all three files in surface `SKILLED`; checklists `code-quality-standards.md`, `universal-checklist.md`, `javascript-checklist.md` for `bots.cjs`, `typescript-checklist.md` and `skill-authoring.md` for the two `.ts` files
- Quality gate evidence: absent, no `sk-code-quality` verdict was handed to this review
- Advisory score: 79/100
- Rule sources: code-quality-standards.md, universal-checklist.md, javascript-checklist.md, typescript-checklist.md, skill-authoring.md. Overrides: none. Refused: none. Ignored: none. Conflicts: none

### Advisory score breakdown

| Dimension | Score | Why |
| --- | --- | --- |
| Correctness | 18/30 | One confirmed resolution fault that strands queued requests and blocks an install |
| Security | 22/25 | No vulnerability found. State the pin exists to protect can land outside it |
| Patterns | 17/20 | Every verb takes the root from one resolver, as the module comments say |
| Maintainability | 12/15 | `jobEnv`'s docstring claims an agreement the code does not keep |
| Performance | 10/10 | Nothing measured or suspected |

## Findings

### P1 - Required

1. The no-job fallback in `jobEnv` drops the shell's absolute state-root pin, so the CLI writes and reads a different root than an install from the same shell resolves, and `bots schedule install` is refused with a message about jobs that do not exist.
   - Case: In a repository with no installed job and no `stateRoot` in `bots/config.json`, run any verb with `SKILLED_BOTS_STATE_ROOT=/W/state` in the shell. `bots.cjs:3990` builds `resolveEnv` from `installer.jobEnv` (`installer.ts:1072`), which finds no job file and falls through to `installer.ts:1083`. That line passes only `jobEnvironmentVariables(...)` (`installer.ts:515-518`), which returns `{ XDG_STATE_HOME: dirname(pin) }` and never the pin itself. `userStateRoot` (`state-root.ts:119-127`) then finds no pin and appends the tool folder, so every verb resolves `/W/system-skilled-bots` instead of `/W/state`. Two inputs trigger it: any absolute pin whose last segment is not `system-skilled-bots`, and any shell that exports the pin alone or together with `SKILLED_BOTS_IDENTITY`.
   - Evidence, observed: with `SKILLED_BOTS_STATE_ROOT=/tmp/c1b/state` and a checkout whose origin is `acme/demo`, `bots enqueue demo --source test --event-id evt-1` exited 0 and wrote `rq-835f8bcd…` to `/tmp/c1b/system-skilled-bots/acme%2Fdemo/requests/inbox`, not to `/tmp/c1b/state`. Adding `SKILLED_BOTS_IDENTITY=acme/other` changed nothing: the second request still landed under `acme%2Fdemo` in that same root. A `bots drain` resolving the account-home default then exited 0 and left both requests in place, so the queue they sit in is one no job watches.
   - Evidence, observed: `installer.installSchedule({ checkoutRoot: '/tmp/c1b/checkout', botId: 'drain', env: { SKILLED_BOTS_STATE_ROOT: '/tmp/c1b/state', … }, seams })` returned `{ ok: false, reason: 'state-home-changed', detail: 'the installed jobs of this repository use the state root /tmp/c1b/system-skilled-bots, and this shell resolves /tmp/c1b/state; run from a shell with XDG_STATE_HOME=/tmp/c1b, or run bots schedule uninstall for each installed job first. Nothing changed' }`. No job was installed: the temp agents folder was empty before and after, and `/tmp/c1b/state` was never created. The comparison is `installer.ts:674-685`, where `stateRoot` comes from the shell (`installer.ts:654`, `/tmp/c1b/state`) and `installedRoot` comes from the same fallback (`/tmp/c1b/system-skilled-bots`). The advice it prints names an `XDG_STATE_HOME` the caller never set, and tells them to uninstall jobs that do not exist.
   - Evidence, corroborating: the project's own live-check run hit this and worked around it, `scratch/live-check-report.md:107`: "After `stateRoot` was pinned, the CLI-created approval, run records, receipts, and queue files are under `.bots-state`. The first two run attempts also created run artifacts under `system-skilled-bots/` before `stateRoot` was pinned." The workaround was a `bots/config.json` `stateRoot`, which works because `installer.ts:1081` then returns the bare environment and `userStateRoot` takes the config value.
   - Evidence, intended behaviour: it is not intended. `jobEnv`'s own docstring says the opposite at `installer.ts:1066-1069`: "With no readable job file, the state home pinned is the one an install from this shell would write, so a verb before any install and the job installed after it agree." The install side does honour the pin: `preflight` resolves `userStateRoot(config.value, env)` at `installer.ts:654` and writes `{ ...environmentVariables, ...pinned }` into the job environment at `installer.ts:710`. `ARCHITECTURE.md:324` documents the pin as the first of three sources, so a reader is told it wins. The only pins that survive today are the accidental ones: a pin ending in `/system-skilled-bots` round-trips through `dirname`, and an `XDG_STATE_HOME`-only shell round-trips because `jobEnvironmentVariables` is its inverse.
   - Why the guard or test misses it: `isolatedEnv` (`tests/support.ts:30-38`) isolates state through `XDG_STATE_HOME` and never through the pin, so every install test installs from an XDG or a config-stateRoot environment. The pin only enters the suite through a plist (`installer.vitest.ts:275`, `:1382`, `:1785`) or as hand-built job values handed to a run (`cli-run.vitest.ts:82`). The describe named for this area, `installer.vitest.ts:1058`, varies `XDG_STATE_HOME` between shells and never the pin, and it installs first, so the no-job branch is never reached with a pin. `repo-config.vitest.ts` and `installer.vitest.ts -t "operator verbs from a shell with another state home"` pass today (17 and 2 tests, exit 0), which is the baseline that hides this.
   - Smallest change: one line at `installer.ts:1083`, carrying the pin the shell already states, for example `const pinnedRoot = env[PINNED_STATE_ROOT_ENV]?.trim()` and `{ ...jobEnvironmentVariables(config.value, userStateRoot(config.value, env)), ...(pinnedRoot !== undefined && pinnedRoot !== '' && isAbsolute(pinnedRoot) ? { [PINNED_STATE_ROOT_ENV]: pinnedRoot, ...pinsOf(env) } : {}) }`. Measured: with that value added, `userStateRoot(defaultRepoConfig(), jobEnv({ checkoutRoot, botId: DRAIN_ID, env: shell }))` returns the pin and equals the root `preflight` computes, so the refusal at `installer.ts:678` stops firing and pre-install verbs land in the root the job will pin. A test beside `installer.vitest.ts:1058` that calls `jobEnv` with a shell pin and no job file is enough to hold it.
   - Decision records: `005-bots-refinement-research/decision-record.md` and `004-continuous-improvement/decision-record.md` say nothing about the pin, the fallback or the install refusal; Q001-Q010 of the first and the cycle entries of the second are about packet layout, build scope and process. The change contradicts no recorded decision.
   - Adversarial self-check:

     | Finding | Hunter severity | Skeptic challenge | Referee verdict | Final severity |
     | --- | --- | --- | --- | --- |
     | Pin dropped by the no-job fallback | P0 | No data loss: the request files stay, and the refusal writes nothing. Is a pinned shell an input the contract allows? Yes: `ARCHITECTURE.md:324` and `userStateRoot`'s own doc both make the pin the first source, and `preflight` honours it | Confirmed, downgraded to P1 | P1 |

## Observations

These are below the reporting bar: either deliberate, documented, or a doc gap rather than a code fault.

- `retention.seenMarkerDays: null` in `bots/config.json` is refused `retention.seenMarkerDays-invalid` (`repo-config.ts:139-153`, `:236-239`), although `INSTALL-GUIDE.md:505` and `repository-config-and-identity.md:30` call `null` the default. `repo-config.vitest.ts:212` pins the refusal on purpose, so this is a deliberate choice with a documentation edge, not a bug to fix here.
- A relative `SKILLED_BOTS_STATE_ROOT` is silently ignored (`state-root.ts:120-121`): `./state` with `XDG_STATE_HOME=/tmp/c1b/xdg` resolved `/tmp/c1b/xdg/system-skilled-bots`, and without XDG it resolved `HOME/.local/state/system-skilled-bots`. The docs say an absolute value wins, so the behaviour matches them; the silence is the only concern.
- Free text that starts with a dash is refused as an option when it is positional: `bots answer abc "- no, use the other file"` printed `bots: unknown option: - no, use the other file` and exited 2, while option values may start with a dash (`bots.cjs:342-346`). `bots answer abc -- "- no"` parses, but `USAGE` never mentions `--`.
- `bots drain`'s empty pass creates the identity state tree through `queueFolders` → `ensureIdentityState` (`bots.cjs:956`) before it decides there is nothing to do, so a read-shaped pass is not write-free. Nothing is lost or wrong, and the install path makes the same folders.
- `repo-config.ts:137` tests block keys with `key in defaults`, which also matches `Object.prototype` names, so `{"retention": {"toString": 5}}` is accepted rather than refused `unknown-key`. Nobody types that, and the value is only stored as a positive integer.

## Positive highlights

- Every verb under review resolves identity and the state root through one function, `bots.cjs:3990`, and no verb joins a state path by hand. That is what made this one fault findable at a single line.
- The refusal path is disciplined: `state-home-changed`, `identity-changed` and `job-env-diverges` all return before the first write and say "Nothing changed", which the observed refusal confirmed.
- `bots.cjs` keeps its pre-runtime refusals (`isBotChild`, `checkActorOptions`, `checkRemember`, `checkWith`, `checkEnqueue`, `checkChat`) in front of every file read, and the exit codes match the documented taxonomy (`0/1/2/4/5/6` in `run-context.ts:51-60`).
- `state-root.ts` treats a doubtful grant as no grant (`readLiveGrant`, `:446-476`) and refuses an unreadable cursor rather than reading it as none (`readBotCursor`, `:604-635`).

## Commands run

1. `env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT=/tmp/c1b/state node .skilled/bin/bots.cjs enqueue demo --source test --event-id evt-1 --repo /tmp/c1b/checkout` → exit 0, request landed in `/tmp/c1b/system-skilled-bots`
2. Same with `SKILLED_BOTS_IDENTITY=acme/other` → exit 0, request landed under `acme%2Fdemo`
3. `env -u AI_SESSION_CHILD HOME=/tmp/c1b/home node .skilled/bin/bots.cjs drain --repo /tmp/c1b/checkout` → exit 0, nothing claimed
4. `node /tmp/c1b/probe.cjs` (imports `state-root.ts` and `installer.ts`, no writes) → `installRoot /tmp/c1b/state`, `cliRoot /tmp/c1b/system-skilled-bots`, `agree false`
5. `node /tmp/c1b/probe-install.cjs` (calls `installSchedule` with all seams on temp folders) → `state-home-changed`, nothing written
6. `node /tmp/c1b/probe-fix.cjs` → the proposed fallback resolves `/tmp/c1b/state`, `proposedAgreesWithInstall true`
7. `node .skilled/bin/bots.cjs answer abc "- no, use the other file"` → `bots: unknown option`, exit 2
8. `pnpm exec vitest run tests/repo-config.vitest.ts --configLoader runner --no-cache` → exit 0, 17 passed
9. `pnpm exec vitest run tests/installer.vitest.ts -t "operator verbs from a shell with another state home" --configLoader runner --no-cache` → exit 0, 2 passed, 111 skipped
10. `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --explain <the three files>` → exit 2 (advisory), surface `SKILLED` for all three
11. `git status --porcelain` in the checkout → empty

Not checked: no real `bots schedule install` against launchd (it writes to the host), so the install side is proven by reading `preflight` plus the seam-isolated call; no coverage of `bots chat`, `bots channel` and `bots setup` past their argument parsing and state-root use.

Review status: REQUESTED_CHANGES
