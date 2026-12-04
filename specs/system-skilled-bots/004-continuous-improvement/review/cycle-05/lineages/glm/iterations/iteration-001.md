# Deep Review Iteration 001 — lineage glm

## Dispatcher
Fan-out lineage `glm` (session `fanout-glm-1796356943641-754yyg`), iteration 1 of 2, execution mode AUTONOMOUS (in-process executor; no nested dispatch used). Mode review, dimension: D1 Correctness. Review target: system-skilled-bots vitest suite under `.skilled/skills/system-skilled-bots/runtime/tests` against `runtime/lib` and `.skilled/bin/bots.cjs`, weighted on the cycle 01–04 files. Review scope: the 20 paths in `review-scope-files.txt`; the Rust crate (`.skilled/crates/**`) is out of scope.

Operator review focus (bound to every iteration) and how this iteration addressed it: **test defects only** — (a) public behaviour no test would catch if it broke, (b) flaky tests, (c) weak assertions, (d) missing coverage of the ten named recent fixes. This iteration ran four scope-restricted greps over the 13 in-scope test suites plus targeted reads of the cited regions: it mapped each of the ten named fixes to its covering test (9 of 10 verified covered with file:line evidence; 1 verified uncovered — roster `--as`), swept weak-assertion and real-timer patterns, and checked guard-family coverage in `bots.cjs` parseArgs.

Sources read this iteration: dispatch bindings, `deep-review-config.json`, `deep-review-state.jsonl` (1 run-open row), `deep-review-findings-registry.json`, `deep-review-strategy.md`, `review-scope-files.txt`. No `steer.md` existed at iteration start (checked).

## Files Reviewed
- `.skilled/bin/bots.cjs:105-129` (usage lines), `:340-351` (--as value guards), `:449-521` (channel verb parse guards incl. roster/drain/listen/setup), `:2203-2204`, `:3328-3332` (help/error ordering)
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:38-83` (usage exit mapping), `:120-136` (event-id/key + typo --help + setup --remove --as)
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:88-188` (link records, --as tty, --secret name check)
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts:126-300` (setup --check --json document, pending channel rows)
- `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:655-720, 1040-1069` (own/named tunnel step lists)
- `.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:315-362` (keychain byte bound, kill-read timing)
- `.skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts:1-43` (identity-unknown remedy)
- `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:40-90` (race child busy-wait), `:1300-1358` (grant expiry)
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:425-470` (jobStep, tunnelKind)
- doctrine: `review-core.md` (severity + reach calibration) loaded before severity calls

## Findings - New

### P0 Findings
None.

### P1 Findings
1. **Untested CLI guard: `channel roster takes no --as`** — .skilled/bin/bots.cjs:473 — parseArgs refuses `--as` on every `channel roster` verb (`if (options.as !== undefined) return { error: 'channel roster takes no --as' }`), but no test in the in-scope suites exercises this refusal. The focus item "roster --as hint" is therefore not locked by the suite: a mutation deleting `.skilled/bin/bots.cjs:473` survives every test, and `bots channel roster add ada --role owner --as bob` flips from exit 2 with `bots: channel roster takes no --as` to silent acceptance (the roster handler at bots.cjs:468-479 never reads `options.as`, so the flag is ignored and the command succeeds).
   Finding class: instance-only
   Scope proof: `rg -n "takes no --as" runtime/tests/*.vitest.ts` returns only cli-run.vitest.ts:129 (`channel setup --remove`) and cli-run.vitest.ts:1424 (`remember --list`); zero hits for roster. The sibling drain/listen guards are also uncovered — carried as P2 finding 2.
   Affected surface hints: ["bots channel roster", "parseArgs guard family", "CLI usage contract"]
   Case: run `bots channel roster add ada --role owner --as bob`; the guard must refuse with exit 2 and the exact first stderr line `bots: channel roster takes no --as`; no test sends that argv, so deleting the guard line changes observable behaviour with a green suite.

   Claim adjudication (compact skeptic/referee, gate-relevant P1):
   ```json
   {"type":"claim_adjudication","type_of_finding":"P1","claim":"The roster --as refusal guard at .skilled/bin/bots.cjs:473 has no covering test in the declared review scope, so its deletion survives the suite.","evidenceRefs":[".skilled/bin/bots.cjs:473",".skilled/bin/bots.cjs:468-479",".skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:129",".skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:1424"],"counterevidenceSought":"Searched all in-scope suites for 'takes no --as', 'roster' plus '--as', and for any conformance source-slice assertion naming the roster guard; also checked whether the roster handler re-validates options.as after parse.","alternativeExplanation":"A second --as validation could exist later in runChannelVerb or the roster handler, which would make the parse guard redundant and the gap harmless; the read of bots.cjs:468-479 and 2203-2204 found no such re-check, but the full roster handler body was not read line by line.","finalSeverity":"P1","confidence":0.85,"downgradeTrigger":"A direct read of the full roster handler showing a later options.as validation, or an out-of-scope test file asserting the refusal, downgrades this to P2 or rules it out."}
   ```

