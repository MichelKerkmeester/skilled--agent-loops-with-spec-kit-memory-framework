---
title: "Acceptance Criteria: Phase 3: runtime faults"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "runtime faults acceptance"
  - "busy bot wait criteria"
  - "pid start token criteria"
  - "dispatch process group criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/003-runtime-faults"
    last_updated_at: "2026-12-05T14:29:09Z"
    last_updated_by: "runtime-lane"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "runtime-lane-003"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Acceptance Criteria: Phase 3: runtime faults

<!-- SPECKIT_LEVEL: 3 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
**Packet:** `003-runtime-faults`
**Level:** 3
**Status:** In Progress
**Date:** 2026-12-05
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given random sequences of enqueue, claim, crash, retry, drain and clock steps, When the seeded property test runs, Then a request sits in one folder, is never dispatched again once final, keeps its attempts within the bound and ends in done or quarantine | Test at `.skilled/skills/system-skilled-bots/runtime/tests/queue-property.vitest.ts:181`. `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run tests/queue-property.vitest.ts` exits 0 on the old code, on every later step and in the full suite. A mutation that put orphaned claims back in the inbox failed it with `dispatched after it was final` Observed 2026-12-05: 1 passed, and the mutation run printed the counterexample and `1 failed` | Met | - |
| AC-002 | REQ-002 | Given a bot whose runs answer `lease-held`, When ten drains run a minute apart and a chat request meets the same refusal, Then neither request is quarantined, attempts stay 0, deferrals grow, a request waits for its `notBefore` and a wait past six hours ends `wait-bound` | Test at `.skilled/skills/system-skilled-bots/runtime/tests/busy-wait.vitest.ts:42`. `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run tests/busy-wait.vitest.ts` failed 6 of 6 on the old code (`retry-bound` on attempt 3, chat `quarantined`) and passes 6 of 6 after Observed 2026-12-05 | Met | - |
| AC-003 | REQ-003 | Given a claim owner or a lease whose pid is alive but whose start token is from an earlier process, When liveness is read, Then it reads as gone, and a record with no token keeps the pid rule | Tests at `.skilled/skills/system-skilled-bots/runtime/tests/pid-reuse.vitest.ts:38` and `.skilled/skills/system-deep-loop/runtime/tests/unit/loop-lock-start-token.vitest.ts:34`. `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run tests/pid-reuse.vitest.ts` failed 2 of 3 on the old code (`expected null to be 'pid 14104'`) and `cd .skilled/skills/system-deep-loop/runtime && npx vitest run tests/unit/loop-lock-start-token.vitest.ts` failed 4 of 5. Both pass in full after Observed 2026-12-05 | Met | - |
| AC-004 | REQ-004 | Given a bot run whose executor starts a grandchild and outlives a one second bound, When the run times out, Then the grandchild is gone, the event loop turned during the run and the lease is ten minutes and names the owner start token | Tests at `.skilled/skills/system-skilled-bots/runtime/tests/dispatch-group.vitest.ts:53` and `.skilled/skills/system-deep-loop/runtime/tests/unit/executor-audit-async-parity.vitest.ts:64`. `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run tests/dispatch-group.vitest.ts` failed 3 of 3 on the old code (grandchild alive, 0 ticks, `ttl 1022000`) and passes 3 of 3 after. `cd .skilled/skills/system-deep-loop/runtime && npx vitest run tests/unit/executor-audit-async-parity.vitest.ts` failed its 4 parity cases on the old code, its SIGTERM-ignoring grandchild case failed on the parity code before the grace fix, and all 5 pass after Observed 2026-12-05 | Met | - |
| AC-005 | REQ-005 | Given the deep-loop runtime suite, When it runs after the change, Then no test fails that its baseline passed | Async runner at `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1780`. `suite-lock.sh .skilled/skills/system-deep-loop/runtime npm test`: baseline 4078 passed, 2 failed, 11 skipped. After: 228 files, 4090 passed, 0 failed, 11 skipped, exit 0. `npm run typecheck` prints no error Observed 2026-12-05 | Met | - |
| AC-006 | REQ-001 | Given the bots runtime, When the full suite and the typecheck run, Then both exit 0 with the property test counted | Install at `.skilled/skills/system-skilled-bots/runtime/package.json:20`. `suite-lock.sh .skilled/skills/system-skilled-bots/runtime npm test`: baseline 74 files and 1654 tests. After: 78 files and 1667 tests passed, exit 0. `npm run typecheck` prints no error Observed 2026-12-05 | Met | - |
| AC-007 | REQ-006 | Given the docs that describe the queue, the lease and the dispatch, When they are read, Then they describe the new behaviour and their code citations land on the cited code | Busy wait described at `.skilled/skills/system-skilled-bots/USER-GUIDE.md:693`. `rg -c 'deferred\|wait-bound\|start token\|process group' .skilled/skills/system-skilled-bots/ARCHITECTURE.md .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints 5 for ARCHITECTURE and 7 for USER-GUIDE. Every ARCHITECTURE citation into a changed file was printed against its target line and read Observed 2026-12-05 | Met | - |
| AC-008 | REQ-007 | Given the playbook, When the package validator runs, Then it passes with the three new scenarios | Scenarios registered at `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:37`. `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS ... scenarios=91 ... violations=0` Observed 2026-12-05 | Met | - |
| AC-009 | REQ-007 | Given BOT-091, BOT-092 and BOT-093, When a DeepSeek worker runs each in a clean detached tmux session with the stub and with `cli-pi` on GLM 5.3 Flash, Then each run is recorded with its verdict | First row at `specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/003-runtime-faults/evidence/scenario-runs.md:15`. `rg -c '^\| BOT-(089|090|091) \|' evidence/scenario-runs.md` prints `6`, and each row reads PASS Observed 2026-12-05: prints 6, six PASS, each log line confirmed by the orchestrator in `/tmp/b3scen.*/out.log` | Met | - |
| AC-010 | REQ-005 | Given the coordinator's review, When it is recorded, Then a medium review row reads pass | `rg -c '\| (fable\|opus) \| medium \| pass \|$' evidence/review.md` prints at least 1 | Pending | - |
| AC-011 | REQ-007 | Given this child folder, When the strict validator runs, Then it prints `RESULT: PASSED` | Task at `specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/003-runtime-faults/tasks.md:71`. `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` prints `RESULT: PASSED` Observed 2026-12-05: `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED` | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT
**Closeable:** No

AC-010 waits on the coordinator's review at Opus medium.
<!-- /ANCHOR:closure -->
