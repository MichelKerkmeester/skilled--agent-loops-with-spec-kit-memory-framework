# Iteration 3: Bounding an invented shape, and who verifies completion

## Focus

Answer Q5 (BOUNDING) and Q6 (VERIFICATION OWNERSHIP). Q5 asks how the fixes in the bounded re-review-loop packet apply to a loop whose shape is invented per run. Q6 asks how the mode makes orchestrator-side verification the default rather than optional. The strategy's next unchecked question selected this focus; iteration 2's recommended focus named both.

## Actions Taken

1. Read the bounded re-review parent spec's problem statement and nine-phase map.
2. Read the child specs and implementation summaries for stable finding identity, the bounded re-review mode, scope rules, lineage reaping, the dispatch preamble and archive retention.
3. Read `rereview.cjs` defaults and outcome vocabulary, and the `--rereview` contract in `review.md`.
4. Read the bots `005-011` loop rules and evidence bar, the `005` orchestrator-verification requirement, and the combined synthesis's corrected finding.
5. Read the deep-research post-dispatch validation contract to see what "complete" mechanically means.
6. Checked the operator's guard-fix hypothesis against this checkout; it is not recorded here, so it stays an observation.

## Findings

1. **The round cap is now blocked at authoring time, and the cap unit is a round or generation, never an iteration.** The goal-lint child makes an uncapped "review again until clean" fail with a `loop_cap` row, and the bounded re-review mode ships a default cap of three generations that only an explicit `--rereview-cap` raises. This is the first bounding fix an invented shape must inherit: a shape without `round_cap` must be refused before it starts. [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs:44-49] [SOURCE: .skilled/commands/deep/review.md:113-114] [SOURCE: .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:70-74]

2. **Stable finding identity is what makes a round-over-round progress test honest.** The bounded packet records the measured failure: round 14 reported 11 active P1 rows, but four were one AC-003 finding under four lineage ids and four wordings; a stall rule comparing raw counts would read that as no progress. The fix keys identity on the finding content and reports distinct active findings beside raw rows, so a repeated row counts once. [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/003-stable-finding-identity/spec.md:56-60] [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/003-stable-finding-identity/implementation-summary.md:49-52]

3. **A bounded generation has four moving parts: a snapshot, a delta scope, a replay obligation and typed outcomes.** Each `--rereview` generation reviews only files changed since the prior snapshot plus the files of its open P0/P1 findings, must replay those findings before it may stop, and ends in one of five outcomes (`clean`, `fixAndRerun`, `stalled`, `capReached`, `notRun`). A stall stops the chain with `rereviewStalled`, and a generation past the cap is refused with exit 3. That is a complete bound for a repeat-until-clean shape. [SOURCE: .skilled/commands/deep/review.md:113-115] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs:247-297,319-360]

4. **Scope rules bound the work as much as the cap does: round records leave scope, and describing docs enter in round 1.** In the audited run 46 of 102 raw active P0/P1 rows were filed against the packet's own docs, many about earlier rounds' write-ups, and describing docs stayed out of scope until round 20, which then found pre-redesign drift. The fix tells every iteration that a record of an earlier round is history and sweeps describing docs into the first scope with a recorded reason. A per-run shape must therefore declare both `scope` and `exclude`, with its own round records excluded by default. [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/005-review-scope-rules/spec.md:58-62] [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/005-review-scope-rules/implementation-summary.md:49]

5. **A finished-but-hung worker is a bounding failure, and reaping it must preserve its findings.** The audited round 22 lineage wrote its report and logged its stop, then did not exit; it was killed by hand 30 minutes later, and the kill turned its findings untrusted. The fix reaps a lineage once everything it wrote in the attempt checks out and stops changing for two minutes, and counts its findings. A dynamic loop that uses CLI workers needs the same reap rule or it pays a slot and loses evidence on every hang. [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/006-finished-lineage-reap/spec.md:57-61] [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/006-finished-lineage-reap/implementation-summary.md:47-50]

6. **Unbounded snapshot retention is a real bounded-loop cost: 26 generations held 8.8 GB, almost all of it byte copies with no evidence value.** The retention fix keeps reports, registries and state and expires bulky baselines. An invented shape that snapshots each round needs the same split between evidence and bulk, or the loop's own history becomes the packet's largest artifact. [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/009-review-archive-retention/spec.md:57-60]

7. **A worker that exits 0 having written nothing is the clearest proof that "complete" is not a completion signal.** The dispatch-preamble child records that the single-executor path sent no child-dispatch opening, so the first cli-codex iteration stopped at the documentation-scope question, wrote nothing and exited 0; the fan-out path already carried the pre-resolved opening. The fix is one preamble on the single-executor path. For a dynamic mode this is a contract requirement: every worker gets the pre-resolved, non-interactive preamble, and an empty artifact is a failure even at exit 0. [SOURCE: specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/008-dispatch-gate-preamble/spec.md:56-61]

