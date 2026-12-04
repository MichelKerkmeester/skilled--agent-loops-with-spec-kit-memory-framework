# Review Iteration 3

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, iteration 3 of 3, status `complete`
- Session: `fanout-deepseek-1796339596530-y6lz3k`, generation 1, lineageMode `new`, executionMode `auto`
- Dimension: **traceability** (D3)
- Focus coverage: this iteration reviewed the operator focus in the traceability dimension — the first-run setup steps and their undo records (`firstRunSteps`, `runSteps`, `stateStep`, `configStep`, `drainStep`), the removal plan, the `--check` reports, and whether the tests that name those claims actually prove them. It adds one P2 (the documented guided order does not match the step table), records `checklist_evidence` as not applicable with the reason, and rules out two undo hypotheses only after reading the code that refutes them. Style was not reviewed.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:89-502` — exit codes, record shape, `runSteps`, `checkSteps`, `checkDocument`, `checkExit`, `outcomeExit`, `removalPlan`
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:505-600` — `stateStep`, `configStep`
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:700-796` — `checkerStep`, `drainStep` (install/enable/rollback and the early ownership write)
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:886-1030` — `cargoToolStep`, `screenStep`, the channel step adapter
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1048-1090` — `firstRunSteps`, `setupFirstRun`
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1145-1300` — the removal plan and its file simulation
- `.skilled/bin/bots.cjs:127-133` — the documented guided order
- `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:196-1033` — the step tests, read for what each title claims
- `specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:54-84` — the packet's criteria table and closure statement

## Findings - New

### P0 Findings

None.

### P1 Findings

None new. `R1-P1-001` remains **active** and is carried to the synthesis; it is what forces this iteration's verdict.

### P2 Findings

1. **The help text promises the runtime dependencies first, and the step table runs them seventh** -- `.skilled/bin/bots.cjs:127` -- the `setup` entry in USAGE says the guided run does "the runtime dependencies, the state root, bots/config.json, a first bot from a recipe and the drain job, then the screen and channel offers". `firstRunSteps` runs `state, config, bot, checker, drain, commit-trigger, tool:cargo, screen`, then the channels (`first-run-setup.ts:1048-1059`). The dependency install is therefore the seventh step, and the first host change an operator is asked to approve is the drain launchd job (`first-run-setup.ts:765-767`), not a dependency install.
    - Finding class: `doc-implementation-drift`
    - Scope proof: the help line is in `.skilled/bin/bots.cjs` and the step order is in `first-run-setup.ts`, both in the declared scope.
    - Affected surface hints: `bots setup`, `bots setup --check` (its rows and `next` follow table order), the help text, and any doc that repeats the guided order.
    - Case: an operator reads `bots --help` before running `bots setup`, expects to be asked about runtime dependencies first, and is instead asked to write `bots/config.json`, then a bot, and then to approve a launchd drain job before the cargo install is ever offered; `bots setup --check --json` reports the steps in the implemented order, so the `next` field names `state`, `config` or `bot` rather than a dependency.

## Traceability Checks

