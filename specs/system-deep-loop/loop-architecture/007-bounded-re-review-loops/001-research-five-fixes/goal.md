---
title: "Goal: Research five proposed fixes for deep-review loops that run many rounds without converging"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "bounded re review loops goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/001-research-five-fixes"
    last_updated_at: "2026-12-09T07:30:00Z"
    last_updated_by: "orchestrator"
    recent_action: "Authored the durable directive"
    next_safe_action: "Run the deep-research loop against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "dlh-007-bounded-re-review-loops"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Research five proposed fixes for deep-review loops that run many rounds without converging

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Decide which of the five fixes proposed by the 25-round review-loop audit hold up, so a later packet builds only those.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The research runs through the `/deep:research` workflow for exactly 5 iterations, never a hand-rolled loop. |
| D2 | GPT models run only through cli-codex on the OpenAI provider, as `gpt-6-luna` at `max` effort and `fast` tier. A quota or credit limit stops the run; the executor and model never change. |
| D3 | This packet builds none of the fixes. It writes only inside its own folder. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `ls research/iterations/iteration-*.md | wc -l` prints 5.
- [x] `research/research.md` exists and names a verdict of adopt, adapt or drop for each of the five fixes.
- [x] `validate.sh specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG
<!-- FILL: Record each step with its command output. Keep this table current. GOOD: T001 Done. `ls logs/archive | wc -l` printed 3. WEAK: Progress is good. -->

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Packet scaffold | Done | `create.sh --path` printed the Level 1 tree |
| Codex login | Done | `codex login status` printed `Logged in using ChatGPT` |
| Five iterations | Done | `ls research/iterations/iteration-*.md \| wc -l` printed 5; `verify-iteration.cjs` passed each |
| Synthesis | Done | `research/research.md` holds a verdict for each fix; `synthesis_complete` at ledger sequence 15 |

### Deviations and findings

| Item | Note |
|------|------|
| Parent `graph-metadata.json` | `create.sh` added this packet to the sub-track's `children_ids`. That write is the script's, as the spec authoring card states. |
| Iteration 1 redispatch | The first cli-codex dispatch stopped at Gate 3 and wrote nothing, because `dispatch-iteration.cjs` sends no child-dispatch preamble. The one allowed redispatch, and iterations 2 to 5, carried the preamble from the cli-external-orchestration shared reference. |
<!-- /ANCHOR:log -->
