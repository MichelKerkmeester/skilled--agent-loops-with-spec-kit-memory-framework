---
title: "Feature Specification: Phase 16: improvement-research"
description: "A phase parent for the improvement research: two expansive deep-research fan-outs of fifteen and twenty iterations on Fable 5.2 medium and Vibe deepseek-flash, then one Fable 5.2 high synthesis across all thirty-five and a fresh Opus high peer review. Nothing is built."
trigger_phrases:
  - "improvement research"
  - "phase 16 improvement research"
  - "skilled bots improvement research"
  - "workflow triggers research"
importance_tier: "important"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research"
    last_updated_at: "2026-11-30T05:40:00Z"
    last_updated_by: "016-005"
    recent_action: "Closed child 005, the living memory research"
    next_safe_action: "Await the operator's pick of an LM row for an 018 build child"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "016-am1-parent"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->
<!-- SPECKIT_LEVEL: 2 -->
# Feature Specification: Phase 16: improvement-research

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build` |
| **Phase** | 16 of 17 |
| **Predecessor** | `015-deep-review` |
| **Successor** | `017-user-and-install-guides` |
| **Handoff Criteria** | Children 001 and 002 close with their merged registries at 15 and 20 iterations, child 003's `research/research.md` holds the ranked table across both runs and its `research/peer-review.md` ends `Final verdict: PASS`, and `validate.sh --recursive --strict` prints `RESULT: PASSED` for this folder. Child 004's registry reads 5 iterations, its `design/review.md` ends `Final verdict: PASS` and its `design/key-map.md` ends with its Approved row reading Met. A plan seed becomes a later phase only when the operator approves it. Child 005's merged registry reads 6 iterations and each lineage 3, and its `design/review.md` ends `Final verdict: PASS`. Child 006's merged registry reads 15 iterations, its `vibe` lineage 10 and its `opus` lineage 5, and its `research/review.md` ends `Final verdict: PASS`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Phases 001 to 015 build, prove, align and review the OpenBot parity surface, but none looks across the finished surface for what to improve next, and the runtime has no external-event trigger, no multi-bot workflow file and no create-workflow command, so a loop such as a ClickUp code review status loop needs hand-written glue today. The operator asked on 2026-11-29 for research on both, decision Q038 in `../decision-record.md`.

### Purpose
One evidence-ranked list of improvement and workflow opportunities across thirty-five research iterations, each with a plan seed, checked by an independent reviewer before the operator picks the next phases.

> **Phase-parent note:** This `spec.md` and `goal.md` are the only authored documents at the parent level. The plan, tasks, acceptance criteria and continuity of each work stream live in the six child folders listed in the Phase Documentation Map below.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- App UI, UX and general skilled-bots logic improvements: one expansive fan-out, `fable` on `cli-claude-code` with `claude-fable-5-2` at `medium` for 5 iterations beside `vibe` on `cli-mistral-vibe` with `deepseek-flash` for 10 (child 001)
- Workflow triggers and authoring, with a ClickUp code review status loop as the worked case: one expansive fan-out, `vibe` for 15 iterations beside `fable` for 5 (child 002)
- One synthesis across all thirty-five iterations by Fable 5.2 high, a peer review by a fresh Opus high agent and at most one revision pass (child 003)
- Claude Code UI and UX parity for the terminal app: one `/deep:research:auto` run of five Fable 5.2 medium iterations on `cli-claude-code`, then a Fable 5.2 high interaction spec and key map, a fresh Opus high review and the operator's approval of the key map (child 004)
- Living memory for skilled bots across every repo in the context folder: one `/deep:research:auto` fan-out of three Fable 5.2 medium iterations on `cli-claude-code` beside three `deepseek-v4-1-flash-1017-max` iterations on `cli-devin`, then a Fable 5.2 high synthesis and a fresh Opus high review that repeats until it passes (child 005)
- Terminal app UI and UX closer to Claude Code and to the best terminal UIs in the context repos and online: one `/deep:research:auto` fan-out of ten `deepseek-flash` iterations on `cli-mistral-vibe` beside five `claude-opus-5-5` iterations at `medium` on `cli-claude-code`, then one Fable 5.2 medium peer review that repeats until it passes (child 006)

### Out of Scope
- Building any opportunity. Each plan seed becomes a later phase only when the operator approves it
- The desktop app, a research skip list and a browser computer per bot, which the parent goal's D6 keeps out. No child reopens D1 to D6
- Any recommendation that lets a bot start, queue, schedule or answer another bot. The child-write bar stays
- Any edit to code, skills, crates, commands or workflows

### Files to Change
Every write lands under the six children's own folders. Each child's `spec.md` section 3 lists its files.

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `001-app-and-logic-improvements/research/` | Create | 001 | The fan-out's lineages, merged registry and `research.md`, written by the workflow |
| `002-workflow-triggers-and-authoring/research/` | Create | 002 | The same for the workflow research |
| `003-synthesis-and-peer-review/research/` | Create | 003 | The synthesis `research.md` and the `peer-review.md` record |
| `004-claude-code-ui-parity/research/` and `004-claude-code-ui-parity/design/` | Create | 004 | The research run's state and `research.md`, then the interaction spec, the key map and the review |
| `005-living-memory/research/` and `005-living-memory/design/` | Create | 005 | The fan-out's lineages, merged registry and `research.md`, then the synthesis and the review |
| `006-terminal-ux-research/research/` | Create | 006 | The fan-out's lineages, merged registry and `research.md`, then the peer review `review.md` |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-app-and-logic-improvements/ | Fifteen iterations on app UI, UX and bot logic improvements, ids `IO-01` upward | Complete |
| 2 | 002-workflow-triggers-and-authoring/ | Twenty iterations on event triggers, workflow authoring and multi-bot composition, ids `WF-01` upward | Complete |
| 3 | 003-synthesis-and-peer-review/ | The Fable high synthesis across both runs, the Opus high review and at most one revision pass | Complete |
| 4 | 004-claude-code-ui-parity/ | Five Fable 5.2 medium iterations on Claude Code UI and UX parity for the terminal app, ids `UI-01` upward, then a Fable high interaction spec and key map, an Opus high review and the operator's approval | Complete |
| 5 | 005-living-memory/ | Three Fable 5.2 medium and three Devin deepseek-v4-1-flash-1017-max iterations on living memory across every repo in the context folder, ids `LM-01` upward, then a Fable high synthesis and an Opus high review | Complete |
| 6 | 006-terminal-ux-research/ | Ten Vibe deepseek-flash and five Opus 5.5 medium iterations on bringing the terminal app closer to Claude Code and the best terminal UIs in the context repos and online, ids `TX-01` upward, then a Fable 5.2 medium peer review | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit
- Children 001 and 002 do not wait for each other. Both wait for phase 015 to merge, and child 003 waits for both
- Child 004 waits for no other child. It reads the terminal app's code and design docs, not the research of children 001 to 003
- Child 005 waits for no other child. It reads the context repos and the memory phase, not the research of children 001 to 004
- Child 006 waits for no other child. It reads the terminal app's code, the 004 design and the 018 children that built it, not the research of children 001 to 005

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-app-and-logic-improvements | 003-synthesis-and-peer-review | The merged registry reads 15 iterations and every acceptance row is Met | `node -e "console.log(require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements/research/findings-registry.json').metrics.iterationsCompleted)"` prints `15` |
| 002-workflow-triggers-and-authoring | 003-synthesis-and-peer-review | The merged registry reads 20 iterations and every acceptance row is Met | the same command on `002-workflow-triggers-and-authoring` prints `20` |
| 004-claude-code-ui-parity | The planned 018 screen children 001, 003, 009 and 013 | The registry reads 5 iterations, `design/review.md` ends `Final verdict: PASS` and `design/key-map.md` ends with its Approved row reading Met | `node -e "console.log(require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/findings-registry.json').metrics.iterationsCompleted)"` prints `5` |
| 005-living-memory | The 018 build children its rows name | The merged registry reads 6 iterations and each lineage 3, and `design/review.md` ends `Final verdict: PASS` | `node -e "console.log(require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research/findings-registry.json').metrics.iterationsCompleted)"` prints `6` |
| 006-terminal-ux-research | The 018 build children its rows name | The merged registry reads 15 iterations, the `vibe` lineage 10 and the `opus` lineage 5, and `research/review.md` ends `Final verdict: PASS` | `node -e "console.log(require('./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/findings-registry.json').metrics.iterationsCompleted)"` prints `15` |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- None block the plan. Each research run's own questions live in its `research/deep-research-strategy.md`.
- A dropped Vibe lineage re-runs first on Vibe's `deepseek-flash`, the same model, and only then on the LLM Gateway route through `cli-pi`, because Vibe's roster is closed to `deepseek-flash` and `glm-flash` [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:457]. Child 001's `plan.md` section 7 holds the procedure.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: the six `[0-9][0-9][0-9]-*/` folders beside this file
- **Parent Spec**: `../spec.md`
- **Parent Goal**: `../goal.md`, whose row for this phase binds this packet's `goal.md`
- **Decisions**: Q035 and Q038 in `../decision-record.md`
