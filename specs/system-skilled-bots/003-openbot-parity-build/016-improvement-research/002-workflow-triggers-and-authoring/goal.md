---
title: "Goal: Phase 16.2: workflow-triggers-and-authoring"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "workflow triggers and authoring goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring"
    last_updated_at: "2026-11-29T15:30:00Z"
    last_updated_by: "016-am1"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "016-am1-002-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Phase 16.2: workflow-triggers-and-authoring

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give the operator one ranked list of workflow opportunities for event-driven loops and multi-bot workflows, with a ClickUp code review status loop as the worked case and covering external event triggers, event-to-run intake, a create-workflow command, templates and a recipe gallery, multi-bot composition, hub and advisor routing and `/doctor:bots` checks, each with evidence and a phase-shaped plan seed, from 20 expansive fan-out iterations on Fable 5.2 medium and Vibe deepseek-flash run after phase 015 merges, as child 002 of phase 16.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The research is read-only on the product. Its findings go only under `002-workflow-triggers-and-authoring/research/`, and the workflow's own bounded writes stay in this folder's `spec.md` and `implementation-summary.md`. |
| D2 | It starts only after 015 has merged into `system-skilled-bots`: `015-deep-review`'s registry reads `0 0` for P0 and P1 and its strict validation passes. |
| D3 | Exactly 20 iterations in two lineages: 15 on `vibe`, `cli-mistral-vibe` with `deepseek-flash` at its fixed max, and 5 on `fable`, `cli-claude-code` with `claude-fable-5-2` at `medium` and `--sandbox-mode=danger-full-access`. |
| D4 | The run is the one `/deep:research:auto` command in `plan.md` section 3, with `--depth-mode=expansive` and `--stop-policy=max-iterations` and one `--executor` group per lineage. |
| D5 | A dropped Vibe lineage re-runs first on Vibe `deepseek-flash`, the same model, then, if that fails or the failure is a Mistral quota or provider error, on the LLM Gateway route `llmgateway/deepseek-v4.1-flash-1017` through `cli-pi` at `max`, for the same iterations, as `plan.md` section 7 says. Vibe's roster is closed to that id. |
| D6 | This child delivers its own ranked `research.md`. The Fable 5.2 high synthesis across both research children and the fresh Opus high peer review belong to child `003-synthesis-and-peer-review`. |
| D7 | The sources are the three the operator chose: the runtime (`.skilled/bin/bots.cjs`, `runtime/lib`, the BOT.md template and the hub registry), the OpenBot source and the web on n8n, Zapier, GitHub Actions, Temporal, agent schedulers and ClickUp's webhook docs. Web reads carry their URLs. Product claims cite file:line. |
| D8 | The research does not reopen the parent goal's frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. |
| D9 | The child-write bar stays: no recommendation may let a bot start, queue, schedule or answer another bot. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/015-deep-review --strict` prints `RESULT: PASSED`.
- [ ] `node -e "const c=require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort||'-',e.iterations].join(' ')).join(', '))"` prints `max-iterations expansive vibe cli-mistral-vibe deepseek-flash - 15, fable cli-claude-code claude-fable-5-2 medium 5`, or the same line with `pi-fallback cli-pi deepseek-v4.1-flash-1017 max 15` in place of the `vibe` entry after the fallback, and `rg -c '^\| fable \| cli-claude-code \| claude-fable-5-2 \| medium \| 5 \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/implementation-summary.md` and `rg -c -e '^\| vibe \| cli-mistral-vibe \| deepseek-flash \| max \| 15 \|' -e '^\| pi-fallback \| cli-pi \| deepseek-v4.1-flash-1017 \| max \| 15 \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/implementation-summary.md` each print `1`.
- [ ] `node -e "const fs=require('fs'),d='specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/';const r=require('./'+d+'findings-registry.json'),f=require('./'+d+'lineages/fable/findings-registry.json');const n=fs.readdirSync(d+'lineages').reduce((s,l)=>s+fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length,0);console.log(r.metrics.iterationsCompleted,f.metrics.iterationsCompleted,n)"` prints `20 5 20`.
- [ ] `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/research.md` prints `1`, and `rg -c '^\| WF-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/research.md` prints the same number of at least `1` as `rg -c '^\| WF-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/research.md`.
- [ ] `rg -c '^\| WF-[0-9]{2} \|([^|]+\|){2} [HML][a-z]+ \| [SML] \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/research.md` and `rg -c -e '^\| WF-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: [^|]+:[0-9]' -e '^\| WF-[0-9]{2} \|([^|]+\|){4}[^|]*https?://' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/research.md` each print the row count, and `rg -c --include-zero -i '^\| WF-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot)' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/research.md` prints `0`.
- [ ] `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/research.md` exits 0, and `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/(graph-metadata|description)[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/(graph-metadata|description)[.]json$'` prints `0`.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring` prints `RESULT: PASSED` |
| Phase 015 precondition | Pending | 015's findings registry does not exist on this branch, so D2 does not hold yet |
| Research run | Pending | `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research` exits 1 |
| Acceptance criteria | Pending | Every row in `acceptance-criteria.md` reads `Unmet` |

### Deviations and findings

| Item | Note |
|------|------|
| Criteria merge acceptance rows | Criterion 1 is AC-001, 2 carries AC-002, 3 is AC-003, 4 is AC-004, 5 carries AC-005, AC-009 and AC-010, 6 is AC-006 and 7 is AC-007. AC-008, the citation of the three sources, rides in D7 and AC-011, the seven topic areas, rides in the objective, because the goal sits at its seven-criterion cap |
| Parent decisions restated | D2, D5, D7, D8 and D9 repeat decisions the 016 parent goal also holds, so this child reads on its own |
| Count source | As in child 001: criterion 3 reads the merged `findings-registry.json` and the Fable lineage's own registry |
<!-- /ANCHOR:log -->
