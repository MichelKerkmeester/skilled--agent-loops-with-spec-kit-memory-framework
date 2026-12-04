# Review Iteration 002

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`
- Run: `fanout-deepseek-1796356943641-754yyg`, generation 1, lineageMode `new`, lineage `deepseek`
- Config: `maxIterations=2`, `stopPolicy=max-iterations`, so this iteration is the last pass and convergence is telemetry only
- Dimensions this iteration: **security**, **traceability**, **maintainability** (closing the four configured dimensions with correctness swept in iteration 1)
- Operator review focus: test defects only — surviving mutations, flaky tests, weak assertions, missing coverage of the cycle 01-04 fixes. This iteration addresses the focus through its flake-mechanics half (temp dirs, env mutation, order dependence, real timers) and the named fixes whose process-boundary coverage iteration 1 had not reached.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:520-545` (the `item-busy` wait assertion)
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:452-510` (`routines` clock case and its install record)
- `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:620-630`, `:730-740`, `:780-795`, `:1280-1292`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:181-220`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts:290-330`, `:618-630` (`FS-11` doctor presentation guards)
- `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:509-522` (the next-command ordering case)
- `.skilled/skills/system-skilled-bots/runtime/tests/support.ts:18-37` (`tempDir`, `cleanupTemp`, `isolatedEnv`), `runtime/tests/runner-support.ts:47-72` (`botWorld`), `:126-134` (`runCli`)
- `.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:310-320`, `:680-695`, `:745-790`, `:870-880`, `:1190-1210`
- `.skilled/bin/bots.cjs:238-270` (`VERB_SPECS`, `KNOWN_OPTIONS`), `:449-530` (`parseChannel`), `:631-650`

## Findings - New

### P0 Findings

None.

### P1 Findings

None new. **R1-P1-001 stands.** Its `downgradeTrigger` was tested this iteration: no in-scope test spawns the CLI with an unknown verb, with or without `--help` (`rg 'badverb|unknown verb'` over `runtime/tests` returns only the `parseArgs` unit case at `cli-run.vitest.ts:133` and two unrelated stubbed exit codes in `event-intake.vitest.ts:129` and `installer.vitest.ts:119`). The trigger condition is unmet, so the finding keeps P1.

### P2 Findings

1. **The `--as` refusals on `channel roster` and `channel unlink` have no test at any layer** -- `.skilled/bin/bots.cjs:473` -- `parseChannel` refuses `--as` for `channel roster` at `:473` and for `channel unlink` at `:465`, and nothing asserts either. The only `--as` refusal pinned anywhere in the suite is the templated `channel setup --remove takes no --<option>` guard at `cli-run.vitest.ts:127-131` (`bots.cjs:524`), plus `remember --list takes no --as` at `cli-run.vitest.ts:1424`. Deleting `:473` therefore leaves the entire suite green while `bots channel roster add bob --role owner --as alice` starts accepting the flag and silently ignoring it, so the roster write looks attributed to alice and is not.
   Finding class: `missing-test-coverage`
   Scope proof: both anchors are inside the declared scope (`bots.cjs`, `runtime/tests/cli-run.vitest.ts`); `review-scope-files.txt` lists both.
   Affected surface hints: `bots.cjs` `parseChannel` roster and unlink branches; `channel roster add|remove`, `channel unlink`.
   Case: an operator runs `bots channel roster add bob --role owner --as alice` to record who added bob. With the guard deleted the write succeeds with no attribution and the CLI says nothing, because `rosterAdd` takes the identity from the repo config rather than from `--as`.

## Traceability Checks

| protocolId | status | gateClass | applicable | evidence | summary |
|---|---|---|---|---|---|
| `spec_code` | pass | hard | true | `specs/system-skilled-bots/004-continuous-improvement/cycles.md:23`, `.skilled/bin/bots.cjs:465`, `.skilled/bin/bots.cjs:473`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:127` | The cycle-04 fix list is traceable to cases in the suite (enqueue both ids, help on a bad verb, channel `--secret` grammar, identity remedy, own-tunnel step, `--remove` refuses `--as`, roster teaching line, pending channel row, grant expiry, keychain bound). The two `--as` refusals in `parseChannel` are the exception: present in code, named by no test. |
| `checklist_evidence` | notApplicable | soft | false | `specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md` | The target is a test suite; no acceptance row is claimed as evidenced by this iteration. |

## Integration Evidence

- `runtime/tests/cli-run.vitest.ts:126` `expect(parseArgs([...]))` and `bots.cjs:524` are the same guard shape as `bots.cjs:465` and `:473`; the two untested ones differ only in which subverb they name, which is why the missing cases read as an omission rather than a deliberate exemption.
- `runtime/tests/runner-support.ts:126` (`runCli`) is the only process-level entry the CLI cases use; it appends `--repo` and `--skilled-tree`, so any new case for a typo'd verb must place the help token before those appends, which is what makes the omission in R1-P1-001 easy to repeat.

## Edge Cases

