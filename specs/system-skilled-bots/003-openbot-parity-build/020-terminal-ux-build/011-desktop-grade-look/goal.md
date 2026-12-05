---
title: "Goal: Phase 11: desktop-grade-look"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "desktop grade look goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look"
    last_updated_at: "2026-12-05T13:30:00Z"
    last_updated_by: "020-011-close"
    recent_action: "Closed the packet after the z2 r2 re-check passed"
    next_safe_action: "None. AC-011 stays a step the operator runs"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-011-stage-1"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 11: desktop-grade-look

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Make the bots-ui terminal app look like a dedicated desktop app, like the context repos' apps and Warp, while it stays a terminal app: research, synthesis, an operator-approved design and a build, as child 011 of phase 20.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Four stages, each with its own gate: research, synthesis, design and build (Q108). |
| D2 | The research is one `/deep:research:auto` run of 12 iterations on `deepseek-v4.1-flash-1017` at thinking `max` through `cli-pi`, one lineage `pi`. A dropped lineage re-runs on `cli-pi`, then `cli-devin`, never Vibe. |
| D3 | Fable 5.2 medium writes the synthesis and Opus medium peer-reviews it, both dispatched by the coordinator. |
| D4 | The build opens only when the last line of `design/visual-spec.md` reads `\| **Approved** \| Met \|` and 020.010 cut 2 has merged (PD-1). Stages 1 to 3 write only this folder. |
| D5 | It stays a terminal app: no desktop app, no web view, and every row names its phone-grid and `NO_COLOR` form. |
| D6 | No new key outside the approved design, no new dependency without an operator decision, and no row lets a bot start, queue, schedule or answer another bot. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `ls specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/research/lineages/pi/iterations/iteration-*.md | wc -l` prints `12`.
- [x] `rg -c '^\| DG-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/research/research.md` prints at least `1`.
- [x] `tail -n 1 specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/design/visual-spec.md` prints `| **Approved** | Met |`.
- [x] `rg -c '\| (Unmet|Pending) \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/acceptance-criteria.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look --strict` prints `RESULT: PASSED`.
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
| Scaffold | Done | `create.sh --level 3 --with-goal --with-lazy-addons`, after `recommend-level.sh --loc 1500 --files 20 --architectural` printed Level 3 |
| Research (stage 1) | Done | One `pi` lineage, 12 iterations in 734 s, exit 0, registry status `COMPLETE` with 117 key findings, 24 `DG-` ids and 43 distinct URLs; newInfoRatio fell from 0.95 to 0.3 |
| Synthesis (stage 2) | Done | `research/research.md` holds 15 ranked `DG-` rows, and the Opus medium review's nine findings read `fixed` |
| Design (stage 3) | Done | The operator approved the design under Q116, and the last line of `design/visual-spec.md` reads `\| **Approved** \| Met \|` |
| Build (stage 4) | Done | 17 DL rows built, the r1 review's findings fixed and the z2 r2 re-check passed 0/0/1. The packet closed on 2026-12-05 |

### Deviations and findings

| Item | Note |
|------|------|
| One-lineage run through `--only-lineage pi` | The runner refuses a one-lineage matrix unless `--only-lineage` names the lineage. `decision-record.md` ADR-001 records why this run uses it |
| Containment advisory | The runner recorded the docs the orchestrator wrote during the run as contested paths and kept a recoverable copy under `research/lineages/pi/containment/quarantine/1/`. No file was reverted and the lineage wrote nothing outside `research/` |
| `timeline.md` not kept | `--with-lazy-addons` also writes `timeline.md`, which the order did not ask for, so it was removed before any edit |
<!-- /ANCHOR:log -->
