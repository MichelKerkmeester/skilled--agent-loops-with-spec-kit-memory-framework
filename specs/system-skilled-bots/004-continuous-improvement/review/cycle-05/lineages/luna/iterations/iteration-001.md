# Review Iteration 001

## Dispatcher

- Run: `fanout-luna-1796356943641-754yyg`; executor: `cli-codex model=gpt-6-luna`.
- Target: pre-bound JavaScript runtime and CLI files in `review-scope-files.txt`; Rust remains out of scope.
- Review dimension: correctness. The operator focus was addressed by comparing the named recent behavior fixes with their scoped test assertions and checking the tests for weak assertions and wall-clock dependence.

## Files Reviewed

The 20 pre-bound paths were searched in their supplied order. Focused source/test reads covered the listed CLI parser cases, setup checks and steps, standing-grant cases, identity refusals, and keychain byte-boundary tests.

- `.skilled/bin/bots.cjs`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/queued-run.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts`

## Findings - New

## Findings by Severity

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **Answer race tests use wall-clock time for their barrier and elapsed check** -- `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:57-58,536-540` -- the race child proceeds when its `Date.now()` deadline passes without asserting that the peer-ready file appeared, and the stale-lock test measures a 1.9-second lower bound with `Date.now()`. A wall-clock step can open the race before both children contend or make a correctly waiting lock look too fast. Use a monotonic clock and fail the barrier if the peer did not become ready.
Finding class: test-isolation
Scope proof: the scoped `answer.vitest.ts` contains the bounded ready-file loop at lines 57-58 and the wall-clock elapsed assertion at lines 536-540; no out-of-scope result is used for this finding.
Affected surface hints: ["answer concurrency barrier", "stale-lock timing test"]
Case: the host clock moves forward while a child waits for its peer, or changes during the lock wait, so the test releases early or fails despite correct lock behavior.

2. **Identity refusal test leaves one remediation unprotected** -- `.skilled/bin/bots.cjs:804-805; .skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts:23-25` -- the CLI offers both setting `identity` and adding an origin remote. The test checks the reason and the config-file remedy, but never asserts the origin-remote remedy, so deleting that option would leave the suite green.
Finding class: matrix/evidence
Scope proof: exact scoped reads show the renderer's two remedies at `bots.cjs:804-805` while the refusal assertions at `identity-refusal.vitest.ts:23-25` cover only the identity/config text.
Affected surface hints: ["bots CLI identity refusal", "identity-refusal.vitest.ts"]
Case: a repository has neither a configured identity nor an origin remote, and a later change removes the remote setup guidance from the refusal.

3. **Standing-grant test does not check the next request after expiry** -- `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:1331-1347` -- the test checks that a two-hour grant has the requested duration and does not ask immediately. It never evaluates the next decision at or after `expiresAt`, so a regression that keeps an expired grant active would pass this test.
Finding class: matrix/evidence
Scope proof: the scoped test asserts the duration and current `asks === false` at lines 1345-1347; no assertion covers the boundary at `grant.expiresAt`.
Affected surface hints: ["standing-grant expiry", "answer.vitest.ts"]
Case: the next request of the granted kind arrives at or after the stored grant expiry and should require a fresh approval.

## Traceability Checks

- `spec_code`: notApplicable; this pass is bound to JavaScript test adequacy and has no spec file in its target list.
- `checklist_evidence`: notApplicable; no acceptance-checklist artifact is in the pre-bound target list.

## Integration Evidence

- `.skilled/commands/deep/assets/deep-review.yaml`: checked the configured graph-convergence event and max-iteration decision path.
- `.skilled/skills/system-deep-loop/deep-review/SKILL.md` and `assets/prompt-pack-iteration.md.tmpl`: checked iteration, delta, state, and v2 search-ledger requirements.
- `.skilled/skills/sk-code/sk-code-review/references/review-core.md` and `assets/test-quality-checklist.md`: used P0/P1/P2 and test-reliability criteria.

## Edge Cases

- Initialization recorded the run-open event before the top-level `stopPolicy` was corrected from its fallback to `max-iterations`. The current config is confirmed corrected; the gateway receipt for run-open retains the earlier config digest. This provenance mismatch is retained here rather than hidden.
- The pre-iteration graph check returned graph `STOP_BLOCKED` because dimension coverage was still zero, while `convergence.cjs` returned loop decision `CONTINUE` with `reasonDetail=stopPolicyMaxIterations`. The graph-convergence event was recorded; this check does not stop the configured two-iteration loop.
- Two exploratory searches used the test-directory path rather than only the 20 pre-bound files. Their out-of-bound results were discarded. All findings and confirmations in this iteration are based on the exact scope list and its direct reads; subsequent searches remain restricted to that list.

## Confirmed-Clean Surfaces

- `cli-run.vitest.ts:120-164` asserts the `--event-id`/`--key` refusal and the non-zero `badverb --help` result.
- `cli-channel.vitest.ts:170-177` asserts invalid channel `--secret` names are rejected before setup.
- `first-run-setup.vitest.ts:1263-1282` asserts a pending channel row names its first unfinished step.
- `channel-setup.vitest.ts:448-461,1050-1058` asserts the `--as <name>` roster remedy and omission of the `cloudflared` tool step for an own tunnel.
- `cli-run.vitest.ts:127-130` asserts `channel setup --remove` rejects `--as`.
- `secrets.vitest.ts:323-335` tests both sides of the keychain byte limit and verifies the rejected value spawns no keychain command.

## Ruled Out

- The listed parser, channel setup, first-run pending-step, own-tunnel, removal-flag, and keychain byte-bound cases have specific assertions in the scoped tests cited above.
- The configured grant-duration path is covered for the requested interval; only the post-expiry next-decision boundary remains uncovered (finding 3).
- No P0 or P1 test defect was confirmed in this correctness pass.

## Next Focus

- Dimension: security
- Focus area: secrets, permission boundaries, identity refusals, and security-relevant test isolation in the same 20 files
- Reason: correctness coverage is complete for this pass; review security behavior and its negative tests next
- Rotation status: correctness completed; security is next; traceability and maintainability remain
- Blocked/productive carry-forward: direct source-to-test comparison was productive; the initial out-of-bound search results are discarded
- Required evidence: scoped source lines paired with the exact failing or missing test assertion

Review verdict: PASS
