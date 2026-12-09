# Review Iteration 002 — Traceability

BINDING: target=.skilled/commands/doctor/scripts/overlay-engine.cjs
BINDING: maxIterations=10
BINDING: convergence=0.10
BINDING: mode=review
BINDING: dimensions=correctness,security,traceability,maintainability
BINDING: specFolder=specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation

## Dimension

`traceability` — spec alignment, checklist evidence, and reference-versus-code integrity.

The dispatch header rendered `Dimension: security`, while `deep-review-strategy.md` §12 named `traceability` and gave a reason (the open P1's reach depends on the packet's checklist). Both were read; the state files are the persistent authority for focus, so `traceability` was taken and the mismatch is recorded under Edge Cases. `security` remains untouched and is the first unchecked dimension for iteration 3.

## Dispatcher

- Route: `mode=review`, `target_agent=deep-review`, `execution=single_review_iteration`.
- Iteration derived from the state log: exactly one `type:"iteration"` record present, so this is iteration 2. The dispatch prompt's number (2) agrees.
- Run id `2026-12-08T17:29:46.897Z`; lineage `new`, generation 1, `continuedFromRun` null.
- Writable paths resolved under the review packet root before any write.
- Prior state consumed: 4 active findings (2 P1, 2 P2), `checklist_evidence` the only unfinished core protocol, and one open search-debt row (`SL-006`, `destructive_prune`).

## Files Reviewed

Read-only, inside the declared scope plus the packet and reference surfaces traceability explicitly authorises.

- `.skilled/commands/doctor/scripts/overlay-engine.cjs` — `pruneEmptyDirs` and its gate plumbing (485-528), `applyOnePlan`'s prune call site (3455-3482), `restoreDroppedKeys` and its position in `applyJsonOperations` (2310-2436), `listedRecords` and `stateAfterWrites` (5750-5793), the three `recordedKeys` wiring sites (4128, 4970, 7377), `captureUnderLock`'s tail (6097-6195).
- `.skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs` — existence and title inventory (92,899 bytes; `repin-runs` fixtures at 150, 220, 1293, 1748, 1827).
- Cross-reference, context evidence only: `.skilled/skills/system-skilled-doctor/references/overlays.md` (56, 63, 75, 424, 490), `.skilled/commands/doctor/overlay.md` (38, 68, 104), `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md` (T001-T014, Completion Criteria), `implementation-summary.md` (109), `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh` (160-175).

## Findings - New

### P0 Findings

None. No blocker was confirmed this iteration.

### P1 Findings

1. **The checklist's T011 evidence does not reproduce: the cited comment-hygiene check aborts on its own parse error and cannot exit 0 for any file** -- .skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:169 -- `tasks.md` T011 records `[x]` with "Verify: `quality-gate.cjs` and `check-comment-hygiene.sh` exit 0" and the evidence "exit 0 for each file on both checks", for both `overlay-engine.cjs` and its test file. `bash -n` on that script exits 2 at line 169 with `syntax error near unexpected token ')'`: the wrapper's embedded Python body is being parsed as shell, so the checker never reaches its first input. Running it on the review target printed the same error at the same line and exited 2. The script's last change is `f494536b42c` (2026-10-28), six weeks before this packet's task evidence was recorded, so the failure predates the claim rather than following it.
   Case: an operator or release gate reads `tasks.md` T011 as proof that comment hygiene was enforced on the engine; re-running the named check cannot produce the recorded `exit 0` on any file, so the row is an unbacked `[x]` in the only closure gate a Level-1 packet has.
   Finding class: evidence-integrity
   Scope proof: the finding is against the checklist row, not the script. `tasks.md` T011 is the only row naming these two checks; the script is cited as context evidence, and no code finding is raised against it because it sits outside the declared review target. The failure mode is invocation-independent: a shell parse error is raised before the script reads `argv`.
   Affected surface hints: ["tasks.md:T011", "check-comment-hygiene.sh", "quality-gate.cjs"]
   Claim adjudication:
   ```json
   {"type":"contradiction","claim":"T011's recorded evidence that check-comment-hygiene.sh exited 0 on both code files cannot be reproduced; the script fails to parse at its own line 169 and aborts before reading any input","evidenceRefs":[".skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh:169","specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md","specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/implementation-summary.md:109"],"counterevidenceSought":"looked for a second copy of the checker that T011 may have invoked instead, checked whether the syntax error is invocation-dependent, and checked whether the script was edited after the packet recorded its evidence","counterevidenceSoughtResult":"three files carry the name: .skilled/skills/system-spec-kit/runtime/cli/rules/check-comment-hygiene.sh, and two under sk-code-quality/scripts/; the invoked copy aborts at parse time regardless of arguments because the error is in the file's own heredoc structure; git log shows its last change on 2026-10-28, predating the packet","alternativeExplanation":"the check genuinely passed when T011 ran, and a later unrelated commit broke the script","alternativeExplanationAdjudication":"the script's last commit predates the packet by six weeks, so no later change can explain the break; the remaining possibility is that T011 recorded an expected result rather than an observed one","finalSeverity":"P1","confidence":0.85,"downgradeTrigger":"a recorded T011 run log showing exit 0 from a working copy of the checker, or a commit touching the script between 2026-10-28 and the packet's task evidence that this read missed"}
   ```
   Note on the sibling check: `quality-gate.cjs` rejected a bare path argument with `USAGE: unknown argument` and exit 3, so its own usage was not established here. That is a limitation of this read, not evidence against T011's `quality-gate.cjs` half, and no finding rests on it.

