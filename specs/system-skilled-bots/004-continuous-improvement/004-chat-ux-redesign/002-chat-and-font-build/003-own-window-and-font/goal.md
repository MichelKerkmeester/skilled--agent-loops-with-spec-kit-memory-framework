---
title: "Goal: The bots screen in its own window in JetBrainsMono Nerd Font"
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
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/003-own-window-and-font"
    last_updated_at: "2026-12-07T15:40:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "b634c3f4-e652-4bd7-a4d8-75ad8e6917f3"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: The bots screen in its own window in JetBrainsMono Nerd Font

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Open `bots ui` in its own window in JetBrainsMono Nerd Font with the icons on, and make the setup check name the font and offer its install.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The terminal pick and its argv live in `runtime/lib/ui-window.ts`, apart from the verb, so tests drive them with a fake filesystem and env. |
| D2 | Every launch is an argv with no shell, and every launch flag is checked against its terminal's own docs before it is written. |
| D3 | `bots ui` runs in place off macOS, over SSH, inside tmux or screen, with no TTY, with `--terminal here` and inside a window it opened. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/003-own-window-and-font --strict` prints `RESULT: PASSED`.
- [ ] `rg -c --include-zero '\| (Unmet|Pending) \|' specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/003-own-window-and-font/acceptance-criteria.md` prints `0`.
- [ ] `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck)` exits 0.
- [ ] `node .skilled/bin/bots.cjs setup --check --json | jq -e '.steps[] | select(.id=="font")'` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` and `violations=0`.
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
| Phase planned | Done | `validate.sh --strict` printed `RESULT: PASSED` on the plan |
| Window launch and `--terminal` | Done | `tests/ui-window.vitest.ts` 20 passed, `tests/cli-ui.vitest.ts` 6 new passed |
| Font row and its install | Done | `tests/first-run-setup.vitest.ts` 11 new passed; `bots setup --check --json \| jq -e '.steps[] \| select(.id=="font")'` exit 0, `"state": "done"` on this Mac |
| Runtime suite | Done | Clean env: 102 files, 1926 passed of 1926, typecheck exit 0 (1889 at the start) |
| BOT-188 on cli-pi `llmgateway/deepseek-v4.1-flash-1017` | PASS | `.skilled/skills/.state/vibe-runs/c002-003-188-189/verdict.md` and `188.log`; model read from the pi session record |
| BOT-189 on the same worker | PASS | Same `verdict.md` and `189.log` |
| Playbook validator | PASS | `scenarios=165 … violations=0` |
| Operator's look at the window | Done | `scratch/captures/ui-window-nerd-font.png`: Ghostty with `--font-family=JetBrainsMono NF`, robot and branch icons drawn; the operator asked the session to check it by screenshot |

### Deviations and findings

| Item | Note |
|------|------|
| The plan named `setup-steps.ts` for the font row | That file holds only the step engine; every row is built in `firstRunSteps` in `first-run-setup.ts`, so the row went there. The spec's file table is amended to match |
| Launch Services gives a window launchd's PATH | Found on the live run's design check: the screen runs `node` and the executor CLIs by name, so PATH travels beside the marker for Ghostty and Terminal.app |
| Ghostty kept one idle instance per closed window | Found on the live run: `--quit-after-last-window-closed=true` added, per Ghostty's bundled reference |
| The suite fails one chat test inside an AI session | `cli-chat` "one step line per new event type" exits 1 with `recursion-guard-ancestry` when run under Claude Code; the clean-env tmux run passes it. Environmental, not a code fault |
<!-- /ANCHOR:log -->
