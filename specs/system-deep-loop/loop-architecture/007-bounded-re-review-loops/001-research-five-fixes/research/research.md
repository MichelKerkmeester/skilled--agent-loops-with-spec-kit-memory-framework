---
title: "Deep Research: Bounded Re-review Loops"
trigger_phrases: []
---
# Deep Research: Bounded Re-review Loops

**Packet**: `specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops`
**Session**: 2026-12-09T07:17:00.034Z (generation 1)
**Iterations**: 5 (complete x5)
**Executor**: cli-codex, `codex exec --model gpt-6-luna -c model_reasoning_effort=max -c service_tier=fast`, as the dispatch receipts in `research/dispatch-receipts/` record

---

## 1. EXECUTIVE OVERVIEW

A `/deep:review` remediation loop ran 25 rounds on one packet without reaching 0 active P0 and 0 active P1. An audit proposed five fixes. This research checked each fix against the current deep-loop code, the audited run and the counterarguments. All five fixes hold up in part, and none holds up as written, so every verdict is **adapt**.

| # | Fix | Verdict | Confidence |
|---|-----|---------|------------|
| 1 | Bounded re-review mode for `/deep:review` | Adapt | 0.84 |
| 2 | Goal lint rule against an uncapped "until 0 P1" criterion | Adapt | 0.84 |
| 3 | Two scope rules: drop round records, sweep describing docs in round 1 | Adapt | 0.84 |
| 4 | `fanout-run.cjs` reaps a finished reviewer lineage | Adapt | 0.86 |
| 5 | Descriptive doc drift is P2 | Adapt | 0.83 |

**Headline conclusions**

1. Nothing today bounds review generations. `--restart` opens generation+1 and archives the old packet, and `maxIterations` limits iterations inside one generation only. Fix 1 is the structural owner, and it must sit after `phase_synthesis` so each generation still merges and reports.
2. The goal linter cannot reject anything today: it always returns 0. Fix 2 needs a blocking result, and it must read the Decisions section too, because the audited "until" rule sat in decision D5 rather than in a completion criterion.
3. Fix 3's exclusion rule should drop volatile round records, not whole files. Dropping `acceptance-criteria.md` outright would also hide a changed acceptance condition.
4. Fix 4 is safe only when the reap waits for this run's own legal stop, synthesis and report, and those artifacts stay unchanged through the grace window.
5. Fix 5 matches the existing P2 rule for documentation gaps, but it alone would not have closed AC-006: two of round 24's three P1s described observable UI states a reviewer checks by running the app.
6. The five fixes miss stable finding identity. A stall rule that counts raw P1 rows would read duplicates as lack of progress.

---

## 2. BACKGROUND & CONTEXT

The audited packet is `specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/` in the `661-openbot-chat-ux-redesign` worktree. The operator asked for one rerun after remediation. Decision D5, a completion criterion and AC-006 turned that into "review again after each fix until a round reports 0 active P0 and 0 active P1", with no round cap. The audit report lists the evidence: 24 archived rounds plus the live one, scope growing from 29 to 86 files, 46 of 102 raw active P0 and P1 rows aimed at the packet's own records, and a 7.7 GB archive.

---

## 3. RESEARCH QUESTIONS

1. Fix 1: is a bounded re-review mode feasible, how is it designed, which files change, what are its risks, and what already covers part of it?
2. Fix 2: can the goal lint detect an uncapped "until 0 P1" criterion reliably, what would it flag wrongly, and where else must the rule live?
3. Fix 3: where does scope discovery live, how would each scope rule be built, and what would each rule hide or catch?
4. Fix 4: what does the runner do on close, stall and timeout, how would a grace-period reap be designed safely, and how should the merge classify a reaped lineage?
5. Fix 5: what do the severity tables say, would the rule have changed the audited outcome, and what do the five fixes miss together?

All five were answered, one per iteration.

---

## 4. METHODOLOGY

The `/deep:research:auto` workflow ran five single-executor iterations through `dispatch-iteration.cjs --executor cli-codex`, with stop policy `max-iterations`. Each iteration read the audit report, the audited packet's goal, acceptance criteria, summary and sampled `review-archive/` lineages, and the current deep-loop code in this repository. Each one wrote a narrative, a delta file and a state record through the append gateway, and `verify-iteration.cjs` passed all five. The orchestrator spot-checked four load-bearing citations against the code: the runner's `close` handler, the linter's return value, the replay gate condition and the severity table.

---

