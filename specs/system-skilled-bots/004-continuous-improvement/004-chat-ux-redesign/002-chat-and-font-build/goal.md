---
title: "Goal: Chat and font build"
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
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build"
    last_updated_at: "2026-12-09T07:00:02Z"
    last_updated_by: "coordinator"
    recent_action: "Closed the phase: its three children are Complete with every acceptance criterion Met"
    next_safe_action: "None: the phase is complete"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "b634c3f4-e652-4bd7-a4d8-75ad8e6917f3"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Chat and font build

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Build direction C in Claude Code's colours, Esc to stop a chat send with a progress text in its working line, and `bots ui` running in the terminal it was started in, with the JetBrainsMono Nerd Font window opening when `--terminal <name>` asks for one, each tested and run on an external executor.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The C frames in `001-references-and-mockups/scratch/mockups/frames/` and rulings Q186 to Q188 set the look, its rows and its colour roles. |
| D2 | The phases run in order 001, 002, 003, and each touches only the files its own spec names. |
| D3 | A progress text carries an event type mapped to a step, never a run's output text. |
| D4 | The screen stays readable without the font: today's marks unless `--nerd-font` is passed, the ASCII stand-ins under `--ascii`. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001-claude-code-look | `001-claude-code-look/goal.md` |
| 002-stop-and-progress | `002-stop-and-progress/goal.md` |
| 003-own-window-and-font | `003-own-window-and-font/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build --recursive --strict` prints `RESULT: PASSED` for this folder and its three children.
- [ ] `rg -c --include-zero '\| (Unmet|Pending) \|' -g acceptance-criteria.md specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build | rg -v ':0$' | wc -l` prints `0`.
- [ ] `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck) && cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0.
- [ ] `cargo clippy --locked --all-targets --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml -- -D warnings` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` and `violations=0`.
- [ ] `test -f specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/scratch/review.md && rg -c --include-zero '^- P[01] ' specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/scratch/review.md` prints `0`.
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
| Three phase children scaffolded and planned | Done | `create.sh --phase --parent` exited 0, and `validate.sh --recursive --strict` passed the children |
| Phase 001 claude-code-look | Done | Code `5410f26f5b3`, `6c716df5ac5`, `21db36c29b2`, `1f4d9886cd8`; closed in `e878cc348d2` |
| Phase 002 stop-and-progress | Done | Code `b179b35245d`; closed in `0aa8f48b3be`; BOT-186 and BOT-187 PASS on cli-pi |
| Build review | Done | `scratch/review.md`: 2 P1 and 3 P2 fixed with tests, 5 P2 open, 1 pre-existing P1-class defect outside the build's diff. After the fixes: runtime 1932 of 1932, typecheck 0, cargo test all ok, clippy and fmt 0 |
| Phase 003 own-window-and-font | Done | Code `d8cb8205547`; BOT-188 and BOT-189 PASS on cli-pi `llmgateway/deepseek-v4.1-flash-1017`; the Ghostty window shows the font and the icons, `003-own-window-and-font/scratch/captures/ui-window-nerd-font.png` |

### Deviations and findings

| Item | Note |
|------|------|
| The font row lives in `first-run-setup.ts` | Phase 003's plan named `setup-steps.ts`, which holds only the step engine. The child spec's file table is amended, so D2 holds against the amended table |
| Review remediation crossed into phase 002's files | The review's P1 on an Esc while the CLI loads was fixed in the chat send of `.skilled/bin/bots.cjs` and in `bots-tui/src/update/chat.rs`, both phase 002 files, after phase 002 had closed. The fix is a review finding on the build, so it lands under the build's review rather than reopening phase 002; D2 is stretched here and named rather than hidden |
| Split into three phases | The level helper scored the build Level 3 with a phase score of 30 of 50, threshold 25, so it became a phase parent. Its template-only plan, tasks, criteria and summary were removed. |
| Amendment: `bots ui` window follows D3 | The operator answered "Run in place (Recommended)" and then "Amend D3 to in-place (Recommended)" on 2026-12-08. The objective named the own window as the default for `bots ui`. It now says plain `bots ui` runs in the terminal it was started in, and the JetBrainsMono Nerd Font window opens when `--terminal <name>` asks for one, as the parent's amended D3 says. No completion criterion names the window, so none changed, and the binding table is unchanged. This phase's `spec.md` still describes the own window as the default, and this amendment does not edit it. |
<!-- /ANCHOR:log -->
