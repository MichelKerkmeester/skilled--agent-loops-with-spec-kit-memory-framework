---
title: "Goal: Phase 3: runtime faults"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "runtime faults goal"
  - "packet goal"
  - "completion criteria"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/003-runtime-faults"
    last_updated_at: "2026-12-05T17:30:00Z"
    last_updated_by: "runtime-lane"
    recent_action: "Met every completion criterion and closed the packet"
    next_safe_action: "Coordinator merges the lane"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "runtime-lane-003"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 3: runtime faults

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Fix Fable's three runtime faults behind a property test of the request queue: a busy bot makes a request wait instead of failing, a timed-out bot run ends its whole process group while the event loop stays free, and a reused pid never reads as the owner it replaced.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The property test lands first, uses `fast-check` as the one test-only install (Q142), is seeded and bounded, and must pass after every later change. |
| D2 | A busy refusal (`lease-held`, `awaiting-resume-hold`) adds no attempt: it writes `notBefore` and one more `deferrals`, and only an age of six hours since enqueue ends the wait, as `wait-bound`. A failed retry also waits a growing delay. |
| D3 | A start token from `ps -o lstart=`, read with `LC_ALL=C` and `TZ=UTC`, sits beside the pid in claim owners and lease records. A record without one keeps the pid rule, and an unreadable token counts as alive. |
| D4 | The bots dispatch awaits the deep-loop asynchronous runner, brought to parity with the blocking one, which stays unchanged for its other callers. The lease is a ten minute heartbeat TTL with a per-run timer. |
| D5 | No stop verb, lanes or watchdog here, and no change to `channel-terminal.ts`, `conversation.ts` or `bots.cjs`. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run tests/queue-property.vitest.ts tests/busy-wait.vitest.ts tests/pid-reuse.vitest.ts tests/dispatch-group.vitest.ts` exits 0.
- [x] `cd .skilled/skills/system-deep-loop/runtime && npx vitest run tests/unit/loop-lock-start-token.vitest.ts tests/unit/executor-audit-async-parity.vitest.ts tests/unit/executor-audit-process-group.vitest.ts` exits 0.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0, and `cd .skilled/skills/system-deep-loop/runtime && npm test` reports no failed test.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0`, and `rg -c '^\| BOT-(091|092|093) \|' specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/003-runtime-faults/evidence/scenario-runs.md` prints `8`.
- [x] `rg -c '\| (fable|opus) \| medium \| pass \|$' specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/003-runtime-faults/evidence/review.md` prints at least `1`.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/003-runtime-faults --strict` prints `RESULT: PASSED`.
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
| Baselines | Done | Bots runtime 74 files, 1654 passed. Deep-loop 4078 passed, 2 failed, 11 skipped |
| Property test (4.2) | Done | Passes on the old code. A mutation that re-ran orphaned claims failed it |
| Busy bot (1.1) | Done | `busy-wait.vitest.ts` 6 red, then 6 green |
| Pid reuse (1.4) | Done | `pid-reuse.vitest.ts` 2 of 3 red and `loop-lock-start-token.vitest.ts` 4 of 5 red, then green |
| Async dispatch (1.2) | Done | `dispatch-group.vitest.ts` 3 red, then green. Parity tests 5 red, then green |
| Full gates | Done | Bots 78 files, 1667 passed. Deep-loop 4090 passed, 0 failed |
| Scenario runs (Q146) | Done | `evidence/scenario-runs.md`: six PASS rows, after three scenario fixes found by the first live runs |
| Review round 1 | Done | REVISE 0/3/5, all eight fixed in `19ece40b2d6`, each red then green (`evidence/r1/`); BOT-092 rerun and BOT-096 added, four PASS rows |
| Review round 2 | Done | PASS 0/0/1; the aged-lease P2 fixed red then green (`evidence/r2/`), review rows in `evidence/review.md` |

### Deviations and findings

| Item | Note |
|------|------|
| Drain clock field | Named `clock`, not `now`, because `scheduledDrain` spreads its own `now: Date` into the drain input |
| Grace timer | The async runner cleared its SIGKILL timer when the leader exited, so a grandchild that ignored SIGTERM survived. Fixed by hand, red test first |
<!-- /ANCHOR:log -->
