# Review Iteration 001

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`
- Run: `fanout-deepseek-1796356943641-754yyg`, generation 1, lineageMode `new`, lineage `deepseek` of cycle-05 fan-out
- Config: `deep-review-config.json` in this lineage; `maxIterations=2`, `stopPolicy=max-iterations`, `convergenceThreshold=0.1`
- Review target: the vitest suite under `.skilled/skills/system-skilled-bots/runtime/tests` read against `.skilled/skills/system-skilled-bots/runtime/lib` and `.skilled/bin/bots.cjs`; target type `files`, 20 scope files from `review-scope-files.txt`
- Operator review focus: test defects only — surviving mutations, flaky tests, weak assertions, and missing coverage of the cycle 01-04 fixes
- Dimension this iteration: **correctness** (first of the four; the operator focus is covered inside it)

## Files Reviewed

- `.skilled/bin/bots.cjs:308-312` (`usageExit`), `:400-420` (`checkEnqueue`), `:449-484` (`parseChannel`), `:555-660` (`parseArgs`), `:3300-3340` (`main`)
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:47-52`, `:60-75`, `:120-137`, `:196-235`
- `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:44-90`, `:440-520`
- `.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:318-360`
- `.skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts:17-43`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:167-180`, `:290-300`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts:275-300`
- `.skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts:255-292`
- `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:684-710`, `:769-812`
- Artifact `answer.vitest.ts:56-58` is the embedded child program (`ANSWER_CHILD`) spawned by `:474-497` and `:617-637`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **A typo'd verb followed by `--help` has no end-to-end exit-status test** -- `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:133` -- The cycle 01-04 fix "enqueue both ids and help on a bad verb" is pinned only as a `parseArgs` return value. `parseArgs(['badverb','--help'])` is asserted to equal `{ error: 'unknown verb: badverb' }`, and the two sibling cases on the next lines assert `{ help: true }`. Nothing runs the binary with a bad verb plus `--help` and asserts the process status. The only CLI-level usage-exit test in the file is `cli-run.vitest.ts:47-52`, and it uses the valid `run` verb with `--schedule-index`; no test anywhere runs `runCli(world, ['badverb'])` either, so the whole unknown-verb exit path is unpinned at the process boundary.
   Finding class: `missing-test-coverage`
   Scope proof: both anchors are inside the declared scope (`runtime/tests/cli-run.vitest.ts`, `.skilled/bin/bots.cjs`); `review-scope-files.txt` lists both.
   Affected surface hints: `bots.cjs` `main` help/error branch order, `bots.cjs` `usageExit`.
   Case: an operator types `bots enqeueu --help` to look up the usage of the verb they mistyped. The parse layer answers `{ error: 'unknown verb: enqeueu' }`, `main` routes it to `usageExit`, which prints the refusal and the usage and returns `2` — but a later change that answers `--help` from `argv` before parsing would print the usage and return `0`, telling the operator the typo worked, and every test in the suite would still pass.
   ```json
   {"id":"R1-P1-001","type":"missing-test-coverage","claim":"The bad-verb-plus-`--help` fix is pinned at the parser only, so `main`'s decision to treat a parse error as a usage exit is not covered end to end.","evidenceRefs":[".skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:133",".skilled/bin/bots.cjs:571",".skilled/bin/bots.cjs:3325",".skilled/bin/bots.cjs:308"],"counterevidenceSought":"Searched every in-scope test for a spawned bad verb (`rg 'badverb|unknown verb'` over runtime/tests) and for a CLI-level usage-exit assertion; the only hits are the parseArgs unit case at cli-run.vitest.ts:133 and unrelated stubbed exit codes in event-intake.vitest.ts:129 and installer.vitest.ts:119. The schedule-index case at cli-run.vitest.ts:47-52 does pin `usageExit`'s `2`, but on a path where the parser produced no help token.","alternativeExplanation":"The team may treat the parser as the contract and the exit code as covered by the schedule-index case, which would make the natural mutation (moving the verb check inside parseArgs) caught. That mutation is caught; the surviving one sits in `main`, which has no test of its own ordering.","finalSeverity":"P1","confidence":"medium-high","downgradeTrigger":"A CLI-level assertion such as `expect(runCli(world, ['badverb','--help']).status).toBe(2)` exists in a file outside this scope — then this drops to P2, because the gap would be a relocated test rather than a missing one.","downgradeOwner":"iteration 2 recheck"}
   ```

