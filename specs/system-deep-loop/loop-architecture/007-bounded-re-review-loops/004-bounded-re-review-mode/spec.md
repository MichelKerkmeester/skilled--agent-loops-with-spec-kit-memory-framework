---
title: "Feature Specification: Bounded re-review mode"
description: "/deep:review --rereview turns review-until-clean into numbered generations with a cap of three, scoped to what changed plus the prior P0 and P1 files, that stop on clean, cap, stall or no run."
trigger_phrases:
  - "bounded re-review"
  - "rereview generation cap"
  - "review until clean loop"
  - "rereview stall stop"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Bounded re-review mode

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `worktrees/666-bounded-re-review-build` |
| **Parent Spec** | ../spec.md |
| **Phase** | 4 of 9 |
| **Predecessor** | 003-stable-finding-identity |
| **Successor** | 005-review-scope-rules |
| **Handoff Criteria** | A review run records a snapshot and a decision, and --rereview opens a capped, scoped next generation or refuses with the archive moved back |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the bounded re-review build.

**Scope Boundary**: The review workflow's restart, scope-discovery, config and synthesis steps, a new re-review script, the replay gate and the fan-out lineage values. The session stop reasons and the ledger schema do not change.

**Dependencies**:
- Phase 003's distinct finding counts, which the stall rule compares
- Research section 6 and section 12A items 1 and 4

**Deliverables**:
- `rereview.cjs` with snapshot, plan and decide
- `--rereview`, `--rereview-cap` and `--rereview-after-stall` on `/deep:review`
- Typed generation stop reasons `rereviewCapReached` and `rereviewStalled`
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Review-until-clean had no end of its own. The audited run's goal said to rerun the review after each fix until clean, and 25 generations ran while the root config said `maxIterations` 6, because that cap bounds iterations inside one generation, not generations. Restart opens generation plus one but never repeats the review, caps generations or carries the prior findings forward. Round 12 reached 0 P0 and 0 P1 with failed coverage, so a zero count alone is not clean.

### Purpose
An operator who wants review-until-clean gets a capped chain of generations that each review only what changed and stop with a named outcome.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ rereview.cjs snapshot (generation 1 start)
{"status":"ok","snapshot":"spec/review/rereview-snapshot.json","head":"12ee3a6...","dirtyFiles":0}
$ rereview.cjs decide --verdict CONDITIONAL --iterations 5
{"status":"ok","outcome":"fixAndRerun","stop_reason":null,"generation":1,"cap":3,"distinct_active_p0":0,"distinct_active_p1":2,"follow_up_count":0}
$ rereview.cjs plan (generation 2, after src/a.js was fixed)
{"status":"ok","generation":2,"cap":3,"scope_count":2,"changed_count":1,"prior_finding_file_count":2}
$ rereview.cjs decide (generation 2, the same two P1s)
{"status":"ok","outcome":"stalled","stop_reason":"rereviewStalled","generation":2,"cap":3,"distinct_active_p0":0,"distinct_active_p1":2,"follow_up_count":2}
$ rereview.cjs plan after the stall
{"status":"refused","reason":"prior_stalled",...}  exit=3
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- `rereview.cjs`: tree snapshot, changed files between snapshots, the next generation's plan and refusals, and the generation decision
- `deep-review.yaml`: the plan after the restart archive with the archive moved back on refusal, a snapshot on every other run, the plan's scope in both scope-discovery steps, the `rereview` config block, and the decision after synthesis
- `convergence.cjs`: the fix replay gate also holds a re-review generation after the first, with required rows at least the prior finding count
- `fanout-run.cjs`: the root's `rereview` block copied into each lineage config
- `GENERATION_STOP_REASONS` in the lifecycle taxonomy
- The command flags, the presentation bindings, the Bounded Re-review protocol section and README rows

