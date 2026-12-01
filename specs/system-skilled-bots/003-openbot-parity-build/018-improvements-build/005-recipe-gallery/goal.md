---
title: "Goal: Phase 5: recipe-gallery"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "recipe gallery goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery"
    last_updated_at: "2026-11-30T19:20:00Z"
    last_updated_by: "018-005-unit-orchestrator"
    recent_action: "Met every completion criterion at the close"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-005"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 5: recipe-gallery

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Ship five recipes that run on today's runtime, a create route that starts from one, and a gate that keeps every recipe valid, as phase 5 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | A recipe is copied at creation. No `BOT.md` points at a recipe. |
| D2 | `recipe.json` lists parameters as `{name, prompt, required}`. Each `BOT.md` carries an origin comment. |
| D3 | `/bots:create` gains one optional recipe input and ends by printing operator commands. It runs none. |
| D4 | The gate test lives in `runtime/tests/`, because vitest includes only `tests/**/*.vitest.ts`. This departs from the seed's "under scripts/". |
| D5 | Workflow, loop, recipe and trigger phrases join the create mode's aliases and router class, never the hub-identity class. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `ls .skilled/skills/system-skilled-bots/assets/recipes/*/recipe.json | rg -c .` prints `5`, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run tests/recipe-gate.vitest.ts -t "^WF-13 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- [ ] `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "make a workflow that reviews code when a ClickUp task moves to code review" | rg -c '"workflowMode":"skilled-bot-creation"'` prints `1`, `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `4`, and `cd .skilled/skills/system-skilled-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0.
- [ ] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery/acceptance-criteria.md` prints nothing.
- [ ] `BASE=$(sed -n 's/^Base: //p' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE" HEAD -- .skilled/skills/system-skilled-bots/runtime/lib .skilled/bin/bots.cjs | rg -c --include-zero .` prints `0`.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Done | 018.017 merged as `e96dc2fa237` and 018.003 as `e85ab8a0a19` |
| Build | Done | Built, reviewed twice and fixed. `evidence/review.md` holds every finding with its commit |
| Acceptance criteria | Done | Every row of `acceptance-criteria.md` reads `Met` |

### Deviations and findings

| Item | Note |
|------|------|
| Criteria are folded to seven | The plan listed nine, and `check-goal.cjs` allows three to seven |
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| The review criterion accepts an Opus high row | Operator decision Q049 of 2026-11-30: Opus 5.5 high stands in for Fable when Fable usage runs out, and that review's rows read `opus \| high`. The r1 and r2 rows stay `fable \| medium` |
<!-- /ANCHOR:log -->
