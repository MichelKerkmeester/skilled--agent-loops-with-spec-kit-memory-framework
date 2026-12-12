---
title: "Implementation Plan: Alignment residuals for the bots work"
description: "Fix the five lane A runtime findings at their source, each with a test that fails without the fix. Then trace the bots grants list miss to the scorer's read-only floor and widen its lift to a closing list or show verb, and add a Rust surface to the local alignment map. The proof is the bots and advisor suites, the scorer eval and regression suite against baselines captured before the edit, and the S17 battery rows."
trigger_phrases:
  - "bots alignment residuals plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Alignment residuals for the bots work

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript (bots runtime, advisor scorer), YAML (local surface map) |
| **Framework** | None added |
| **Storage** | The bots state root's queue and needs-you files |
| **Testing** | Bots and advisor vitest suites, `capture-scorer-eval-baseline.mjs`, `skill_advisor_regression.py`, `run-battery.cjs` |

### Overview
Each runtime finding is fixed where it arises. The scorer miss is traced first: both prompts score 0.614, so the 0.25 is a confidence floor, not a weak match. The floor fires on a read-only verb anywhere in the prompt, but its lift for a skill's own multi-word signal only accepted a leading verb. The lift now accepts the verb at either edge. The surface map gains S17 for the one Rust crate.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] The five findings and the probe miss reproduced on origin/main
- [x] The advisor baselines captured before the scorer edit
- [x] The operator's choices recorded for P2-2 and the scorer scope

### Definition of Done
- [x] All acceptance criteria met
- [x] No suite, eval metric or regression case below its baseline
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Fix at the source: each change sits in the function that produced the fault.

### Key Components
- **`answerLocked` in `answer.ts`**: settles an answer under the item lock. The grant re-answer branch now writes the new words before the resume is queued.
- **`quarantineByReason` and `doneRequestsPastBound` in `request-queue.ts`**: the status reader's quarantine groups and retention's done-folder bound.
- **`executeRetention` in `status-index.ts`**: deletes what a plan names. Done files now pass `pruneDoneFile`, the same resolved-path check run folders pass.
- **`readOnlyRouteAllowed` in the advisor's `fusion.ts`**: decides whether a skill escapes the read-only explainer floor.

### Data Flow
A resumed run reads its answer from the needs-you item, so writing the item is enough for the run to see the new words. The advisor scores lanes, then `confidenceFor` applies the explainer floor unless `readOnlyRouteAllowed` lifts the skill.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `runner.ts` `runBot` | Refuses a run whose context does not resolve | update (dead branch removed) | Runner suite passes unchanged |
| `answer.ts` `answerLocked` | Settles answers | update | Extended re-answer test fails on the old code |
| `request-queue.ts` | Quarantine groups, done bound | update | New quarantine test fails on the old code; done-bound tests unchanged |
| `status-index.ts` `executeRetention` | Deletes planned files | update | New boundary test fails on the old code |
| Advisor `fusion.ts` `readOnlyRouteAllowed` | Read-only floor lift, every skill | update | Gate test, eval, regression and vitest against baselines |
| Local `surface-map.yaml` | Alignment battery surfaces | update | S17 plan and run on a Rust range, absent on a non-Rust range |

Required inventories:
- Same-class producers: the read-only floor's other lifts were read. Only the multi-word signal lift tied the verb to the prompt's start.
- Consumers of changed symbols: `quarantineByReason` feeds the status reader; `RetentionPlan.doneFiles` is built only by `planRetention`; `readOnlyRouteAllowed` is called once in `fusion.ts`.
- Matrix axes: verb position (leading, closing, middle) by signal size (one word, several words).
- Algorithm invariant: a done file is deleted only when its resolved folder ends in its identity's `requests/done` and the file is not a link.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reproduces each finding and captures the advisor baselines. Implementation fixes the five runtime findings, the scorer gate and the surface map, each with its test. Verification reruns every gate and compares it with the baseline.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The changed runtime functions and the scorer gate | `npx vitest run` in each runtime |
| Integration | Routing across the labelled corpus, holdout and regression cases | `capture-scorer-eval-baseline.mjs`, `skill_advisor_regression.py` |
| Manual | The bots prompts through the advisor CLI, and S17 in the battery | `skill-advisor.cjs advisor_recommend`, `run-battery.cjs` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| The skilled alignment run folder | Internal | Green | The findings could not be traced |
| Rust toolchain | External | Green | S17 could not run |
| The advisor's built `dist` | Internal | Green | The CLI would serve the old scorer |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a routing result below its baseline, a failing suite, or a resumed run that reads the wrong answer.
- **Procedure**: `git revert <commit>` undoes the runtime and scorer changes; rebuild the advisor `dist` after it. The surface map is gitignored: restore it from the copy taken before the edit, or delete the S17 block and the S17 entry in lane A.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | None | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Packet close |
<!-- /ANCHOR:phase-deps -->

---