### Out of Scope
- A new session stop reason or ledger schema entry: each generation's own session still ends on an ordinary stop reason, and the generation outcome is a separate record
- Round-1 describing-doc sweep and round-record exclusion: phase 005
- Archive retention: phase 009
- Running generations automatically: each generation is an explicit `--rereview` run, so the operator fixes findings between generations

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs` | Create | Snapshot, plan and decide |
| `.skilled/commands/deep/assets/deep-review.yaml` | Modify | Plan, snapshot, scope, config and decision steps |
| `.skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs` | Modify | Replay gate on re-review generations |
| `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs` | Modify | Copy the rereview block into lineage configs |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/lifecycle-taxonomy.cjs` | Modify | Generation stop reasons |
| `.skilled/commands/deep/review.md`, `.skilled/commands/deep/assets/deep-review-presentation.txt` | Modify | Flag rows and setup bindings |
| `.skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md` | Modify | Bounded Re-review section |
| `.skilled/commands/deep/assets/compiled/deep-review.contract.markdown` | Modify | Regenerated compiled contract |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/rereview.vitest.ts`, `.skilled/skills/system-deep-loop/runtime/tests/unit/rereview-workflow-wiring.vitest.ts` | Create | Script and workflow wiring tests |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/stop-decision.vitest.ts`, `.skilled/skills/system-deep-loop/runtime/tests/unit/fanout-run.vitest.ts`, `.skilled/skills/system-deep-loop/runtime/tests/unit/lifecycle-taxonomy.vitest.ts` | Modify | Replay gate, lineage values and taxonomy cases |
| Runtime scripts and test READMEs | Modify | Rows for the new script and tests |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | A re-review generation is refused past the cap, after a clean prior, after a prior that ran no iteration, after a stall without the override, when nothing is left to review, or when the prior did not finish synthesis through the workflow, and a refusal leaves the packet as it was. |
| REQ-002 | Clean needs 0 active P0, 0 active P1, no failed required gate and a PASS verdict; the last generation the cap allows stops with its P0 and P1 identities as follow-ups and never passes. |
| REQ-003 | A generation whose distinct active P0 plus P1 count did not fall from the prior one stops as stalled with a typed stop reason. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-004 | A later generation reviews the files changed since the prior snapshot, dirty and untracked files included, plus the files of the prior active P0 and P1 findings. |
| REQ-005 | A later generation must show the prior generation's P0 and P1 findings replayed before it may stop, on the single-executor path and in every fan-out lineage. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: A two-generation chain in a temp repository goes fixAndRerun, then a two-file scope, then stalled, then a refused plan with exit 3.
- **SC-002**: Running the workflow's plan step against a packet with no decision exits 3 and puts the archive back.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Risk | The cap of 3 is a judgment, not a measured value | Med | `--rereview-cap` raises it per chain, and the decision records the cap used |
| Risk | Changed-files scope misses related docs nobody changed | Med | Phase 005 adds the round-1 describing-doc sweep |
| Risk | A review run outside the workflow cannot open a chain | Low | Intended: only a decision the workflow wrote opens the next generation, so direct fan-out calls cannot extend a chain |
| Dependency | Distinct counts from phase 003 | Low | A plan with no prior distinct counts skips the stall check rather than guessing |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: A snapshot hashes only dirty and untracked files; files that match HEAD are named by the commit.

### Security
- **NFR-S01**: No new file write outside the review packet the run already owns.

### Reliability
- **NFR-R01**: Deterministic: the same inputs give the same output and order.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- No prior packet: `--rereview` halts with a usage error before planning.
- A file deleted since the prior snapshot leaves the scope, and so does a prior finding file that no longer exists.
- A dirty file reverted to its committed content counts as changed.
- A generation with zero iterations is `notRun`, never clean.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | One new script, five workflow steps, two runtime changes and docs |
| Risk | 12/25 | Touches the restart path and a legal-stop gate |
| Research | 10/20 | Design from research section 6; cap of 3 is a judgment |
| **Total** | **36/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None open. The cap default of 3 stays a judgment the research named; it can be measured once chains have run.
<!-- /ANCHOR:questions -->

---
