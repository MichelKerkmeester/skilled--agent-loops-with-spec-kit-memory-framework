---
title: Deep Review Strategy Template
description: Runtime template copied to review/ during initialization to track review progress, dimension coverage, findings, and outcomes across iterations.
trigger_phrases:
  - "deep review strategy template"
  - "review dimension tracking"
  - "exhausted review approaches"
  - "review session tracking"
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - Session Tracking Template

Runtime template copied into the resolved `{artifact_dir}/` during initialization. Tracks review progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep review session. Records which dimensions remain, what was found (P0/P1/P2), what review approaches worked or failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{artifact_dir}/deep-review-strategy.md` and populates Topic, Review Dimensions, Known Context, and Review Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, reviews the assigned dimension/files, updates findings, marks dimensions complete, and sets new Next Focus.
- **Mutability:** Mutable, updated by both orchestrator and agents throughout the session.
- **Protection:** None (shared mutable state). Orchestrator validates consistency on resume.
- **Ownership:** Machine-managed metrics and coverage blocks are wrapped in explicit ownership markers. Human commentary and operator overrides live outside those markers.

---

## 2. TOPIC
Review: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign
Operator focus: Review the terminal redesign design package before the operator approves it. Cover: (1) every VR row is buildable against the bots-tui crate as it is, with the reads, files, tests and key limits it names; (2) the 58 target frames in design/mockups (read the .txt and open the PNGs) agree with visual-spec.md rules, sizes and each other; (3) the conversation text, approval, composer, status and footer read like Claude Code (research/claude-code-shapes.md) with Orca's sidebar, and nothing copies an Anthropic mark; (4) Orca citations against specs/system-skilled-bots/context/orca-main (MIT), lifted parts named for THIRD_PARTY_NOTICES; (5) the Orca phone terminal: grids, key bytes, taps, keyboard; (6) collisions with siblings 001 to 008 of 020 and the parent decisions; (7) acceptance rows and goal criteria can fail. No code is built yet, so judge the plan, not missing code.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
Implementation code is not being built; the existing bots-tui crate is a feasibility baseline for the design plan.

---

## 5. STOP CONDITIONS
Reach iteration 10 without stopping on convergence telemetry. Stop on unrecoverable state corruption or a failed required workflow gate.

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
- P1 (Required): 7
- P2 (Suggestions): 2
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
[First iteration -- populated after iteration 1 completes]
- Cross-checked AC-005 directly against REQ-005 and the VR table; this exposed the exact mismatch in the closure oracle (iteration 1).
- Compared all 20 Orca source paths against the pinned checkout and parsed each text-frame block for product strings; this separated supported source claims from unreviewed raster output (iteration 2).
- Compared the target's Phase 1b parent-edit plan with the live 020 order and checked AC-006's machine proof against its required Q-row approval (iteration 3).
- Mapped the VR rows to the existing theme, layout, wide-grid and PTY test seams; confirmed test-only phone-byte coverage can use the current arbitrary-byte PTY writer (iteration 4).

---

- Compared all 58 frame headers and styled text blocks with the visual-spec index and declared grid dimensions; the text source is internally consistent, while rendered output remains blocked (iteration 5).
- Cross-referenced the portrait, landscape, and bottom-16 phone frames with the visual spec; the scoped text layouts align, while device lift and key routing remain unverified (iteration 6).
- Compared the named Claude Code turn, reply, composer, approval, and hint shapes with the target frames and the retained Orca sidebar; no text-level mismatch was established (iteration 7).
- Compared VR-16 exact-byte cases with every phone action in section 11.3; this exposed a missing explicit Ctrl+L redraw case (iteration 8).
- Compared AC-003 and REQ-003 against the renderer contract and goal checks; the file counts do not prove current PNG provenance or dimensions (iteration 9).
- Cross-referenced AC-017's one-test verifier with VR-15's three planned portrait, landscape, and resize tests (iteration 10).
## 9. WHAT FAILED
[First iteration -- populated after iteration 1 completes]
- Per-frame `.txt` and `.png` cross-check could not run because those generated assets are outside the pre-bound scope (iteration 1).
- The bound code list excludes `src/event.rs`, so byte-to-action routing could not be verified; VR-10's OX-06 approval guard also conflicts with the formal no-behavior-change boundary (iteration 2).
- Parent and track decision edits are named for Phase 1b but have no local closure check, and AC-006's verifier checks the marker without checking the operator's Q-row answer (iteration 3).
- The scoped model does not establish whether the raw status payload contains VR-14's `lastRun` fields; its producer is outside the boundary (iteration 4).

---

- Frame text/rendered PNG agreement and Unicode cell-width behavior remain unverified because generated assets and renderer execution are outside this pass (iteration 5).
- Actual keyboard lift, device redraw, and phone byte-to-action behavior remain unverified because their mobile/router implementations are outside the reviewed source set (iteration 6).
- Rendered visual fidelity remains unverified because generated PNGs were not included in the scope (iteration 7).
- The phone byte-routing implementation remains unverified because its event-router path is outside the bound review list (iteration 8).
- AC-020 and the goal count any Phone check prefix, without enforcing the Gates location or device, grid, and result fields (iteration 9).
- Renderer provenance, PNG dimensions, and a real-phone result remain unverified by the current acceptance commands (iteration 9).
- AC-017 can pass with one matching test even if the remaining VR-15 grid cases have no test (iteration 10).
- The iteration 9 input retained TIMESTAMP_PLACEHOLDER as claimedTimestamp; the append gateway supplied the authoritative projected timestamp, and the projection was not edited directly.
<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### No Anthropic product text or Claude product string was found inside the 58 text-frame blocks. PNG appearance remains unverified. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No Anthropic product text or Claude product string was found inside the 58 text-frame blocks. PNG appearance remains unverified.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No claim is made that the planned VR-15 tests themselves would be incorrect; the finding is limited to the acceptance oracle's one-test threshold. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: No claim is made that the planned VR-15 tests themselves would be incorrect; the finding is limited to the acceptance oracle's one-test threshold.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No correctness defect was established in the current seven-row geometry itself; the plan explicitly changes that geometry and names the existing producers and tests. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No correctness defect was established in the current seven-row geometry itself; the plan explicitly changes that geometry and names the existing producers and tests.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No dependency cycle between 008 and 009 was established: 008's capture code is already merged, and its after set can run after 009 and 020.007. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: No dependency cycle between 008 and 009 was established: 008's capture code is already merged, and its after set can run after 009 and 020.007.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No direct conflict with sibling 002–007 requirements was established by this packet-document pass; detailed code/test touchpoints remain for later correctness and maintainability passes. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: No direct conflict with sibling 002–007 requirements was established by this packet-document pass; detailed code/test touchpoints remain for later correctness and maintainability passes.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No direct key-map collision with sibling 001: the redesign keeps the key table and footer labels fixed. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: No direct key-map collision with sibling 001: the redesign keeps the key table and footer labels fixed.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No evidence establishes that an operator skipped T021; the finding is that its acceptance command cannot prove the check. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: No evidence establishes that an operator skipped T021; the finding is that its acceptance command cannot prove the check.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No evidence in this pass establishes that the current generated PNGs are stale or incorrectly sized; the raster files and renderer implementation are outside the bound scope. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: No evidence in this pass establishes that the current generated PNGs are stale or incorrectly sized; the raster files and renderer implementation are outside the bound scope.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No fourth/fifth selection behavior was inferred from the frames; the target explicitly leaves approval-open key semantics to the established Orca state and 020.001. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: No fourth/fifth selection behavior was inferred from the frames; the target explicitly leaves approval-open key semantics to the established Orca state and 020.001.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No implementation is missing at this stage: the packet is waiting for operator design approval before its build phase. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No implementation is missing at this stage: the packet is waiting for operator design approval before its build phase.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No metadata/index or declared row-count mismatch was found in the in-scope text source. This does not rule out a PNG mismatch because image files were not in the boundary. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: No metadata/index or declared row-count mismatch was found in the in-scope text source. This does not rule out a PNG mismatch because image files were not in the boundary.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No mismatch was observed between the sampled portrait/landscape/keyboard frame compositions and the stated docking/visibility rules. This does not prove that the phone renderer lifts the frame or that byte actions route correctly. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: No mismatch was observed between the sampled portrait/landscape/keyboard frame compositions and the stated docking/visibility rules. This does not prove that the phone renderer lifts the frame or that byte actions route correctly.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No new phone layout defect was established from the section 11.2 text rules. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: No new phone layout defect was established from the section 11.2 text rules.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No new tap or mouse-report action path is added by this design; the phone action limits and the decision to leave mouse mode out are explicit. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No new tap or mouse-report action path is added by this design; the phone action limits and the decision to leave mouse mode out are explicit.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No new violation was inferred from the declined M29 frame. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: No new violation was inferred from the declined M29 frame.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No P0 safety or data-loss issue was established in the reviewed surfaces. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No P0 safety or data-loss issue was established in the reviewed surfaces.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No separate finding was raised for question-mark or slash entry: the general typed-text case may cover those printable keys, and no contradictory evidence was found. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: No separate finding was raised for question-mark or slash entry: the general typed-text case may cover those printable keys, and no contradictory evidence was found.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No stale/missing Orca source path was found in the lifted-parts table. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No stale/missing Orca source path was found in the lifted-parts table.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No text-shape mismatch was established between the named CC references, visual-spec mappings, and the sampled source frames. The unreviewed raster output remains an explicit boundary, not a visual pass. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: No text-shape mismatch was established between the named CC references, visual-spec mappings, and the sampled source frames. The unreviewed raster output remains an explicit boundary, not a visual pass.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No unnecessary new renderer or test framework is required by the mapped rows; existing `theme.rs`, `view/mod.rs`, `tests/panes/wide.rs`, and `tests/pty_smoke.rs` provide the named extension points. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: No unnecessary new renderer or test framework is required by the mapped rows; existing `theme.rs`, `view/mod.rs`, `tests/panes/wide.rs`, and `tests/pty_smoke.rs` provide the named extension points.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The absence of Ctrl+L from the enumerated VR-16 sequence list is a bounded test-coverage gap, not evidence that the current keyboard encoder is wrong. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: The absence of Ctrl+L from the enumerated VR-16 sequence list is a bounded test-coverage gap, not evidence that the current keyboard encoder is wrong.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The one-wave VR-02–04 commit is not treated as an unresolved commit ambiguity because the spec ordering and W4 task both state the same group and reason. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: The one-wave VR-02–04 commit is not treated as an unresolved commit ambiguity because the spec ordering and W4 task both state the same group and reason.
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
[Review angles that were investigated and definitively eliminated -- consolidated from iteration dead-end data]
- [Approach]: [Why ruled out] (iteration N, evidence: [source])

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: correctness.
- Focus area: phase synthesis and terminal-gate evidence for the completed ten-iteration review.
- Reason: iteration 10 reached the configured maximum; workflow requires terminal gates and synthesis.
- Rotation status: final cross-reference complete; no further review iteration.
- Blocked/productive carry-forward: generated PNG/TXT inspection, renderer implementation, and live phone behavior remain outside the bound review list.
- Required evidence: all ten iteration artifacts, the latest registry, and the terminal-gates result.
- Recovery note: record terminal gates, then synthesize with stopReason maxIterationsReached.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT
Initial snapshot: the review scope is pre-bound to 58 existing paths. The review is a plan audit; no implementation is expected. The operator focus also requests PNG/TXT frame inspection and sibling/parent collision checks, so those surfaces will be checked against the bound scope before any conclusion.

### Bounded Context Snapshot

Populate during initialization before the first review dimension runs. Keep this pointer-based and scoped to the declared review target:

- Target pointers: files, specs, symbols, or resource-map entries under review.
- Behavior claims: acceptance criteria, public contracts, or docs to verify.
- Reuse and conventions: existing patterns that define expected implementation shape.
- Review risks and gaps: stale graph or memory caveats, missing files, and out-of-scope areas.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use this snapshot only to seed review dimensions and final traceability.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | [pending/pass/partial/fail/blocked] | [N] | [details] |
| `checklist_evidence` | core | [pending/pass/partial/fail/blocked] | [N] | [details] |
| `skill_agent` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `agent_cross_runtime` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `feature_catalog_code` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `playbook_capability` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
[Per-file coverage state table -- populated from the pre-bound scope]

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/plan.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/implementation-summary.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/evidence/review.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/README.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/design/chat-mockups.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/design/mockups.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/README.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/app.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/keys.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/lib.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/main.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/model.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/state.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/theme.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/view/README.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/view/banner.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/view/footer.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/view/header.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/view/mod.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/view/overlay.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/view/panes.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/src/view/tabs.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/README.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/answer_flow.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/answer_flow/README.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/answer_flow/prompt_list.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/answer_flow/refusal.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/answer_flow/support.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/chat.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/chat/README.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/chat/flow.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/chat/support.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/cli_client.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/end_to_end.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/README.md` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/activity.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/budget.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/chat.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/filter.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/first_run.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/inbox.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/markers.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/reorder.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/routines.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/sanitize.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/states.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/support.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/panes/wide.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | — | — | 0 P0, 0 P1, 0 P2 | not reviewed |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 10
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-luna-1796251042223-o8t7c3, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: spec-folder
- Cross-reference checks: core=spec_code, checklist_evidence; overlay=skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability
- Started: 2026-12-02T22:45:33.000Z
<!-- MACHINE-OWNED: END -->

---

## 17. EXAMPLE (POPULATED)

Reference snippet showing a partially populated strategy file mid-review. Use this as a visual anchor when opening a live strategy doc.

```markdown
## 1. REVIEW CHARTER
- Target: .skilled/skills/system-deep-loop/deep-research (skill, v1.4.0)
- Dimensions: correctness, test-coverage, cross-runtime-parity, observability
- Stop conditions: rolling newInfoRatio < 0.08 for 2 iterations OR all dimensions converged OR max=7 reached
- Success criteria: zero P0 in correctness; test-coverage P0 resolved or deferred with rationale

## 4. NEXT FOCUS
- Dimension: test-coverage
- Files: .skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs, .skilled/skills/system-spec-kit/runtime/cli/tests/deep-research-contract-parity.vitest.ts
- Why: Iteration 2 surfaced a P0 (convergence-path coverage gap); needs a focused follow-up before correctness can terminate PASS.

## 9. COVERAGE MATRIX
| Dimension            | Status     | Iterations touched |
|----------------------|------------|--------------------|
| correctness          | converged  | 1                  |
| test-coverage        | converging | 2, 4               |
| cross-runtime-parity | converging | 3                  |
| observability        | converging | 4                  |
```

