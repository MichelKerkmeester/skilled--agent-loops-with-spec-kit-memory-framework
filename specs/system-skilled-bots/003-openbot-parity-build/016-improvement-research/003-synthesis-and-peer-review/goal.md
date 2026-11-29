---
title: "Goal: Phase 16.3: synthesis-and-peer-review"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "synthesis and peer review goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review"
    last_updated_at: "2026-11-29T15:30:00Z"
    last_updated_by: "016-am1"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "016-am1-003-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 16.3: synthesis-and-peer-review

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give the operator one ranked list across both research runs, written by Fable 5.2 high from all 35 iterations and passed by a fresh Opus high peer review, so the next phases are chosen from checked evidence, as child 003 of phase 16.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Read-only on the product and on both research children. This child writes only `research/research.md`, `research/peer-review.md`, its `implementation-summary.md`, `tasks.md` and `acceptance-criteria.md`. |
| D2 | It starts only after children 001 and 002 have both closed, which itself waits for 015 to merge into `system-skilled-bots` with its registry at `0 0` for P0 and P1. |
| D3 | It reads the two runs as planned: 001 at 15 iterations (5 on Fable 5.2 medium through `cli-claude-code`, 10 on Vibe `deepseek-flash` at max) and 002 at 20 (15 on Vibe, 5 on Fable), each one expansive `/deep:research:auto` with `--stop-policy=max-iterations`, with a dropped Vibe lineage re-run on `llmgateway/deepseek-v4.1-flash-1017` through `cli-pi`. |
| D4 | Fable 5.2 high writes the synthesis across all 35 iterations, dispatched by the top orchestrator as a Claude agent with `model: fable` and `effort: high`. |
| D5 | A fresh `opus-high` agent with no prior context then peer-reviews it, read-only on every file except `research/peer-review.md`. On `Verdict: REVISE` Fable high makes one revision pass and Opus high re-checks once. A `Final verdict: FAIL` holds this child for the operator. |
| D6 | Each synthesis row keeps its child id, `IO-nn` or `WF-nn`, and two rows that propose the same change merge into the higher-ranked id. The evidence still rests on the three sources each child read, cited file:line or by URL. |
| D7 | No row reopens the parent goal's frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. |
| D8 | The child-write bar stays: no recommendation may let a bot start, queue, schedule or answer another bot. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `node -e "const d='specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/',g=p=>require('./'+d+p+'/findings-registry.json').metrics.iterationsCompleted;console.log(g('001-app-and-logic-improvements/research'),g('001-app-and-logic-improvements/research/lineages/fable'),g('002-workflow-triggers-and-authoring/research'),g('002-workflow-triggers-and-authoring/research/lineages/fable'))"` prints `15 5 20 5`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements/acceptance-criteria.md specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md` prints nothing.
- [x] `rg -c -e '^\| synthesis \| [^|]+ \| fable \| high \|' -e '^\| review \| opus-high \| opus \| high \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/implementation-summary.md` prints `2`.
- [x] `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` prints `1`, `rg -c '^\| (IO|WF)-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` prints the same number as `rg -c '^\| (IO|WF)-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md`, and `rg -c '^\| IO-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` and `rg -c '^\| WF-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` each print at least `1`.
- [x] `rg -c -e '^\| (IO|WF)-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: [^|]+:[0-9]' -e '^\| (IO|WF)-[0-9]{2} \|([^|]+\|){4}[^|]*https?://' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` prints the row count, and `rg -c --include-zero -i '^\| (IO|WF)-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot)' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` prints `0`.
- [x] `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/peer-review.md` prints `1`, and `rg -c '^Final verdict: ' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/peer-review.md` prints `1`.
- [x] `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` exits 0, and `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/(graph-metadata|description)[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/(graph-metadata|description)[.]json$'` prints `0`.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review` prints `RESULT: PASSED` |
| Children 001 and 002 | Done | Criterion 1 prints `15 5 20 5`, and both were committed before the synthesis |
| Synthesis and review | Done | 57 ranked rows after one revision; the review returned `Verdict: REVISE` and the re-check ended `Final verdict: PASS` |
| Acceptance criteria | Done | Every row in `acceptance-criteria.md` reads `Met` |

### Deviations and findings

| Item | Note |
|------|------|
| Why a third child | The task put the synthesis and review at the 016 parent. The phase rule keeps `tasks.md` and `acceptance-criteria.md` in children only, so they live here instead, as the task's own fallback says |
| AC-003 pattern fixed | Its seven-cell pattern could never match a cell ending in a space before the pipe; it now uses criterion 3's form |
| Criteria merge acceptance rows | Criterion 1 is AC-001, 2 is AC-002, 3 is AC-003, 4 carries AC-004 and AC-008, 5 is AC-005, 6 is AC-006 and 7 is AC-007. AC-009 and AC-010 ride in D6, because the goal sits at its seven-criterion cap |
<!-- /ANCHOR:log -->
