# Review Iteration 10

## Dispatcher
- Run: fanout-luna-1796251042223-o8t7c3; iteration 10 of 10; mode review; inline executor.
- Target: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign.
- Focus: correctness cross-reference fallback for the phone-grid gate; compare AC-017's verifier with VR-15's named tests and section 11.2 requirements.
- Operator review focus addressed: checked whether the required phone screens, grids, bottom-16 layout, and resize behavior are represented in the acceptance command. No tests or implementation code were run.
- All configured dimensions were already covered; this is the required cross-reference fallback at the max-iteration cap.

## Files Reviewed
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:82-85
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118,136,209
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:92
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:286-294
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/review-scope-files.txt
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/steer.md (absent)
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/deep-review-config.json
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/deep-review-state.jsonl
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/deep-review-findings-registry.json
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/deep-review-strategy.md

## Findings - New
One new gate-related finding was established. Eight prior active findings remain open, so the current active set is seven P1 and two P2.

### P0 Findings
None.

### P1 Findings
1. **AC-005 can clear without checking the stated build-row conditions** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70 -- Active finding carried from an earlier iteration (R1-P1-001).
Finding class: correctness.
Scope proof: The acceptance check, governing requirement, and affected VR rows are inside the declared target.
Affected surface hints: acceptance closure; VR row completeness; test-bearing row set; declined VR-18; file-only VR-19.
Case: 19 row headers remain while row details or the VR-18 decline status are missing; AC-005 still prints 19.
Claim adjudication:
```json
{
  "type": "claim_adjudication",
  "claim": "AC-005's asserted row completeness is not enforced by its verification and conflicts with REQ-005's explicit test-bearing row set and exceptions.",
  "evidenceRefs": [
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:197",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:138",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:139",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:140"
  ],
  "counterevidenceSought": "Compared the governing REQ-005 row/test scope and the VR-17 to VR-19 table entries against AC-005's prose and command; no row-content or exception assertion exists in the AC-005 command.",
  "alternativeExplanation": "The word 'test' might mean any row-level verification, with the REQ-005 exceptions understood implicitly; AC-005's count-only command does not encode that interpretation.",
  "finalSeverity": "P1",
  "confidence": 0.91,
  "downgradeTrigger": "Downgrade to P2 if AC-005 states the REQ-005 test-bearing row set and declined/file-only exceptions, and its executable check validates those fields rather than only counting rows."
}
```

2. **VR-10 omits the known guard against approving an unseen question** -- .skilled/crates/bots-tui/src/state.rs:3004 -- Active finding carried from an earlier iteration (R2-P1-001).
Finding class: security.
Scope proof: OX-06, the VR-10 requirement, terminal-floor rules, and the existing answer handler are all in the declared review target; the Orca license/source checkout is supporting context only.
Affected surface hints: approval overlay; optionless approval action; 24x8 floor; phone use; VR-10; answer-flow tests.
Case: A five-line approval question at the 24x8 floor exceeds the visible panel rows; dispatching ApproveOnce before the last line appears still creates the answer because the branch has no visibility guard.
Claim adjudication:
```json
{
  "type": "claim_adjudication",
  "claim": "The accepted OX-06 safety behavior is assigned to VR-10, but the target excludes behavior changes and its panel requirement/test do not include the guard; the current optionless approval action has no visible-question check.",
  "evidenceRefs": [
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:109",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:131",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:240",
    ".skilled/crates/bots-tui/src/state.rs:3004",
    ".skilled/crates/bots-tui/src/state.rs:3010",
    ".skilled/crates/bots-tui/src/view/overlay.rs:177"
  ],
  "counterevidenceSought": "Compared OX-06's VR-10 assignment with the visual spec, the formal out-of-scope rule, the VR-10 test row, and the current state handler. Numbered picks check row visibility, but the optionless approve branch has no such check; no VR-10 test names the OX-06 case.",
  "alternativeExplanation": "An event-router guard outside the pre-bound source list might prevent Action::ApproveOnce until the question is fully visible. That would not resolve the plan mismatch: OX-06 assigns the guard to VR-10 while the target explicitly excludes behavior changes and its test row does not prove the guard.",
  "finalSeverity": "P1",
  "confidence": 0.89,
  "downgradeTrigger": "Downgrade or close if the design either reassigns OX-06 to a named packet with an owned acceptance check, or includes a VR-10 acceptance test proving that a five-line 24x8 approval cannot be answered before the final question line is drawn."
}
```