## 5. KEY FINDINGS SUMMARY

- No owner and no cap exist for repeated review generations [SOURCE: .skilled/commands/deep/review.md:110] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs:36].
- `fixCompletenessReplayGate` replays prior findings only for a security-sensitive fix scope [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs:1009].
- The goal linter is advisory and returns 0 on every run [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:603].
- Spec-folder scope discovery always includes the packet's canonical docs and has no describing-doc sweep [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:745].
- The runner settles a lineage only on the child's `close` event [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3502].
- The merge marks a lineage's findings untrusted when its runner status is failed [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs:1145].
- The deep-review severity table already rates documentation gaps P2 [SOURCE: .skilled/skills/system-deep-loop/deep-review/SKILL.md:147].

---

## 6. FINDINGS: FIX 1, BOUNDED RE-REVIEW MODE

**Verdict: adapt, confidence 0.84.**

**What already covers part of it.** Restart lineage gives each generation a parent session and an archive [SOURCE: .skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md:626]. Commit-range targets get a changed-file scope [SOURCE: .skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md:467]. Convergence and the legal-stop gates bound one generation. None of these repeats the review, caps generations, or carries the prior finding set forward: the prior-lineage helper reads only the session id, generation and log digest [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs:36].

**Design.**
- Add an entry point such as `--rereview-of=<prior generation>` with a cap of 3 generations, the first review included. Raising the cap needs an explicit override.
- Snapshot the reviewed tree before each generation, tracked, dirty and untracked files included. The audited run reviewed uncommitted work on a spec-folder target, so a commit range alone would have missed its changes.
- Scope each later generation as the files changed since the prior snapshot plus the files of prior active P0 and P1 findings.
- Run the normal review, merge and synthesis for every generation. The outer decision goes after `phase_synthesis` [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:2070], because a fan-out run jumps from spawn straight to synthesis [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:424].
- Stop clean only on 0 active P0 and 0 active P1 with the existing coverage gates passing. Round 12 of the audited run reached 0/0 with failed coverage, so a zero count alone is not clean.
- Stop and ask when the count of distinct, adjudicated active P1s does not fall between generations. At the cap, record the remaining findings as follow-ups and never report a pass.
- Give the cap and stall outcomes a typed stop reason. The lifecycle taxonomy and the review ledger schema constrain stop reasons, so a new one must be registered there [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/lifecycle-taxonomy.cjs:45] [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-review-ledger-schema/deep-review-ledger-schema.ts:363].

**Files.** `.skilled/commands/deep/review.md` (flag table), `.skilled/commands/deep/assets/deep-review.yaml` (lifecycle setup near `step_apply_lifecycle_request`, scope discovery and the post-synthesis decision), `runtime/scripts/workflow-steps.cjs` (prior generation plus tree snapshot), `runtime/scripts/convergence.cjs` (widen the replay gate beyond security fixes), `runtime/lib/deep-loop/lifecycle-taxonomy.cjs`, `runtime/lib/deep-review-ledger-schema/deep-review-ledger-schema.ts`, and `deep-review/references/protocol/loop-protocol.md` (Lifecycle Branches).

**Counterarguments and risks.**
- Raw P1 counts are noisy. Round 14 reported 11 P1 rows for six distinct findings, and several P1s were later refuted. A stall rule over raw counts would stop runs that were progressing, or keep running ones that were not.
- Changed-files-plus-prior-findings scope misses related docs nobody changed yet. Fix 3's round-1 sweep is still needed.
- Automatic generations multiply archive growth, which reached 7.7 GB in the audited run.
- A cap of 3 is a judgment, not a measured value.

---

## 7. FINDINGS: FIX 2, GOAL LINT RULE

**Verdict: adapt, confidence 0.84.**

**What already covers part of it.** Nothing. The linter checks rules 4 and 5 only. Run on the audited goal it reported `rule4_violations=4` and nothing about termination.

**Why the rule as written would not work.**
- The linter cannot reject anything: `main` prints its findings and returns 0 [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:603]. Another advisory row would repeat the audited failure.
- The audited "until" loop sat in decision D5. Its completion criterion said only that the newest round must show zero active P0 and P1. The goal reader returns Completion Criteria items only [SOURCE: .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:172], so a criterion-only pattern would have missed this exact case.

