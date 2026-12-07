---
title: "Implementation Summary"
description: "Esc stops the chat's own send through the run's stop file, and the working line names the step the run reached beside the seconds."
trigger_phrases:
  - "stop and progress implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/002-stop-and-progress"
    last_updated_at: "2026-12-07T17:23:35Z"
    last_updated_by: "generate-context"
    recent_action: "Closed the phase: T001 to T013 done at b179b35245d"
    next_safe_action: "Start phase 003, own window and font"
    packet_purpose: "Purpose: Esc stops the chat's own run and nothing else, and the working line shows the run's latest step, as Q188 ruled."
    blockers: []
    key_files:
      - ".skilled/bin/bots.cjs"
      - ".skilled/skills/system-skilled-bots/runtime/lib/run-control.ts"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-stop-and-progress"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "6737c540-f002-4b67-bd34-1d7f4f8ba0ed"
      workspace: "/Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign"
      savedAt: "2026-12-07T17:23:35Z"
      locatorKind: "transcript_path"
      version: 1
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Stop a chat send and show its progress

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-stop-and-progress |
| **Completed** | 2026-12-07 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A chat send can now be stopped, and while it runs the working line says what its run is doing. Esc on a send that is out sends SIGTERM to the bots CLI the screen started, and to nothing else. The CLI finds its own run by the lease that names its pid, asks that run to stop through its stop file, waits for the run to record the stop, and exits. A CLI still alive ten seconds after the signal is killed with its process group.

While the run works, the CLI writes `· <bot> · <step>…` each time the run's last event type maps to a new step, at most once a second. The screen reads those lines while it waits and draws `hello · using a tool… 14s · Esc to stop`. A stopped turn draws `⊘ stopped by you` behind the stopped mark, never as a red failure, and its line does not come back into the input.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `runtime/lib/run-control.ts` | Modify | `requestStop` takes an optional run id |
| `.skilled/bin/bots.cjs` | Modify | `watchSend`: the SIGTERM handler for the send's own run and the step lines |
| `bots-tui/src/cli/write.rs`, `cli/child.rs`, `cli/mod.rs` | Modify | `chat_send_watched` polls, reports steps, signals its child and kills the group after the grace |
| `bots-tui/src/data.rs`, `state/messages.rs`, `app.rs` | Modify | The chat worker's stop flag, `Effect::ChatStop` and `Msg::ChatProgress` |
| `bots-tui/src/keys/chat.rs`, `keys/mod.rs`, `update/chat.rs`, `update/mod.rs`, `state/chat.rs` | Modify | `Esc stop` while a send is out, one stop per send, and the stopped outcome |
| `bots-tui/src/components/working_line.rs`, `turn.rs`, `chat_status.rs` | Modify | The step in the working line, the stopped turn and the `Esc stop` hint |
| Runtime and crate tests, the fake CLI, goldens, chat frames | Modify | Tests first for each step, and the drawn text rewritten |
| `manual-testing-playbook/terminal-screen/chat-stop-send.md`, `chat-send-progress.md` | Create | BOT-186 and BOT-187 |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Each step got its failing test first: the scoped stop, the SIGTERM handler, the step lines and the filter in the runtime, then the polling send, the Esc mapping, the working line and the stopped turn in the crate. The code landed in `b179b35245d`. The release binary then stopped a live send on the stub in tmux, and a cli-pi DeepSeek V4.1 Flash worker ran both scenarios on the stub and on a real cli-pi bot.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The build was split into three phases on separate parts of the code | The level helper scored it Level 3 with a phase score of 30 of 50, and the look, the send and the launch touch different files |
| The screen signals only its own child, and the CLI stops its run | The run's stop file is the runtime's own path, so the run records the stop and no executor is cut off mid-record |
| A ten second grace before the group kill | The run looks for a stop once a second and gives its executor five seconds after SIGTERM |
| Esc does nothing during a stop, and Ctrl+C leaves the input | One stop per send, and the operator can still leave while it runs |
| A queued line goes back to the input after a stop | The operator just stopped the bot, so nothing new goes out on its own |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cargo test --locked` | 1260 passed, 0 failed (1248 at the start) |
| clippy `-D warnings`, `cargo fmt --check` | Exit 0 |
| `npm test`, `npm run typecheck` in a clean env | 1889 passed of 1889, typecheck exit 0 (1886 tests at the start) |
| Live stop in the release binary | `scratch/captures/t011-*.txt`: the steps, `stopping…`, `⊘ stopped by you`, record `stopped-by-operator`, the other bot's run alive |
| BOT-186, BOT-187 on an external executor | PASS on the stub and on cli-pi llmgateway `glm-5.3-flash` (`scratch/bot-186-verdict.md`, `scratch/bot-187-verdict.md`) |
| Playbook validator | `PASS`, 163 scenarios, `violations=0` |
| `validate.sh --strict` | `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A stop reads as failed in Activity.** `runtime/lib/activity.ts` files a run with exit class `operator` under `failed`, so the status row reads `✗ <bot> failed` after a stop. This predates the phase and also hits the `stop` verb.
2. **Real executors show `working` only.** `cli-pi`, `cli-codex`, cursor, devin and vibe log plain text, so no event word reaches the step map.
3. **Stale wording.** BOT-094, the crate `README.md` and `src/components/README.md` still describe the old chat; the parent's docs pass owns them.
<!-- /ANCHOR:limitations -->