3. **Phase 1b parent updates are absent from the completion oracle** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168 -- Active finding carried from an earlier iteration (R3-P1-001).
Finding class: traceability.
Scope proof: The planned parent edits and local closure gates are in the target; parent goal/spec and decision rows are named integration context.
Affected surface hints: phase map; child binding; PD-1 crate order; 002 wait; shared-file ownership; Q075–Q078; Phase 3 gate.
Case: Every local acceptance row is marked Met and strict validation passes, but the parent still lists only children 001–008 and keeps 020.002 first; the new child has no authoritative place in the phase order.
Claim adjudication:
```json
{
  "type": "claim_adjudication",
  "claim": "The target plans parent and decision-record amendments needed to insert 009 before 020.002, but its closure checks do not require those amendments, so the child can close while the parent still omits 009 and preserves the conflicting crate order.",
  "evidenceRefs": [
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:169",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:48",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:66",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:72",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:80",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:86",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:106",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:50",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:75"
  ],
  "counterevidenceSought": "The target Phase 1b file list schedules parent/track amendments, and D3 says the parent PD-1 will state the new order once Phase 1b lands. The local acceptance table and completion criteria contain no check for those edits or Q075–Q078, while the parent currently names only eight children and keeps D4's 002–007 order.",
  "alternativeExplanation": "The coordinator may complete the scheduled Phase 1b edits before opening Phase 3 and record Q075–Q078; the target's local closure gates do not prove that happened.",
  "finalSeverity": "P1",
  "confidence": 0.88,
  "downgradeTrigger": "Add an acceptance/completion check that verifies the parent phase map and goal bind child 009, PD-1 places it before 002, shared-file ownership and 002's wait are amended, and Q075–Q078 are recorded before Phase 3 opens."
}
```

4. **AC-006 does not prove the operator approval it requires** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71 -- Active finding carried from an earlier iteration (R3-P1-002).
Finding class: traceability.
Scope proof: AC-006, REQ-006, D8, and the planned decision-record updates are all target packet requirements.
Affected surface hints: AskUserQuestion handoff; visual-spec approval row; Q075–Q078; Phase 3 entry gate.
Case: The coordinator changes the final line to `| **Approved** | Met |` without an operator answer or Q row; AC-006 still passes because `tail -n 1` sees only the marker.
Claim adjudication:
```json
{
  "type": "claim_adjudication",
  "claim": "The mockup approval gate can satisfy AC-006 by changing the approval marker alone even though the requirement and goal require an operator answer recorded as a Q row.",
  "evidenceRefs": [
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:198",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:53",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:169"
  ],
  "counterevidenceSought": "REQ-006 and D8 require AskUserQuestion approval and a Q row, but AC-006 only reads the approval marker; the decision-record edits are planned for Phase 1b and are not tied to this check.",
  "alternativeExplanation": "The coordinator is instructed to ask the operator and may treat the external response as the trusted gate; the acceptance command does not independently establish that response or its Q-row record.",
  "finalSeverity": "P1",
  "confidence": 0.87,
  "downgradeTrigger": "Make AC-006 verify the recorded operator answer and its matching Q row before accepting the Met marker, or name and validate an equivalent durable approval record."
}
```