8. **Orchestrator-side verification is already the bots loop's rule, but it is advice and memory, not a mechanical gate.** The `005-011` loop rules say the main session verifies every worker result by checking export or exit status, reviewing the diff, rerunning tests, checking comment hygiene and running strict validation; the combined synthesis records the orchestrator re-opening every top-tier research item and refuting a leaf's fix (`R25`) before carrying the corrected version. The deep-research workflow's own post-dispatch check, by contrast, verifies only that the iteration file, state record, delta and route proof exist. That gap is why a worker can report complete while a defect remains. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/spec.md:140] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/combined-synthesis.md:49-51,353] [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:1700-1723]

9. **The bounded-loop fixes transfer to an invented shape only as invariants the contract must declare and the mode must default, not as prose the worker is asked to follow.** Concretely: every shape declares `round_cap`, `no_progress_exit`, `scope`/`exclude`, `worker_reap`, `retention` and a `verify` node; the mode refuses a shape that omits the first two and supplies the rest from defaults. Verification becomes one of the shape's own stages, owned by the orchestrator, and a worker's node closes only on that stage's recorded evidence. [INFERENCE: based on findings 1-8 above and the fixed field list in iteration 1]

## Ruled Out

- Relying on the worker's own `status: complete`: rejected by the exit-0-with-nothing-written case and by the leaf fix the orchestrator had to refute.
- Applying the bounded re-review fixes by copying the review workflow: rejected because the fixes are contracts (identity, cap, scope, reap, retention), not review-only code; a dynamic loop needs them per shape, not a second review workflow.
- Treating the goal lint as sufficient bounding: rejected because it only scans goal Decisions and Completion Criteria; a packet-file contract can bypass it unless the mode validates the contract itself.

## Dead Ends

- Searching this checkout for the operator's exact "guard fix would re-queue a run on every later answer" defect: no matching record in the copied loops or the packet. It remains an unverified observation, not evidence.
- Searching the deep-research workflow for a semantic verification step: `post_dispatch_validate` is artifact-and-schema only, so there is no existing hook to reuse for defect-level verification.

## Edge Cases

- Ambiguous input: "verification ownership" could mean the worker self-check or the orchestrator's independent check. Selected interpretation: independent orchestrator check, because the evidence is about worker claims that survived self-check.
- Contradictory evidence: the workflow does check something after dispatch, which could read as verification; resolved by separating artifact existence from defect correctness.
- Missing dependencies: the operator's guard-fix defect cannot be confirmed in this checkout; recorded as an observation and excluded from recommendations.
- Partial success: the fix mapping is complete for six of the bounded packet's nine children; the two remaining children (doc-drift severity, goal lint) are named but not re-read in full.

## Sources Consulted

- `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/spec.md:55-125`
- `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/003-stable-finding-identity/spec.md:56-60`
- `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/003-stable-finding-identity/implementation-summary.md:49-52`
- `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/004-bounded-re-review-mode/implementation-summary.md:47-50`
- `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/005-review-scope-rules/spec.md:58-62`
- `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/005-review-scope-rules/implementation-summary.md:49`
- `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/006-finished-lineage-reap/spec.md:57-61`
- `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/008-dispatch-gate-preamble/spec.md:56-61`
- `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops/009-review-archive-retention/spec.md:57-60`
- `.skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs:44-49,247-297,319-360`
- `.skilled/commands/deep/review.md:113-115`
- `.skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:70-74`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005-011/spec.md:140-146`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops/005/combined-synthesis.md:49-51,353`
- `.skilled/commands/deep/assets/deep-research.yaml:1700-1723`

## Assessment

- New information ratio: 0.8
- Questions addressed: BOUNDING, VERIFICATION OWNERSHIP
- Questions answered: both; Q5 maps six fixes to contract invariants, Q6 names the mechanical gap and the verify-stage fix.

## Reflection

- What worked and why: reading the child specs' measured-behavior blocks gave exact failure counts (11 rows vs 4, 46 of 102, 8.8 GB, exit 0 with nothing written), which turned bounding from principle into evidence.
- What did not work and why: the operator's specific guard-fix defect is not recorded in this checkout; the broader verification claim stands on the exit-0 case and the refuted leaf fix, so the specific case is an observation.
- What I would do differently: check for a mechanical verification step before assuming one exists; the workflow only validates artifacts.

## Recommended Next Focus

NESTING and CONCURRENCY: trace how a loop inside a packet, phase child or goal records state, survives compaction and hand-over through `generate-context.js` and the session-handover hooks, then price the shared-worktree scope-check failure and the smallest isolation rule.