### P2 Findings
2. **Sibling takes-no guards on `channel drain` and `channel listen` are uncovered** — .skilled/bin/bots.cjs:503-504, 512-513 — the same guard family refuses `--role`, `--secret` and `--as` on `channel drain` and `channel listen`; no in-scope test asserts any of these six refusals (`rg "drain takes no|listen takes no" runtime/tests` returns zero hits). Deleting any one arm survives the suite and the option is silently ignored by the handler.
   Finding class: class-of-bug
   Scope proof: same grep as finding 1 across all runtime/tests suites; the guard family shares the pattern `[...].find((name) => options[name] !== undefined)` at bots.cjs:503 and 512.
   Affected surface hints: ["bots channel drain", "bots channel listen", "parseArgs guard family"]
   Case: run `bots channel drain --as bob` (or `--secret x` / `--role owner`, or the listen equivalents); the guard must refuse with `bots: channel drain takes no --as`; no test sends these argv forms, so removing an arm of the guard is uncaught.

3. **`channel setup --remove` guard covered only on its --as arm** — .skilled/bin/bots.cjs:520-521 — cli-run.vitest.ts:127-129 locks only the `--as` arm of the removal guard `['secret','tunnel','hostname','as'].find(...)`; the `--secret`, `--tunnel` and `--hostname` arms have no covering test (`rg "setup --remove takes no" runtime/tests` → only the --as case). A mutation dropping `secret` from that list survives the suite and `bots channel setup telegram --remove --secret x` stops refusing.
   Finding class: instance-only
   Scope proof: cli-run.vitest.ts:127-129 is the only test of this guard; the named recent fix in the focus list is the --as arm, which is covered; the other three arms are not.
   Affected surface hints: ["bots channel setup --remove", "parseArgs guard family"]
   Case: run `bots channel setup telegram --remove --secret x`; expected refusal `bots: channel setup --remove takes no --secret`; uncovered, so deleting the `secret` arm is uncaught.

4. **`bots <typo> --help` exit contract verified only at parse level** — .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:133-136 — the named fix "bots <typo> --help exiting non-zero" is locked only by `parseArgs(['badverb','--help'])` returning `{error}`; no in-scope test runs the CLI process with a typo verb plus `--help` and asserts a non-zero status (process-level usage exits are asserted only for other argv, e.g. cli-run.vitest.ts:51 for `--schedule-index`). The composition parse-error → usageExit at bots.cjs:3328-3332 (help checked before error) is untested end to end. Coverage note, not an active defect: parseArgs never sets both `help` and `error`, so the help-before-error ordering is currently harmless.
   Finding class: instance-only
   Scope proof: `rg "unknown verb|runCli\(world, \['[a-z-]*bad" runtime/tests/cli-run.vitest.ts cli-channel.vitest.ts cli-setup.vitest.ts` → only the parse-level test at cli-run.vitest.ts:133-136.
   Affected surface hints: ["bots <unknown-verb> --help", "usageExit mapping", "process exit codes"]
   Case: run `bots badverb --help` as a process; the suite never asserts its exit status, so a regression that routes typo+--help to the help path with exit 0 would survive every in-scope test.

## Traceability Checks
- `spec_code` (core): ran — mapped the operator's ten named recent fixes to covering tests, and mapped the guard-family surface of `bots.cjs` parseArgs to its tests. Result: 9 of 10 named fixes verified covered with file:line evidence; roster `--as` verified uncovered (finding 1); typo --help covered at parse level only (finding 4). Evidence: cli-run.vitest.ts:120-136; cli-channel.vitest.ts:169-177; cli-setup.vitest.ts:286-297; answer.vitest.ts:1300-1328; channel-setup.vitest.ts:1050-1069; cli-run.vitest.ts:127-129; identity-refusal.vitest.ts:21-41; secrets.vitest.ts:323-335; bots.cjs:473.
- `checklist_evidence` (core): deferred to iteration 2 within budget; acceptance-criteria.md will be read and mapped then.

## Integration Evidence
No integration surfaces beyond the declared review target were reviewed this iteration; the CLI surface named in findings is `.skilled/bin/bots.cjs`, which is in scope (reviewScopeFiles[0]).

