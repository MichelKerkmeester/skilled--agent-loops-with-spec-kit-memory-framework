---
title: "Goal: Relaunch from repo root and subfolder-safe Claude hook guard"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "hooks-plugins-extensions/session-handover/003-relaunch-from-repo-root"
    last_updated_at: "2026-11-30T06:00:00Z"
    last_updated_by: "orchestrator"
    recent_action: "Built and verified the relaunch root and guard fix"
    next_safe_action: "Fable review, then the operator decides the push"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "c75c86e4-c1f9-4a22-a408-ba40dca84175"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Relaunch from repo root and subfolder-safe Claude hook guard

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** A hand-over starts its receiver at the repository root, and a Claude session opened in any subfolder of a Skilled checkout keeps its hooks while other projects stay silent.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The `skilled-loop` wrapper finds the start tree: the folder the loop started in when it holds `.skilled/hooks`, else the git top of that folder when that holds one. It keeps a recorded cwd that holds its own `.skilled/hooks` unless the cwd lies strictly below the start tree, starts a cwd strictly below the start tree at the start tree, then starts a cwd inside the start folder's git checkout at that checkout's top level, then at `git -C <recorded cwd> rev-parse --show-toplevel`, and in the recorded cwd when that prints nothing. |
| D2 | The Claude guard tests `.skilled/hooks` in the project folder first, then at the git top level, where it exports `CLAUDE_PROJECT_DIR` as that top level, and exits 0 only when both miss. |
| D3 | The guard is changed in its renderer, `sync-hook-registrations.cjs`, and the settings files are regenerated from it, never edited by hand. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `node --test .skilled/hooks/session-handover/tests/*.test.cjs` reports fail 0, including the case 'a relaunch from a recorded subfolder starts the receiver at the git top level'.
- [x] The hook registration Vitest file reports fail 0, including its subfolder and other-checkout guard case.
- [x] `skilled-loop-wrapper-repo-root.test.cjs` reports fail 0, including its nested-checkout and own-tree cases.
- [x] `node .skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/sync-hook-registrations.cjs --check` prints PASS.
- [x] A `jq` count of Skilled hook commands without the new guard prints 0 for `.claude/settings.json` and for `~/.claude/settings.json`.
- [x] `validate.sh` on this packet with `--strict` prints RESULT: PASSED.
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
| Build | Done | Review fixes built red first, suites green, dispatch probe deny from the subfolder, jq proof 36 of 36 export form in both settings files |

### Deviations and findings

| Item | Note |
|------|------|
| Goal kind | Authored as a top-level goal because the folder above this packet is a track with no spec.md, so the packet has no phase parent. |
| D1 amended | The operator approved through AskUserQuestion on 2026-11-30, relayed by the coordinator, with the answer "Yes, amend D1 (Recommended)". A recorded cwd that holds its own tree now keeps the receiver there. |
| Start checkout over handoff root | The coordinator asked to prefer `SESSION_HANDOVER_REPO_ROOT` when the cwd lies under it. For a barter launch that root resolves to `barter/ai-speckit/skilled` through the `.skilled` link, so the top level of the folder the loop started in is used instead. |
| D2 extended | A review found that scripts reading `CLAUDE_PROJECT_DIR` first still saw the subfolder, so `dispatch-preflight-lint` allowed a payload it denies at the root. The fallback now exports the variable. |
| D1 amended again | A second review found that a session started at the Skilled root that ran `cd barter/ai-speckit` handed over into barter, whose `.skilled` link gives it a tree. The operator answered "Fix it", relayed by the coordinator, so the own-tree rule now skips a cwd strictly below a start folder that holds a tree. |
| D1 amended a third time | A third review found that a loop started in `barter/ai-speckit/skilled` that drifted into one of its subfolders relaunched at `barter/ai-speckit`. Under the operator's same answer "Fix it", relayed by the coordinator, a cwd strictly below the start tree now starts at the start tree, and D1 names how the start tree is found. |
<!-- /ANCHOR:log -->
