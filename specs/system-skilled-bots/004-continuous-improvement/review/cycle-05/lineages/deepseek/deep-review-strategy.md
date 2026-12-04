---
title: Deep Review Strategy - system-skilled-bots vitest suite
description: Live review strategy for the fan-out lineage deepseek, reviewing the system-skilled-bots vitest suite against runtime/lib and bots.cjs during cycles 01 to 04.
trigger_phrases:
  - "deep review strategy"
  - "test defect review"
importance_tier: normal
contextType: planning
version: 1.12.0.0
---

# Deep Review Strategy - Session Tracking

## 1. OVERVIEW

Lineage `deepseek` of cycle-05 fan-out review. Two-iteration budget under `stopPolicy: max-iterations`, so convergence is telemetry only and every configured dimension is covered across the two passes.

## 2. TOPIC

Review target: the vitest suite under `.skilled/skills/system-skilled-bots/runtime/tests` read against the production modules under `.skilled/skills/system-skilled-bots/runtime/lib` (`answer.ts`, `channel-setup.ts`, `first-run-setup.ts`, `request-drain.ts`, `secrets.ts`, `setup-steps.ts`) and `.skilled/bin/bots.cjs`.
Operator focus: test defects only -- surviving mutations, flaky tests, weak assertions, and missing coverage of the cycle 01-04 fixes. The Rust crate is out of scope.

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- The Rust crate under `.skilled/crates/**` is out of scope.
- Production fixes are not implemented here; findings are reported for a later implementation pass.
- Test style preferences without a behavioural consequence are not reported.

## 5. STOP CONDITIONS

- Hard stop at `maxIterations: 2` with `stopPolicy: max-iterations`.
- No `P0` and no gate-relevant `P1` left open.

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] security
- [x] traceability
- [x] maintainability

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 1
- P2 (Suggestions): 4
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

- Reading the parser and `main` as one path: the surviving mutation sits in the ordering between them, which a parser-only test cannot see (iteration 1).
- Sampling the named cycle 01-04 fixes producer-to-test first: eight of the ten fixes have a case that asserts an exact document, first stderr line, or exit code, which closes them quickly and frees the budget for the four that do not (iteration 1).
- Grepping refusal strings across the suite to find guards with no case: the `--as` family surfaced as the only refusal family with just one tested member (iteration 2).
- Reading the test-support helpers before judging flakiness: `tempDir`/`cleanupTemp`/`botWorld` answer the shared-directory and env questions in one read (iteration 2).

## 9. WHAT FAILED