5. **AC-003 does not prove the required render output** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:68 -- Active finding carried from an earlier iteration (R9-P1-001).
Finding class: correctness.
Scope proof: AC-003, REQ-003, the visual-spec render contract, and the goal's mockup comparison check are all within the pre-bound target; the renderer implementation and generated raster files are excluded.
Affected surface hints: AC-003; REQ-003; 58 rendered mockups; operator approval; SF Mono Medium 15; frame pixel dimensions.
Case: The folder contains 58 ANSI files and 58 old or manually substituted PNGs with incorrect content or dimensions; AC-003 still passes because it only counts filenames.
Claim adjudication:
```json
{
  "type": "claim_adjudication",
  "claim": "AC-003 can pass with 58 ANSI files and 58 PNGs even when the PNGs are stale, unrelated to the current frame sources, rendered with the wrong settings, or have the wrong pixel dimensions; REQ-003 and the visual spec require current output from the unit renderer at specified settings and dimensions.",
  "evidenceRefs": [
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:68",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:195",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:412",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:69",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:68",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:59",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/plan.md:62"
  ],
  "counterevidenceSought": "The plan and T003 say build.py runs the unit renderer; the implementation summary describes rendered and visually reviewed frames, and AC-004 checks pair count and referenced paths. None of those checks ties each current PNG to its frame source or asserts its dimensions; AC-003 itself checks only .ans and .png counts.",
  "alternativeExplanation": "The normal workflow may run build.py and Fable/operator reviews may notice a stale or wrongly sized PNG. Those activities reduce the chance of a bad artifact but are not encoded in AC-003 or the goal's 58-pair check.",
  "finalSeverity": "P1",
  "confidence": 0.88,
  "downgradeTrigger": "Downgrade if a required acceptance command reruns the renderer from the current frame sources and verifies each PNG against its frame's expected pixel dimensions or equivalent provenance."
}
```

6. **AC-020 can pass without a real-phone check** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:85 -- Active finding carried from an earlier iteration (R9-P1-002).
Finding class: correctness.
Scope proof: AC-020, REQ-020, the goal criterion, and T021's operator phone-check instructions are in the pre-bound target.
Affected surface hints: AC-020; REQ-020; T021; real-phone review; device and grid evidence; operator release gate.
Case: A draft contains the line Phone check: pending outside the Gates section with no device, grid, or result; the prefix count is 1 and both the acceptance and goal checks pass.
Claim adjudication:
```json
{
  "type": "claim_adjudication",
  "claim": "AC-020 and the goal's phone-check criterion count a line prefix but do not establish that it is under the Gates heading or records a device, grid, and result, so the required real-phone review can be skipped while the criterion passes.",
  "evidenceRefs": [
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:85",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:212",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:72",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:97",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/plan.md:164"
  ],
  "counterevidenceSought": "T021 explicitly assigns the real phone inspection to the operator and requires device, grid, and result under Gates; however, AC-020, REQ-020, the plan's gate row, and the goal only count a line beginning Phone check:.",
  "alternativeExplanation": "The coordinator may follow T021 manually and write a complete line, but the acceptance command does not distinguish that evidence from a pending or empty line.",
  "finalSeverity": "P1",
  "confidence": 0.91,
  "downgradeTrigger": "Downgrade if the acceptance and goal checks require exactly one non-pending Phone check row under Gates and validate its device, grid, and result fields."
}
```

7. **AC-017 can pass with only one VR-15 test** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:82 -- New this iteration.
Finding class: correctness.
Scope proof: AC-017, REQ-017, the VR-15 test list, the task verifier, and the phone-grid rules are in the pre-bound target.
Affected surface hints: AC-017; REQ-017; VR-15; portrait bottom 16 rows; landscape 92x12; resize redraw; phone grid tests.
Case: Only vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows exists and passes while the landscape and resize tests are absent; ct vr_15_ still finds one test and AC-017 passes.
Claim adjudication:
```json
{
  "type": "claim_adjudication",
  "claim": "AC-017 verifies only that at least one test matching vr_15_ exists, while VR-15 names three distinct tests for portrait, landscape, and resize redraw; the acceptance check can pass without proving the required view and grid cases are covered.",
  "evidenceRefs": [
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:82",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:136",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:209",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:92",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:288",
    "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:293"
  ],
  "counterevidenceSought": "VR-15 names three test functions and describes the complete matrix; one comprehensive test might cover every required case. However, AC-017 and T115 assert only that the prefix count is at least one, not that all three planned tests or their six-screen/two-grid/bottom-16 assertions exist.",
  "alternativeExplanation": "A single test could contain all required assertions, but the acceptance command cannot distinguish that from a lone portrait test while landscape or resize coverage is absent.",
  "finalSeverity": "P1",
  "confidence": 0.9,
  "downgradeTrigger": "Downgrade if AC-017 requires all three named test functions or otherwise verifies every screen at both grids, bottom-16 content, and resize redraw."
}
```

