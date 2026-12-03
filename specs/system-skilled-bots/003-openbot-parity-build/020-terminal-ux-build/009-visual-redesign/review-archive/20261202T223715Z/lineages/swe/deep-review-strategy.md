# Deep Review Strategy - Session Tracking

Lineage `swe` of the fan-out review run `2026-12-02T21:08:32Z` (session `fanout-swe-1796245719404-t7dyzw`, generation 1, lineageMode `new`). Executor: cli-devin model swe-2-max.

## 1. OVERVIEW

### Purpose

Persistent review state for the 009-visual-redesign design package: which dimensions remain, findings (P0/P1/P2), what worked or failed, and the next focus. Read at every iteration.

### Usage

- One dimension per iteration, plus the operator review focus every iteration.
- Findings externalized to `iterations/iteration-NNN.md`, `deltas/iter-NNN.jsonl`, and the gateway-owned `deep-review-state.jsonl`.

---

## 2. TOPIC

Review the terminal-redesign design package in `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign` before operator approval. Target type: spec-folder. This is a design review — no code is built yet; judge the plan against the bots-tui crate as it is today, the Orca reference (MIT, read-only), the 53 mockup frames, sibling children 001-008 of 020, and the falsifiability of acceptance rows and goal criteria.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] security
- [ ] traceability
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- Not a code review: no implementation exists yet; missing code is not a finding.
- Not a re-litigation of 020 parent decisions already recorded in the parent packet.
- No fixes: findings only; remediation is a follow-up packet.
- Orca context is read-only evidence, never a write target.

---

## 5. STOP CONDITIONS

- stopPolicy `max-iterations`: the loop runs all 10 iterations; convergence is telemetry only.
- Hard cap: 10 iterations, 120 minutes wall clock since createdAt.
- Terminal gates (evidence, scope, coverage) computed by `terminal-gates.cjs` before synthesis.

---

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 0
- P2 (Suggestions): 3
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
[Populated after iteration 1 completes]

---

## 9. WHAT FAILED
[Populated after iteration 1 completes]

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### "A VR row might name a non-existent file or test file" -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "A VR row might name a non-existent file or test file"
- Why ruled out: refuted for every row: each Files cell names existing paths plus `src/view/sidebar.rs` and `F/captures/*` explicitly marked `(new)`/created-by-the-row, and every named test file exists under `tests/`.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The 87-shot before set and renderer might be absent" -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "The 87-shot before set and renderer might be absent"
- Why ruled out: refuted: 87 PNGs under `../008-screen-captures/captures/before/emulated/`, `scratch/capture/render.py` present, `build.py:329` takes `--render` as a required arg.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "VR-14's `lastRun` premise is false because `model.rs` never sees those fields" -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "VR-14's `lastRun` premise is false because `model.rs` never sees those fields"
- Why ruled out: refuted: the claim is about the status payload, not the current parser; the fixture proves the payload holds all three fields and VR-14 is the parser extension itself.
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
[Consolidated from iteration dead-end data]

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
Iteration 2 — security dimension: the key/dependency freeze (REQ-009, D2/D7), payload-parse safety of the new `lastRun` fields, pty byte handling for the VR-16 key rail, and untrusted-content handling in frames/mockups tooling (`build.py` over frame text).

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/{spec,plan,tasks,acceptance-criteria,implementation-summary,goal}.md`, `design/visual-spec.md`, `design/mockups/frames.md` (+ 53 frames under `design/mockups/`), `evidence/review.md`.
- Build surface: `.skilled/crates/bots-tui/` — `src/{app,keys,lib,main,model,state,theme}.rs`, `src/view/{banner,footer,header,mod,overlay,panes,tabs}.rs`, `tests/` suite, `design/{chat-mockups,mockups}.md`.
- Reference surface: `specs/system-skilled-bots/context/orca-main` (MIT, read-only) for fidelity comparison and THIRD_PARTY_NOTICES naming.
- Sibling surface: children 001-008 of `020-terminal-ux-build` and the 020 parent decisions.
- Behavior claims: acceptance-criteria rows and goal criteria must be able to fail.
- Review risks: design-only packet — findings are about the plan's soundness, not missing code; 53 frames is a large visual surface, so PNG verification is sampling plus textual frame agreement.

resource-map.md not present; skipping coverage gate.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | pending | - | Spec claims vs buildable surface |
| `checklist_evidence` | core | pending | - | Acceptance/checklist items vs cited evidence |
| `skill_agent` | overlay | pending | - | - |
| `agent_cross_runtime` | overlay | pending | - | - |
| `feature_catalog_code` | overlay | pending | - | - |
| `playbook_capability` | overlay | pending | - | - |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 10
- Convergence threshold: 0.10 (weighted severity ratio; stopPolicy=max-iterations makes it telemetry)
- Session lineage: sessionId=fanout-swe-1796245719404-t7dyzw, parentSessionId=2026-12-02T21:08:32Z, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: spec-folder
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-02T21:11:39Z
<!-- MACHINE-OWNED: END -->
