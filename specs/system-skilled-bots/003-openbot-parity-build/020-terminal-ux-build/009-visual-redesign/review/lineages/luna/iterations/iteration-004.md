# Review Iteration 4: Maintainability

## Dispatcher

- Target: `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign`.
- Dimension: maintainability. The operator focus addressed here is whether the VR file/test map fits the current bots-tui layout and whether phone-grid and byte-input tests can extend existing test seams.
- The pre-bound scope is the maximum code boundary. `steer.md` was checked before this pass and is absent.

## Files Reviewed

- Target `spec.md`, `goal.md`, `tasks.md`, `design/visual-spec.md`, and `review/lineages/luna/review-scope-files.txt`.
- `.skilled/crates/bots-tui/src/theme.rs`, `src/model.rs`, `src/state.rs`, `src/view/mod.rs`, and `src/view/panes.rs`.
- `.skilled/crates/bots-tui/tests/panes/wide.rs`, `tests/panes/support.rs`, and `tests/pty_smoke.rs`.
- `review/lineages/luna/deep-review-strategy.md` and the existing findings registry/state for carry-forward.

## Findings - New

No new findings this iteration. The five active findings below carry forward from iterations 1–3.

### P0 Findings

None.

### P1 Findings

1. **Carried forward: AC-005 can clear without checking the stated build-row conditions** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70` -- AC-005 counts 19 VR headers while stating that every row names files and a test. REQ-005 preserves the VR-18 declined and VR-19 file-only exceptions, which AC-005 neither models nor checks.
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

3. **Carried forward: Phase 1b parent updates are absent from the completion oracle** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168` -- The target schedules the 020 parent map, nine-child binding, PD-1 order, shared-file rows, objective, 002 wait, and Q075–Q078 for Phase 1b. No target acceptance row or goal criterion verifies those edits. The current parent still binds through 008 and orders crate work as 020.002–020.007, while target D3 requires 009 before 020.002.
   {"type":"claim_adjudication","claim":"The target plans parent and decision-record amendments needed to insert 009 before 020.002, but its closure checks do not require those amendments, so the child can close while the parent still omits 009 and preserves the conflicting crate order.","evidenceRefs":["specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:169","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:48","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:66","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:72","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:80","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:86","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:106","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:50","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:75"],"counterevidenceSought":"The target Phase 1b file list schedules parent/track amendments, and D3 says the parent PD-1 will state the new order once Phase 1b lands. The local acceptance table and completion criteria contain no check for those edits or Q075–Q078, while the parent currently names only eight children and keeps D4's 002–007 order.","alternativeExplanation":"The coordinator may complete the scheduled Phase 1b edits before opening Phase 3 and record Q075–Q078; the target's local closure gates do not prove that happened.","finalSeverity":"P1","confidence":0.88,"downgradeTrigger":"Add an acceptance/completion check that verifies the parent phase map and goal bind child 009, PD-1 places it before 002, shared-file ownership and 002's wait are amended, and Q075–Q078 are recorded before Phase 3 opens."}
   Finding class: traceability.
   Scope proof: the planned parent edits and local closure gates are in the target; parent goal/spec and decision rows are named integration context.
   Affected surface hints: phase map, child binding, PD-1 crate order, 002 wait, shared-file ownership, Q075–Q078, Phase 3 gate.
   Case: every local acceptance row is marked Met and strict validation passes, but the parent still lists only children 001–008 and keeps 020.002 first; the new child has no authoritative place in the phase order.