### P2 Findings
8. **AC-016 does not verify the Orca MIT permission notice** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:81 -- Active finding carried from an earlier iteration (R2-P2-001).
Finding class: security.
Scope proof: AC-016 and REQ-016 are inside the target; the MIT license and notice-file convention are explicitly named integration evidence for this design.
Affected surface hints: AC-016; REQ-016; VR-01; Orca section in THIRD_PARTY_NOTICES.md.
Case: The Orca notice contains its heading and Copyright (c) 2026 Lovecast Inc. but omits the MIT permission notice; both current AC-016 grep checks pass.

9. **VR-16 omits the named Ctrl+L redraw action** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137 -- Active finding carried from an earlier iteration (R8-P2-001).
Finding class: correctness.
Scope proof: The action matrix, VR-16 planned byte list, and REQ-018 are all within the target packet; no input-router path is needed to establish that the planned test case is absent.
Affected surface hints: VR-16; REQ-018; phone key-rail test; Ctrl+L redraw.
Case: An implementation that drops or misroutes Ctrl+L can still pass the listed VR-16 sequences because the planned byte matrix never asserts the redraw action.

## Traceability Checks
- **spec_code — partial (hard):** VR-15's required case matrix is broader than AC-017's one-test minimum; the phone implementation and test bodies are not built or reviewed in this plan audit. Evidence: spec.md:136,209; acceptance-criteria.md:82.
- **checklist_evidence — fail (hard):** AC-017 adds to the active AC-003, AC-005, AC-006, AC-016, and AC-020 verification gaps. Evidence: acceptance-criteria.md:68,70,71,81,82,85; spec.md:136,195,209,212.

## Integration Evidence
- VR-15 names src/view/panes.rs, src/state.rs, and tests/panes/wide.rs. This pass reviewed the planned test contract only; no implementation or test body was in scope as a built deliverable.
- Section 11.2 describes the 46x36 and 92x12 views, portrait bottom 16 rows, and redraw after resize. AC-017's command checks only for at least one matching test.

## Edge Cases
- A single comprehensive test could assert the full matrix. The plan instead names separate portrait, landscape, and resize tests, while both AC-017 and T115 require only one matching test; the gate does not prove which case set ran.
- This final cross-reference fallback was used because all four configured dimensions were already covered; the tenth iteration is required by max-iterations.
- No implementation defect is claimed because the target has not reached build and the relevant test bodies are not yet part of the design plan.

## Confirmed-Clean Surfaces
- VR-15's source plan identifies the exact intended test module and lists separate portrait, landscape, and resize test names.
- The spec keeps the phone screen floor, terminal key map, and feature scope unchanged; this iteration found no new key-byte or viewport-limit collision.

## Ruled Out
- No claim is made that the planned VR-15 tests themselves would be incorrect; the finding is limited to the acceptance oracle's one-test threshold.
- No new phone layout defect was established from the section 11.2 text rules.

## Next Focus
- Dimension: correctness.
- Focus area: phase synthesis and terminal-gate evidence for the completed ten-iteration review.
- Reason: iteration 10 reached the configured maximum; workflow requires terminal gates and synthesis.
- Rotation status: final cross-reference complete; no further review iteration.
- Blocked/productive carry-forward: generated PNG/TXT inspection, renderer implementation, and live phone behavior remain outside the bound review list.
- Required evidence: all ten iteration artifacts, the latest registry, and the terminal-gates result.
- Recovery note: record terminal gates, then synthesize with stopReason maxIterationsReached.

Review verdict: CONDITIONAL
