---
title: "Implementation Summary"
description: "bots ui opens its own window in JetBrainsMono Nerd Font where there is a desktop, and the setup check has a font row that offers the install after a yes."
trigger_phrases:
  - "own window and font implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/003-own-window-and-font"
    last_updated_at: "2026-12-07T19:40:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Checked the live Ghostty window: the font and the Nerd Font icons draw"
    next_safe_action: "None in this phase; the docs follow in parent phase 003"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts"
      - ".skilled/bin/bots.cjs"
      - ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-own-window-and-font"
      parent_session_id: null
    completion_pct: 95
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: The bots screen in its own window in JetBrainsMono Nerd Font

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 003-own-window-and-font |
| **Completed** | 2026-12-07 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

On macOS at a desktop terminal, `bots ui` now opens the screen in a new window of the first installed of Ghostty, WezTerm, kitty and Terminal.app, started in `JetBrainsMono NF` and given `--nerd-font`, and exits 0. `--terminal <ghostty|wezterm|kitty|terminal|here>` names one, and `here` runs the screen in the current terminal as before. The screen runs in place off macOS, over SSH, inside tmux or screen, without a TTY on stdin and stdout, and inside a window `bots ui` opened, which it knows by `BOTS_UI_WINDOW=1` in the window's env. A named terminal that is not installed exits 2 and names the ones found. `--nerd-font` now also reaches the screen in place.

`bots setup --check` has a `font` row after the screen row. It passes when a JetBrainsMono Nerd Font file is in `~/Library/Fonts` or `/Library/Fonts`, reads missing with `brew install --cask font-jetbrains-mono-nerd-font` otherwise, and is unavailable off macOS. `bots setup` runs that command only after a typed yes, and records a no or a host without brew as skipped. `/doctor:bots` names the row and its next step.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `runtime/lib/ui-window.ts` | Create | `planWindow`: the in-place rules, the pick and each terminal's argv |
| `.skilled/bin/bots.cjs` | Modify | `--terminal` and `--nerd-font` on `ui`; `uiOpenWindow` spawns the window detached with no shell and waits for it to start, and for a launcher to exit 0; the usage text |
| `runtime/lib/first-run-setup.ts` | Modify | `fontStep` and its place in `firstRunSteps` |
| `runtime/tests/ui-window.vitest.ts` | Create | The pick order, each argv and every in-place case |
| `runtime/tests/cli-ui.vitest.ts`, `first-run-setup.vitest.ts`, `cli-setup.vitest.ts` | Modify | The flag, the launch, the refusal and the font row |
| `.skilled/commands/doctor/bots.md` | Modify | The font row in the doctor's report; the `.claude` and `.opencode` copies are links to it |
| `manual-testing-playbook/terminal-screen/ui-own-window.md`, `setup-font-row.md`, the root page | Create, Modify | BOT-188 and BOT-189 |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Each part got its failing test first: the pick and the argv rows, the in-place cases, the flag and the launch through an injected spawn, then the font row on a fake folder. The argv rows follow `scratch/terminal-flags.md`, where Ghostty and Terminal.app were tried on this Mac and WezTerm and kitty come from their docs. A live `bots ui` from Terminal.app opened Ghostty with the built argv, which showed two gaps the plan had missed, both now fixed: a window started through Launch Services gets launchd's short PATH, so PATH travels beside the marker, and each Ghostty instance stayed running after its window closed, so Ghostty gets `--quit-after-last-window-closed=true`. A cli-pi DeepSeek V4.1 Flash worker on llmgateway ran BOT-188 and BOT-189 and both passed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The build was split into three phases on separate parts of the code | The level helper scored it Level 3 with a phase score of 30 of 50, and the look, the send and the launch touch different files |
| The font row lives in `first-run-setup.ts`, not `setup-steps.ts` as the plan named | `setup-steps.ts` holds the step engine and the record. Every setup row, `screen` and `tool:cargo` among them, is built in `firstRunSteps` in `first-run-setup.ts`, so the row sits beside them. Recorded as an amendment in `spec.md` |
| The in-place rules come before a named terminal | A window nobody can see is never wanted, so `--terminal kitty` inside tmux still runs in place |
| The font install records no undo | Other apps use the font, so `--remove` leaves it |
| The window carries the caller's PATH and a named list of settings | The screen runs `node` and the executor CLIs by name, and launchd's PATH holds neither; the state root and the look settings would otherwise differ from the caller's. Credentials are never put on an argv |
| A window is reported opened only once it started | The review found `bots ui` claimed a window on a refused launcher; `open` and `osascript` exit with whether macOS opened it |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `npm test && npm run typecheck`, clean env in detached tmux | 102 files, 1926 passed of 1926, exit 0 (1889 at the start, +37) |
| `node .skilled/bin/bots.cjs setup --check --json \| jq -e '.steps[] \| select(.id=="font")'` on this Mac | `"state": "done"`, exit 0 |
| `quality-gate.cjs --files` on the seven changed code files | `NO_BLOCKER_FOUND`, exit 0 |
| Review of the build's code | Two P1 and three P2 fixed with tests, the rest open as P2: `../scratch/review.md` |
| `sync-runtime-mirrors.cjs --check` | `PASS: 271 mirrors across 10 trees are in sync` |
| Playbook validator | `PASS … scenarios=165 … violations=0` |
| BOT-188 and BOT-189 on cli-pi `llmgateway/deepseek-v4.1-flash-1017` | Both PASS, `.skilled/skills/.state/vibe-runs/c002-003-188-189/verdict.md`; model read from the pi session record |
| Live `bots ui` from Terminal.app | Ghostty started with `--font-family=JetBrainsMono NF -e … ui --terminal here --nerd-font`; the first window sat at the macOS Gatekeeper prompt |
| Live `bots ui` on a checkout with bots | Ghostty pid 62461 with `--font-family=JetBrainsMono NF`; `scratch/captures/ui-window-nerd-font.png` shows the robot and branch icons drawn, checked by the session at the operator's direction |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A first Ghostty launch stops at Gatekeeper.** A Homebrew Ghostty carries `com.apple.quarantine`, so its first launch shows the Gatekeeper prompt and the command inside does not start until someone clicks Open. Once approved, the window shows the screen in the font with the icons (SC-001, `scratch/captures/ui-window-nerd-font.png`).
2. **WezTerm and kitty argv are inferred.** Each part is in their docs, but neither is installed here, so neither was opened.
3. **Only named variables reach a Ghostty or Terminal.app window.** PATH, the state root, `XDG_STATE_HOME`, `NO_COLOR`, `BOTS_NO_MOTION`, `BOTS_NO_BG_QUERY`, `EDITOR` and `VISUAL` are carried. A credential an executor CLI reads only from the environment is not, so such a CLI needs its key in its own config or the shell profile the window loads.
4. **`--nerd-font` goes to every window**, as REQ-001 asks. Terminal.app has no symbol fallback, so without the font it draws the icons as boxes until the setup row's install runs.
<!-- /ANCHOR:limitations -->
