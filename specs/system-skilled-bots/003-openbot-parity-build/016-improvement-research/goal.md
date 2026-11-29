---
title: "Goal: Phase 16: improvement-research"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "improvement research goal"
  - "packet goal"
  - "durable directive"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research"
    last_updated_at: "2026-11-29T15:40:00Z"
    last_updated_by: "016-am1"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "016-am1-parent-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 16: improvement-research

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give the operator one peer-reviewed, ranked list of app, bot-logic and workflow improvements from 35 research iterations.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Read-only on the product. Each child writes in its own folder. |
| D2 | Nothing runs until 015 has merged with its registry at `0 0`. |
| D3 | 001: Fable 5.2 medium (`cli-claude-code`) x5, Vibe `deepseek-flash` x10. 002: Vibe x15, Fable x5. |
| D4 | Both runs: `--depth-mode=expansive --stop-policy=max-iterations`. |
| D5 | A dropped Vibe lineage re-runs on Vibe, then on LLM Gateway through `cli-pi`. |
| D6 | In 003 Fable 5.2 high synthesizes, then a fresh Opus high agent peer-reviews. |
| D7 | Each child reads its three named sources, cited file:line or by URL. |
| D8 | No row reopens the build goal's D1 to D6. |
| D9 | No recommendation may let a bot start, queue, schedule or answer another bot. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001-app-and-logic-improvements | `001-app-and-logic-improvements/goal.md` |
| 002-workflow-triggers-and-authoring | `002-workflow-triggers-and-authoring/goal.md` |
| 003-synthesis-and-peer-review | `003-synthesis-and-peer-review/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`.
- [x] `node -e "const d='specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/',g=p=>require('./'+d+p+'/findings-registry.json').metrics.iterationsCompleted;console.log(g('001-app-and-logic-improvements/research'),g('001-app-and-logic-improvements/research/lineages/fable'),g('002-workflow-triggers-and-authoring/research'),g('002-workflow-triggers-and-authoring/research/lineages/fable'))"` prints `15 5 20 5`.
- [x] `node -e "const g=c=>{const x=require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/'+c+'/research/deep-research-config.json');return x.stopPolicy+' '+x.antiConvergence.depthMode};console.log(g('001-app-and-logic-improvements'),g('002-workflow-triggers-and-authoring'))"` prints `max-iterations expansive max-iterations expansive`.
- [x] `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` prints `1`.
- [x] `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/peer-review.md` prints `1`.
- [x] `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/(graph-metadata|description)[.]json$'` prints `0`.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research --recursive --strict` prints `RESULT: PASSED`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research` prints `RESULT: PASSED` |
| Children 001 and 002 | Done | Criterion 2 prints `15 5 20 5` and criterion 3 `max-iterations expansive max-iterations expansive`. Every lineage stopped on `maxIterationsReached` with no fallback |
| Child 003 | Done | 57 ranked rows; the review returned `Verdict: REVISE`, one revision and one re-check ran, and the record ends `Final verdict: PASS` |
| Two-step Vibe fallback, operator answer of 2026-11-29 in Q038 | Done | Vibe's `deepseek-flash` is the same model, so a dropped Vibe lineage re-runs on Vibe first and on the LLM Gateway route through `cli-pi` only when that fails or the failure is a Mistral quota or provider error. D5 and both children's `plan.md` section 7 say so |

### Deviations and findings

| Item | Note |
|------|------|
| Three children, not two | The operator chose "016 splits into two children". The synthesis and review need tasks and acceptance rows, which the phase rule keeps in children only, so they sit in child 003 |
| Phase thresholds | A standard packet gains phase children only when both thresholds pass. This split rests on the operator's decision Q038, not on the score |
| Vibe fallback route | The operator named the LLM Gateway route through Vibe. Vibe's roster is closed to `deepseek-flash` and `glm-flash`, so the route runs through `cli-pi` |
| AC-003 pattern in child 003 | Its seven-cell pattern could never match a cell ending in a space before the pipe. It now uses the form child 003's goal criterion 3 already used |
| Criteria cover child detail | Each child goal holds the full checks: the lineage split, the table regexes, the exclusions and the Unmet rows. Criterion 7's recursive validation runs every child's own gate |
<!-- /ANCHOR:log -->