### P2 Findings

1. **The packet's disclosure claim for the recheck run is short by two items: the row reports eight needs-review findings and the summary names six** -- specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/implementation-summary.md:109 -- `tasks.md` T013 records "`recheck.cjs` printed `still_open=0 new=0`" with the evidence `resolved=1 still_open=0 new=0 needs_review=8`, and adds "Each needs-review finding has its evidence in `implementation-summary.md`". The summary line carrying that result names six closures — `A-1` and `X-1` by the link tests, `A-2` by the sibling test, `C-1` by the coverage check, `B-1` and `D-1` by the wording search — and a scan of the whole document finds no other `A-`/`B-`/`C-`/`D-`/`X-` identifier. Two of the eight needs-review findings therefore have no named disposition in the document that T013 points at.
   Case: a release reader checks the packet's Completion Criteria ("the recheck reports nothing still open"), sees `needs_review=8`, follows T013's pointer to `implementation-summary.md`, and finds six of the eight accounted for with no note that two remain.
   Finding class: documentation-gap
   Scope proof: one row of `tasks.md` against one line of `implementation-summary.md`; the count is arithmetic over identifiers present in the file, so the bound is the document itself rather than an inference about the recheck tool.
   Affected surface hints: ["tasks.md:T013", "implementation-summary.md"]
   Claim adjudication: not required at P2. `recheck.cjs` was not found at `.skilled/commands/doctor/scripts/recheck.cjs`, so the eight were not enumerated and the two unnamed ones cannot be identified — only the count shortfall is proven.

## Carried Forward (not new)

Both open P1 findings from iteration 1 were re-read against this iteration's evidence and remain active. Neither was reclassified.

- **R1-P1-001** (`capture` writes state without the recorded `setKeyOnItem` keys, engine 6179) — **sharpened, severity unchanged.** The documented contract resolves the ambiguity that iteration 1 left open: `overlays.md` describes `keys` as part of the version-2 record and states the consequence of losing it — "An older engine ignores the `keys` record and drops it on its next write, so a `setKeyOnItem` dropped after that is not taken back" [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:75]. It also states the general invariant directly: "A script must not write `sync-state.json`: one that writes it as version 1 drops the records of the items and values the `json-entry` overlays wrote, and those then stay in the live files after they leave an entry set" [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:490]. `captureUnderLock` is the engine's own second writer and does exactly what the reference forbids a script to do. Additionally, `captureUnderLock` has a live `state` object in hand from `loadState` and passes `pin`, `files`, `links`, `items`, `sets` — the dropped values are readable at the write, not unknowable [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:6179]. The same omission drops `regeneratePending`, and `overlays.md` states the invariant it breaks: after a failed step "the state says so, and the next `apply` runs the steps again even when every destination is already in sync. Until then `status` prints a `REGEN` line and fails" [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:75]. A capture therefore clears a failing `REGEN` gate without any step having run. Recorded as a refinement row in the delta, not as a new finding.
- **R1-P1-002** (capture token guard matches ancestor path segments, engine 4373) — unchanged by this iteration's reads. No new evidence was gathered for or against it; it was not re-examined and its confidence stands at 0.7.

