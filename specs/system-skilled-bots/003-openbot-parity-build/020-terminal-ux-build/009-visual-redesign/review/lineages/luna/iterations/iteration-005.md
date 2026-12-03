# Review Iteration 5

## Dispatcher
- Run: fanout-luna-1796251042223-o8t7c3; iteration 5 of 10; mode review; inline executor.
- Target: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md.
- Focus: correctness cross-reference of the 58 in-scope frame blocks against the visual spec's grid, size index, and declared row counts.
- Operator review focus addressed: compared all frame headers and text grids in frames.md with visual-spec.md. The generated PNG/.txt output and visual appearance remain outside the pre-bound scope.

## Files Reviewed
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/review-scope-files.txt:8 — confirms the frame source is in scope and generated render outputs are omitted.
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9,2347 — frame headers and M01–M58 text blocks.
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:105,416 — grid rules and frame index.
- Lineage steer.md — absent at this iteration.

## Findings - New
No new finding was established. The active findings below remain open and keep the verdict conditional.

### P0 Findings
None.

### P1 Findings
1. **AC-005 can clear without checking the stated build-row conditions** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70 -- Active finding carried from an earlier iteration.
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

2. **VR-10 omits the known guard against approving an unseen question** -- .skilled/crates/bots-tui/src/state.rs:3004 -- Active finding carried from an earlier iteration.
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

3. **Phase 1b parent updates are absent from the completion oracle** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168 -- Active finding carried from an earlier iteration.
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

4. **AC-006 does not prove the operator approval it requires** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71 -- Active finding carried from an earlier iteration.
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


### P2 Findings
5. **AC-016 does not verify the Orca MIT permission notice** -- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:81 -- Active finding carried from an earlier iteration.
Finding class: security.
Scope proof: AC-016 and REQ-016 are inside the target; the MIT license and notice-file convention are explicitly named integration evidence for this design.
Affected surface hints: AC-016; REQ-016; VR-01; Orca section in THIRD_PARTY_NOTICES.md.
Case: The Orca notice contains its heading and Copyright (c) 2026 Lovecast Inc. but omits the MIT permission notice; both current AC-016 grep checks pass.


## Traceability Checks
- **spec_code — partial (hard):** 58 text-frame headers and the visual-spec index agree by ID, name, columns, and rows; generated render output is not in the supplied scope. Evidence: frames.md:9,2347; visual-spec.md:105,416; review-scope-files.txt:8.
- **checklist_evidence — fail (hard):** carried gaps remain at AC-005, AC-006, and AC-016; this frame-geometry pass does not close them. Evidence: acceptance-criteria.md:70,71,81.

## Integration Evidence
- No command, workflow, caller, skill, MCP/code tool, or runtime mirror was reviewed in this pass. The visual spec names a renderer pipeline at visual-spec.md:412, but its implementation and emitted images are outside this review pass.

## Edge Cases
- Frame blocks are a styled-text DSL: grid width was assessed after stripping style delimiters, and row count was checked against each header. This does not independently validate Unicode cell width or renderer behavior.
- M29 is explicitly declined in frames.md:1280; its presence in the design source is not a build requirement.
- The operator requested PNG/TXT inspection, but those generated files are absent from review-scope-files.txt:8; raster/text-render pairing stays blocked rather than treated as a pass.

## Confirmed-Clean Surfaces
- The scoped source contains 58 unique fenced IDs, M01–M58; each block has the declared number of rows and no text width beyond its header columns after style-markup removal.
- The 58 visual-spec index rows match the corresponding frame ID, name, and dimensions. Observed size groups include 24x8, 46x36, 46x16, 92x12, 80x24, 100x30, 120x40, 132x40, and 140x40.
- The visual-spec band table assigns the 24x8 floor three to five body rows, 46x36 twenty-eight body rows, and 92x12 four body rows; the frames remain at those declared full-terminal heights.

## Ruled Out
- No metadata/index or declared row-count mismatch was found in the in-scope text source. This does not rule out a PNG mismatch because image files were not in the boundary.
- No new violation was inferred from the declined M29 frame.

## Next Focus
- Dimension: correctness.
- Focus area: cross-reference phone portrait, landscape, and keyboard-open frame behavior against the visual-spec docking and visibility rules, using only in-scope test/layout surfaces; keep byte-to-action routing blocked because src/event.rs is outside scope.
- Reason: all configured dimensions are complete; continue the required max-iteration run by broadening the phone interaction angle.
- Rotation status: correctness cross-reference fallback, second focused pass.
- Blocked/productive carry-forward: frame metadata was productive; PNG appearance, rendered Unicode-cell behavior, and src/event.rs routing remain unverified.
- Required evidence: visual-spec.md sections 5 and 11.3–11.5, frames M37–M53, VR-16/test seam, and review-scope-files.txt.
- Recovery note: retain all active findings; do not retry exhausted brand-string, geometry, or framework approaches without contradictory evidence.

Review verdict: CONDITIONAL
