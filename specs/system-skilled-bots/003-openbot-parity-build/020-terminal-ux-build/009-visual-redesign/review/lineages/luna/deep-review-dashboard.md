---
title: Deep Review Dashboard
description: Auto-generated reducer view over the review packet.
---

# Deep Review Dashboard - Session Overview

Auto-generated from JSONL state log, iteration files, findings registry, and strategy state. Never manually edited.

<!-- ANCHOR:overview -->
## 1. OVERVIEW

Reducer-generated observability surface for the active review packet.

<!-- /ANCHOR:overview -->
<!-- ANCHOR:status -->
## 2. STATUS
- Review Target: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign (spec-folder)
- Started: 2026-12-02T22:45:33.000Z
- Status: COMPLETE
- Iteration: 10 of 10
- Provisional Verdict: FAIL
- Failed required gates at stop: coverage
- hasSearchDebt: true
- hasAdvisories: false
- Session ID: fanout-luna-1796251042223-o8t7c3
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: maxIterationsReached

<!-- /ANCHOR:status -->
<!-- ANCHOR:dimension-expansion -->
## 2A. DIMENSION EXPANSION
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:dimension-expansion -->
<!-- ANCHOR:findings-summary -->
## 3. FINDINGS SUMMARY

| Severity | Count |
|----------|------:|
| P0 (Blockers) | 0 |
| P1 (Required) | 7 |
| P2 (Suggestions) | 2 |
| Resolved | 0 |

<!-- /ANCHOR:findings-summary -->
<!-- ANCHOR:progress -->
## 4. PROGRESS

| # | Focus | Dimensions | Ratio | P0/P1/P2 | Status |
|---|-------|------------|-------|----------|--------|
| 1 | correctness: plan feasibility, frame geometry, and acceptance behavior across the operator review focus | correctness | 1.00 | 0/1/0 | complete |
| 2 | security: source/license integrity, brand boundary, phone approval action safety, and acceptance evidence across the operator review focus | security | 0.55 | 0/2/1 | complete |
| 3 | traceability: parent/child decision alignment and evidence that approval and completion gates can be enforced | traceability | 0.48 | 0/4/1 | complete |
| 4 | maintainability: map planned VR files and tests to existing bots-tui extension seams and current grid/PTY helpers | maintainability | 0.00 | 0/4/1 | complete |
| 5 | correctness: cross-reference the 58 in-scope frame blocks against visual-spec grid, size index, and declared row counts | correctness | 0.00 | 0/4/1 | complete |
| 6 | correctness: cross-reference phone portrait, landscape, and keyboard-open frame behavior against visual-spec docking and visibility rules | correctness | 0.00 | 0/4/1 | complete |
| 7 | correctness: compare named Claude Code shapes with target conversation, composer, approval, status, footer, and Orca sidebar frames | correctness | 0.00 | 0/4/1 | complete |
| 8 | correctness: cross-reference section 11.3 phone actions with VR-16 exact-byte PTY test coverage | correctness | 0.05 | 0/4/2 | complete |
| 9 | correctness: cross-reference AC-003 and AC-020 verification commands with REQ and goal evidence for rendered mockups and the real-phone check | correctness | 0.31 | 0/6/2 | complete |
| 10 | correctness: cross-reference fallback for AC-017 phone-grid test coverage against VR-15's named tests and section 11.2 | correctness | 0.14 | 0/7/2 | complete |

<!-- /ANCHOR:progress -->
<!-- ANCHOR:dimension-coverage -->
## 5. DIMENSION COVERAGE

| Dimension | Status | Open findings |
|-----------|--------|--------------:|
| correctness | covered | 5 |
| security | covered | 2 |
| traceability | covered | 2 |
| maintainability | covered | 0 |

<!-- /ANCHOR:dimension-coverage -->
<!-- ANCHOR:blocked-stops -->
## 6. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 7. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: none
- graphBlockers: none

<!-- /ANCHOR:graph-convergence -->
<!-- ANCHOR:trend -->
## 8. TREND
- Last 3 ratios: 0.05 -> 0.31 -> 0.14
- convergenceScore: 0.86
- openFindings: 9
- persistentSameSeverity: 5
- severityChanged: 0
- repeatedFindings (deprecated combined bucket): 5