## Edge Cases
- Real-timer waits observed but not proven flaky: the answer race child busy-waits up to 15 s of real time on a file rendezvous (answer.vitest.ts:57-58) and the keychain kill-read test asserts `elapsed < 15_000` around a 10 s kill with a 20 s vitest budget (secrets.vitest.ts:346-362). These are bounded and deterministic on failure paths; no repeated-run evidence of flake, so recorded as deferred search rows, not findings.
- `cli-run.vitest.ts:208` derives `CLOCK_OFFSET_MS` from the real clock at module load, rounding to whole seconds; the 1-second quantisation keeps fixture timestamps stable, so recorded as observed, no defect claimed.
- checklist_evidence protocol deferred to iteration 2 (budget), recorded above.
- Partial-success limit: 20 in-scope files (~48k lines) against a 2-iteration cap; coverage this iteration is grep-swept plus targeted reads of the cited regions, not a full read of every file. Files not opened this iteration remain `partial`.

## Confirmed-Clean Surfaces
- enqueue `--event-id` with `--key` rejection: covered, cli-run.vitest.ts:120-122 (exact error object).
- `channel --secret` name check: covered, cli-channel.vitest.ts:169-177 (exit 2 + exact first stderr line for both link and setup).
- `setup --check` pending channel rows: covered, cli-setup.vitest.ts:286-297 (channel:telegram/slack/signal/whatsapp rows with exact key sets).
- grant expiry next step: covered, answer.vitest.ts:1300-1328 (exact `grant-expiry-required` / `grant-expiry-over-cap` first lines incl. the `pass --expires 1 to 24` next-step text, re-send path included).
- own-tunnel step list: covered, channel-setup.vitest.ts:1050-1069 (`tool:cloudflared` absent from an own-tunnel walk, present for named; plan lines hold no tunnel commands for own at 1041/1047) and 684-697 (own without hostname stops at `job:tunnel:whatsapp` with the exact --hostname message).
- `channel setup --remove` refusing `--as`: covered, cli-run.vitest.ts:127-129.
- identity-unknown remedy: covered, identity-refusal.vitest.ts:21-41 (exit 4 + exact remedy `set "identity": "owner/name" in bots/config.json` on three verbs + enqueue refusal shape).
- keychain byte bound: covered, secrets.vitest.ts:323-335 (over-bound refusal with exact detail, no spawn (`k.log()` empty), and the boundary below the bound accepted).
- Weak-assertion sweep: the `toBeDefined` hits (cli-channel.vitest.ts:100, first-run-setup.vitest.ts:1537/1715/1777-1779, channel-setup.vitest.ts:1068) are presence checks immediately backed by stronger adjacent assertions (e.g. cli-channel.vitest.ts:101 sorts the record's exact key set); no assertion found that passes whatever the code does.

## Ruled Out
- Flaky-env class: secrets.vitest.ts uses `mkdtempSync(join(tmpdir(), prefix))` per-test worlds (secrets.vitest.ts:69); cli tests use per-world state roots; no shared fixed temp dir found in the in-scope suites this iteration.
- `--help` alone (bare) and per-verb `--help`: parse-level covered (cli-run.vitest.ts:135-136, cli-ui.vitest.ts:192); the gap is only the typo+help composition (finding 4).
- The answer race test's 15 s busy-wait (answer.vitest.ts:57-58): bounded real-timer rendezvous; a timeout degrades into the same concurrent-answer race the test exists to exercise; no unbounded sleep or shared-state leak claimed.

## Next Focus
- dimension: security
- focus area: trust-boundary and secret-handling test defects in the same scope (secrets store/refusal paths, channel link/setup auth surfaces, env handling in cli tests), plus the carry-forward flaky-timer evidence and the checklist_evidence core protocol.
- reason: iteration 2 of 2 under stopPolicy max-iterations; D2 Security is next in the dimension queue and the deferred search rows need a disposition before the terminal stop.
- rotation status: rotating D1 Correctness (complete, CONDITIONAL) → D2 Security.
- blocked/productive carry-forward: PRODUCTIVE — "grep the exact guard/error string across the in-scope suites, then read the cited region" (produced finding 1); reuse for security guards. BLOCKED — none.
- required evidence: file:line for every finding; repeated-run or arithmetic evidence before claiming any timer flake.
- recovery note: n/a (no recovery mode active).

## SCOPE VIOLATIONS
None — every write this iteration resolved inside `specs/system-skilled-bots/004-continuous-improvement/review/cycle-05/lineages/glm/`.

## Verdict
Active findings this iteration: 1 active P1 (finding 1), 3 active P2, 0 active P0. No active P0; an active P1 remains → CONDITIONAL.

Review verdict: CONDITIONAL
