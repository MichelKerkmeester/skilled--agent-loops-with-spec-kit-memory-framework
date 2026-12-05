---
title: "Goal: Phase 8: screen-captures"
description: "The durable directive and completion criteria this packet executes against, so every screen of the terminal app is captured before and after the 020 build."
trigger_phrases:
  - "screen captures goal"
  - "phase 8 screen captures goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures"
    last_updated_at: "2026-12-02T09:10:53Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-008-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 8: screen-captures

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Capture every screen and UI state of the `bots-ui` terminal app as PNG, a before set now and an after set once 020.007 has merged, through tmux emulation and a real Terminal window, as child 008 of phase 20, writing no product file.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | A before set at the `Base:` sha, before any 020 crate change, and an after set once 020.007 has merged (Q071). The child closes only after the after set. |
| D2 | No file under `.skilled/` is written, except the skill folder's capture set, which the closing change replaces with the after set (operator amendment). The harness lives in `scratch/capture/`, reads the crate and runs its release binary. |
| D3 | Both methods (Q072): the real binary in tmux, each frame rendered to PNG, and one Terminal.app window shot with `screencapture -l` (Q073). Keys go through `tmux send-keys`. No computer use. |
| D4 | Data comes only from a harness shim over the crate's fake bots CLI, never the real `bots.cjs`, with temp `HOME`, `XDG_STATE_HOME`, `SKILLED_BOTS_STATE_ROOT` and `TMPDIR` and a fake `security` first on `PATH`, all on the `bots-ui` command alone. A state the shim cannot serve is listed as unreachable with its reason. |
| D5 | No `launchctl`, `brew`, keychain or network call. tmux runs on a private socket. Kill only the harness's own tmux server, never a process by pid, name or pattern, and close only the recorded window id. |
| D6 | A missing Screen Recording or Automation permission is recorded once, never retried in a loop, never changes the exit code and keeps the window row `Unmet` until the operator grants it or waives the row. |
| D7 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D8 | One Fable 5.2 medium review of each set. A usage limit stops it. No Opus stand-in. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/acceptance-criteria.md` prints nothing.
- [x] `cd specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures && for s in before:B after:A; do n=$(ls captures/${s%:*}/emulated/*.png | rg -c .); y=$(rg -c "^\| ${s#*:}[0-9]{2,3} \|.*\| yes \|$" inventory.md); [ "$n" = "$y" ] || echo "mismatch $s"; done` prints nothing.
- [x] `ls specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/*/window/*.png | rg -c .` prints `14`, or AC-005 and AC-009 read `Waived` against a decision row.
- [x] `/usr/bin/python3 $PWD/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/scratch/capture/render.py --self-test` prints `self-test ok`.
- [x] `rg -c '\| (fable|opus) \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/evidence/review.md` prints at least `2`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/evidence/review.md` prints nothing.
- [x] `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' | while read c; do git show --name-only --format= $c; done | rg -v '^\.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/' | rg -c '^\.skilled/'` prints nothing, and `diff <(ls specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/after/emulated | rg '\.png$') <(ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop | rg '\.png$' | rg -v '^window-')` prints nothing.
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
| Goal authored | Done | `check-goal.cjs` prints `RESULT: PASSED`, and `goal.cjs packet` prints `packet_budget=unknown`, as a child slice does |
| Before set | Done | 87 emulated and 7 window shots at the `Base:` crate tree, Fable 5.2 medium review round 2 passed, the window shots retaken with no new `bots-cap` line in `~/.zsh_history` (0 before, 0 after) |
| After set | Done | 103 emulated shots at `After base:` `2a9388c5ad0`, published to the skill folder with the same head's 16 phone shots. No window shot, ADR-002 proposed. The Opus 5.5 medium review is the coordinator's after this handoff |
| Close | Done | 2026-12-05: z2 r1 and z2 r2 passed on Opus 5.5 medium. ADR-002 was accepted under epic Q137, so criterion 3 holds by AC-009 `Waived`. Strict validation prints `RESULT: PASSED` with no `Unmet` row |

### Deviations and findings

| Item | Note |
|------|------|
| Operator answers | Q070 to Q074 in `../../decision-record.md` fix the home, the timing, the method, the window fallback and the worktree |
| Operator amendment of 2026-12-03 | App screenshots live in the skill folder. D2, REQ-007, AC-007, criterion 6, the plan and the tasks now copy the after set to `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/` in the change that closes this child, replacing the set there. Criterion 6 is open again until that copy lands |
| Second operator amendment of 2026-12-03 | The skill folder's captures split into `desktop/` and `mobile/` (Q090, ADR-001). The 94 current captures moved to `terminal-screen/desktop/`, and `mobile/` waits for 020.009's phone after set. The epic's Q107 ungrouped the emulated shots into the root of `desktop/`, and a real-window shot goes there too with a `window-` filename prefix. D2, T014, the plan and criterion 6 name `desktop/`. The directive is unchanged |
| Q127 review model | The operator ended Fable reviews on 2026-12-04 (Q127), so criterion 5 accepts `(fable\|opus) \| medium` and the after-set review runs on Opus 5.5 medium |
| Three-digit shots | The after set holds shots 100 to 104, so criterion 2 counts `[0-9]{2,3}` |
| After-set window shots | Skipped, because an unattended run never drives the operator's Terminal windows. ADR-002 proposes the waiver for criterion 3 and AC-009 |
<!-- /ANCHOR:log -->
