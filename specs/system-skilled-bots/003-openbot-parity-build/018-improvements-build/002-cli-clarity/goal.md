---
title: "Goal: Phase 2: cli-clarity"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "cli clarity goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity"
    last_updated_at: "2026-11-29T18:40:57Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-002"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 2: cli-clarity

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** A checker refusal names its invariant, a `--json` failure is one object, the Skilled tree is remembered, and the CLI tells a failed read from an empty list, as phase 2 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | When the checker fails this bot's own `BOT.md` on exactly one invariant, that id is the refusal reason. Two or more keep `checker-failed`. Exit codes do not change. The floor case is already named and stays. |
| D2 | `skilledTree` is an optional string in `bots/config.json`. Order: the flag, the key, then today's resolution. |
| D3 | `skilled-tree-refused` and `runner-unresolved` details name the path tried and the fix. |
| D4 | A failed read prints `bots: read failed: <what>` and never the empty-state line. A row built from a damaged file shows `unknown`. |
| D5 | Each empty state of `routines`, `inbox`, `status` and `channel list` gains one teaching line, copied from the screen's pane copy. |
| D6 | Under `--json` a refusal writes one JSON object to stderr and no prose line. Class comes from the runner's taxonomy. |
| D7 | `ui-unavailable` and `ui-not-built` each gain one sentence naming `bots status`, `bots activity`, `bots inbox` and `bots routines`. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for r in IO-04 IO-05 IO-17 IO-09 IO-26 IO-07; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(IO-04|IO-05|IO-17|IO-09|IO-26|IO-07) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [ ] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [ ] `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity/acceptance-criteria.md` prints nothing.
- [ ] `rg -c "'skilledTree'" .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` prints at least `1`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Pending | 018.017 has not merged. 017 merged as `e96dc2fa237`. |
| Build | Pending | Nothing is built at `d90d0bcfd1f`. The row checks fail today. The regression gates pass today and must still pass |
| Acceptance criteria | Pending | Every row of `acceptance-criteria.md` reads `Unmet` |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
<!-- /ANCHOR:log -->