### P2 Findings

1. **The answer race can silently degrade to two sequential answers** -- `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:57` -- The child program writes its own ready file and then busy-waits for the sibling's with `Date.now()` and `Atomics.wait` up to 15 s. When the wait expires the child proceeds anyway, so on a slow machine (two `tsx` compiles under load) both children answer one after the other and the case still passes: it asserts one `ok: true`, one `item-answered-differently`, and no `.lock` files left, all of which hold for sequential answers too. Nothing asserts that the two children overlapped, which is the only state the case exists to exercise.
   Finding class: `flaky-test`
   Scope proof: in scope via `runtime/tests/answer.vitest.ts`; the failure path is `answer.vitest.ts:56-58` inside `ANSWER_CHILD`, used by the cases at `:474-497` and `:617-637`.
   Affected surface hints: `answerItem` lock acquisition in `runtime/lib/answer.ts`; the answer-race cases.
   Case: a loaded CI box spends 16 s compiling the second child; the first child's 15 s ceiling expires, it answers alone, the second child then answers and is refused, and the race case reports green having never run the concurrent path.
2. **A wall-clock elapsed bound turns machine speed into a product assertion** -- `.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:356` -- The keychain-read case measures `Date.now()` around `resolveSecret` against a 10 s implementation deadline and asserts `elapsed < 15_000`. Under load the kill-and-report path can exceed 15 s, and the failure that results is indistinguishable from a code defect, while the behaviour the case actually promises (`reason === 'secret-store-unreadable'` and the "did not answer within 10 s" detail) is already asserted on the two preceding lines. The bound adds no behavioural coverage and is the only clock-dependent assertion in the file.
   Finding class: `flaky-test`
   Scope proof: in scope via `runtime/tests/secrets.vitest.ts`; the case sits in `describe('keychain backend')`.
   Affected surface hints: keychain read timeout in `runtime/lib/secrets.ts`.
   Case: a CI runner is saturated by parallel vitest workers; `resolveSecret` returns the correct refusal at 15.6 s and the case fails on `elapsed`, which reads as a timeout regression in `secrets.ts`.
3. **`not.toBe(0)` where the sibling case pins the documented code** -- `.skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts:27` -- The enqueue identity refusal asserts only that the status is non-zero, while the case below it pins `4` for `inbox`, `pause` and `routines`. A change that moved the enqueue refusal onto the usage exit (`2`) or a generic failure (`1`) would satisfy the first case and still leave the file's own second case meaningful only for the other three verbs; the suite therefore does not pin which non-zero code the identity-unknown remedy on enqueue uses.
   Finding class: `weak-assertion`
   Scope proof: in scope via `runtime/tests/identity-refusal.vitest.ts`; the assertion and its sibling are at `:27` and `:50`.
   Affected surface hints: identity-unknown refusal exit code in `.skilled/bin/bots.cjs`, `bots enqueue`.
   Case: a refactor routes the enqueue identity refusal through `usageExit` and returns `2`; the enqueue case stays green, and any script keying on exit `4` for identity-unknown silently changes behaviour.

## Traceability Checks

| protocolId | status | gateClass | applicable | evidence | summary |
|---|---|---|---|---|---|
| `spec_code` | pass | hard | true | `specs/system-skilled-bots/004-continuous-improvement/cycles.md:23`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:120`, `:127`, `:133`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:167`, `.skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts:33`, `.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:323` | The cycle-04 record names the fixes reviewed here (enqueue both ids and help on a bad verb, channel `--secret` grammar, identity remedy on every context refusal, keychain bound, `--remove` refuses `--as`, roster step `--as` hint, own-tunnel cloudflared step, pending channel step); each has a matching case in the suite. The named gap is the exit-status layer, not a missing fix. |
| `checklist_evidence` | notApplicable | soft | false | `specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md` | The target is a test suite rather than a checklist-bearing packet artifact; the review reads the packet's cycle record instead and no acceptance row is claimed as evidenced by this iteration. |

## Integration Evidence