**Design.** Match an operational review or remediation loop (repeat, rerun or continue, plus zero active P0 or P1) across the durable Decisions and Completion Criteria sections, skipping the volatile log. Require a cap that names rounds or generations, not iterations, and an explicit no-progress exit that keeps unresolved findings as follow-ups. Give this rule a blocking result, and have the create-goal handoff treat that result as a stop. Put the normative rule in `references/authoring-standards.md` §4 [SOURCE: .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:58], and add conditional guidance to the acceptance-criteria template, which is where the uncapped rule first entered the closure contract [SOURCE: .skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl:53].

**Files.** `sk-create-goal/scripts/lint-goal-criteria.cjs`, `scripts/tests/lint-goal-criteria.test.cjs`, `references/authoring-standards.md`, `SKILL.md`, `README.md`, `scripts/README.md`, and `system-spec-kit/templates/addons/acceptance-criteria.md.tmpl`. The goal templates point at the shared standard, so they need no change.

**Counterarguments and risks.**
- A pattern cannot read every paraphrase: "continue after each fix" or "latest pass is clean" can carry the same loop.
- A per-run number is not a cap. One repository goal pairs a 10-iteration `/deep:review` with "rerun until no P0/P1" [SOURCE: specs/system-speckit/runtime-and-release/001-system-speckit-v4/019-memory-decommission-branch-landing/goal.md:58], and a plain number match would wrongly pass it.
- Quoted examples, a cap given in a separate criterion, and instructions to document an unsafe loop would be flagged wrongly unless the rule reads context. Build a small positive and negative corpus from real goals before choosing the blocking threshold.

---

## 8. FINDINGS: FIX 3, TWO SCOPE RULES

**Verdict: adapt, confidence 0.84.** Adopt the round-1 sweep in a narrow form, and narrow the exclusion to volatile round records.

**Where scope lives.** Spec-folder scope discovery is in the YAML. It reads a goal file manifest when one exists. Otherwise it gathers implementation files named in the canonical packet docs, plus their tests, and it always adds the canonical docs [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:745]. Fan-out resolves the list once at the root and binds it to every lineage [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:428] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:299]. So both rules change scope discovery and need no runner change.

**Rule A, exclude a round's own write-ups.** The audit counted 46 of 102 raw active P0 and P1 rows against the packet's own docs, such as a round record saying round sixteen was still "in the future". Dropping `acceptance-criteria.md` and `implementation-summary.md` whole would also hide a changed acceptance condition or a false completion claim. Instead, move round-by-round history into review-owned records, or support excluding named sections while the file stays in scope. The current scope file is a plain list of paths, so section exclusion needs a contract change.

**Rule B, sweep describing docs in round 1.** The first sampled scope file held 29 paths and did not list `USER-GUIDE.md` or `terminal-screen.md`. A round-20 scope file lists both, and rounds 21 to 24 then found pre-redesign drift in them. That shows the sweep would have put them in scope earlier. It does not prove which findings reviewers would have produced then. Seed the search from changed paths, public symbols and screen labels the packet docs already name, search an allowlisted doc surface, and record each search term and each candidate so a reviewer sees why a file entered scope.

**Files.** `.skilled/commands/deep/assets/deep-review.yaml` (spec-folder discovery and fan-out root scope), `deep-review/SKILL.md`, whose boundary says not to widen scope past the declared target [SOURCE: .skilled/skills/system-deep-loop/deep-review/SKILL.md:105], and the scope-discovery manual testing scenario.

**Counterarguments and risks.** Generic terms such as "chat" or "screen" pull in unrelated history, while exact identifiers miss prose that uses a synonym. A wider round-1 scope also costs more per lineage.

---

## 9. FINDINGS: FIX 4, RUNNER REAPS A FINISHED LINEAGE

**Verdict: adapt, confidence 0.86.**

**What the runner does today.** It settles a lineage only on `close`, which waits for process exit and closed stdio [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3502]. On timeout it sends SIGTERM to the process group, and the caller treats any signal as a failure before checking artifacts. The stall watchdog appends a warning and never stops the child [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:3280]. The pool's lag ceiling applies only while work is queued [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-pool.cjs:587]. In audited round 22, lineage `ocgo-2` wrote its report and logged its stop, was killed by hand 30 minutes later, and its findings were marked untrusted with `runner_failed:exit`.

**Design.** Start the grace timer only when this invocation's state log passes the existing legal-stop check, synthesis is complete, the report exists and terminal gates pass, all bound to the current session and run. Require those artifacts to stay unchanged through the grace window, about 120 seconds. Then signal the process group, wait for `close`, and run the existing artifact and completion checks before returning success. Return the reaped lineage through the normal success path with a diagnostic note, and `fanout-merge.cjs` needs no change. A new runner status would need explicit merge handling, because the merge accepts every status other than failed [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs:1145].

