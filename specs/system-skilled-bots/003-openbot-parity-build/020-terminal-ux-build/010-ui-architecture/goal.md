---
title: "Goal: Phase 10: ui-architecture"
description: "What the ui-architecture child must deliver: research, a design and a build that make the terminal app easy to style, with a component library and a clear module layout."
trigger_phrases:
  - "ui architecture goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture"
    last_updated_at: "2026-12-02T22:28:47Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-010-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 10: ui-architecture

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Make the bots-ui terminal app easy to style from one place, give it a library of named components with a gallery, and give its files and modules a clear layout, with no drawn byte and no key changed.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Three stages: research, then design, then a build the coordinator dispatches after the design review and the operator's word. Stages 1 and 2 write no product code. |
| D2 | No new dependency in `Cargo.toml` (PD-3). |
| D3 | The restructure changes no drawn byte and no key. The new look stays 020.009's and the keys stay 020.001's. |
| D4 | 020.005's TX-17 owns the four palettes and `--theme`. This child owns the shape they fill. `NO_COLOR`, `--ascii`, `TERM=dumb` and the 16, 256 and truecolor tiers keep working. |
| D5 | A style file under the state root, if the design has one, stays owner only and is never executed. |
| D6 | No option, trait or layer without a present user. |
| D7 | Build order: after 019.003 and before 020.009's build (AD-2, reversible until the build starts). |
| D8 | Nothing lets a bot start, queue, schedule or answer another bot. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture --strict` prints `RESULT: PASSED`.
- [ ] `test -s specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/research/research.md && echo yes` prints `yes`.
- [ ] `tail -n 1 specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md` prints `| **Approved** | Met |`.
- [ ] `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `check-goal.cjs` prints `RESULT: PASSED` |
| Stage 1 research | Done | `research/research.md`, ten iterations, two lineages. The build waits for the design and the operator |

### Deviations and findings

| Item | Note |
|------|------|
| Scaffold written by the orchestrator | The draft docs were shorter than a worker brief |
<!-- /ANCHOR:log -->
