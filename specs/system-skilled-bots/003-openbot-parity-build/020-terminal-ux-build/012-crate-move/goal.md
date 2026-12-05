---
title: "Goal: Phase 12: crate-move"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "crate move goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/012-crate-move"
    last_updated_at: "2026-12-05T13:30:00Z"
    last_updated_by: "020-012-crate-move"
    recent_action: "Moved the crate and met every criterion"
    next_safe_action: "Coordinator merges and amends epic criterion 6"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-012-crate-move"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 12: crate-move

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Move the `bots-tui` crate from `.skilled/crates/bots-tui/` to `.skilled/skills/system-skilled-bots/runtime/bots-tui/` with every live path and skill tool following it.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | One commit holds only the `git mv`, so history follows (Q109). |
| D2 | Spec folders keep their historical paths, except the commands of open units that run against the crate. |
| D3 | `target/` stays out of git and out of what the skill tools walk. |
| D4 | The epic `goal.md` and the state-folder scripts are the coordinator's and are named, not edited. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `rg -l 'crates/bots-tui' --hidden -g '!**/target/**' -g '!specs/**' .` prints nothing.
- [x] `bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0.
- [x] `node .skilled/commands/doctor/scripts/sk-skill-check.cjs .skilled/skills/system-skilled-bots` runs to a `Result:` line rather than `VALIDATOR_CANNOT_RUN`.
- [x] `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/012-crate-move/acceptance-criteria.md` prints nothing.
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
| Rename | Done | `75c52a860a7`, 210 entries, all `R100` |
| Live paths | Done | `9f18a27505c` removes `.skilled/crates/README.md`, `5404ab20ac7` holds the rewrites. The path search prints nothing |
| Packager ignore | Done | `8802254caa5`, 48 regression tests pass and the skill check runs |
| Open units | Done | `1086712f04e` re-points 008's and 010's commands |
| Gates | Done | Crate 1,090 passed, runtime 1,654 passed, both through the lock with exit 0 |

### Deviations and findings

| Item | Note |
|------|------|
| `9f18a27505c` holds only the README removal | Its `git add` stopped on the already-removed path, so the commit took only the staged removal while its message describes the rewrites. `5404ab20ac7` carries the rewrites and says so. No commit was amended |
| Rewrites done by script, not by DeepSeek workers | One link-aware script recomputed every relative link and path in 75 files in a single pass. A brief per file would have taken longer than the edit and risked depth mistakes |
<!-- /ANCHOR:log -->
