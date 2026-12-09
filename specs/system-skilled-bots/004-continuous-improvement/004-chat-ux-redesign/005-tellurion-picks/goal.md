---
title: "Goal: Tellurion picks: six terminal UI and UX improvements for the bots screen"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks"
    last_updated_at: "2026-12-08T10:40:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Ask the operator for the yes before the push to main"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-tellurion-picks"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Tellurion picks: six terminal UI and UX improvements for the bots screen

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** An operator glancing at the bots screen can tell how long each run has worked, whether it is still alive, what waits on them and what to do about a failure, using only data the screen already reads.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The JSON payloads, the `bots` CLI and the runtime stay as they are, except the `bots ui` window choice in phase 004. Each pick reads fields the screen already receives. |
| D2 | Tellurion's code is not copied, because it is AGPL-3.0. Only its patterns are taken. |
| D3 | Picks 1 and 2 sit in phase 001, picks 3 and 6 in phase 002, picks 4 and 5 in phase 003, and the launch default in phase 004. |
| D4 | The push to main waits for the operator's yes in the moment. No earlier approval and no child goal answers it. |
| D5 | Each phase passes its own strict validation before the next phase begins. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001-working-run-state | `001-working-run-state/goal.md` |
| 002-menu-and-failure-draft | `002-menu-and-failure-draft/goal.md` |
| 003-focus-and-health-page | `003-focus-and-health-page/goal.md` |
| 004-terminal-agnostic-launch | `004-terminal-agnostic-launch/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs` prints `RESULT: PASSED` for `specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks` and for each of its four phase children.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks --recursive --strict` prints `RESULT: PASSED`.
- [x] `rg -n '^- \[ \]'` over the `goal.md` file of each of the four phase children prints nothing.
- [x] `node .skilled/hooks/goal/bin/goal.cjs packet specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks --workspace "$PWD"` prints `packet_budget=ok`.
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
| Phase map and phase folders match by name | Done | The map and the direct phase folders both name 001-working-run-state, 002-menu-and-failure-draft, 003-focus-and-health-page and 004-terminal-agnostic-launch. |
| Each phase child passes the checker | Done | `check-goal.cjs` printed `RESULT: PASSED (5/5 checks)` for 001, 002, 003 and 004 on 2026-12-08. |
| Recursive strict validation of this packet | Done | `validate.sh` with `--strict --recursive` printed `RESULT: PASSED` for this packet and for each of its four phase children, exit 0. |
| Push to main | Waiting | Waits for the operator's yes in the moment (decision D4). Nothing is pushed. |

### Deviations and findings

| Item | Note |
|------|------|
| Phase map status is stale | The Phase Documentation Map in `spec.md` marks all four phases Pending. Each child `spec.md` says Complete. This goal does not edit `spec.md`. |
| Phase 003 review gate record conflicts | The phase 003 goal records that its acceptance file and its implementation summary disagree about whether the review gate ran. The phase 003 to 004 handoff in `spec.md` needs that gate, so the operator must settle it first. |
<!-- /ANCHOR:log -->