4. **Carried forward: AC-006 does not prove the operator approval it requires** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71` -- AC-006 says the `Met` marker follows an AskUserQuestion answer recorded as a Q row, but its verifier checks only the last line of `visual-spec.md`. The target schedules Q075–Q078 without checking that the approval answer is among them.
   {"type":"claim_adjudication","claim":"The mockup approval gate can satisfy AC-006 by changing the approval marker alone even though the requirement and goal require an operator answer recorded as a Q row.","evidenceRefs":["specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:198","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:53","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:169"],"counterevidenceSought":"REQ-006 and D8 require AskUserQuestion approval and a Q row, but AC-006 only reads the approval marker; the decision-record edits are planned for Phase 1b and are not tied to this check.","alternativeExplanation":"The coordinator is instructed to ask the operator and may treat the external response as the trusted gate; the acceptance command does not independently establish that response or its Q-row record.","finalSeverity":"P1","confidence":0.87,"downgradeTrigger":"Make AC-006 verify the recorded operator answer and its matching Q row before accepting the Met marker, or name and validate an equivalent durable approval record."}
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

- `spec_code`: partial. The existing layout, theme and PTY seams align with the planned files/tests, but the status payload source is outside the pre-bound scope and VR-14's `lastRun` input cannot be confirmed here.
- `checklist_evidence`: fail remains active from prior passes; AC-005, AC-006 and AC-016 still have open proof gaps.
- Source/test mapping: the target's rows name the current layout producers and existing pane, wide-grid and PTY test files; no test command was run because this is a plan review.

## Integration Evidence

- `state.rs:857` owns the current seven-row body calculation and the 24x8 floor; `view/mod.rs:13` owns the explicit view modules and `Bands` layout. VR-02 names both current producers, and VR-03/04 name their shared header, tabs, banner and footer surfaces.
- `theme.rs:104` already provides a `Theme` type and colour/glyph structures, so VR-01 can extend the existing theme surface rather than adding a renderer layer.
- `tests/panes/wide.rs:31` already has a reusable body-draw helper for width/row assertions. `tests/pty_smoke.rs:196` writes arbitrary byte sequences through an existing PTY writer, which supports the planned VR-16 test-only change.
- Current `model.rs:45` `StatusRow` contains no `lastRun`; the only model `last_run` is `Routine.last_run` at `model.rs:195`, with `run_id`, `at` and `outcome`. The status-payload producer is not in the supplied scope, so whether its raw JSON contains the three VR-14 fields is unresolved.
- The target's VR-02–04 shared-file wave is repeated in its ordering paragraph and task W4; the implementation sequence is explicitly one commit for that group, followed by the remaining rows.

## Edge Cases

- `src/view/sidebar.rs` is absent at the current base, and the target explicitly labels it new; that is planned work, not a missing implementation defect.
- The production key router `src/event.rs` and the status-payload producer are outside the pre-bound scope. The PTY helper proves a test seam exists, but not that the current key router receives every Orca byte or that the payload contains VR-14's asserted fields.
- The generated M01–M58 `.txt` and `.png` assets remain out of scope, so their geometry and visual agreement remain blocked.
- No tests were run; current code was read only as the feasibility baseline requested by the operator.

## Confirmed-Clean Surfaces

- The planned view changes target existing module seams, layout producers, theme structures, and test harnesses; the sidebar is an explicit new module registered through `view/mod.rs`.
- The 46x36 and 92x12 plan exercises fit existing helpers for pane drawing and arbitrary PTY input; the production byte routing remains unverified.
- The VR-02–04 shared commit is repeated in the spec ordering and task wave, so it is a documented group exception to the per-row sequence.

## Ruled Out

- No unnecessary new renderer or test framework is required by the mapped rows; existing `theme.rs`, `view/mod.rs`, `tests/panes/wide.rs`, and `tests/pty_smoke.rs` provide the named extension points.
- The one-wave VR-02–04 commit is not treated as an unresolved commit ambiguity because the spec ordering and W4 task both state the same group and reason.

## Next Focus

- Dimension: correctness.
- Focus area: cross-reference the 58 in-scope frame text blocks against visual-spec sizes, line grammar, phone grids, and the named conversation/approval shapes; keep raster comparison blocked without the generated PNGs.
- Reason: all configured dimensions are now covered; use the workflow's cross-reference fallback while continuing the max-iteration run and broadening the operator-focus angles.
- Rotation status: configured dimensions complete; this pass begins cross-reference fallback under correctness.
- Blocked/productive carry-forward: view/test mapping was productive; the raw status-payload source, `src/event.rs`, and generated frame assets remain out of scope.
- Required evidence: frames.md blocks, visual-spec sizing and rendering rules, the 24x8 floor, mobile grids, and named Claude Code shape references.
- Recovery note: preserve all active acceptance and approval findings; keep VR-14 payload-field and phone-byte claims unresolved until their producers enter scope.

Review verdict: CONDITIONAL
