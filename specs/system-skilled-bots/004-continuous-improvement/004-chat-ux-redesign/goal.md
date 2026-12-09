---
title: "Goal: Chat UX redesign closer to Claude Code and Warp, with JetBrains Mono Nerd Font by default"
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
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign"
    last_updated_at: "2026-12-07T11:20:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "96abd25b-636e-41d8-b20f-5f3a4e9147b5"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Chat UX redesign closer to Claude Code and Warp, with JetBrains Mono Nerd Font by default

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Make the bots chat, its input, its working line and its typing look and behave like Claude Code and Warp, with `bots ui` running in the terminal it was started in, JetBrains Mono Nerd Font available on request and as the setup default, and the work merged into `main`.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The operator picks a mockup direction before any crate or runtime file changes (Q182). |
| D2 | Claude Code and Warp are studied as patterns only: no code, asset or value is copied from either (Q185). |
| D3 | The font default means all four of Q184: an own window in JetBrainsMono Nerd Font opens when `--terminal <name>` asks for one, Nerd Font icons with today's marks as the fallback, a setup check that offers the install, and pictures in that font. Plain `bots ui` runs in the terminal it was started in, and the screen stays readable without the font. |
| D4 | Every behaviour change lands with a test that failed first, and ships a playbook scenario run for real on an external executor CLI, never by Claude. |
| D5 | Claude agents are Opus 5.5 medium by default, and Opus 5.5 high when the operator names it, still at most three at once. DeepSeek workers at most eight on disjoint files. |
| D6 | A font install, a release publish, a push to `main` and the worktree removal each wait for the operator's yes in this session. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001-references-and-mockups | `001-references-and-mockups/goal.md` |
| 002-chat-and-font-build | `002-chat-and-font-build/goal.md` |
| 003-docs-pictures-and-merge | `003-docs-pictures-and-merge/goal.md` |
| 004-open-items-fixes | `004-open-items-fixes/goal.md` |
| 005-tellurion-picks | `005-tellurion-picks/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign --recursive --strict` prints `RESULT: PASSED` for the parent and its five children.
- [x] `rg -l '\| (Unmet|Pending) \|' -g acceptance-criteria.md specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign | rg -c --include-zero .` prints `0`.
- [x] `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck && cargo test --locked --manifest-path bots-tui/Cargo.toml)` exits 0.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` and `violations=0`.
- [x] `git fetch origin && git merge-base --is-ancestor f723d8c4e01 origin/main` exits 0.
- [x] `git worktree list | rg -c --include-zero '/661-openbot-chat-ux-redesign'` prints `0`.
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
| Packet scaffolded with three children in worktree 661 | Done | `create.sh --level phase-parent` and `--phase --phases 3` exited 0 on 2026-12-07 |
| Rulings Q184 and Q185 recorded, Q182 carried | Done | `decision-record.md` |
| Phase 001 closed, direction C picked (Q186), colours and scope ruled (Q187, Q188) | Done | `665c12cdf22`, `68f6fd8c18a`, `164d7c60536` |
| Phase 002 planned as three phases with goals | Done | `002-chat-and-font-build/goal.md`, `check-goal.cjs` passed on all four goals |
| Phase 005 bound by phase-add | Done | `005-tellurion-picks/goal.md` written and its binding row added here. `check-goal.cjs` printed `RESULT: PASSED (5/5 checks)` and `goal.cjs packet` printed `packet_budget=ok`. |
| Goal complete | Done | All six criteria pass on main f723d8c4e01: AC-006 waived by ADR-001 in phase 004; worktree 661 removed with its review state copied to ~/Archive/chat-ux-review-state; criterion 5 now names f723d8c4e01 because the 661 branch was deleted; follow-up: the root BOT-190 to BOT-194 playbook cells were never covered by a trusted review lineage |

### Deviations and findings

| Item | Note |
|------|------|
| Phase 002 split into three phases | The level helper scored the build Level 3 with a phase score of 30 of 50, so `002-chat-and-font-build` became a phase parent with `001-claude-code-look`, `002-stop-and-progress` and `003-own-window-and-font`. Its binding row here is unchanged |
| Placeholder child removed | The phase-parent scaffold made `001-validation-phase-PROVIDE-DESCRIPTIVE-SLUG`; it was deleted and the three named phases renumbered 001 to 003 |
| Amendment: phase 004 bound, child count set to five | The operator answered "Amend it (Recommended)" on 2026-12-08. The amendment adds the binding row for `004-open-items-fixes/goal.md` and changes the child count in the first completion criterion to five, for phases 001 to 005. No decision changed. |
| Phase 005 left unbound | `005-tellurion-picks/goal.md` did not exist when the 004 amendment was made on 2026-12-08, so its binding row was left out. The 005 goal was written later, and its row is added by phase-add. Until then the checker reported the missing 005 row. |
| Amendment: D5 model tier | Asked how to settle D5 on 2026-12-08, the operator answered "Amend D5 (Recommended)". D5 now reads: Claude agents are Opus 5.5 medium by default, and Opus 5.5 high when the operator names it, still at most three at once. The DeepSeek clause is unchanged, and no other decision changed. |
| 005 agents ran on Opus high | The build and close-out agents for `005-tellurion-picks` ran on Opus high before this amendment, and the amendment now covers them. That phase's folder records no model; the evidence is the orchestrating session's own dispatch record, which sent those agents as the `opus-high` agent type. |
| Amendment: D3 in place | The operator answered "Amend D3 to in-place (Recommended)" on 2026-12-08, to a logic-sync question. D3 named an own window as the font default, but the operator had already chosen "Run in place (Recommended)" for the launch. D3 now opens the own window only when `--terminal <name>` asks for one, and plain `bots ui` runs in the terminal it was started in. No other decision changed. The phase-001 window choice recorded as Q186 is superseded, since it opened a window in the first of four terminals found installed (Ghostty, WezTerm, kitty, Terminal.app). `005-tellurion-picks/004-terminal-agnostic-launch` built the in-place default. |
| Child objectives still name the own window | `002-chat-and-font-build/goal.md` and `002-chat-and-font-build/003-own-window-and-font/goal.md` still open with `bots ui` in its own window and no condition on `--terminal`. This amendment did not edit them, because its write scope is this goal. Each needs the same change before its next check. |
| Objective still reads as a default terminal app | The objective says the terminal app opens in JetBrains Mono Nerd Font by default. Plain `bots ui` no longer opens a terminal app, so that sentence no longer matches D3 for the default launch. The objective was not changed, because this amendment covers D3 only. The operator decides whether it changes. |
| Amendment: objective matches D3 | The operator answered "Reword to match D3 (Recommended)" on 2026-12-08. The objective still named the terminal app opening in JetBrains Mono Nerd Font by default, which no longer matched D3 after the in-place amendment. It now says `bots ui` runs in the terminal it was started in, with the font available on request and as the setup default. No decision and no completion criterion changed. This closes the last two rows above, now that both child goals carry the same change. The parent `spec.md` and the child specs still describe the own window as the default, and this amendment does not edit them. |
<!-- /ANCHOR:log -->
