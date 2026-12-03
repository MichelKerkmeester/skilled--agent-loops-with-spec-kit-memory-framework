---
title: "Goal: Phase 1: key-map-delta"
description: "This goal states what the key-map delta of phase 20 must deliver, the decisions it freezes and the checks that decide when the operator's approval closes it."
trigger_phrases:
  - "key map delta goal"
  - "phase 20 key map approval"
  - "terminal key map delta"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta"
    last_updated_at: "2026-12-03T09:00:00Z"
    last_updated_by: "020-001-close"
    recent_action: "Recorded the operator approval Q086 to Q089 and closed the unit"
    next_safe_action: "Coordinator merges the unit, the key-changing children may open on the approved delta"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-001-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 1: key-map-delta

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Write the key-map delta for the 16 key-changing rows of the terminal UX research, name the approved rulings it reverses and stop at the operator's approval, so no key-changing child of phase 20 opens on a key the operator has not seen, as child 001 of phase 20.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The delta covers the 16 key-changing rows of research.md section 7 and the five phone items 020.009 named for it (PH-01 to PH-05), and nothing else, and the child opens only on the waits of section 5 of the design sheet, which is D2 of the phase. |
| D2 | It adds no key to the product. A key-changing child binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. The operator approves row by row, and a struck row is listed on the approval record's `Struck rows:` line (PD-17). |
| D3 | Crate order: one crate unit at a time: 019.003, then 020.010 cut 1, then the 020.009 build, then 020.002 to 020.007, then 020.010 cut 2 (Q084, Q085). This child writes no crate file, so the order binds it only as a wait. |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the delta before the approval handoff and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios. This child changes no behaviour, so it adds no test and leaves the gate it found. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `rg -o 'TX-[0-9]{2}' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md | sort -u | tr '\n' ' '` prints `TX-02 TX-03 TX-05 TX-06 TX-11 TX-12 TX-13 TX-15 TX-16 TX-17 TX-18 TX-19 TX-24 TX-26 TX-27 TX-28 `.
- [x] `tail -n 1 specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `| **Approved** | Met |`.
- [x] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/evidence/review.md` prints nothing.
- [x] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta` prints `RESULT: PASSED` |
| Design | Done, awaiting review and approval | `design/key-map.md` and `design/approval-question.md` written on base `f5bc7034bd4`. The approval line reads `\| **Approved** \| Pending \|` |
| Design review r1 | Fixed | Fable medium REVISE with 0 P0, 3 P1 and 10 P2. F1 to F13 are fixed: PH-03 is a draft guard, question 1 names where `Shift+Enter` and `Alt+Enter` still send, K1 is two options of question 2, K2 is decided and ADR-006 records the first reply with its reopen condition |
| Design re-checks r2 and r3 | Done | r2 at `bfb386da517`: Fable medium revise with 0 P0, 2 P1 and 6 P2, fixed at `8df940e8af0`. r3 at `8df940e8af0`: Fable medium pass with 0 P0, 0 P1 and 2 P2. R1 fixed at the close, R2 settled by Q087. Rows in `evidence/review.md` |
| Operator approval | Done | 2026-12-03, all four questions approved with no strike: Q086 to Q089 of the 003 `decision-record.md`. K1 decided as search `Esc` first. ADR-006 stands. The last line of the delta reads `\| **Approved** \| Met \|` |
| Close | Done | Every acceptance row Met. Validate strict on this folder prints `RESULT: PASSED`. All five criteria above hold |

### Deviations and findings

| Item | Note |
|------|------|
| PD-1 serial crate | The coordinator's revisable choice, as PD-1 in the PD table of ../spec.md states it. |
| PD-2 lift targets | The coordinator's revisable choice, as PD-2 in the PD table of ../spec.md states it. |
| PD-3 in-crate renderers | The coordinator's revisable choice, as PD-3 in the PD table of ../spec.md states it. |
| PD-4 flag names | The coordinator's revisable choice, as PD-4 in the PD table of ../spec.md states it. |
| PD-5 theme values | The coordinator's revisable choice, as PD-5 in the PD table of ../spec.md states it. |
| PD-6 detail and back keys | The coordinator's revisable choice, as PD-6 in the PD table of ../spec.md states it. |
| PD-8 paste chip | The coordinator's revisable choice, as PD-8 in the PD table of ../spec.md states it. |
| PD-9 file list | The coordinator's revisable choice, as PD-9 in the PD table of ../spec.md states it. |
| PD-12 test names | The coordinator's revisable choice, as PD-12 in the PD table of ../spec.md states it. |
| A1 scope amended | D1 now covers the five phone items 020.009 named for this delta, bound by the operator's requirement of 2026-12-02: "Our app should also work seamlessly when opened as terminal in orca mobile app". ADR-001 of decision-record.md |
| A2 crate order amended | D3 now reads 019.003, 020.010 cut 1, the 020.009 build, 020.002 to 020.007, then 020.010 cut 2 (Q084, Q085). ADR-002 |
| A3 approve guard | Built in 020.009's VR-10 by the operator's answer Q082, so the delta lists it as made and gives it no row. ADR-003 |
| A4 reviews | The full review and the narrow re-reviews are Fable 5.2 medium, because D5 names Fable. The coordinator dispatches them. ADR-004 |
| A5 executor and wording | Workers ran on cli-pi because vibe-worker.sh reads the keychain. The approval line reads Pending and `Struck rows:` is empty until the operator answers, and the answer takes the next free Q id. ADR-005 |
| A6 PH-03 draft guard | The coordinator's ruling on review r1 F1 replaced the burst trigger: `Up` and `Down` walk the history only in an empty composer or an unedited recalled line. In `chat` typing `Esc` leaves and keeps the draft (AM:122), so the design names `Ctrl+U` and `Down` past the newest line as the ways to clear a recalled line, in place of the ruling's `Esc` |
| A7 row-level strike | A partial strike of a group arrives as the question's `Other` answer naming the row ids, because a group of up to nine rows cannot carry an option per row within four options |
| A8 parent lines | The coordinator authorized two lines of the 020 parent `spec.md` in this unit's commit: PD-17 now holds an empty `Struck rows:` line until the operator answers, as ADR-005 says, and PD-12 also names the `ph_NN_` prefix of the phone rows' tests |
| A9 close parent lines | At the close the coordinator authorized three more lines of the 020 parent `spec.md`, 85, 141 and 202, so each line that cites PD-12 also names `ph_NN_` (review r3 R1) |
<!-- /ANCHOR:log -->