- `spec_code` (**core**) -- status `partial`, applicable: true, gateClass `hard`
  - Evidence: `.skilled/bin/bots.cjs:127`, `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1048`.
  - Summary: the setup step table and the help text agree on every step but not on their order, which is finding 1; every other documented setup promise checked (`--check` changes nothing, `--remove` undoes setup's own work, a typed yes per host change) holds against the code.
- `checklist_evidence` (**core**) -- status `notApplicable`, applicable: false
  - Evidence: `specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:54` (the only criteria row is the template placeholder with `[YOUR_VALUE_HERE]` cells), `:84` (the closure statement is still a placeholder).
  - Summary: the packet carries no filled acceptance criterion, so there is no checklist evidence to test the reviewed code against; this is the packet's state, not a code defect, and it is recorded here so the synthesis can report the missing acceptance gate rather than imply one passed.

## Integration Evidence

- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:236-263` — `updateSetupScope`, the lock + read + write that every step entry goes through, which is why `drainStep`'s early ownership write is safe against a concurrent setup.
- `.skilled/bin/bots.cjs:2258-2361` — `runSetupVerb`'s mode selection, the `--check` return path and `outcomeExit`, the caller that maps the step engine's outcome to an exit code.
- `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:653` ("a run killed between install and enable is finished by the rerun, and remove uninstalls the job"), `:632` ("a refused enable takes the install back"), `:732` ("a record that cannot be written takes the install back") — the tests that name the rollback behaviour this iteration audited.

## Edge Cases

- **`bots setup --check` exits 1 when work remains.** `checkExit` returns `SETUP_EXIT.failed` for any unsettled row (`setup-steps.ts:469-471`), and `runSetupVerb` returns that value (`bots.cjs:2329`, `:2335`). The exit is deliberate and documented in `checkExit`, but the USAGE exit table calls 1 "run failure" (`.skilled/bin/bots.cjs:145`), so a script reading the table cannot tell "setup found work to do" from "a run failed". Recorded as an ambiguity rather than a finding because the check's own contract is explicit and no caller in scope misreads it.
- **`bots setup --remove` never removes the state root the `state` step created.** `stateStep.apply` returns `undo: null` and no files (`first-run-setup.ts:535-537`), and `removalPlan` documents the exclusion ("The state root, the records, memory and every secret are never part of the plan", `:1202-1210`). The USAGE sentence "`--remove` undoes what setup did" (`bots.cjs:132-133`) is broader than the behaviour; leaving run state is the safe reading, so this is recorded as an edge case, not a defect.
- **Packet-level: no acceptance criterion exists to test against.** `checklist_evidence` is `notApplicable` for the reason given above; the synthesis carries it forward so the merged report does not read as an acceptance pass.
- **No new P0 or P1** arose, so no Hunter/Skeptic/Referee pass was required this iteration.

## Confirmed-Clean Surfaces

1. **The drain step's rollback is correct on every failure path, including the one that matters.** `drainStep` records `{by: 'setup', undo: {kind: 'job'}}` *before* the enable (`first-run-setup.ts:771-784`), so a run killed between install and enable is owned by the rerun (`ownHeld()`, `:752`), a refused enable uninstalls and clears the undo only when the uninstall succeeded (`:786-792`), and a record that cannot be written uninstalls before failing (`:781-784`). `appliedEntry`'s undo fallback (`setup-steps.ts:303-313`) keeps the recorded undo when a later apply reports none, which is what makes the omitted `undo` on a failed cleanup safe rather than a lost job.
2. **`--check` writes nothing.** Every `check` in `firstRunSteps` is a read: `existsSync` (`:517-532`), `proposeConfig` (`:556-563`), `listBotIds` (`:610-616`), the read-only checker spawn (`:708-711`), `jobs.installed`/`present` (`:758-763`), `readRepoConfig` (`:811-818`), `findOnPath` (`:893-895`), `existsSync(binary)` (`:950-953`), and `checkSteps` only reads the record (`setup-steps.ts:413-437`).
3. **`--remove` never deletes an operator's edit.** The plan compares each file's live digest to the digest setup recorded and prints `kept <path>: it changed since setup wrote it` (`first-run-setup.ts:1161-1163`, `:1220-1228`), and refuses a path outside the checkout (`:1185-1190`).
4. **A step the operator already had is never reversed.** Every step entry that found the work already done records `by: 'found'` with `undo: null` (`setup-steps.ts:288-300`), and the plan skips any entry whose `by` is not `setup` (`:496-499`); the cargo step records a brew undo only when setup ran the install (`first-run-setup.ts:914`), with the "cargo already on the machine records no brew undo" test proving it (`first-run-setup.vitest.ts:962`).
5. **The `state` step's check and apply agree on what they create.** `check` requires the identity base folder and the thirteen request/lease/switch/needs-you/record/install/receipt/secret/conversation folders (`first-run-setup.ts:517-532`), and `apply` calls `ensureIdentityState`, which creates exactly those (`state-root.ts:175-192`).

## Ruled Out

- **A failed apply losing the undo of a job it installed.** Refuted by reading `drainStep` end to end: the ownership entry is written before the enable, and `appliedEntry` keeps the recorded undo when the apply omits one (`setup-steps.ts:310`), so the only case where `undo` becomes null is the case where the job was actually uninstalled.
- **`--check` reporting `by: 'setup'` for a step that is now missing as if setup had just done it.** `checkSteps` copies the record's `by` verbatim (`setup-steps.ts:426-427`), which is the intended meaning ("setup did this and it is now gone") and is what keeps `--remove` able to find it.
- **A removal that runs out of order.** `removalPlan` walks the step table reversed (`first-run-setup.ts:1216`), which is the recorded order because `runSteps` writes entries in table order; a file two steps wrote is simulated as it goes (`:1191-1198`), so one yes covers both.
- **`SETUP_EXIT` colliding with the CLI's documented exit table.** `needsTty: 4` and `waiting: 5` (`setup-steps.ts:90`) line up with the documented `4 refused before dispatch` and `5 awaiting decision` (`.skilled/bin/bots.cjs:145`), so no finding is raised.

## Next Focus

- Dimension: none remaining — synthesis
- Focus area: consolidate the four open findings into the review report and hand the run to the terminal gates and the merger
- Reason: the three configured iterations are spent (`stopPolicy: max-iterations`, `maxIterations: 3`); convergence is telemetry for this run
- Rotation status: correctness, security and traceability reviewed; maintainability was covered only as a residual read (the module headers, the doc comments and the doc/implementation drift in finding 1)
- Blocked/productive carry-forward: productive — testing each doc comment as a claim (setup order, removal exclusions, target scope) produced finding 1 and killed two would-be false findings
- Required evidence: the findings registry plus this iteration's file:line set
- Recovery note: none

Review verdict: CONDITIONAL
