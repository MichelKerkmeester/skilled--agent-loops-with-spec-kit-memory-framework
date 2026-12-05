---
title: "Goal: Phase 4: channel-history-system"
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
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/004-channel-history-system"
    last_updated_at: "2026-12-05T17:45:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "design-004-channel-history-system"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Phase 4: channel-history-system

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** A bot reached from Telegram, Slack, Signal, WhatsApp or the terminal answers with its chat's own conversation in view, and an operator can list, search, reset, delete and prune those conversations.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | One conversation per chat, or per thread on Slack and Telegram, with the id `<channel>-<readable chat>-<hash>` (ADR-001). |
| D2 | Channel messages use the terminal chat's append path in `runtime/lib/conversation.ts`; no second store (ADR-002). |
| D3 | The drain renders the block just before the run, with the request's own message last and no later human message (ADR-003). |
| D4 | The 40-message and 8,000-character cut stays, with a note naming how many older messages were left out (ADR-004). |
| D5 | Reset, delete and prune remove conversation files only and never touch memory (ADR-005 to ADR-007). |
| D6 | A run's block comes from exactly one file of its own identity (ADR-010). |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [ ] `grep -c 'appendMessage(' .skilled/skills/system-skilled-bots/runtime/lib/channel-{telegram,slack,signal,whatsapp}.ts` prints a count of 1 or more for each of the four files.
- [ ] `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck)` exits 0, with a case per network transport whose second message's block holds the first message and its reply.
- [ ] `node .skilled/bin/bots.cjs chat <id> --search <text>` prints matching messages, and `--prune` with no `--older-than` value exits 2 before removing anything.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0`, and this child's `evidence/scenario-runs.md` holds a stub row and a pi GLM 5.3 Flash row reading PASS for each new scenario and no FAIL row.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/004-channel-history-system --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG
<!-- FILL: Record each step with its command output. Keep this table current. GOOD: T001 Done. `ls logs/archive | wc -l` printed 3. WEAK: Progress is good. -->

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Design as ADR-001 to ADR-011 (T001) | Done | `decision-record.md` |
| Level raised to 3 | Done | `recommend-level.sh --loc 1500 --files 25 --api --db --architectural` printed Level 3, score 88 |
| Design docs validated | Done | `validate.sh <child> --strict` printed `Errors: 0  Warnings: 0` and `RESULT: PASSED`; `check-goal.cjs` printed `RESULT: PASSED (5/5 checks)` |
| Build (T002 onward) | Pending | Waits for `003-runtime-faults` to merge |

### Deviations and findings

| Item | Note |
|------|------|
| OpenBot group threads | `history-openbot.md` says OpenBot splits a group into per-person threads; `conversations.yaml:684-687` answers a group with one shared transcript. ADR-009 and ADR-011 follow the code |
| ADR-007 retention | Proposed, awaiting the operator's confirmation |
<!-- /ANCHOR:log -->
