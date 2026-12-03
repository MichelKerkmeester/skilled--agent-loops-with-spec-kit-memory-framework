# Deep Review Iteration 001

## Dispatcher

- Target: `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign` (58 pre-bound review paths).
- Executor: inline review pass in this lineage; no nested dispatch.
- Dimension: correctness.
- Operator focus addressed: compared the documented five-row frame geometry and current `bots-tui` band/body calculations; checked the build-row and acceptance/goal assertions; read the text frame manifest and phone behavior rules; identified which requested visual, phone-key, Orca-source, sibling, and parent checks are outside the bound file list. This is a plan review; no implementation is expected yet.
- Setup: session `fanout-luna-1796251042223-o8t7c3`, generation 1, lineage mode `new`, stop policy `max-iterations`.

## Files Reviewed

- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md`: lines 30–42, 78–96, 188–202.
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md`: lines 122–140, 193–213.
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md`: lines 31–33, 64–86.
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md`: lines 44–57, 63–73, 84–106.
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md`: lines 59–125, 215–243, 262–295, 333–359, 483.
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md`: lines 1–115; confirmed 58 frame headers, but not the generated per-frame text or PNG files.
- `.skilled/crates/bots-tui/src/state.rs`: lines 852–859.
- `.skilled/crates/bots-tui/src/view/mod.rs`: lines 80–111.
- `.skilled/crates/bots-tui/src/view/footer.rs`: lines 98–124.
- `.skilled/crates/bots-tui/tests/panes.rs`: lines 292–320.
- Lineage inputs: `review/lineages/luna/review-scope-files.txt`, `review/lineages/luna/deep-review-config.json`, and `review/lineages/luna/deep-review-strategy.md`.

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **AC-005 can clear without checking the stated build-row conditions** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70` -- AC-005 says every VR row names files and a test, but its verification only counts 19 VR rows. REQ-005 scopes `vr_NN_` tests to VR-01–10 and VR-14–16, while the table marks VR-18 declined and VR-19 as a file row (`spec.md:197`, `spec.md:138`, `spec.md:139`, `spec.md:140`). The criterion and the explicit row exceptions do not agree, and the count command cannot establish either files/tests completeness or the declined/file-only exceptions.
   {"type":"claim_adjudication","claim":"AC-005's asserted row completeness is not enforced by its verification and conflicts with REQ-005's explicit test-bearing row set and exceptions.","evidenceRefs":["specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:197","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:138","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:139","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:140"],"counterevidenceSought":"Compared the governing REQ-005 row/test scope and the VR-17 to VR-19 table entries against AC-005's prose and command; no row-content or exception assertion exists in the AC-005 command.","alternativeExplanation":"The word 'test' might mean any row-level verification, with the REQ-005 exceptions understood implicitly; AC-005's count-only command does not encode that interpretation.","finalSeverity":"P1","confidence":0.91,"downgradeTrigger":"Downgrade to P2 if AC-005 states the REQ-005 test-bearing row set and declined/file-only exceptions, and its executable check validates those fields rather than only counting rows."}
   Finding class: correctness.
   Scope proof: both the under-specified acceptance check and the governing build-row requirement are inside the declared target; cited VR rows are the same table governed by REQ-005.
   Affected surface hints: acceptance closure, VR-01–VR-19 row completeness, test-bearing row set, declined VR-18, file-only VR-19.
   Case: an editor can preserve 19 row headers while omitting a row's file/test detail or the VR-18 decline status; AC-005's command still prints 19 and does not prove its Then clause.

### P2 Findings

None.

## Traceability Checks

- `checklist_evidence`: fail for AC-005's stated row-content condition; the count-only verification does not test the condition and conflicts with REQ-005's exceptions.
- Plan-to-code feasibility: partial. The current body calculation and band geometry use seven rows (`state.rs:857-859`, `view/mod.rs:80-111`); VR-02's planned five-row geometry is a direct, buildable adjustment to those existing surfaces. The existing composer thresholds also have focused tests (`tests/panes.rs:292-320`) that the plan lists for updating.
- Visual-frame parity: blocked for generated assets. The bound list contains `frames.md`, not the per-frame `.txt` and `.png` files requested by the operator.

## Integration Evidence

- The plan names the existing layout producers `.skilled/crates/bots-tui/src/state.rs` and `.skilled/crates/bots-tui/src/view/mod.rs`; the five-row change maps to their current `saturating_sub(7)` calculations.
- The plan names `.skilled/crates/bots-tui/tests/panes.rs` for geometry and composer coverage; existing tests encode the current seven-row geometry and explicit composer thresholds, so those are real break surfaces rather than nonexistent targets.
- The phone section cites Orca's keyboard, viewport, and byte behavior, but the bound code list does not include `src/event.rs`, the app's key router. Exact byte-to-action behavior remains unverified in this pass.

## Edge Cases

- The bound scope has 58 entries. It excludes generated M01–M58 `.txt`/`.png` assets and `.skilled/crates/bots-tui/src/event.rs`; therefore the requested frame-by-frame image comparison and independent phone key-byte routing check cannot be completed inside this scope.
- Sibling packets 001–008 and the 020 parent were not inspected in this correctness pass; no sibling compatibility conclusion is claimed yet.
- The AC-005 / REQ-005 disagreement is recorded as a logic-sync conflict and review continues under the dispatcher's instruction.
- No code is built yet, as expected by the design-stage review; missing `vr_NN_` tests and screenshots are not treated as implementation defects.

## Confirmed-Clean Surfaces

- The current crate's minimum-size rule is 24 columns by 8 rows (`state.rs:852-854`), matching the design's stated floor. The planned 24x8 body of three rows follows the five-row chrome rule.
- VR-02 targets the same existing body/bands functions that currently subtract seven rows; no new layout subsystem is required for this change.
- The manifest contains 58 `### MNN` entries, matching the design's stated frame count. This confirms only the manifest count, not the generated frame content or render parity.

## Ruled Out

- No correctness defect was established in the current seven-row geometry itself; the plan explicitly changes that geometry and names the existing producers and tests.
- No implementation is missing at this stage: the packet is waiting for operator design approval before its build phase.
- No P0 safety or data-loss issue was established in the reviewed surfaces.

## Next Focus

- Dimension: security.
- Focus area: brand and license boundaries, third-party attribution order, and whether phone interaction wording introduces any unplanned action surface.
- Reason: correctness pass found one acceptance oracle mismatch; next pass checks the externally sourced material and action constraints.
- Rotation status: rotate to the next configured dimension; continue the operator's seven-part review focus.
- Blocked/productive carry-forward: direct spec-to-source reads were productive; generated-frame inspection and the key-router check remain blocked by the pre-bound scope.
- Required evidence: `visual-spec.md` section 16, `research/claude-code-shapes.md`, the `THIRD_PARTY_NOTICES.md` build-row commitment, and the phone interaction rules with their named Orca source paths.
- Recovery note: if the target scope is not expanded by the dispatcher, keep excluded asset and key-router checks explicitly blocked rather than inferring a pass.

Review verdict: CONDITIONAL