- Reading whole test files end to end: 20k lines against a 24-call budget, so the pass had to sample `describe` blocks by named fix instead (iteration 1).
- Two drafts taken from a grep hit alone: a `nextFireAt` clock race and an `indexOf` guard were written up before the surrounding case was read, and both failed that read. Grep proves a line exists, not that it is wrong (iteration 2).

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### **`CLOCK_OFFSET_MS` and `runCli` argument appending** were eliminated in iteration 1 and are not re-entered here. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`CLOCK_OFFSET_MS` and `runCli` argument appending** were eliminated in iteration 1 and are not re-entered here.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`CLOCK_OFFSET_MS` drifting as a flake source** (`cli-run.vitest.ts:208`): the offset is computed once at module load and every fixture instant moves with it, so relative states (open, expired, answered) are preserved; the fixtures' nearest boundary is days away from the shifted clock, so no case can cross a state boundary mid-run. Examined and eliminated. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`CLOCK_OFFSET_MS` drifting as a flake source** (`cli-run.vitest.ts:208`): the offset is computed once at module load and every fixture instant moves with it, so relative states (open, expired, answered) are preserved; the fixtures' nearest boundary is days away from the shifted clock, so no case can cross a state boundary mid-run. Examined and eliminated.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`nextFireAt` racing the real clock (`cli-run.vitest.ts:506`)** was drafted as a flaky-test finding and withdrawn: the case installs `15 */6 * * *`, so the computed next fire is up to six hours ahead of the assertion's `Date.now()`, and only a run landing in the same instant as the quarter-hour boundary could fail. Examined and eliminated. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`nextFireAt` racing the real clock (`cli-run.vitest.ts:506`)** was drafted as a flaky-test finding and withdrawn: the case installs `15 */6 * * *`, so the computed next fire is up to six hours ahead of the assertion's `Date.now()`, and only a run landing in the same instant as the quarter-hour boundary could fail. Examined and eliminated.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`runCli` appending `--repo`/`--skilled-tree` after user arguments breaking parsing**: `parseArgs` reads options positionally and its only positional order rule is the verb first, which `--repo` never disturbs. Examined and eliminated. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`runCli` appending `--repo`/`--skilled-tree` after user arguments breaking parsing**: `parseArgs` reads options positionally and its only positional order rule is the verb first, which `--repo` never disturbs. Examined and eliminated.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`tempDir` reuse across parallel test files**: `mkdtempSync` gives every call a fresh directory under the OS temp root and `cleanupTemp` splices only its own list. Examined and eliminated. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`tempDir` reuse across parallel test files**: `mkdtempSync` gives every call a fresh directory under the OS temp root and `cleanupTemp` splices only its own list. Examined and eliminated.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`toBeGreaterThanOrEqual(0)` as a weak guard on a line lookup (`cli-setup.vitest.ts:622`)** was drafted as a weak-assertion finding and withdrawn: `indexOf` returns `-1` for a miss, so the guard is a real not-found check rather than an always-true assertion. Examined and eliminated. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`toBeGreaterThanOrEqual(0)` as a weak guard on a line lookup (`cli-setup.vitest.ts:622`)** was drafted as a weak-assertion finding and withdrawn: `indexOf` returns `-1` for a miss, so the guard is a real not-found check rather than an always-true assertion. Examined and eliminated.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The `item-busy` wait assertion (`answer.vitest.ts:540`, `elapsed >= 1_900`)** is a real-time lower bound, but on a deliberate two-second wait whose refusal detail already names the holder; a fast machine cannot make the wait disappear, and removing the wait is exactly what the assertion is for. Examined and eliminated. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **The `item-busy` wait assertion (`answer.vitest.ts:540`, `elapsed >= 1_900`)** is a real-time lower bound, but on a deliberate two-second wait whose refusal detail already names the holder; a fast machine cannot make the wait disappear, and removing the wait is exactly what the assertion is for. Examined and eliminated.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The generic `channel setup --remove takes no --<option>` guard (`bots.cjs:524`) being untested for `--as`**: it is pinned by `cli-run.vitest.ts:127-131`, and the template covers every option in the same branch. Examined and eliminated. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **The generic `channel setup --remove takes no --<option>` guard (`bots.cjs:524`) being untested for `--as`**: it is pinned by `cli-run.vitest.ts:127-131`, and the template covers every option in the same branch. Examined and eliminated.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Weak `toContain` on a branch-agnostic fragment in the identity cases**: `identity-refusal.vitest.ts:33-34` asserts `'identity-unknown'`, `'"identity"'` and `'bots/config.json'`, which only the remedy path prints together. Examined and eliminated. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **Weak `toContain` on a branch-agnostic fragment in the identity cases**: `identity-refusal.vitest.ts:33-34` asserts `'identity-unknown'`, `'"identity"'` and `'bots/config.json'`, which only the remedy path prints together. Examined and eliminated.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

<!-- /ANCHOR:exhausted-approaches -->
## 10A. SATURATED / SWEPT DIMENSIONS AND EXPANSION FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

## 11. RULED OUT DIRECTIONS

- `CLOCK_OFFSET_MS` drift (`cli-run.vitest.ts:208`): the offset moves every fixture instant together, so relative item states are preserved and no case can cross a boundary mid-run (iteration 1).
- `runCli` appending `--repo`/`--skilled-tree` after the caller's arguments (`runtime/tests/runner-support.ts:126`): `parseArgs` reads options positionally and only fixes the verb as the first positional, so the appended options cannot disturb a verb (iteration 1).
- `toContain` on branch-agnostic fragments in the identity cases (`identity-refusal.vitest.ts:33-34`): the three fragments asserted are printed together only by the remedy path (iteration 1).
- `nextFireAt` racing the real clock (`cli-run.vitest.ts:506`): the case installs `15 */6 * * *`, so the computed next fire is hours ahead of the assertion's `Date.now()` (iteration 2).
- `toBeGreaterThanOrEqual(0)` as an always-true guard (`cli-setup.vitest.ts:622`, `first-run-setup.vitest.ts:516`): `indexOf` answers `-1` on a miss, so the guard really does reject a not-found (iteration 2).
- The `item-busy` real-time lower bound (`answer.vitest.ts:540`): a deliberate two-second wait, and removing the wait is exactly what the assertion exists to catch (iteration 2).

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: none remaining — all four configured dimensions are reviewed
- Focus area: the open P1 needs a CLI-level case (`runCli(world, ['badverb', '--help'])` asserting the usage exit) and the new P2 needs one case (`channel roster --as` and `channel unlink --as`)
- Reason: the iteration cap is reached, so this pass becomes the synthesis input rather than a new review pass
- Rotation status: correctness swept in iteration 1, security/traceability/maintainability swept in iteration 2; no dimension exhausted
- Blocked/productive carry-forward: productive — the parser-to-`main` seam and the untested `parseChannel` branches are where surviving mutations live
- Required evidence: none further at this cap; the deferred scope files are named in the search ledger rather than reported clean

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