<!-- /ANCHOR:trend -->
<!-- ANCHOR:corruption-warnings -->
## 9. CORRUPTION WARNINGS
No corrupt JSONL lines detected.

<!-- /ANCHOR:corruption-warnings -->
<!-- ANCHOR:search-debt -->
## 10. SEARCH DEBT
- graphCoverageMode: graphless_fallback
- candidateCoverage: covered=14, ruledOut=20, deferred=0, blocked=3

### Search Debt
- iteration 2 phone_byte_action_mismatch (blocked): src/event.rs is outside the pre-bound scope.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/review-scope-files.txt:1
- iteration 4 status_payload_field_provenance (blocked): Cannot confirm whether the external status payload contains lastRun/dispatchedAt/exitReason/exitClass without its producer path.; evidence=.skilled/crates/bots-tui/src/model.rs:22, .skilled/crates/bots-tui/src/model.rs:45, .skilled/crates/bots-tui/src/model.rs:195, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:135
- iteration 5 frame_text_raster_mismatch (blocked): M01–M58 generated .txt/.png outputs and renderer implementation are absent from review scope.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:412, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/review-scope-files.txt:8

### Ruled-Out Candidates
- iteration 1 layout_geometry (ruled_out): Direct reads confirmed a localized, buildable geometry change with an existing test surface.; evidence=.skilled/crates/bots-tui/src/state.rs:857, .skilled/crates/bots-tui/src/view/mod.rs:91
- iteration 2 source_citation_drift (ruled_out): Verified all source paths and used OX identifiers against the target's pinned references.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:17, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:483, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181
- iteration 2 brand_copy_boundary (ruled_out): The product string does not appear in the 58 text-frame blocks; raster marks remain unchecked.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:493, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:13
- iteration 3 phone_key_map_scope_collision (ruled_out): Any phone key changes are explicitly reserved for child 001.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:46, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:47, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:47
- iteration 3 capture_harness_order (ruled_out): 008 owns the capture harness; target REQ-014 calls it after the planned 009-before-002 build sequence.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:183, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:206
- iteration 4 shared_view_file_change_coordination (ruled_out): No additional renderer or test framework is required by the mapped rows.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:122, .skilled/crates/bots-tui/src/theme.rs:104, .skilled/crates/bots-tui/src/view/mod.rs:13, .skilled/crates/bots-tui/src/state.rs:857
- iteration 4 phone_byte_test_seam (ruled_out): VR-16 can add a test-only case using the current writer without adding a harness or dependency.; evidence=.skilled/crates/bots-tui/tests/pty_smoke.rs:196, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137
- iteration 4 row_commit_wave (ruled_out): The specific VR-02–04 exception is repeated with its shared-file rationale; no active commit-plan ambiguity remains.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:122
- iteration 5 frame_grid_geometry (ruled_out): No text-grid geometry mismatch was observed in the scoped frame source; renderer cell-width behavior is not established by this check.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2347
- iteration 5 frame_index_metadata_consistency (ruled_out): No frame-index metadata mismatch was observed.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:416
- iteration 6 phone_frame_grid_visibility (ruled_out): No phone portrait/landscape grid mismatch was observed in the scoped source.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:109, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1630, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1900
- iteration 6 phone_keyboard_bottom_rows (ruled_out): No missing composer/ask/reply content was observed in M52 or M53.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:262, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2101, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2126
- iteration 6 phone_landscape_approval_fit (ruled_out): M47 contains all three reply rows after dropping the separate title.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1984, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:136
- iteration 7 conversation_turn_shape_alignment (ruled_out): No text-level operator/reply/metadata mismatch was observed in M05/M54/M57.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:26, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:205, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2151
- iteration 7 composer_hint_hierarchy (ruled_out): No composer/hint hierarchy mismatch was observed in M12/M17.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:34, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:35, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:506, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:719
- iteration 7 permission_selection_shape (ruled_out): No unframed permission hierarchy defect was observed; no-preselection is named in the design decision.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:36, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:37, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:254, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1046
- iteration 7 orca_sidebar_conversation_separation (ruled_out): No text-level sidebar/conversation collision was observed.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:553, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2249
- iteration 8 phone_printable_key_coverage (ruled_out): No additional printable-key coverage finding is raised.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:311, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137

