# Deep Review Iteration 002

## Dispatcher

- Target: `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign` (58 pre-bound review paths).
- Executor: inline review pass in this lineage; no nested dispatch.
- Dimension: security.
- Operator focus addressed: checked the Orca source and MIT pin, attribution plan, brand boundaries in the text-frame blocks, phone action limits, approval rendering at the terminal floor, and the acceptance gate for third-party notices. Carried forward the AC-005 issue. Generated PNG/TXT inspection and sibling/parent collision checks remain incomplete because those paths are outside this pass's pre-bound scope.
- Setup: session `fanout-luna-1796251042223-o8t7c3`, generation 1, lineage mode `new`, stop policy `max-iterations`.

## Files Reviewed

- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md`: lines 109, 131, 137, 148–156, 197, 208.
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md`: lines 80–82.
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md`: lines 17, 238–241, 298–329, 333–345, 477–493.
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md`: lines 13, 17–20, 24–43.
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md`: lines 176, 181–182, 187–188, 190, 193–195.
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md`: line 493 and all 58 fenced frame text blocks.
- `.skilled/crates/bots-tui/src/state.rs`: lines 2996–3019.
- `.skilled/crates/bots-tui/src/view/overlay.rs`: lines 163–178.
- `specs/system-skilled-bots/context/orca-main/LICENSE`: lines 1–13; checkout HEAD `5c723d9c7a6fa450a5903b1e208f5f2cf89199fe`.
- `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`: line 5 and lines 15–38.
- Lineage inputs: `review/lineages/luna/review-scope-files.txt`, `review/lineages/luna/deep-review-config.json`, and `review/lineages/luna/deep-review-strategy.md`.

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **Carried forward: AC-005 can clear without checking the stated build-row conditions** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70` -- AC-005 still says each VR row names files and a test, while its command only counts 19 row headers; REQ-005 and VR-18/VR-19 preserve explicit exceptions (`spec.md:197`, `spec.md:138-140`).
   {"type":"claim_adjudication","claim":"AC-005's asserted row completeness is not enforced by its verification and conflicts with REQ-005's explicit test-bearing row set and exceptions.","evidenceRefs":["specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:197","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:138","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:139","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:140"],"counterevidenceSought":"Compared the governing REQ-005 row/test scope and the VR-17 to VR-19 table entries against AC-005's prose and command; no row-content or exception assertion exists in the AC-005 command.","alternativeExplanation":"The word 'test' might mean any row-level verification, with the REQ-005 exceptions understood implicitly; AC-005's count-only command does not encode that interpretation.","finalSeverity":"P1","confidence":0.91,"downgradeTrigger":"Downgrade to P2 if AC-005 states the REQ-005 test-bearing row set and declined/file-only exceptions, and its executable check validates those fields rather than only counting rows."}
   Finding class: correctness.
   Scope proof: the acceptance check, governing requirement, and affected VR rows are inside the declared target.
   Affected surface hints: acceptance closure, VR row completeness, test-bearing row set, declined VR-18, file-only VR-19.
   Case: 19 row headers remain while row details or the VR-18 decline status are missing; AC-005 still prints 19.

2. **VR-10 omits the known guard against approving an unseen question** -- `.skilled/crates/bots-tui/src/state.rs:3004` -- Orca finding OX-06 assigns VR-10 a rule that approval does nothing until the whole question has been drawn (`research/research.md:181`). The target's 24x8 floor leaves three body rows (`visual-spec.md:117`); VR-10 removes framing at this size but never specifies or tests that guard (`visual-spec.md:240`, `spec.md:131`). The current optionless approval branch creates an answer without checking which question lines are visible; only numbered row picks use `row_shown` (`state.rs:3004`, `state.rs:3010`).
   {"type":"claim_adjudication","claim":"The accepted OX-06 safety behavior is assigned to VR-10, but the target excludes behavior changes and its panel requirement/test do not include the guard; the current optionless approval action has no visible-question check.","evidenceRefs":["specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:109","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:131","specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:240",".skilled/crates/bots-tui/src/state.rs:3004",".skilled/crates/bots-tui/src/state.rs:3010",".skilled/crates/bots-tui/src/view/overlay.rs:177"],"counterevidenceSought":"Compared OX-06's VR-10 assignment with the visual spec, the formal out-of-scope rule, the VR-10 test row, and the current state handler. Numbered picks check row visibility, but the optionless approve branch has no such check; no VR-10 test names the OX-06 case.","alternativeExplanation":"An event-router guard outside the pre-bound source list might prevent Action::ApproveOnce until the question is fully visible. That would not resolve the plan mismatch: OX-06 assigns the guard to VR-10 while the target explicitly excludes behavior changes and its test row does not prove the guard.","finalSeverity":"P1","confidence":0.89,"downgradeTrigger":"Downgrade or close if the design either reassigns OX-06 to a named packet with an owned acceptance check, or includes a VR-10 acceptance test proving that a five-line 24x8 approval cannot be answered before the final question line is drawn."}
   Finding class: security.
   Scope proof: OX-06, the VR-10 requirement, terminal-floor rules, and the existing answer handler are all in the declared review target; the Orca license/source checkout is supporting context only.
   Affected surface hints: approval overlay, optionless approval action, 24x8 floor, phone use, VR-10, answer-flow tests.
   Case: a five-line approval question at the 24x8 floor exceeds the visible panel rows; dispatching `ApproveOnce` before the last line appears still creates the answer because the branch has no visibility guard.

### P2 Findings

3. **AC-016 does not verify the Orca MIT permission notice** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:81` -- AC-016 checks only for `## Orca` and a `Lovecast` string. The referenced MIT license requires the copyright and permission notice in copies or substantial portions (`LICENSE:12-13`), and the existing notice-file convention says the full license text appears at its first source entry (`THIRD_PARTY_NOTICES.md:5`). A heading plus copyright could satisfy AC-016 while omitting the permission text.
   Finding class: security.
   Scope proof: AC-016 and REQ-016 are inside the target; the MIT license and notice-file convention are explicitly named integration evidence for this design.
   Affected surface hints: AC-016, REQ-016, VR-01, Orca section in THIRD_PARTY_NOTICES.md.
   Case: the Orca notice contains its heading and `Copyright (c) 2026 Lovecast Inc.` but omits the MIT permission notice; both current AC-016 grep checks pass.

