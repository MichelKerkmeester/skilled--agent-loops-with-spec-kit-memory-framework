---
title: "Goal: Phase 9: visual-redesign"
description: "This goal states what the visual redesign of phase 20 must deliver, the decisions it freezes and the checks that decide when the operator's approval and the build close it."
trigger_phrases:
  - "visual redesign goal"
  - "phase 20 visual redesign approval"
  - "bots ui redesign goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign"
    last_updated_at: "2026-12-02T13:00:00Z"
    last_updated_by: "020-009-design"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-009-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 9: visual-redesign

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Redesign the look of the bots-ui terminal app toward Orca, with type and conversation text close to Claude Code, in the four areas the operator named and for the Orca mobile app's terminal, approved from rendered mockups before any build, so the screen reads clean, calm and clear without changing a key, as child 009 of phase 20.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The redesign covers the four areas the operator named (Q076), the operator's request to move the look toward Orca, the operator's request that the app works in the Orca mobile app's terminal and the operator's version 3 request that type and conversation text read like Claude Code, and nothing else, as `design/visual-spec.md` states them. |
| D2 | No key change and no binding change: every footer label keeps its text, line and priority. Key changes a phone needs are named for 020.001 in `visual-spec.md` section 11.3. Two operator amendments. One (Q082): VR-10's approve guard changes what `y` does in `src/state.rs`, with no binding change. The other (Q091): test expectations in `src/keys.rs` that follow the body height may change, and no binding, footer label or key behaviour other than the page size changes. |
| D3 | Crate order: after 020.010 cut 1 has merged and before 020.002 (Q077, Q084), per the 020 parent's PD-1. |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file, fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of each design version that goes to the operator, one of the build diff before merge, and a narrow Fable re-review per fix commit, no Opus stand-in, so a Fable limit stops the review and is reported. |
| D6 | Each build row VR-01 to VR-10 has a test named `vr_NN_`, and so do VR-14 to VR-16, each row updates in its own commit exactly the fixtures with their packet copies (PD-11) and the tests its change breaks, VR-02 to VR-04 are one wave in one commit, the crate suite is green through `suite-lock.sh` after each commit, VR-11 is a final sweep with no copy work, VR-18 is declined and not built, VR-19 is a file row with no `vr_` test, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and no Anthropic branding, logo or wording enters the product. The Claude Code shapes of `research/claude-code-shapes.md` are screen shapes only. |
| D8 | Phase 3 opens only when the last line of `design/visual-spec.md` reads `\| **Approved** \| Met \|`, which only the coordinator sets after the operator approves the mockups through AskUserQuestion. |
| D9 | A bots sidebar draws from 132 columns, takes no focus and no key and needs no read the app does not make, so outside Activity its line is a last result in the past with its age (`visual-spec.md` section 6, DV-08). |
| D10 | Each row that lifts a part of Orca names its path (`visual-spec.md` section 16), and VR-01 writes the Orca section of `THIRD_PARTY_NOTICES.md` before any other lifting row. The Orca name, its logo, third-party icons and fonts and every bot-to-bot or run-from-screen surface stay out. |
| D11 | Mouse mode stays out unless the operator approves it (`visual-spec.md` section 11.4), and the mascot of M29 is declined. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md` prints nothing, and the parent amendments are in: `rg -c '^### Q07[5-8]$' specs/system-skilled-bots/003-openbot-parity-build/decision-record.md` prints `4`, and `rg -c '^\| PD-1 \|.*020\.009' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md` prints `1`.
- [x] `Q=$(sed -n 's/^[|] [*][*]Answer[*][*] [|] \(Q[0-9]*\) [|]$/\1/p' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md); test -n "$Q" && rg -q "^### $Q$" specs/system-skilled-bots/003-openbot-parity-build/decision-record.md && tail -n 1 specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md` prints `| **Approved** | Met |`.
- [x] `rg -c 'class="pair( declined| weighed)?"' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/compare.html` prints `58`.
- [x] `for n in 01 02 03 04 05 06 07 08 09 10 14 15 16; do rg -q "fn vr_${n}_" .skilled/crates/bots-tui/src .skilled/crates/bots-tui/tests || echo "no test vr_$n"; done` prints nothing.
- [x] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/evidence/review.md` prints at least `2`, `rg -c '^\| v2 design: .*\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/evidence/review.md` prints at least `1`, `rg -c '^\| v3 design: .*\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/evidence/review.md` prints at least `1` and `rg -c '^\| build: .*\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/evidence/review.md` prints at least `1`.
- [x] `ls specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/captures/after/emulated/*.png | wc -l` prints `87`, and `ls specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/captures/after-phone/*.png | wc -l` prints `14`, and `ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop/*.png | wc -l` prints `87`, and `ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/mobile/*.png | wc -l` prints `14`.
- [ ] `sed -n '/^### Gates$/,/^### /p' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/implementation-summary.md | rg -c '^Phone check: .+, portrait [0-9]+x[0-9]+ and landscape [0-9]+x[0-9]+, (pass|fail)'` prints `1`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign` prints `RESULT: PASSED` |
| Design (Phase 1a) | Done | `design/visual-spec.md` and `design/mockups/` written at `ce58a78e8d9` |
| Design version 2 | Done | `design/visual-spec.md` and `design/mockups/` rewritten toward Orca and for the phone at `5642c84f779` |
| Design review round 1 | Revise | `evidence/review.md`, 5 P1 and 8 P2, each answered in the round 2 design |
| Design review of version 2 | Pass | `evidence/review.md`, revise at `96976382f69` with 4 P1 and 10 P2, pass at `45df5292859` with 4 P2, all four fixed after the pass |
| Design version 3 | Done | `design/visual-spec.md` and `design/mockups/` rewritten toward Claude Code's conversation and SF Mono |
| Design review of version 3, round 1 | Revise | `evidence/review.md`, 3 P1 and 13 P2, each answered and not yet re-read |
| Operator's version 3 words | Recorded | "Fonts used, conversation text ui etc should be similar to claude code still feels bit vinecoded" |
| Operator's answer, 2026-12-02 | Not approved | "Make sure all screenshots are recaptured and we first do 10 iters of deep review using luna max fast and swe 2 max cli devin and cli codex". Mascot: "Leave it out (Recommended)" |
| Deep review of version 3 | Answered | `review/review-report.md`: two lineages, 0 P0, 7 P1 and 11 P2, answered in one round with the eight P2 of the Fable re-read: 17 fixed and one carried, the approve guard of OX-06 (DV-42), which the operator folded into VR-10 at the approval (Q082) |
| Operator approval | Done | 2026-12-03 at 06:03, "Approve, fold guard in" (Q082). The approval line reads Met and the approve guard joins VR-10 |
| Build (Phase 3) | Built, review pending | VR-01 to VR-17 and VR-19 committed one per row, `9cfc4ac56b1` to `f35f360e3b1`. Crate suite 721 passed, 0 failed, 1 ignored. npm 1614 passed. Playbook 58 scenarios, 0 violations. The build review (Z5) and the phone check (T021, not a blocker by Q106) remain |
| Build review and fixes | Pass | Z2 round 1 (Fable, REVISE 0/5/4) and two fix rounds, re-checked by Opus 5.5 medium (round 2 REVISE 0/1/1, round 3 PASS 0/0/0). The Fable 5.2 medium build pass Z5 (`review-020-009-z5-fable.md`, PASS 0/0/1) read `d677c9d5287..2b33559d8cc` at `d60ac19376a`. Its P2, Z5-1, is a Known Limitation |
| Close | Done | Every acceptance row Met except AC-020, Waived by ADR-001 (epic Q106). The phone check criterion stays open with T021 as an operator task |

### Deviations and findings

| Item | Note |
|------|------|
| Every design choice is the orchestrator's | DV-01 to DV-46 in `design/visual-spec.md`, revisable by the operator at the approval |
| Correction: PD-11 stands, a packet copy changes in the same commit as its fixture | The coordinator withdrew the round 1 ruling that VR-11 holds the packet copies. VR-01 to VR-10 update theirs, and VR-11 is a final sweep |
| Amendment by the coordinator: D6 and D11 say the mascot is declined | The operator answered "Leave it out (Recommended)" on 2026-12-02 |
| Operator amendment of 2026-12-03: screenshots split into desktop and mobile (Q090) | The skill folder's set now holds `desktop/` and `mobile/`. The completion criterion that counts the skill's 87 PNGs reads `terminal-screen/desktop/`, where the epic's Q107 ungrouped the former `emulated` subfolder, and it now also counts the 14 phone shots in `terminal-screen/mobile/`, as VR-19 and AC-021 do |
| Operator amendment of 2026-12-03: the page test follows the taller body (Q091) | The operator answered "Update the one test (Recommended)" on 2026-12-03. The page test in `src/keys.rs` follows the taller body, and no binding, footer label or key behaviour other than the page size changes. The REQ-009 check now reads only the lines outside the test module |
| Coordinator ruling of 2026-12-03: the after shots are taken once | Per-row after shots are not taken. 020.008's harness takes the after shots once, at VR-13 (all 87 desktop shots) and VR-17 (the 14 phone shots), which covers every row's After column |
<!-- /ANCHOR:log -->