- **Dimension coverage under a two-iteration cap.** Correctness took iteration 1 and the remaining three dimensions share iteration 2. Security was reviewed narrowly (the secrecy assertions in `secrets.vitest.ts` and the write-nothing assertions in `cli-setup.vitest.ts`); maintainability was reviewed at the level of test-isolation mechanics (`tempDir`, `cleanupTemp`, `botWorld`) rather than file-by-file structure. Both are recorded as reviewed, with that limit stated rather than implied.
- **A P2 that is the same class as the open P1.** The `--as` guard finding shares R1-P1-001's shape (a guard with no process-level case) but keeps P2 because its regression silently ignores a flag rather than flipping a documented exit status, and because it is not one of the fixes the operator focus names.
- **Files under scope that were not read.** `queued-run.vitest.ts`, `request-queue.vitest.ts`, `workflow.vitest.ts` and most of `first-run-setup.vitest.ts` were not read in either iteration; their coverage is recorded as deferred in the search ledger and is not reported as clean.
- **Two candidate findings withdrawn after reread.** See Ruled Out, items 2 and 3; both were drafted from a grep hit and failed a direct read of the surrounding case, so neither reached the finding ledger.

## Confirmed-Clean Surfaces

- **Secrecy on the secret paths.** `secrets.vitest.ts:316` asserts the plaintext value never reaches a keychain program's argv, `:685-691` that it never appears in the folder text, captured output or the record JSON, `:749-787` the same for the file backend, and `:1195-1206` that neither `secret set` nor `secret list` prints it. Deleting the redaction of any one of those surfaces fails a specific case.
- **No state written by a refused or read-only path.** `identity-refusal.vitest.ts:31` asserts `filesUnder(world.stateHome)` is empty after the identity refusal, and `cli-setup.vitest.ts:298` asserts `pathsBelow(world.state)` is unchanged after `setup --check --json`.
- **Test isolation mechanics.** `support.ts:18-27` creates each temp directory with `mkdtempSync` and removes only the directories it made; `runner-support.ts:47-63` gives every `botWorld` its own checkout, home, state home and `TMPDIR`. No in-scope file assigns `process.env` or holds module-level mutable state (`rg 'process\.env\.[A-Za-z_]+ =|^let '` over the twelve scope files returns nothing), so order dependence and cross-test leakage have no mechanism in this suite.
- **Clock use in the fake-clock cases.** `channel-setup.vitest.ts:625` compares `world.clock.now` against the link-code TTL, which is the suite's own clock rather than the wall clock, so the TTL assertion cannot flake.
- **Not-found guards that use `indexOf`.** `cli-setup.vitest.ts:622` and `first-run-setup.vitest.ts:516-518` guard a lookup with `toBeGreaterThanOrEqual(0)` and then compare relative order; `indexOf` answers `-1` when the text is absent, so the guard does reject a miss and the following ordering assertion does the rest. Correct as written.

## Ruled Out

1. **The `item-busy` wait assertion (`answer.vitest.ts:540`, `elapsed >= 1_900`)** is a real-time lower bound, but on a deliberate two-second wait whose refusal detail already names the holder; a fast machine cannot make the wait disappear, and removing the wait is exactly what the assertion is for. Examined and eliminated.
2. **`nextFireAt` racing the real clock (`cli-run.vitest.ts:506`)** was drafted as a flaky-test finding and withdrawn: the case installs `15 */6 * * *`, so the computed next fire is up to six hours ahead of the assertion's `Date.now()`, and only a run landing in the same instant as the quarter-hour boundary could fail. Examined and eliminated.
3. **`toBeGreaterThanOrEqual(0)` as a weak guard on a line lookup (`cli-setup.vitest.ts:622`)** was drafted as a weak-assertion finding and withdrawn: `indexOf` returns `-1` for a miss, so the guard is a real not-found check rather than an always-true assertion. Examined and eliminated.
4. **The generic `channel setup --remove takes no --<option>` guard (`bots.cjs:524`) being untested for `--as`**: it is pinned by `cli-run.vitest.ts:127-131`, and the template covers every option in the same branch. Examined and eliminated.
5. **`tempDir` reuse across parallel test files**: `mkdtempSync` gives every call a fresh directory under the OS temp root and `cleanupTemp` splices only its own list. Examined and eliminated.
6. **`CLOCK_OFFSET_MS` and `runCli` argument appending** were eliminated in iteration 1 and are not re-entered here.

## Next Focus

- Dimension: none remaining — all four configured dimensions are reviewed
- Focus area: the open P1 needs a CLI-level case (`runCli(world, ['badverb', '--help'])` asserting the usage exit) and the new P2 needs one case (`channel roster --as` and `channel unlink --as`)
- Reason: the iteration cap is reached, so this pass becomes the synthesis input rather than a new review pass
- Rotation status: correctness swept in iteration 1, security/traceability/maintainability swept in iteration 2; no dimension exhausted
- Blocked/productive carry-forward: productive — the parser-to-`main` seam and the untested `parseChannel` branches are where surviving mutations live
- Required evidence: none further at this cap; the deferred scope files are named in the search ledger rather than reported clean

Review verdict: CONDITIONAL
