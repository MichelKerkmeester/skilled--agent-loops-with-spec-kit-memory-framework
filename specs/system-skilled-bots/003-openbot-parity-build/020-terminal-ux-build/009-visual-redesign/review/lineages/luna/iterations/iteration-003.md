# Review Iteration 3: Traceability

## Dispatcher

- Target: `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign`.
- Dimension: traceability. The operator focus addressed here is the child/parent collision and whether the approval and acceptance gates can pass without their required evidence.
- The pre-bound scope excludes sibling and parent code, but the strategy explicitly requests their packet documents as traceability context. Findings remain on the target packet; no sibling or parent code was reviewed.
- `steer.md` was checked before this pass and is absent.

## Files Reviewed

- Target `spec.md`, `goal.md`, and `acceptance-criteria.md`, including the planned Phase 1b parent edits, build order, completion criteria, and approval gate.
- Parent `020-terminal-ux-build/spec.md` and `goal.md`; track `003-openbot-parity-build/decision-record.md` rows Q058 and Q070–Q074.
- Siblings 001–008: each `goal.md`, `spec.md`, and `acceptance-criteria.md`, with attention to the key-map gate, shared UI areas, theme, captures, and child order.
- `review/lineages/luna/review-scope-files.txt` and `review/lineages/luna/deep-review-strategy.md`.

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **Carried forward: AC-005 can clear without checking the stated build-row conditions** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70` -- AC-005 still counts 19 VR headers while stating that every row names files and a test. REQ-005 preserves the VR-18 declined and VR-19 file-only exceptions, which AC-005 neither models nor checks.
   {"type":"claim_adjudication","claim":"AC-005's asserted row completeness is not enforced by its verification and conflicts with REQ-005's explicit test-bearing row set and exceptions.","evidenceRefs":["specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:197","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:138","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:139","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:140"],"counterevidenceSought":"Compared the governing REQ-005 row/test scope and the VR-17 to VR-19 entries against AC-005; its command checks only row headers.","alternativeExplanation":"The word 'test' might mean any row-level verification, with the REQ-005 exceptions understood implicitly; AC-005's count-only command does not encode that interpretation.","finalSeverity":"P1","confidence":0.91,"downgradeTrigger":"Downgrade to P2 if AC-005 states the REQ-005 test-bearing row set and declined/file-only exceptions, and its executable check validates those fields rather than only counting rows."}
   Finding class: correctness.
   Scope proof: the acceptance check, governing requirement, and affected VR rows are in the declared target.
   Affected surface hints: acceptance closure, VR row completeness, test-bearing row set, declined VR-18, file-only VR-19.
   Case: 19 row headers remain while row details or the VR-18 decline status are missing; AC-005 still prints 19.

2. **Carried forward: VR-10 omits the known guard against approving an unseen question** -- `.skilled/crates/bots-tui/src/state.rs:3004` -- OX-06 assigns the visibility guard to VR-10, but the target excludes behavior changes and its panel requirement/test do not specify the guard. The optionless approval branch creates an answer without checking whether the full question is visible; the numbered-pick branch checks `row_shown` at `state.rs:3010`.
   {"type":"claim_adjudication","claim":"The accepted OX-06 safety behavior is assigned to VR-10, but the target excludes behavior changes and its panel requirement/test do not include the guard; the current optionless approval action has no visible-question check.","evidenceRefs":["specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:109","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:131","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:240",".skilled/crates/bots-tui/src/state.rs:3004",".skilled/crates/bots-tui/src/state.rs:3010",".skilled/crates/bots-tui/src/view/overlay.rs:177"],"counterevidenceSought":"Compared OX-06's VR-10 assignment with the visual spec, the formal out-of-scope rule, the VR-10 test row, and the current state handler. Numbered picks check row visibility, but the optionless approve branch has no such check; no VR-10 test names the OX-06 case.","alternativeExplanation":"An event-router guard outside the pre-bound source list might prevent Action::ApproveOnce until the question is fully visible. That would not resolve the plan mismatch: OX-06 assigns the guard to VR-10 while the target explicitly excludes behavior changes and its test row does not prove the guard.","finalSeverity":"P1","confidence":0.89,"downgradeTrigger":"Downgrade or close if the design either reassigns OX-06 to a named packet with an owned acceptance check, or includes a VR-10 acceptance test proving that a five-line 24x8 approval cannot be answered before the final question line is drawn."}
   Finding class: security.
   Scope proof: OX-06, VR-10, terminal-floor rules, and the current answer handler are within the target review boundary; the router was not reviewed.
   Affected surface hints: approval overlay, optionless approval action, 24x8 floor, phone use, VR-10, answer-flow tests.
   Case: a five-line approval question at the 24x8 floor exceeds the visible panel rows; dispatching `ApproveOnce` before the last line appears still creates the answer.

3. **Phase 1b parent updates are absent from the completion oracle** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168` -- The target schedules the 020 parent map, nine-child binding, PD-1 order, shared-file rows, objective, 002 wait, and track decision rows Q075–Q078 for Phase 1b. None of the target acceptance rows or goal criteria verifies that those parent records were updated. The current parent still binds only through child 008 and orders crate work as 020.002–020.007, while target D3 requires 009 before 020.002. Local target validation could pass while the parent order remains authoritative and omits 009.
   {"type":"claim_adjudication","claim":"The target plans parent and decision-record amendments needed to insert 009 before 020.002, but its closure checks do not require those amendments, so the child can close while the parent still omits 009 and preserves the conflicting crate order.","evidenceRefs":["specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:169","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:48","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:66","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:72","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:80","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:86","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:106","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:50","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:75"],"counterevidenceSought":"The target's Phase 1b file list explicitly schedules parent/track amendments, and D3 says the parent PD-1 will state the new order once Phase 1b lands. The local acceptance table and completion criteria contain no check for those edits or Q075–Q078, while the parent currently names only eight children and keeps D4's 002–007 order.","alternativeExplanation":"The coordinator may complete the scheduled Phase 1b edits before opening Phase 3 and record Q075–Q078; the target's local closure gates do not prove that happened.","finalSeverity":"P1","confidence":0.88,"downgradeTrigger":"Add an acceptance/completion check that verifies the parent phase map and goal bind child 009, PD-1 places it before 002, shared-file ownership and 002's wait are amended, and Q075–Q078 are recorded before Phase 3 opens."}
   Finding class: traceability.
   Scope proof: the planned parent edits and local closure gates are in the target; parent goal/spec and decision rows are named integration context.
   Affected surface hints: phase map, child binding, PD-1 crate order, 002 wait, shared-file ownership, Q075–Q078, Phase 3 gate.
   Case: every local acceptance row is marked Met and strict validation passes, but the parent still lists only children 001–008 and keeps 020.002 first; the new child has no authoritative place in the phase order.

