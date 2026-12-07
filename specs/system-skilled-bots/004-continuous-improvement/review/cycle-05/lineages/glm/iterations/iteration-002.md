# Deep Review Iteration 002 — lineage glm

## Dispatcher
Fan-out lineage `glm` (session `fanout-glm-1796356943641-754yyg`), iteration 2 of 2 (final: stopPolicy max-iterations), execution mode AUTONOMOUS (in-process executor; no nested dispatch used). Mode review, dimension: D2 Security. Review scope unchanged: the 20 paths in `review-scope-files.txt`; the Rust crate (`.skilled/crates/**`) is out of scope.

Operator review focus (bound to every iteration) and how this iteration addressed it: **test defects only** — this iteration swept the security-relevant surfaces of the same scope (secret-leak prevention, file permissions, name grammar, approver/confirm gates, env pinning) for untested public behaviour, and resolved the flaky-timer search rows deferred from iteration 1 by reading the three cited timer tests in full: the answer race tests (answer.vitest.ts:463-505, 604-648) are robust (assertions are winner-independent), the busy-lock lower bound (answer.vitest.ts:536-540) is load-safe (load only lengthens elapsed), and the keychain kill-read upper bound (secrets.vitest.ts:359) is load-sensitive — raised as finding 5. Weak-assertion sweep over workflow/queued-run suites returned no hits. The ten named recent fixes carry forward as verified in iteration 1 (9 covered, roster `--as` uncovered — still active).

Sources read this iteration: dispatch bindings, `deep-review-state.jsonl` (run-open + iteration-1 rows), `deep-review-findings-registry.json` (reducer-refreshed), `deep-review-strategy.md`, `acceptance-criteria.md` (checklist_evidence). No `steer.md` existed at iteration start (checked).

## Files Reviewed
- `.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:85-120, 280-362` (perms heal test, kill-read timing, argv/stdin leak checks)
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:48-56` (name grammar constants), `:152-156` (nameInvalid never reaches a backend), `:227-232` (keychainAccount build), `:355-357`, `:436-447` (0600 file backend), `:583`
- `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:455-545` (two-answers-one-lands, stale lock, busy-lock wait), `:596-648` (roster approver races), `:650-665` (proposal review)
- `.skilled/skills/system-skilled-bots/runtime/tests/queued-run.vitest.ts:1-100` (secret-value quarantine)
- `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:272-286, 1486, 1525` (typed-yes install gate)
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts:352-560` (per-test PATH/HOME isolation), `.skilled/skills/system-skilled-bots/runtime/tests/activity.vitest.ts:39-45` (TZ save/restore), `.skilled/skills/system-skilled-bots/runtime/tests/actor.vitest.ts:56-123` (pinned operator env), `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:81-83` (fire marker/pinned values excluded from child)
- `.skilled/bin/bots.cjs:338-344, 917, 1398, 1622, 2116-2120, 3443` (executor-side `options.as` reads, closing the F1 alternative explanation)
- `specs/system-skilled-bots/004-continuous-improvement/acceptance-criteria.md:52-59` (traceability context only)

## Findings - New

### P0 Findings
None.

### P1 Findings
None.

### P2 Findings
5. **Load-sensitive upper-bound timing assertion around the 10 s keychain kill** — .skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts:359 — the kill-read test asserts `elapsed < 15_000` (secrets.vitest.ts:359) around a real `KEYCHAIN_TIMEOUT_MS = 10_000` kill (secrets.ts:65) with a 20 000 ms vitest budget (secrets.vitest.ts:361). The headroom between the kill firing and the assertion is 5 s of wall clock for spawn + kill + parse + return; on a loaded runner those phases alone can approach or exceed 5 s, failing a test whose behaviour under test (kill a hung keychain read after 10 s) is still correct. The flake direction is load (upper bound), unlike the busy-lock lower bound at answer.vitest.ts:540, which load cannot break.
   Finding class: test-isolation
   Scope proof: `rg "elapsed" runtime/tests` across the in-scope suites shows exactly two timing assertions: this upper bound (secrets.vitest.ts:359) and the load-safe lower bound (answer.vitest.ts:540); the race tests assert outcomes, not times.
   Affected surface hints: ["secrets kill-read timeout test", "CI runner load", "vitest timeout budget"]
   Case: run the suite on a runner where spawn + kill of the sleeping keychain child costs more than 5 s of wall clock between the 10 s timeout firing and the assertion reading; `expect(elapsed).toBeLessThan(15_000)` fails although `resolveSecret` killed the hung read exactly as designed.

