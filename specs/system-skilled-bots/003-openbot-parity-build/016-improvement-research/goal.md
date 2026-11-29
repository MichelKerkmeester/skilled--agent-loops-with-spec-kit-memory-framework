---
title: "Goal: Phase 16: improvement-research"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "improvement research goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research"
    last_updated_at: "2026-11-29T10:05:32Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "016-plan-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 16: improvement-research

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give the operator one ranked list of further app UI, UX and skilled-bots logic improvement opportunities, each with evidence and a phase-shaped plan seed, from exactly five Fable 5.2 medium research iterations run after phase 015 merges, as phase 16 of the parent goal's OpenBot parity build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The research is read-only on the product. Its findings go only under `016-improvement-research/research/`, and the workflow's own bounded writes stay inside `016-improvement-research/`. |
| D2 | It starts only after 015 has merged into `system-skilled-bots`. This is a hard precondition: `015-deep-review`'s registry reads `0 0` for P0 and P1, and its strict validation passes. |
| D3 | Exactly five iterations, on Fable 5.2 medium. |
| D4 | The deliverable is the ranked `research.md` with plan seeds. Nothing is built in this phase. |
| D5 | The sources are the three the operator chose: the OpenBot source used in the parity research, web search on comparable bot, agent-scheduler and TUI tools and 013's run results with 015's review findings. Web reads carry their URLs as evidence. Product claims cite file:line. |
| D6 | The research does not reopen the parent goal's frozen decisions D1 to D6. In particular, no desktop app, no research skip list and no browser computer per bot. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/015-deep-review --strict` prints `RESULT: PASSED`.
- [ ] `node -e "const c=require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/deep-research-config.json');console.log(c.executor.kind,c.maxIterations,c.stopPolicy,c.status)"` prints `native 5 max-iterations complete`, and `rg -c '^\| [1-5] \| fable \| medium \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/implementation-summary.md` prints `5`.
- [ ] `node -e "const f=require('fs');console.log(new Set(f.readFileSync('specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/deep-research-state.jsonl','utf8').split('\n').filter(Boolean).map(JSON.parse).filter(r=>r.type==='iteration').map(r=>r.run??r.iteration)).size)"` prints `5`, and `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/iterations/iteration-001.md specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/iterations/iteration-002.md specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/iterations/iteration-003.md specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/iterations/iteration-004.md specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/iterations/iteration-005.md` exits 0.
- [ ] `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/research.md` prints `1`, and `rg -c '^\| IO-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/research.md` prints the same number of at least `1` as `rg -c '^\| IO-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/research.md`.
- [ ] `rg -c -e '^\| IO-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: [^|]+:[0-9]' -e '^\| IO-[0-9]{2} \|([^|]+\|){4}[^|]*https?://' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/research.md` prints the same number as `rg -c '^\| IO-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/research.md`, and `rg -c --include-zero -i '^\| IO-[0-9]{2} \|.*(desktop app|skip list|browser computer)' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/research.md` prints `0`.
- [ ] `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research/research.md` exits 0, and `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/graph-metadata\.json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/description\.json$'` prints `0`.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/acceptance-criteria.md` prints nothing.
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
| Phase 015 precondition | Pending | 015's findings registry does not exist on this branch, so D2 does not hold yet and AC-001 reads `Unmet` |
| Research run | Pending | `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research` exits 1 |
| Acceptance criteria | Pending | All nine rows in `acceptance-criteria.md` read `Unmet` |

### Deviations and findings

| Item | Note |
|------|------|
| D5 and D6 wording | D5 names the three sources where the decision said "the three above", and D6 names the parent goal as the owner of D1 to D6, so this goal reads on its own |
| Seven criteria carry nine acceptance rows | Criterion 1 is AC-001, 2 is AC-002, 3 is AC-003, 4 is AC-004, 5 carries AC-005 and AC-009, 6 is AC-006 and 7 is AC-007. AC-008, the citation of all three sources, rides in D5 because the goal sits at its seven-criterion cap |
<!-- /ANCHOR:log -->