4. **AC-006 does not prove the operator approval it requires** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71` -- AC-006 says the `Met` marker follows an AskUserQuestion answer recorded as a Q row, but its verifier checks only the last line of `visual-spec.md`. The target also schedules Q075–Q078 in the track decision record without checking that the approval answer is among them.
   {"type":"claim_adjudication","claim":"The mockup approval gate can satisfy AC-006 by changing the approval marker alone even though the requirement and goal require an operator answer recorded as a Q row.","evidenceRefs":["specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:198","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:53","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:169"],"counterevidenceSought":"REQ-006 and D8 both require AskUserQuestion approval and a Q row, but the executable AC-006 command only reads the approval marker; the decision-record edits are planned for Phase 1b and are not tied to this check.","alternativeExplanation":"The coordinator is instructed to ask the operator and may treat the external response as the trusted gate; the acceptance command does not independently establish that response or its Q-row record.","finalSeverity":"P1","confidence":0.87,"downgradeTrigger":"Make AC-006 verify the recorded operator answer and its matching Q row before accepting the `Met` marker, or name and validate an equivalent durable approval record."}
   Finding class: traceability.
   Scope proof: AC-006, REQ-006, D8, and the planned decision-record updates are all target packet requirements.
   Affected surface hints: AskUserQuestion handoff, visual-spec approval row, Q075–Q078, Phase 3 entry gate.
   Case: the coordinator changes the final line to `| **Approved** | Met |` without an operator answer or Q row; AC-006 still passes because `tail -n 1` sees only the marker.

### P2 Findings

5. **Carried forward: AC-016 does not verify the Orca MIT permission notice** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:81` -- AC-016 checks only for the Orca heading and Lovecast string, not the permission text required by the MIT license and the existing notice convention.
   Finding class: security.
   Scope proof: AC-016 and REQ-016 are in the target; the MIT license and notice-file convention are named integration evidence.
   Affected surface hints: AC-016, REQ-016, VR-01, Orca section in `THIRD_PARTY_NOTICES.md`.
   Case: the Orca notice has its heading and copyright but omits the MIT permission notice; both current AC-016 grep checks pass.