### Clean Search Proof
- iteration 1 layout_geometry (ruled_out): Direct reads confirmed a localized, buildable geometry change with an existing test surface.; evidence=.skilled/crates/bots-tui/src/state.rs:857, .skilled/crates/bots-tui/src/view/mod.rs:91
- iteration 2 source_citation_drift (ruled_out): Verified all source paths and used OX identifiers against the target's pinned references.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:17, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:483, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181
- iteration 2 brand_copy_boundary (ruled_out): The product string does not appear in the 58 text-frame blocks; raster marks remain unchecked.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:493, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:13
- iteration 3 phone_key_map_scope_collision (ruled_out): Any phone key changes are explicitly reserved for child 001.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:46, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:47, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:47
- iteration 3 capture_harness_order (ruled_out): 008 owns the capture harness; target REQ-014 calls it after the planned 009-before-002 build sequence.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:183, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:206
- iteration 4 shared_view_file_change_coordination (ruled_out): No additional renderer or test framework is required by the mapped rows.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:122, .skilled/crates/bots-tui/src/theme.rs:104, .skilled/crates/bots-tui/src/view/mod.rs:13, .skilled/crates/bots-tui/src/state.rs:857
- iteration 4 phone_byte_test_seam (ruled_out): VR-16 can add a test-only case using the current writer without adding a harness or dependency.; evidence=.skilled/crates/bots-tui/tests/pty_smoke.rs:196, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137
- iteration 4 row_commit_wave (ruled_out): The specific VR-02–04 exception is repeated with its shared-file rationale; no active commit-plan ambiguity remains.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:122
- iteration 5 frame_grid_geometry (ruled_out): No text-grid geometry mismatch was observed in the scoped frame source; renderer cell-width behavior is not established by this check.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2347
- iteration 5 frame_index_metadata_consistency (ruled_out): No frame-index metadata mismatch was observed.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:416
- iteration 6 phone_frame_grid_visibility (ruled_out): No phone portrait/landscape grid mismatch was observed in the scoped source.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:109, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1630, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1900
- iteration 6 phone_keyboard_bottom_rows (ruled_out): No missing composer/ask/reply content was observed in M52 or M53.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:262, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2101, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2126
- iteration 6 phone_landscape_approval_fit (ruled_out): M47 contains all three reply rows after dropping the separate title.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1984, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:136
- iteration 7 conversation_turn_shape_alignment (ruled_out): No text-level operator/reply/metadata mismatch was observed in M05/M54/M57.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:26, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:205, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2151
- iteration 7 composer_hint_hierarchy (ruled_out): No composer/hint hierarchy mismatch was observed in M12/M17.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:34, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:35, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:506, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:719
- iteration 7 permission_selection_shape (ruled_out): No unframed permission hierarchy defect was observed; no-preselection is named in the design decision.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:36, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:37, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:254, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1046
- iteration 7 orca_sidebar_conversation_separation (ruled_out): No text-level sidebar/conversation collision was observed.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:553, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2249
- iteration 8 phone_printable_key_coverage (ruled_out): No additional printable-key coverage finding is raised.; evidence=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:311, specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137

<!-- /ANCHOR:search-debt -->
<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
- Dimension: correctness.
- Focus area: phase synthesis and terminal-gate evidence for the completed ten-iteration review.
- Reason: iteration 10 reached the configured maximum; workflow requires terminal gates and synthesis.
- Rotation status: final cross-reference complete; no further review iteration.
- Blocked/productive carry-forward: generated PNG/TXT inspection, renderer implementation, and live phone behavior remain outside the bound review list.
- Required evidence: all ten iteration artifacts, the latest registry, and the terminal-gates result.
- Recovery note: record terminal gates, then synthesize with stopReason maxIterationsReached.

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 12. ACTIVE RISKS
- 7 active P1 finding(s) — required before release; not a P0 but still blocks PASS.
- 3 search-debt obligation(s) remain deferred or blocked. Verdict is CONDITIONAL until they are covered or ruled out.

<!-- /ANCHOR:active-risks -->