- `.skilled/bin/bots.cjs:3325` (`main`) → `parseArgs` at `:560` → `usageExit` at `:308` is the surface the P1 finding routes through; `cli-run.vitest.ts:47-52` is the only case that reaches `usageExit` from a spawned CLI.
- `.skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts:126` (`runCli`) is the spawn helper every CLI-level case uses; it appends `--repo` and `--skilled-tree` after the caller's arguments, which is why `--help` placement in `parseArgs` matters for any future case that forwards a help token.

## Edge Cases

- **Scope versus the out-of-scope suite.** `review-scope-files.txt` names 20 files, but the fix coverage question reaches into sibling test files (`cli-channel-setup.vitest.ts:386` carries the pending-channel next-command assertion). Those files were read as traceability evidence only; no finding is raised against them, and the coverage claim for "pending channel step in the setup check" is recorded as satisfied from there.
- **Two competing readings of P1 severity.** The parser test does pin the fix's decision, so an argument exists for P2. The finding keeps P1 because the reviewed artifact is the suite and the operator focus ranks "public behaviour no test would catch" as the primary defect class; the `downgradeTrigger` names the evidence that would move it to P2 rather than leaving the disagreement unresolved.
- **Missing optional evidence.** The Rust crate named as out of scope was not read, and no finding here depends on it.

## Confirmed-Clean Surfaces

- `checkEnqueue` both-id refusal: `.skilled/bin/bots.cjs:415` is pinned exactly by `cli-run.vitest.ts:120-125`, including the positive control on the next line.
- `parseChannel` `--secret` grammar: `.skilled/bin/bots.cjs:454` is pinned by `cli-channel.vitest.ts:167-178` for both `channel link` and `channel setup`, at the process boundary with the exact first stderr line and exit `2`; the lib-level byte bound is separately pinned at `secrets.vitest.ts:323-334` (64 bytes accepted, 65 refused, keychain detail text exact).
- Own-tunnel step: `channel-setup.vitest.ts:684-698` asserts `{ kind: 'waiting', step: 'job:tunnel:whatsapp' }` plus the exact `--hostname` remedy, and `:769-812` asserts a flagless check reads the own tunnel back from the record.
- Roster teaching line: `cli-channel.vitest.ts:290-300` asserts the whole two-line document, not a fragment, so the `bots channel roster add <name> --role owner` remedy is pinned.
- Grant expiry: `answer.vitest.ts:1307` and `:1325` assert the first stderr line byte for byte, including `--scope always needs --expires <hours>, a whole number from 1 to 24`.
- Setup check rows: `cli-setup.vitest.ts:275-300` asserts the full ordered step-id list (including all four `channel:*` rows), the exit code, the `next` command, and that a check writes nothing (`pathsBelow`).

## Ruled Out

- **`CLOCK_OFFSET_MS` drifting as a flake source** (`cli-run.vitest.ts:208`): the offset is computed once at module load and every fixture instant moves with it, so relative states (open, expired, answered) are preserved; the fixtures' nearest boundary is days away from the shifted clock, so no case can cross a state boundary mid-run. Examined and eliminated.
- **`runCli` appending `--repo`/`--skilled-tree` after user arguments breaking parsing**: `parseArgs` reads options positionally and its only positional order rule is the verb first, which `--repo` never disturbs. Examined and eliminated.
- **Weak `toContain` on a branch-agnostic fragment in the identity cases**: `identity-refusal.vitest.ts:33-34` asserts `'identity-unknown'`, `'"identity"'` and `'bots/config.json'`, which only the remedy path prints together. Examined and eliminated.

## Next Focus

- Dimension: `security`, `traceability`, `maintainability` (the three remaining configured dimensions, covered together in iteration 2 of 2)
- Focus area: flaky-test mechanics across the remaining scope files (`tempDir` reuse, `process.env` mutation, order dependence, real timers) and the two remaining named fixes whose coverage was not reached this iteration (`channel setup --remove` refusing `--as` at the process boundary, `roster --as` handling)
- Reason: the iteration cap is 2, so the second pass must close dimension coverage and convert this iteration's P1 `downgradeTrigger` into a decision
- Rotation status: correctness swept once; no dimension marked exhausted
- Blocked/productive carry-forward: productive — the parser-to-`main` boundary is where the surviving mutation lived, so iteration 2 reads exit-code plumbing rather than parser rules
- Required evidence: file:line for each mutation that would survive, and the exact assertion that fails to pin it

Review verdict: CONDITIONAL