**Files.** `runtime/scripts/fanout-run.cjs` and `runtime/tests/unit/fanout-run.vitest.ts` (a finished lineage that hangs, `synthesis_incomplete`, a stale report, an artifact that changes during grace).

**Counterarguments and risks.** A report plus a stop row is too weak on its own: a stale report from an earlier run, or a lineage still writing its synthesis, would pass. Silence, a stall warning or an idle queue never prove completion. Reaping frees a slot but does nothing to bound generations.

---

## 10. FINDINGS: FIX 5, DOC-DRIFT SEVERITY RULE

**Verdict: adapt, confidence 0.83.**

**What already covers it.** The deep-review table rates documentation gaps P2 [SOURCE: .skilled/skills/system-deep-loop/deep-review/SKILL.md:147], and `sk-code-review` rates doc polish P2 and spec mismatches P1 [SOURCE: .skilled/skills/sk-code/sk-code-review/references/review-core.md:39]. The rule is mostly a sharper statement of existing policy that reviewers did not apply.

**Design.** Keep descriptive drift at P2. Keep at P1 a documented step, an accepted contract, or an expected value that a real caller or reviewer will act on. State the rule once in `review-core.md` §2 and keep the deep-review severity table and its iteration prompt in sync [SOURCE: .skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl:55].

**Counterarguments and risks.** The rule alone would not have closed AC-006. Round 24 ended with three P1s. Two described observable UI states, a send-in-flight caption and a caption threshold, that a reviewer verifies by running the app, so they stay P1 under any reasonable reading. The third was two changed files missing from scope, which is not doc drift at all. A broad exception keeps every user-facing description at P1. A command-only exception hides wrong guidance and wrong expected UI behavior.

---

## 11. RECOMMENDATIONS

1. Build Fix 2 first. It is the cheapest and it stops the uncapped rule at authoring time, but only with a blocking result and Decisions-section coverage.
2. Build stable finding identity before Fix 1's stall rule (see Section 12A). Without it the P1 trend is not a reliable signal.
3. Build Fix 1 as the owner of "review until clean", with a typed cap and stall outcome, synthesis kept per generation, and coverage gates kept.
4. Build Fix 3's round-1 sweep with recorded search terms, and move round history out of the reviewed packet docs.
5. Build Fix 4 with the gates in Section 9 and the four test cases.
6. Land Fix 5 as a one-place wording change in `review-core.md`, and do not count on it to end loops.

---

## ELIMINATED ALTERNATIVES

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|----------|-------------------|----------|--------------|
| `--restart` alone as the re-review controller | It opens generation+1 but never repeats the workflow or caps generations | `.skilled/commands/deep/review.md:110` | 1 |
| `maxIterations` as the generation cap | It limits iterations inside one generation; the audited root config said 6 while 25 generations ran | `deep-review.yaml:313`, the audit report | 1, 2 |
| A criterion-only regex for Fix 2 | The audited "until" rule sat in decision D5, outside the criteria the linter reads | `lint-goal-criteria.cjs:172` | 2 |
| Another advisory lint row | The linter returns 0 on every run, so an advisory row rejects nothing | `lint-goal-criteria.cjs:603` | 2 |
| Excluding whole packet docs from later rounds | It would also hide a changed acceptance condition or a false completion claim | `deep-review.yaml:745` | 3 |
| A stall warning, silence or an idle queue as proof of completion | None of them proves synthesis or report integrity | `fanout-run.cjs:3280`, `fanout-pool.cjs:587` | 4 |
| Treating any process kill as success | Generic kills and incomplete closeout must keep failing; only a validated reap may succeed | `fanout-run.cjs:3502` | 4 |

No iteration recorded a dead end.

---

## DIVERGENCE MAP

- Saturated directions: none recorded.
- Pivots taken: none. The run used convergence mode `default` with stop policy `max-iterations`.
- Pivot failures and audited overrides: none.
- Remaining frontier: none recorded. Depth mode was `default`.

---

## 12. OPEN QUESTIONS

- Is a cap of 3 generations right, or should it be measured against past runs first?
- Should the tree snapshot for delta scope be a content-hash manifest or a WIP commit per round? The research leans to a content-hash manifest, because it covers dirty and untracked files without touching git history.
- Where should round-by-round history live, if not in the packet's acceptance criteria and summary?
- Would Fix 5's rule have changed any earlier round's outcome? Only round 24 was checked.

