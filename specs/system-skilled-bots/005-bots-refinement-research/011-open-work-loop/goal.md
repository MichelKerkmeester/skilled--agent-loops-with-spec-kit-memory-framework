---
title: "Goal: Open work loop for the bots refinement build"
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
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/011-open-work-loop"
    last_updated_at: "2026-12-10T17:35:17Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "4f6a06d2-2153-4731-a807-4f2a7910af92"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Open work loop for the bots refinement build

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Close the open work the bots refinement build left, bring the bots playbook and feature catalog in line with it, prove each change by running its scenario, then refine the bots in rotating review cycles until they converge.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The work runs in four stages, in order: the 15 open items, then the playbook and catalog, then scenario runs in a disposable checkout, then the refinement cycles. |
| D2 | Each refinement cycle reviews one area in this rotation: runtime logic and CLI commands, docs against the code, slash commands and assets, CLI UX, tests, terminal app UI and UX. Each cycle adds one row to this packet's `cycles.md`. |
| D3 | A change is built only with a concrete failure, `path:line` evidence, why the current guard misses it, the smallest change and a check against the decision records. Anything short of that is logged as an observation. No abstraction, option or layer that no current failure needs. |
| D4 | GPT Luna at max effort on the fast tier through cli-codex does most work. DeepSeek Flash at max effort, through cli-mistral-vibe or cli-opencode on OpenCode Go, is used where it fits better, such as a wide review fan-out. Opus at medium effort is used only for a UI task both got wrong twice. Each switch is logged with its reason. |
| D5 | The main session verifies every worker result itself: diff review, test reruns, comment hygiene and strict validation. A worker's report is a claim until then. |
| D6 | The loop stops after a full six-cycle rotation with no fix that passes D3, after two consecutive cycles with no P0 or P1, or after 12 cycles at most. A cycle whose P0 and P1 count does not fall from the last cycle on the same area stops the loop and asks the operator. Findings open at any stop are logged in `cycles.md` as follow-ups. |
| D7 | Each closed cycle is committed on branch `worktrees/671-bots-refinement-research`, and the branch is pushed once the loop stops. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] Phases 004 and 005 under `specs/system-skilled-bots/005-bots-refinement-research/` each read `Complete` in their `spec.md` Status row, with 0 unchecked boxes in their `tasks.md`.
- [ ] The prompt `bots runs` routes to the status mode and `bots run` to the run mode, and a regression test asserting both passes.
- [ ] Every open item from 1 to 15 is closed or carries a logged reason in this packet's `tasks.md`, and `generate-trigger-index.mjs --check` exits 0.
- [ ] The bots `manual-testing-playbook/` and `feature-catalog/` each name every behavior the build changed, and `cycles.md` records each new or changed scenario's command, output and verdict, with no FAIL left open.
- [ ] `cycles.md` ends on a stop row naming a full clean rotation, two cycles in a row with no P0 or P1, the 12-cycle cap or a no-progress stop, with open findings listed as follow-ups.
- [ ] On the final commit the bots runtime vitest suite, the bots-tui `cargo test`, `cargo fmt --check`, `cargo clippy` and `post-commit-leg.test.sh` all report 0 failures.
- [ ] `validate.sh --strict --recursive` on `specs/system-skilled-bots/005-bots-refinement-research` prints `RESULT: PASSED` for every folder, and `git status -sb` shows the branch even with its origin.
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
| Packet docs | Done | `validate.sh --strict` on this folder printed `RESULT: PASSED` |

### Deviations and findings

| Item | Note |
|------|------|
| Status sample twin | The packet first planned a Rust fixture copy of the status sample. No such file exists, so T006 records that and REQ-002 names the one sample |
<!-- /ANCHOR:log -->