## Traceability Checks
- `checklist_evidence` (core): ran — read `acceptance-criteria.md` and mapped its criteria to this review's evidence. AC-003 (acceptance-criteria.md:56) requires each behaviour-fix commit's new test to fail on the parent commit; the roster `--as` fix (F1-P1-001, still active) has no covering test at all, so AC-003's discipline is unproven for that fix while the other nine named fixes carry covering tests (iteration 1 evidence). Result: `partial`, evidence: acceptance-criteria.md:54-59, .skilled/bin/bots.cjs:473. The AC rows themselves are consistently `Unmet`/in-progress, so no stale-evidence drift is claimed.
- `spec_code` (core, security pass): ran — the security-relevant public behaviours of the in-scope lib files and bots.cjs are locked by tests: secret-value quarantine without dispatch (queued-run.vitest.ts:54-63, asserting the refusal names the env var and the records never contain the value), folder/file permission heal to 0700/0600 (secrets.vitest.ts:284-289), keychain argv/stdin never carrying the value (secrets.vitest.ts:315-320), name grammar refused before any backend (secrets.ts:153-156 + cli-channel.vitest.ts:169-177), roster approver gate (`answer-not-approver`, cli-channel.vitest.ts:163-165, answer.vitest.ts:596-601), typed-yes install gate (channel-setup.vitest.ts:272-286, 1486, 1525), env pinning hygiene (cli-run.vitest.ts:81-83, actor.vitest.ts:105-123). Result: `pass`.
- Overlay protocols (`skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, `playbook_capability`): not applicable to a files-target test review — recorded `notApplicable` in the delta via absence of positive claims; no overlay surface was in the declared scope.

## Integration Evidence
No integration surfaces beyond the declared review target were reviewed this iteration. The packet doc `acceptance-criteria.md` was read as traceability context only (permitted by the strategy's traceability clause), not as a review target.

## Edge Cases
- F1-P1-001's alternative explanation (a second `--as` validation after parse) is now closed: the executor-side `options.as` reads (bots.cjs:338-344, 917, 1398, 1622, 2116-2120, 3443) belong to the link/send/answer paths, and none re-validate or reject `--as` on the roster path, so the parse guard at bots.cjs:473 is the only refusal. F1 stays P1 active.
- The busy-lock test's `expect(elapsed).toBeGreaterThanOrEqual(1_900)` (answer.vitest.ts:540) was examined as a flake candidate and ruled out: a lower bound is load-safe because load only lengthens the measured interval.
- Deferral from iteration 1 (flaky_timer search row) is resolved this iteration: one P2 finding (5); the other two timer sites ruled out with evidence.

## Confirmed-Clean Surfaces
- Answer race tests (answer.vitest.ts:463-505, 604-648): rendezvous via ready-files with a bounded 15 s nudge; assertions (`exactly one ok:true`, loser `item-answered-differently`, winner-independent stored-answer pairs, no leftover locks) hold whichever child wins, so the real-timer wait cannot flip the outcome.
- Env isolation: per-test `PATH`/`HOME` temp dirs (cli-setup.vitest.ts:352, 456, 560), TZ save/restore (activity.vitest.ts:39-45), no un-restored `process.env` mutation found in the in-scope suites.
- Secret-leak prevention: quarantine of a prompt containing a planted secret value, with the value asserted absent from every record (queued-run.vitest.ts:54-63); keychain argv/stdin asserted value-free (secrets.vitest.ts:315-320).
- Permissions and name grammar: 0700/0600 heal test (secrets.vitest.ts:284-289); `SECRET_NAME_PATTERN` refused before any backend spawn (secrets.ts:50, 153-156).

## Ruled Out
- Confirm-gate bypass: install only after a typed yes is tested on the false path (channel-setup.vitest.ts:272-286) and on partial confirm sequences (1486, 1525).
- Executor-side `--as` re-validation on roster: none exists, closing F1's counterevidence (see Edge Cases).
- `workflow.vitest.ts` / `queued-run.vitest.ts` weak assertions: grep returned zero toBeDefined/toBeTruthy-class hits.

## Next Focus
- dimension: none remaining — the iteration cap (2) is reached; D3 Traceability and D4 Maintainability stay uncovered and are named for the operator or a rerun.
- focus area: n/a (terminal stop).
- reason: stopPolicy max-iterations with maxIterations 2; terminal gates and synthesis follow.
- rotation status: D1 complete (CONDITIONAL), D2 complete (CONDITIONAL via carried P1), D3/D4 not covered.
- blocked/productive carry-forward: PRODUCTIVE — exact-string guard grep + targeted region read; the uncovered roster `--as` guard and the three guard-family P2s are the concrete remediation seeds.
- required evidence: n/a (terminal stop).
- recovery note: a rerun of `/deep:review` over the same target with D3/D4 dimensions would close the coverage gap the cap leaves.

## SCOPE VIOLATIONS
None — every write this iteration resolved inside `specs/system-skilled-bots/004-continuous-improvement/review/cycle-05/lineages/glm/`.

## Verdict
Active findings across the run: 1 active P1 (F1-P1-001, carried), 4 active P2 (F2, F3, F4, F5), 0 active P0. No active P0; an active P1 remains → CONDITIONAL.

Review verdict: CONDITIONAL