- Working-tree drift during the run: a concurrent process (a sibling cycle-05 lineage plus its fix worker) edited `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:639`, `runtime/tests/channel-setup.vitest.ts:769`, `runtime/tests/channel-transports.vitest.ts:625` and `runtime/tests/secrets.vitest.ts:456` between 04:03 and 04:05 UTC. Every cited line number in this run sits before those insertion points, so the citations still resolve; the clean claims for the `channel-setup.ts` handshake branch were read before that edit and are reported as read-at-the-time rather than as current.


### Bounded Context Snapshot

- Target pointers: `.skilled/bin/bots.cjs` (3567 lines), `runtime/lib/answer.ts` (580), `channel-setup.ts` (1325), `first-run-setup.ts` (1362), `request-drain.ts` (468), `secrets.ts` (991), `setup-steps.ts` (517); the twenty in-scope vitest files under `runtime/tests/`.
- Behaviour claims: the cycle 01-04 fixes named in the operator focus (enqueue `--event-id` with `--key`, `bots <typo> --help` exit code, channel `--secret` name check, `setup --check` pending channel rows, grant expiry next step, `roster --as` hint, own-tunnel step list, `channel setup --remove` refusing `--as`, identity-unknown remedy, keychain byte bound).
- Reuse and conventions: vitest with `vi.mock`/`vi.useFakeTimers` where the suite already uses them; temp directories under `os.tmpdir()` created per test.
- Review risks and gaps: 20k lines of target against a 24-tool-call budget per iteration, so the pass samples producer/consumer pairs rather than reading every file end to end.

## 14. CROSS-REFERENCE STATUS

<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | pass | 2 | The cycle-04 fix list traces to cases in the suite; the two `parseChannel` `--as` refusals are the exception and are reported as R2-P2-001 |
| `checklist_evidence` | core | notApplicable | 1 | Target is a test suite, not a checklist-bearing packet artifact |
| `skill_agent` | overlay | notApplicable | 2 | Target is a vitest suite; no agent definition is under review |
| `agent_cross_runtime` | overlay | notApplicable | 2 | No runtime mirror is under review |
| `feature_catalog_code` | overlay | notApplicable | 2 | No feature catalog entry is under review |
| `playbook_capability` | overlay | notApplicable | 2 | No playbook capability is under review |
<!-- MACHINE-OWNED: END -->

## 15. FILES UNDER REVIEW

<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| `.skilled/bin/bots.cjs` | D1, D2 | 2 | 1 P1, 1 P2 | partial |
| `runtime/tests/cli-run.vitest.ts` | D1, D2, D4 | 2 | 1 P1 | partial |
| `runtime/tests/answer.vitest.ts` | D1, D4 | 2 | 1 P2 | partial |
| `runtime/tests/secrets.vitest.ts` | D1, D2 | 2 | 1 P2 | partial |
| `runtime/tests/identity-refusal.vitest.ts` | D1, D2 | 2 | 1 P2 | partial |
| `runtime/tests/cli-channel.vitest.ts` | D1, D3 | 2 | 0 | partial |
| `runtime/tests/cli-setup.vitest.ts` | D1, D2, D4 | 2 | 0 | partial |
| `runtime/tests/setup-steps.vitest.ts` | D1, D3 | 1 | 0 | partial |
| `runtime/tests/channel-setup.vitest.ts` | D1, D4 | 2 | 0 | partial |
| `runtime/tests/first-run-setup.vitest.ts` | D2, D4 | 2 | 0 | partial |
| `runtime/tests/queued-run.vitest.ts` | none | - | 0 | deferred |
| `runtime/tests/request-queue.vitest.ts` | none | - | 0 | deferred |
| `runtime/tests/workflow.vitest.ts` | none | - | 0 | deferred |
<!-- MACHINE-OWNED: END -->

## 16. REVIEW BOUNDARIES

<!-- MACHINE-OWNED: START -->
- Max iterations: 2
- Convergence threshold: 0.1
- Stop policy: max-iterations
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-deepseek-1796356943641-754yyg, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T04:02:50Z
<!-- MACHINE-OWNED: END -->
