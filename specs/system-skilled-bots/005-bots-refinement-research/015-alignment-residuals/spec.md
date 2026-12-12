---
title: "Feature Specification: Alignment residuals for the bots work"
description: "The alignment remediation left five small bots runtime findings, one bots prompt the advisor would not route and no alignment checks for Rust changes. This packet fixes all three: the runtime findings, the scorer gate that floored list prompts in CLI word order, and a Rust surface in the operator's local alignment map."
trigger_phrases:
  - "bots alignment residuals"
  - "bots grants list routing"
  - "trailing list verb advisor"
  - "rust surface alignment map"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Alignment residuals for the bots work

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-12 |
| **Branch** | `worktrees/677-bots-alignment-residuals` |
| **Parent Spec** | ../spec.md |
| **Phase** | 15 of 15 |
| **Predecessor** | 014-alignment-remediation |
| **Successor** | None |
| **Handoff Criteria** | The five runtime findings, the routing miss and the Rust coverage gap are fixed, and the gates in `tasks.md` pass against their recorded baselines |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 15** of the bots refinement research packet. Phase 014 left three items with a recorded reason, and the operator asked for them to be fixed.

**Scope Boundary**: five bots runtime functions, one gate in the advisor's shared scorer, and the operator-local alignment surface map.

**Dependencies**:
- The skilled alignment run `~/.local/state/local-skilled-alignment/Skilled/20261212T000450Z`, whose lane A reported findings P2-1 to P2-5 and whose probe P11 failed.

**Deliverables**:
- The five runtime fixes with tests, the scorer fix with a test, and the Rust surface S17.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Lane A found five small faults in the bots runtime. A refusal branch could never run. A second answer to a grant-answered item was accepted, but its words were dropped. A request queued again still showed as quarantined. Retention trusted folder names for done files. A bound check parsed every done file even under the bound. The advisor routed nothing for `bots grants list`, though `list the bots grants` routed. And the alignment command checked no Rust change, because its surface map had no entry for Rust files.

### Purpose
Each of the five faults is fixed with a test that fails without the fix. `bots grants list` routes to the bots hub without moving any other routing result. A Rust change fires the crate's cargo gates in the alignment battery.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ advisor_recommend "bots grants list" (thresholds off)
system-skilled-bots  score 0.614  confidence 0.25
$ advisor_recommend "list the bots grants" (thresholds off)
system-skilled-bots  score 0.614  confidence 0.8676
advisor vitest: 195 files, 3591 passed, 4 skipped
scorer eval: full 161/196, holdout 49/63, ambiguity 21/24, unknown 14, gold-none false fire 5
regression: 86/86 passed, top-1 76/76
$ run-battery --surfaces S17 (before)
no surface S17 in the map
```
Both prompts carry the same lane score, so the 0.25 is a cap applied after scoring: `isReadOnlyExplainer` matches `list` anywhere, and the lift for a skill's own multi-word signal matched only a leading `list` or `show`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- P2-1: remove the identity-mismatch branch in `runBot`, which context resolution can never reach.
- P2-2: when a standing grant answered an item and its resume was never queued, store a person's different words as the answer before the resume is queued. The operator chose this over refusing the new words.
- P2-3: leave a quarantined request out of the quarantine groups while its re-queued copy is live.
- P2-4: remove a planned done file only when it is a plain file inside its own identity's done folder, checked by resolved path as run folders are.
- P2-5: skip parsing the done folder when it holds no more files than the bound.
- The advisor scorer lifts a skill's own multi-word signal when `list` or `show` closes the prompt as well as when it opens it.
- Surface S17 in the operator-local surface map: the bots-tui crate's `cargo fmt`, `cargo clippy` and `cargo test` rows, matched to the CI job.

### Out of Scope
- Bare `bots list` and `grants list`: a single-word signal never lifts the explainer floor, by design.
- A generic per-crate battery mode: the repository holds one crate, so S17 names it.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modify | Unreachable branch removed |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | Modify | New words replace a grant's answer |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Modify | Live copies left out of quarantine groups, early return under the bound |
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` | Modify | Identity-bound done-file prune |
| `.skilled/skills/system-skilled-bots/runtime/tests/` answer, request-queue and status-index suites | Modify | One test per changed behaviour |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/fusion.ts` | Modify | Trailing list or show verb lifts the skill's own signal |
| `.skilled/skills/system-skilled-advisor/runtime/tests/scorer/route-gates.vitest.ts` | Modify | Gate test for both verb positions |
| `.skilled/commands/assets/local-skilled-alignment/surface-map.yaml` (operator-local, gitignored) | Modify | Surface S17 for Rust |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The bots runtime typechecks, and its vitest suite passes with a test for P2-2, P2-3 and P2-4 that fails against the code before the fix. |
| REQ-002 | `bots grants list` routes to `system-skilled-bots`, and the advisor vitest suite, scorer eval and regression suite show no result below their baselines. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-003 | A scope that changes a `.rs` file fires surface S17, its three rows resolve their CI steps and pass, and a scope with no Rust file leaves S17 out. |
| REQ-004 | P2-1 and P2-5 change no observable result: the existing runner and done-bound tests pass unchanged. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `advisor_recommend` returns `system-skilled-bots` for `bots grants list`, `bots grants show` and `bots routines list`.
- **SC-002**: `run-battery.cjs --surfaces S17` on a Rust range reports three passing rows.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Risk | The scorer gate is shared by every skill | High: a looser lift could route a read-only question that should abstain | The lift still needs a multi-word signal that names the skill's id noun. The whole eval, regression and vitest gates were captured before the edit and compared after |
| Risk | Storing new words changes what a resumed run reads | Med | Only for a grant-answered item whose resume never ran, so no run has read the grant's words yet |
| Dependency | The surface map is the operator's local file | Low | It is gitignored, so the change reaches only this machine. The packet records it |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: A done folder at or under its bound is listed but not parsed.
- **NFR-P02**: N/A: no other path changes cost.

### Security
- **NFR-S01**: Retention removes a done file only after its resolved path sits inside its identity's done folder, and never through a link.
- **NFR-S02**: N/A: no credential or network path changes.

### Reliability
- **NFR-R01**: A re-queued request shows in one place only, its live folder.
- **NFR-R02**: N/A: no service or uptime target applies.
<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a done folder that does not exist lists nothing, as before.
- Maximum input: a done folder over its bound is still parsed in full, so the oldest files are found by their enqueue time.
- Failure path: the same words sent again for a grant-answered item keep the grant's answer and its grant id, and only queue the missing resume.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 10/25 | Five runtime functions, one scorer gate, one map surface |
| Risk | 12/25 | The scorer gate is shared by every skill |
| Research | 8/20 | Root cause traced from equal lane scores to the confidence floor |
| **Total** | **30/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The operator chose to store a person's new words for P2-2 and to fix the shared scorer rather than the bots vocabulary.
<!-- /ANCHOR:questions -->

---