## Traceability Checks

- `spec_code`: partial. The build is not expected yet, but OX-06's answer-visibility guard is assigned to VR-10 while the formal target scope excludes behavior changes; the current answer handler has no guard on its optionless branch.
- `checklist_evidence`: fail for AC-016. The criterion checks section/copyright presence but not the permission text the referenced MIT license and notice-file convention require.
- Source citation integrity: pass for the checked Orca references. All 20 source paths in visual-spec section 16 resolve at the pinned commit, and every used OX ID has a row in `research/research.md`.
- Brand boundary: text-only check passed for all 58 frame blocks; none contains `Claude` or `Anthropic`. This does not establish visual-logo absence in the unreviewed PNGs.

## Integration Evidence

- `specs/system-skilled-bots/context/orca-main` is at the full commit named by `visual-spec.md:17`; its `LICENSE` identifies MIT and Lovecast, and its hue values at `mobile/src/theme/mobile-theme.ts:165-173` match the design citations.
- The 20 source paths listed for lifted Orca parts in `visual-spec.md:483-491` all exist at that commit. The referenced OX IDs used by the target also resolve to rows in `research/research.md`.
- The current `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` overview says the first entry for a source carries the full license text. The Orca entry is not present yet, consistent with the planned VR-01 build row.
- `.skilled/crates/bots-tui/src/state.rs:3004` dispatches an optionless approval answer without a visibility check; the adjacent numbered-pick path checks `row_shown` at line 3010. `.skilled/crates/bots-tui/src/view/overlay.rs:164-178` derives the visible content room from the body size.

## Edge Cases

- `LOGIC-SYNC REQUIRED: research/research.md:181 assigns OX-06's approval visibility guard to VR-10, while spec.md:109 excludes behavior changes and spec.md:131 / visual-spec.md:240 do not specify or test the guard. The dispatcher directs this lineage to record the conflict and continue.`
- The operator's frame image/text comparison remains blocked: only `design/mockups/frames.md` is pre-bound, not the generated M01–M58 `.txt` and `.png` files. The text blocks contain no Claude/Anthropic product strings, but visual marks cannot be checked.
- `.skilled/crates/bots-tui/src/event.rs` remains outside the pre-bound scope, so exact phone byte-to-action routing is still unverified.
- Sibling packets 001–008 and the 020 parent decision record have not been read in this security pass; no cross-packet compatibility conclusion is claimed.
- The Orca notice's current absence is expected before VR-01; the finding is that its acceptance proof is too weak, not that the build has not yet written it.
- No code is built yet, as expected by the design-stage review; missing future tests and screenshots are not themselves implementation defects.

## Confirmed-Clean Surfaces

- All 20 Orca paths named for lifted parts resolve at `5c723d9c7a6fa450a5903b1e208f5f2cf89199fe`, the exact commit pinned by the target.
- All OX identifiers used in the target design have matching rows in `research/research.md`.
- The 58 fenced text frames contain no `Claude` or `Anthropic` product strings; the design and decision text explicitly prohibit product name/logo/wording in the frames.
- The phone interaction plan retains existing keys, leaves mouse mode out absent operator approval, and describes the two-press Ctrl+C exit guard; no new run-from-screen action is introduced in the reviewed plan text.

## Ruled Out

- No stale/missing Orca source path was found in the lifted-parts table.
- No Anthropic product text or Claude product string was found inside the 58 text-frame blocks. PNG appearance remains unverified.
- No new tap or mouse-report action path is added by this design; the phone action limits and the decision to leave mouse mode out are explicit.

## Next Focus

- Dimension: traceability.
- Focus area: compare this packet's approval, parent amendments, build order, acceptance rows, and goal criteria with siblings 001–008 and the 020 parent decisions.
- Reason: security review found an unresolved VR-10/OX-06 behavior conflict and an under-specified MIT notice gate.
- Rotation status: rotate to the next configured dimension; continue the full operator focus.
- Blocked/productive carry-forward: pinned-source and citation checks were productive; sibling/parent decisions and generated frame assets remain unreviewed or out of scope.
- Required evidence: sibling 001–008 specs and decision records, 020 parent decisions, current `goal.md`/acceptance rows, and any scoped packet-copy paths named by PD-11.
- Recovery note: preserve the recorded OX-06 logic-sync conflict until a named packet or an explicit design amendment resolves it.

Review verdict: CONDITIONAL