### 12A. WHAT THE FIVE FIXES MISS

1. **Stable finding identity.** The synthesis contract falls back to file plus normalized title, the merge's near-duplicate option is off by default and the deep-review caller does not pass it [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs:332]. Round 14 had four identical AC-003 rows with null content hashes. Fix 1's stall rule depends on this.
2. **Archive retention.** A restart moves every packet child except the lock into the archive [SOURCE: .skilled/commands/deep/assets/deep-review.yaml:691]. Keep reports, registries and state, and expire bulky baselines once their evidence is no longer needed.
3. **The rounds bypassed the workflow.** The audited rounds ran the fan-out runner directly and never ran synthesis, so no round wrote a root `review-report.md`. The runner refuses a direct call only for a one-lineage run. Fix 1 helps only if re-reviews go through it.
4. **Coverage variance.** A 0/0 from seven sampled reviewers over 86 mostly-prose files is partly chance. Fix 1 must keep the coverage gates, and round 12's failed-coverage 0/0 shows why.
5. **The single-executor dispatch path lacks the child preamble.** Found while running this research, not in the audited run: `dispatch-iteration.cjs` prefixes only a route line [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs:157], while the fan-out runner also tells the child that Gate 3 is pre-resolved [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2967]. Iteration 1's first cli-codex dispatch stopped at Gate 3 and wrote nothing, at exit 0.

---

## 13. REFERENCES

- The audit report: `/private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md`. It sits in a session scratchpad and may be cleared.
- The audited packet: `661-openbot-chat-ux-redesign` worktree, `specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/`.
- The per-iteration narratives: `research/iterations/iteration-001.md` to `iteration-005.md`.

## 14. SOURCES CONSULTED (aggregate)

`.skilled/commands/deep/review.md`, `.skilled/commands/deep/assets/deep-review.yaml`, `runtime/scripts/workflow-steps.cjs`, `runtime/scripts/convergence.cjs`, `runtime/scripts/fanout-run.cjs`, `runtime/scripts/fanout-pool.cjs`, `runtime/scripts/fanout-merge.cjs`, `runtime/scripts/dispatch-iteration.cjs`, `runtime/lib/deep-loop/lifecycle-taxonomy.cjs`, `runtime/lib/deep-review-ledger-schema/deep-review-ledger-schema.ts`, `deep-review/SKILL.md`, `deep-review/references/protocol/loop-protocol.md`, `deep-review/references/convergence/convergence.md`, `deep-review/assets/prompt-pack-iteration.md.tmpl`, `sk-create-goal/scripts/lint-goal-criteria.cjs` and its tests, `sk-create-goal/references/authoring-standards.md`, `sk-code-review/references/review-core.md`, `system-spec-kit/templates/addons/acceptance-criteria.md.tmpl`, plus the audit report and the audited packet's goal, acceptance criteria, summary and sampled `review-archive/` lineages.

## 15. RESOURCE MAP

`research/resource-map.md`, emitted from the iteration deltas. The packet had no `resource-map.md` at init.

## 16. CONVERGENCE REPORT

- Stop reason: maxIterationsReached
- Total iterations: 5
- Questions answered: 5 / 5
- Remaining questions: 0
- Last 3 iteration summaries: run 3: Fix 3 scope rules (0.63); run 4: Fix 4 runner reap (0.63); run 5: Fix 5 severity rule and the gaps (0.75)
- Convergence threshold: 0.05
- Divergence summary: no divergent pivots recorded
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.

## 17. APPENDIX: EXECUTION LOG

| Iteration | Focus | Status | newInfoRatio | Findings |
|-----------|-------|--------|--------------|----------|
| 1 | Fix 1, bounded re-review mode | complete | 0.70 | 5 |
| 2 | Fix 2, goal lint rule | complete | 0.80 | 5 |
| 3 | Fix 3, scope rules | complete | 0.63 | 4 |
| 4 | Fix 4, runner reap | complete | 0.63 | 4 |
| 5 | Fix 5, severity rule and the gaps | complete | 0.75 | 4 |

Iteration 1 was dispatched twice. The first cli-codex dispatch exited 0 having written nothing, because the model stopped at the repository's Gate 3 rule. `verify-iteration.cjs` reported `iteration_file_missing`, and the workflow's one allowed redispatch ran with the child-dispatch preamble added to the top of the rendered prompt. Iterations 2 to 5 carried the same preamble.