## Traceability Checks

| Protocol | Status | Applicable | Evidence |
| --- | --- | --- | --- |
| `checklist_evidence` | **partial** | true | First execution in the run. Reproduced: T006's `rg` for the retired stage wording exits 1 with no match; T008's version read prints `5:version: 1.3.1.1`; `$T` exists at 92,899 bytes with `repin-runs` fixtures present, consistent with T004/T005/T010. Did not reproduce: T011 (new P1 above). Partially reproduced: T013 (new P2 above). Not re-run and therefore not credited: T001, T002, T003, T004, T005, T007, T009, T010, T012, T014 — the suite rows need a repo-wide test run, which is outside this iteration's evidence lane. `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md` |
| `playbook_capability` | **partial** | true | The reference states the state-write invariant that the capture path breaks, and the command reference documents `--capture` as moving one live edit into its overlay source without ever mentioning that it rewrites `sync-state.json` [SOURCE: .skilled/commands/doctor/overlay.md:68], so an operator cannot learn from the command doc that capture is the one `apply` form with a state write that is not the post-write record. [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:75] |
| `spec_code` | not run this iteration | — | Carried from iteration 1 at `pass`; no new spec claim was checked here, and the protocol is deliberately left out rather than recorded as pending. |
| `skill_agent`, `agent_cross_runtime`, `feature_catalog_code` | not run | — | No evidence gathered inside the budget; left out rather than recorded as pending or deferred. |

## Integration Evidence

Exact surfaces, not categories:

- `.skilled/commands/doctor/scripts/overlay-engine.cjs`, `module.exports` (9454) — the reachable entry points unchanged by this iteration; the capture finding is reached through `commandCapture` (6197) and `apply --capture`.
- `.skilled/commands/doctor/overlay.md` — the command reference for `--capture` (38, 68, 104); read to test whether the command doc carries the state write it triggers. It does not.
- `.skilled/skills/system-skilled-doctor/references/overlays.md` — the overlay reference for the version-2 state record (56, 63), the state-write and `REGEN` invariant (75), and the script-write prohibition (490).
- `specs/system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation/tasks.md` — the Level-1 closure gate, whose rows T011 and T013 are the two findings of this iteration.
- `.skilled/skills/sk-code/sk-code-quality/scripts/check-comment-hygiene.sh` — cited as context evidence for the T011 finding; read-only and not a review target.
- No runtime mirror of the engine was read or modified.

## Edge Cases

- **Focus mismatch between the dispatch header and the state files.** The prompt rendered `Dimension: security`; `deep-review-strategy.md` §12 rendered `traceability` and explained why it pre-empts config rotation order. The agent contract makes the strategy the persistent authority, so `traceability` was taken. Consequence: `security` is still unreviewed and is the first unchecked dimension for iteration 3. If a later reader expected rotation order to be authoritative, the dimension coverage table now shows `traceability` where `security` was predicted.
- **`SL-006` `destructive_prune` is now settled and should be marked ruled out, not deferred.** Iteration 1 recorded that `pruneEmptyDirs` "removes any folder that readdir reports empty, with no `isUnshippedFolder` gate". The read shows the gate does exist and is threaded: the signature takes `isUnshippedFolder` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:485], the cache branch consults it together with `holdsOnlyPythonCaches` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:500], and the only call site passes `unshippedFolderTest(plan.entry, overlayRoot)` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:3477]. The unguarded `rmdirSync` at 517 runs only for a folder that is already empty *after* the plan's deletes and writes, and the engine creates no folder it does not put a file or link into, so an intentionally empty shipped folder cannot reach it. The deferred case is closed rather than promoted.
- **T011's `quality-gate.cjs` half is unresolved, not disproven.** The check rejected a bare path argument with exit 3, which may be a usage error on this iteration's part. No finding rests on that half; the P1 rests only on the hygiene checker, whose failure is input-independent.
- **T013's two unnamed needs-review findings cannot be enumerated.** `recheck.cjs` is not at the path the row implies, so the shortfall is provable as a count and not as a list. The finding states the shortfall only.
- **`restoreDroppedKeys` ordering was inspected and not faulted.** It runs after `restoreDroppedSets`, which is passed `recordedItems` as a fifth argument, and it skips any record whose item a same-set `insertItems`/`appendItems` still lists [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:2337], matching the reference's statement that such a key "leaves with that item's own rewrite". No finding raised.

