---
title: "Acceptance Criteria: Phase 5: logic-recommendations"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "logic recommendations acceptance"
  - "run control acceptance"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/005-logic-recommendations"
    last_updated_at: "2026-12-06T05:00:00Z"
    last_updated_by: "build-step"
    recent_action: "Closed review r3's three P2 and marked every row Met"
    next_safe_action: "Coordinator merges the lane"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-logic-recommendations"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Acceptance Criteria: Phase 5: logic-recommendations

<!-- SPECKIT_LEVEL: 3 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 005-logic-recommendations
**Level:** 3
**Status:** Complete
**Date:** 2026-12-06
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one. `T` is `.skilled/skills/system-skilled-bots/runtime/tests`.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given an executor that prints a usage-limit marker and exits non-zero, When a queued run meets it, Then the record says `provider-unavailable` and the request waits at least ten minutes with no attempt counted | `T/provider-wait.vitest.ts`, 7 pass, red in `evidence/red/provider-wait-red.txt`; BOT-140 stub PASS (`notBefore` 10 m 1.5 s on, `"attempts": 0`) and external control PASS | Met | - |
| AC-002 | REQ-002 | Given a claim whose drain died, When nothing names its request, Then it returns to the inbox with one attempt, and When a lease side file names it, Then it is quarantined with that evidence | `T/orphan-triage.vitest.ts`, 5 pass, red kept; the property test's mutation check fails as expected (`evidence/red/property-mutation.txt`); BOT-143 PASS on both executors | Met | - |
| AC-003 | REQ-003 | Given a live run, When `bots stop <bot>` runs, Then the run's group ends and the record says `stopped-by-operator`, and a stop with nothing live exits 4 | `T/run-control.vitest.ts`, `T/cli-logic.vitest.ts`; BOT-145 PASS on both executors, the run closed in 5 and 6 seconds | Met | - |
| AC-004 | REQ-004 | Given the optional `abortSignal` on the shared runner, When the deep-loop suite and typecheck run, Then both exit 0 | `evidence/gates.txt`: 232 files, 4099 passed, 11 skipped, exit 0; r3 `evidence/r3/gate-deeploop-npm-test.txt`: 232 files, 4102 passed, 11 skipped, exit 0; typecheck exit 0 | Met | - |
| AC-005 | REQ-005 | Given `postcheck: false`, When the run completes cleanly, Then it records `postcheck-failed` class `author` | `T/postcheck.vitest.ts`, 5 pass, red kept; BOT-141 PASS on both executors | Met | - |
| AC-006 | REQ-006 | Given an answer starting `[NO-UPDATE]`, When the run completes, Then the record holds `noUpdate: true` and no declared target is sent | `T/no-update.vitest.ts`, 5 pass, red kept; BOT-142 PASS on both executors | Met | - |
| AC-007 | REQ-007 | Given a parked pi or Claude Code run, When its answer's resume runs, Then it reopens the session id the first run recorded | `T/session-resume.vitest.ts`, 4 pass, red kept; BOT-144 stub argv `--resume <id>`, external pi `resumed:true` with the same id | Met | - |
| AC-008 | REQ-008 | Given `drainLanes: 2`, When a slow and a quick read-only bot are queued, Then both start within seconds, and two shared writers stay serial | `T/drain-lanes.vitest.ts`, 6 pass, red kept; BOT-146 gap 0.153 s stub and 0.29 s external with lanes | Met | - |
| AC-009 | REQ-009 | Given `stall_minutes: 1`, When the child writes nothing, Then the run ends as `stalled` after about a minute, and a working row carries `progress` | `T/run-control.vitest.ts`; BOT-147 stub ended `stalled` at 66 s; the external `cli-pi` bot is refused `stall_minutes-unsupported` (`evidence/runs/BOT-147-external-r1.txt`) | Met | - |
| AC-010 | REQ-010 | Given `continue: 2` and an unmet check, When the series runs, Then two continuations run and none past the count | `T/until-continue.vitest.ts`, 5 pass, red kept; BOT-148 PASS on both executors (stub after the text fix) | Met | - |
| AC-011 | REQ-011 | Given the inherited pieces, When `activity --explain`, `runs show`, `status --json`, `ui --bell-failed` and a chat to a busy bot run, Then each prints its documented shape | `T/cli-logic.vitest.ts`, `T/cli-ui.vitest.ts`, 33 pass, red in `evidence/red/cli-red.txt`; BOT-149 to BOT-153 PASS, except BOT-152 external SKIP (no built screen binary with the switch) | Met | - |
| AC-012 | REQ-012 | Given the IO-31 case, When its hook budget is tight, Then it no longer times out | Red `evidence/red/io31-hook-300-red.txt` (`Hook timed out in 300ms`), green `evidence/io31-hook-300-green.txt` | Met | - |
| AC-013 | REQ-013 | Given the fourteen scenarios, When each runs on the stub and on pi GLM 5.3 Flash through a pi-worker worker, Then each row is recorded | `evidence/scenario-runs.md`: 28 final rows, 27 PASS, 1 SKIP with its blocker; validator scenarios=124 violations=0; r3 adds BOT-155 (2 PASS) and reruns BOT-145 (2 PASS), validator scenarios=126 violations=0 | Met | - |
| AC-014 | REQ-014 | Given the docs, When read against the code, Then they describe each key, verb and field | ARCHITECTURE, USER-GUIDE, `skilled-bot-creation/references/bot-definition.md`, `feature-catalog/runs/run-control-and-recovery.md`, the deep-loop `executor-audit.md` | Met | - |
| AC-015 | REQ-001 | Given the finished lane, When the bots runtime gate runs, Then `npm test` and `npm run typecheck` exit 0 | `evidence/gates.txt`: 90 files, 1783 passed, exit 0 (baseline 81, 1731); r3 `evidence/r3/gate-bots-npm-test.txt`: 95 files, 1811 passed, exit 0; typecheck exit 0 | Met | - |
| AC-016 | REQ-003 | Given the finished lane, When the coordinator's Opus 5.5 medium review runs, Then it leaves no P0 or P1 open | `review-closeout-005-r1.md` (3 P1, 7 P2, fixed in T021), `review-closeout-005-r2.md` (1 P0, 4 P2, fixed in T024), `review-closeout-005-r3.md` VERDICT PASS P0=0 P1=0 P2=3, the three P2 fixed in T025 (AC-020) | Met | - |
| AC-017 | REQ-015 | Given review r1's ten findings, When each fix lands, Then its test or check fails on the base and passes after | `evidence/r1/red.txt` exit 1, `evidence/r1/green.txt` exit 0; logs in `evidence/runs/` are `.txt` and tracked; bots suite 92 files, 1798 passed | Met | - |
| AC-018 | REQ-016 | Given `recovery: true` and an orphan whose run had started, When a drain finds it, Then it is re-queued naming the interrupted run (or null when unknown) with no attempt spent, the run's prompt carries the recovery line, a third orphan in 24 hours is quarantined `recovered twice in the last day`, and nothing re-runs it while the dead run's child group works | `T/orphan-recovery.vitest.ts` 8 passed, `T/orphan-live-child.vitest.ts` 5 passed (`evidence/r2/`); BOT-154 PASS on stub and pi | Met | - |
| AC-019 | REQ-011 | Given `bots ui --no-motion`, When the verb starts the binary, Then `--no-motion` is in its argv only when typed | `evidence/r1/no-motion-red.txt` exit 1, `evidence/r1/no-motion-green.txt` exit 0; BOT-152 stub PASS | Met | - |
| AC-020 | REQ-017 | Given review r3's three P2, When each fix lands, Then a spawn callback that throws leaves the dispatch waiting for its child, the child is named before its start token is read, a group that outlives SIGKILL stays `working`, and a dead run's working child shows in `bots activity` and is ended by `bots stop` | Red `evidence/r3/red-onspawn-throw.txt` (1 failed, exit 1) and `evidence/r3/red-bots.txt` (4 failed, exit 1); green `evidence/r3/green-onspawn-throw.txt` (4 passed, exit 0) and `evidence/r3/green-bots.txt` (10 files, 42 passed, exit 0); BOT-155 PASS on stub and pi, BOT-145 rerun PASS on both | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Pending` | Waits on the coordinator's review. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met`, `Unmet` or `Pending`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in `decision-record.md`.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** Yes.

AC-001 to AC-020 are Met with evidence. AC-016 closes on the coordinator's r3 review, which left no P0 or P1, and its three P2 are fixed and proven in AC-020. The 1.6 recovery preamble is AC-018, built by operator ruling Q156.
<!-- /ANCHOR:closure -->