## Traceability Checks

- `spec_code`: partial. Target D3 puts 009 before 020.002, while the current parent PD-1 still orders 020.002–020.007; the target schedules a Phase 1b parent amendment but does not make that amendment a closure gate.
- `checklist_evidence`: fail. AC-006 does not check the Q-row approval evidence it requires, and no acceptance or goal criterion verifies the Phase 1b parent integration edits.
- Sibling cross-check: 001's approved-key-map gate is compatible with D2's no-key-change rule. 008's harness already supports an after set after 020.007, which is compatible with target REQ-014 if the planned 009-before-002 order is adopted.

## Integration Evidence

- `020-terminal-ux-build/goal.md:50` and `spec.md:106` keep the current crate order at 019.003 followed by 020.002–020.007; the binding table at `goal.md:75` ends with 008. Target `spec.md:168–169` names the parent and decision-record edits planned for Phase 1b.
- The track `decision-record.md:106–110` currently records Q070–Q074 for child 008 and capture timing, not the planned Q075–Q078 amendments.
- Sibling 008 `spec.md:183` runs its after-set inventory once 020.007 has merged. Target `spec.md:206` reuses that harness; the target says it will amend the parent order before its Phase 3 build.
- Sibling 001 `goal.md:46–47` keeps key changes behind the approved map; target D2 at `goal.md:47` leaves keys and footer labels unchanged.

## Edge Cases

- The current parent omission is expected before the target's Phase 1b edits; this is not reported as an already-failed parent amendment. The finding is that local closure can pass without proving the promised edit landed.
- The 008 after set and 009 after set share the same harness/output area by design. 008's harness can be run after the redesigned 009 and the later 020.007 children; no independent capture implementation is proposed.
- The image/text comparison for the 58 generated frames remains blocked because the pre-bound scope does not contain their `.txt` or `.png` paths. The current pass uses the in-scope frame manifest only.
- This iteration reviewed packet documents as traceability context only. It did not broaden implementation-code findings to sibling or parent paths.

## Confirmed-Clean Surfaces

- The target does not change `src/keys.rs` or footer labels, matching 001's approval boundary.
- 008 supplies a reusable after-set harness and waits for 020.007; the target's planned early build order allows the harness to capture the final redesigned screens later.
- The target identifies the exact parent and track decision files intended for Phase 1b updates, so the schedule is explicit even though its completion proof is missing.

## Ruled Out

- No direct key-map collision with sibling 001: the redesign keeps the key table and footer labels fixed.
- No dependency cycle between 008 and 009 was established: 008's capture code is already merged, and its after set can run after 009 and 020.007.
- No direct conflict with sibling 002–007 requirements was established by this packet-document pass; detailed code/test touchpoints remain for later correctness and maintainability passes.

## Next Focus

- Dimension: maintainability.
- Focus area: inspect how the VR rows map onto current bots-tui files, tests, shared frame fixtures, and the specified narrow-grid limits; identify avoidable coordination or ownership hazards.
- Reason: traceability surfaced approval and parent-closure gaps; the next pass checks whether the planned per-row changes can be maintained safely within the existing crate and test layout.
- Rotation status: advance to the final configured dimension and keep the full operator focus active.
- Blocked/productive carry-forward: parent decision and sibling packet comparisons were productive; generated M01–M58 assets and `src/event.rs` remain outside the pre-bound scope.
- Required evidence: VR row Files/Breaks/Test entries, current scoped bots-tui view/test surfaces, and relevant sibling file ownership.
- Recovery note: retain the Phase 1b parent-amendment and Q-row approval gaps until the target adds closure evidence.

Review verdict: CONDITIONAL
