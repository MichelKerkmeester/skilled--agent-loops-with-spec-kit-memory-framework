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
    last_updated_at: "2026-11-30T05:40:00Z"
    last_updated_by: "016-005"
    recent_action: "Closed child 005"
    next_safe_action: "Await the operator's pick of an LM row for an 018 build child"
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

**Objective:** Give the operator peer-reviewed, ranked lists of app, logic, workflow, UI, memory and terminal UX improvements from 61 iterations.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Read-only on the product. Each child writes in its own folder. |
| D2 | Runs wait for 015 at `0 0`. |
| D3 | 001: Fable x5, Vibe x10. 002: Vibe x15, Fable x5. 004: Fable x5. 005: Fable x3, Devin x3. 006: Vibe x10, Opus medium x5. |
| D4 | Every run: `--depth-mode=expansive --stop-policy=max-iterations`. |
| D5 | A dropped Vibe lineage reruns on Vibe, then `cli-pi`. |
| D6 | 003: Fable high synthesizes, fresh Opus high reviews. |
| D7 | Cite by file:line or URL. |
| D8 | No row reopens build D1 to D6. |
| D9 | No row lets a bot start, queue, schedule or answer another bot. |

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
| 004-claude-code-ui-parity | `004-claude-code-ui-parity/goal.md` |
| 005-living-memory | `005-living-memory/goal.md` |
| 006-terminal-ux-research | `006-terminal-ux-research/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `node -e "const {P0,P1}=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(P0,P1)"` prints `0 0`.
- [x] `node -e "const g=p=>require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/'+p+'/findings-registry.json').metrics.iterationsCompleted,a='001-app-and-logic-improvements/research',b='002-workflow-triggers-and-authoring/research',f='/lineages/fable';console.log(g(a),g(a+f),g(b),g(b+f))"` prints `15 5 20 5`.
- [x] `rg -c -e '"stopPolicy": "max-iterations"' -e '"depthMode": "expansive"' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/00[12]-*/research/deep-research-config.json | rg -c ':2$'` prints `2`.
- [x] `rg -c -e '^\| ID \| Opportunity \|.*\| Plan seed \|$' -e '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-*/research | rg -c ':1$'` prints `2`.
- [x] `cd specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research && node -e "const g=p=>require('./00'+p+'/findings-registry.json').metrics.iterationsCompleted,m='5-living-memory/research',l='/lineages/';console.log(g('4-claude-code-ui-parity/research'),g(m),g(m+l+'fable'),g(m+l+'devin'),g('6-terminal-ux-research/research'))" && rg -cH '^Final verdict: PASS$' 00[456]-*/*/review.md | rg -c ':1$'` prints `5 6 3 3 15` and then `3`.
- [x] `git status --porcelain | rg -c --include-zero -v '^.. specs/system-skilled-bots/003-openbot-parity-build/(016-[^/]+/|[^/]+[.]json$)'` prints `0`.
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
| Child 004, added 2026-11-29 at the operator's request | Done | Criterion 5 prints `5` and `1`. 32 ranked UI rows, the spec passed after two revisions, and the key map is approved as an auto-decision for the operator to confirm |
| Child 005, added 2026-11-30 at the operator's request | Done | Criterion 5 prints `5 6 3 3` and then `2`. 16 compiled rows became 13 ranked LM rows and 3 decision rows, and the review passed after one revision |
| Child 006, added 2026-12-01 at the operator's request | Done | Ten Vibe deepseek-flash and five Opus 5.5 medium iterations on the terminal app's UI and UX, then a Fable 5.2 medium peer review. Criterion 5 printed `5 6 3 3 15` and then `3` on 2026-12-02 and the review ended `Final verdict: PASS` |

### Deviations and findings

| Item | Note |
|------|------|
| Three children, not two | The operator chose "016 splits into two children". The synthesis and review need tasks and acceptance rows, which the phase rule keeps in children only, so they sit in child 003 |
| Phase thresholds | A standard packet gains phase children only when both thresholds pass. This split rests on the operator's decision Q038, not on the score |
| Vibe fallback route | The operator named the LLM Gateway route through Vibe. Vibe's roster is closed to `deepseek-flash` and `glm-flash`, so the route runs through `cli-pi` |
| AC-003 pattern in child 003 | Its seven-cell pattern could never match a cell ending in a space before the pipe. It now uses the form child 003's goal criterion 3 already used |
| Criteria cover child detail | Each child goal holds the full checks: the lineage split, the table regexes, the exclusions and the Unmet rows. Criterion 7's recursive validation runs every child's own gate |
| Two 003 criteria merged | The checker allows three to seven criteria and this goal had seven, so the 003 table and verdict checks became one `rg` call and child 004 took the freed slot |
| Criteria shortened | The 004 rows would have taken the slice over 4,000 characters, so criteria 1, 2, 3 and 6 were reworded to shorter commands that check the same values. Each was run and still passes |
| D3 to D7 reworded | Shorter prose, D3 names 004's five Fable iterations and D4 now covers every run. No choice changed |
| Objective counts 40 iterations | Child 004 added five iterations and its own ranked list, so the objective now counts 40 and names UI parity |
| 004 and 005 share criterion 5 | The checker allows three to seven criteria and this goal had seven, so the 004 criterion now runs from the phase folder and reads both children. Its 004 half was run on 2026-11-30 and still prints 5 and 1 |
| Objective counts 46 iterations | Child 005 adds six iterations and names living memory, and D3 names its split. No other choice changed |
| Criterion 5 repaired on 2026-11-30 | The first write cut it short after its verdict pattern, so it could not run. The full line was restored and run, and it prints `5 6 3 3` then `1` until 005's review exists |
| More criteria shortened for the full criterion 5 | Criterion 2 names the lineage path once, criterion 6 matches any 016 child folder and any JSON file at the build parent, the objective drops one word and D2, D6 and D7 are shorter. Each changed criterion was run and still passes. No choice changed |
| Criterion 5 reads 006 | The checker allows three to seven criteria and this goal had seven, so criterion 5 also reads 006's registry and its `research/review.md` verdict. It is unticked until 006 closes |
| Shorter text for the 006 rows | The 006 rows would have taken the slice over 4,000 characters, so the objective, D2 and D5 to D9 are shorter and criterion 4 matches its table with a shorter header pattern and a folder glob. Criterion 4 was run and still prints `2`. No choice changed |
<!-- /ANCHOR:log -->
