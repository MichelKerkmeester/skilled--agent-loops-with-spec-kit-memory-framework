---
title: "Goal: Phase 11: declared-chain"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "declared chain goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain"
    last_updated_at: "2026-11-29T18:41:06Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-011"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 11: declared-chain

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** The drain follows an operator-approved chain under a stored hash, a step cap and no re-entry, while no bot run touches the queue, as phase 11 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The actor is the drain. On a `completed` outcome it enqueues each step whose `needs` are all complete, with source `chain`. |
| D2 | `bots workflow approve <workflow-id>` stores the sha256 of the workflow file under the state root. It is refused inside a bot run with `child-write-refused: workflow runs no write inside a bot run`. |
| D3 | A file whose hash differs from the approved one makes the drain enqueue nothing. |
| D4 | `CHAIN_STEP_CAP` is 8. A step runs at most once per chain run. |
| D5 | `drain` and `enqueue` stay in `CHILD_REFUSED_VERBS`. |
| D6 | The drain hook sets the run record's `workflow` group on runs it queued. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `for r in WF-10; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(WF-10) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [x] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [x] `bash -c 'for v in "run x" drain "workflow approve x" "workflow approve" "enqueue x --source t --key k"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain/acceptance-criteria.md` prints nothing.
- [x] `ls .skilled/skills/system-skilled-bots/runtime/lib/chain.ts` exits 0, `rg -c 'enqueue' .skilled/skills/system-skilled-bots/runtime/lib/chain.ts` prints nothing, and `rg -c 'enqueue' .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` prints at least `1`, so only the drain holds the enqueue call.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/011-declared-chain` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Met | 018.017, 018.006 and 018.008 are merged on the base `384f58ee723`. 018.010 merged as `c794be3a0e7` and was merged into the worktree as `6b7f12c371a`, which freed T002 and gave this unit the surface set |
| Build | Done | T000 to T007 and Z1 to Z5 are built. The Opus high pre-review's ten findings and round one's six (Fable medium, revise, 1 P1 and 5 P2) are each fixed in their own commit with a revert proof. At `865e1f874f7`, `npm test` through `suite-lock.sh` exits 0 with 67 files and 1248 tests, typecheck exits 0, V-S4 prints `5`, V-005 prints `2` and the playbook passes 58/0. The narrow Opus high r2 re-review read `ae7c7f47319` and passed with 3 P2, each fixed in its own commit (`8e67a5e478b`, `a099f6718ac` and `b2c62432254`), and the lock fix and the live-holder case were each proved by a revert |
| Acceptance criteria | Met | All 13 rows read `Met` with the evidence observed at the close on `865e1f874f7` |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
<!-- /ANCHOR:log -->
