---
title: "Goal: Phase 12: channel-messages"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "channel messages goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages"
    last_updated_at: "2026-11-29T18:41:07Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-012"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 12: channel-messages

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** WhatsApp knows its window, an answered prompt says so in place, and one Slack thread holds a run, as phase 12 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The last inbound instant is recorded per WhatsApp chat. A send outside 24 hours ends `failed` with `whatsapp-window-closed` before any network call. A template fallback is not built. |
| D2 | Slack and Telegram declare `edit: true`. A prompt is rewritten on any answer, a terminal answer included. |
| D3 | The first Slack message's `ts` is stored per run, and later messages of that run carry it as `thread_ts`. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in IO-28 IO-27 IO-38; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(IO-28|IO-27|IO-38) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Met | 018.017, 018.007 and 018.008 merged before open. 018.011 merged as `6ea1189a742`, which the worktree took in as `b3213979fc4`, so the surface set reached this unit and T005 and T006 ran |
| Build | Done | T000 to T006 and Z1 to Z5 are built. The Opus high pre-review's five findings, Z2 round one's seven (Fable medium, revise, 1 P1 and 6 P2) and round two's two (Opus high, revise, 1 P1 and 1 P2) are each fixed in their own commit with a revert proof or a killed mutant. Round three, the narrow Opus high re-review of `6157db8d3cb`, passed with 0 findings. `npm test` through `suite-lock.sh` exits 0 with 67 files and 1291 tests, typecheck exits 0, the child-write bar prints `2` and the playbook passes 58/0 |
| Acceptance criteria | Met | All 11 rows read `Met` with the evidence observed at the close |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| The review pass is an Opus high row under Q049 | The pre-review ran on Opus 5.5 high because Fable was out, and the round two and three re-reviews ran on Opus 5.5 high under the operator's review split, which keeps Fable for the full Z2. Criterion 5 accepts a Fable medium or an Opus high pass row, and AC-009 and S6 in tasks.md now read the same way |
<!-- /ANCHOR:log -->
