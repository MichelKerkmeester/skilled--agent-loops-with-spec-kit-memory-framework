# Deep Review Strategy - Session Tracking

Lineage `swe` of the fan-out review run `2026-12-02T22:37:15Z` (session `fanout-swe-1796251042223-o8t7c3`, generation 1, lineageMode `new`). Executor: cli-devin model swe-2-max.

## 1. OVERVIEW

### Purpose

Persistent review state for the 009-visual-redesign design package: which dimensions remain, findings (P0/P1/P2), what worked or failed, and the next focus. Read at every iteration.

### Usage

- One dimension per iteration, plus the operator review focus every iteration.
- Findings externalized to `iterations/iteration-NNN.md`, `deltas/iter-NNN.jsonl`, and the gateway-owned `deep-review-state.jsonl`.

---

## 2. TOPIC

Review the terminal-redesign design package in `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign` before operator approval. Target type: spec-folder. This is a design review — no code is built yet; judge the plan against the bots-tui crate as it is today, the Orca reference (MIT, read-only), the 58 mockup frames, sibling children 001-008 of 020, and the falsifiability of acceptance rows and goal criteria.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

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
- [x] security
- [x] traceability
- [x] maintainability

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 0
- P2 (Suggestions): 9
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
### "build.py interpolates HTML unsafely" -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "build.py interpolates HTML unsafely"
- Why ruled out: refuted: every interpolated field (`head`, `ident`, `name`, `before`, `note`, `orca`, `claude`) passes `html.escape` (`build.py:296-335`) and `subprocess.run` takes list argv with `/usr/bin/python3` (`build.py:258`) — no shell.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "evidence/review.md `v2-3` (`three items`) contradicts T007 (`four key items`)" -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "evidence/review.md `v2-3` (`three items`) contradicts T007 (`four key items`)"
- Why ruled out: refuted: `v3-17` records the fourth item (chosen-reply on open) added after the v2 fix; the rows compose, not conflict.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "frame text could carry operator secrets" -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "frame text could carry operator secrets"
- Why ruled out: refuted: scanned all 58 frames; paths shown are fictional (`/Users/ada/` style fixtures only exist in test JSON), no secrets, no real user data.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "new `lastRun` fields add a terminal-injection surface" -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "new `lastRun` fields add a terminal-injection surface"
- Why ruled out: refuted: payload strings already pass the sanitizing draw path proven by `tests/panes/sanitize.rs`; the added words are the same exposure class as existing identity strings.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "Orca paths might be stale against the pin" -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "Orca paths might be stale against the pin"
- Why ruled out: refuted: all 53 resolve at cited lines; T013 already verified and re-verified here.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "Parent 'eight children' contradicts this packet's existence" -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "Parent 'eight children' contradicts this packet's existence"
- Why ruled out: refuted as a finding beyond the same row: the inconsistency window is the designed Phase-1b deferral, one root cause with the Q rows.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "pty shim bakes unquoted paths into JS" -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "pty shim bakes unquoted paths into JS"
- Why ruled out: refuted: `serde_json::to_string` produces a properly quoted JS literal for both paths.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "Q-cites are dangling" -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "Q-cites are dangling"
- Why ruled out: partially refuted, kept as P2: the citation sites are unmarked forward references, but spec.md:103 + tasks.md:74-76 document the Phase-1b write side, so the chain traces — recorded as a documentation defect, not a missing-requirement defect.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "REQ-006 fails because the approval line is not `Met`" -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "REQ-006 fails because the approval line is not `Met`"
- Why ruled out: refuted: `Pending` is the required state until the coordinator sets `Met` after the operator approves; the design is working as specified.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "REQ-016 fails because `## Orca` is absent" -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "REQ-016 fails because `## Orca` is absent"
- Why ruled out: refuted: VR-01 writes the section; absence is the required pre-build state.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "Routine `LastRun.at/outcome` are dead fields" -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "Routine `LastRun.at/outcome` are dead fields"
- Why ruled out: refuted: `routines.json` rows carry exactly `runId/at/outcome`; the struct is live, the bot-row shape is simply a different payload the model ignores today.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "VR rows might name missing test files in Breaks" -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "VR rows might name missing test files in Breaks"
- Why ruled out: refuted: every `.rs` name resolves under `tests/`; only `view/sidebar.rs` is a create.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "VR-14's `lastRun` premise is false because `model.rs` never sees those fields" -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "VR-14's `lastRun` premise is false because `model.rs` never sees those fields"
- Why ruled out: refuted: the claim is about the status payload, not the current parser; the fixture's bot rows hold all three fields and `StatusRow` carries no `lastRun` — VR-14 is the parser extension itself.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "VR-16 opens a new input path" -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "VR-16 opens a new input path"
- Why ruled out: refuted: the row feeds existing byte sequences to existing key handling through a pty in a test; no `keys.rs` edit, no new key.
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
Iteration 4 — maintainability dimension: the 58-frame grammar and build tooling's operability (roles, tags, renderer), doc-to-frame drift risk, the sidebar/phone rows' maintainability claims (one rule, no special cases), and whether the build plan keeps the crate gate green per commit.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/{spec,plan,tasks,acceptance-criteria,implementation-summary,goal}.md`, `design/visual-spec.md`, `design/mockups/frames.md` (+ frame assets under `design/mockups/`), `evidence/review.md`, `research/claude-code-shapes.md`.
- Build surface: `.skilled/crates/bots-tui/` — `src/{app,keys,lib,main,model,state,theme}.rs`, `src/view/{banner,footer,header,mod,overlay,panes,tabs}.rs`, `tests/` suite, `design/{chat-mockups,mockups}.md`.
- Reference surface: `specs/system-skilled-bots/context/orca-main` (MIT, read-only) for fidelity comparison and THIRD_PARTY_NOTICES naming; `research/claude-code-shapes.md` for Claude Code surface shapes.
- Sibling surface: children 001-008 of `020-terminal-ux-build` and the 020 parent decisions.
- Behavior claims: acceptance-criteria rows and goal criteria must be able to fail.
- Review risks: design-only packet — findings are about the plan's soundness, not missing code; 58 target frames is a large visual surface, so PNG verification is sampling plus textual frame agreement.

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
- Session lineage: sessionId=fanout-swe-1796251042223-o8t7c3, parentSessionId=2026-12-02T22:37:15Z, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: spec-folder
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-02T22:39:10Z
<!-- MACHINE-OWNED: END -->