## Confirmed-Clean Surfaces

Checked this iteration and found consistent; no finding raised.

- **The three `recordedKeys` wiring sites** (4128, 4970, 7377) all pass `(state.keys || {})[entry.destination] || []` into `planOverlay`, so every planning path that can retract a key reads the same record shape. The capture path is the outlier for writing, not for reading.
- **`stateAfterWrites` and `listedRecords`** (5756-5793) return `{items, sets, keys}` together and place each under its destination, so an apply never writes two of the three record maps without the third.
- **`pruneEmptyDirs`' cache branch** (500-511) refuses to remove a folder that holds anything but Python caches, reports a failed delete through `blocked` and continues rather than aborting the run, and the call site converts each blocked entry into a notice — matching the reference's treatment of cache folders as non-content.
- **`restoreDroppedKeys`' guards** (2331-2360) return early when the array, the item or the key is already gone, so a record for a path the entry set has since rewritten cannot throw.

## Ruled Out

- **`destructive_prune` / `SL-006`: `pruneEmptyDirs` deleting an intentionally empty shipped folder.** Ruled out by reading the signature, the cache branch and the only call site: the gate is present and threaded, the unguarded removal only fires on a folder left empty by the plan's own deletes, and no code path creates a folder without content to put in it. This closes iteration 1's open search debt rather than deferring it again.
- **The reference's `keys` contract disagreeing with the engine's record shape.** Ruled out: the reference's description of the record — array path, identity key, matched identity, key, value written, and whether the engine added it — matches what `restoreDroppedKeys` and `isKeyRecordFor` consume, so the drift is in who writes the record, not in what it holds.

## Next Focus

- Dimension: security
- Focus area: the trust boundaries of the capture path — `isCaptureRestricted` and `protectedPathsFor` as one guard family, and whether a captured live file can carry a credential into the overlay source through a route the read-side guard would refuse.
- Reason: `security` is the only dimension still unreviewed, R1-P1-002 already sits on the wrong side of that guard family at 4373, and this iteration added the command reference as a surface that scopes capture's documented promises.
- Rotation status: correctness (iteration 1) and traceability (this iteration) reviewed; security and maintainability remain.
- Blocked carry-forward: none.
- Productive carry-forward: reading a guard family together with its documented promise (this iteration) and reading a writer against its sibling writers (iteration 1) both settled findings cheaply; continue at the capture/protected-path guard family.
- Required evidence: `isProtectedReadPath` (4340) and `isCaptureRestricted` (4368) read together against `overlays.md`'s protected-path description; a `--capture` route that reaches a `.env` or key file through a directory entry rather than a protected listing; `protectedPathsFor` (4330) and `assertSafeToPlan`.
- Recovery note: not applicable; this iteration converged normally.

## SCOPE VIOLATIONS

None. No path outside the allowed write list was created, modified, renamed or deleted. The two findings that concern files outside the declared review target — `check-comment-hygiene.sh` and `implementation-summary.md` — are findings against the packet's checklist rows, with those files cited as context evidence only, which the traceability protocol authorises.

## Verdict

- Binary gates: evidence pass (both new findings carry `file:line`), scope pass (findings stay on the checklist rows; no code finding was raised against a file outside the target), coverage pass for the one dimension attempted plus one new core protocol.
- No active P0. Three active P1 (two carried, one new) and three active P2 (two carried, one new).
- Reproducible tension worth naming: the new P1 does not touch the engine, so the engine's own state is unchanged by it — but it removes the packet's evidence that a HARD-BLOCK-governed hygiene check ran on the engine.
- `hasAdvisories` is not set to a passing state: P1 findings remain open.

Review verdict: CONDITIONAL
