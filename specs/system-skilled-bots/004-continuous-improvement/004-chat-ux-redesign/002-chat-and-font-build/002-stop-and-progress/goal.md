---
title: "Goal: Stop a chat send and show its progress"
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
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/002-stop-and-progress"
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
# Goal: Stop a chat send and show its progress

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Let Esc stop the chat's own run and nothing else, and show the run's latest step in the working line.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The stop goes through the runtime's stop file for the one run the send started, and the screen signals only the child it spawned. |
| D2 | Step lines read `· <bot> · <step>…` on stderr, at most one a second, and the screen's filter drops every one of them. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/002-stop-and-progress --strict` prints `RESULT: PASSED`.
- [x] `rg -c --include-zero '\| (Unmet|Pending) \|' specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/002-stop-and-progress/acceptance-criteria.md` prints `0`.
- [x] `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck) && cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0.
- [x] `rg -n 'runId\?: string' .skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` prints at least one line.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` and `violations=0`.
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
| Scoped stop, SIGTERM handler, step lines, step filter | Done | T003 to T006, in `b179b35245d` |
| Polling send, Esc stop, working line, stopped turn | Done | T007 to T009, in `b179b35245d` |
| Crate gate | Done | 1260 passed 0 failed (1248 at the start), clippy `-D warnings` and `fmt --check` exit 0 |
| Runtime gate | Done | Clean env: 1889 passed of 1889, typecheck exit 0 (1886 tests at the start, `scratch/baseline.txt`) |
| Live stop in the release binary | Done | `scratch/captures/t011-*.txt`: steps `starting… 3s` then `writing… 12s`, `stopping…`, `⊘ stopped by you`, record `stopped-by-operator`, the other bot's run still alive |
| BOT-186 on an external executor | PASS | A cli-pi DeepSeek V4.1 Flash worker ran it: stub PASS, cli-pi llmgateway `glm-5.3-flash` PASS, the model read from the pi session log (`scratch/bot-186-verdict.md`) |
| BOT-187 on an external executor | PASS | The same worker setup: stub PASS with steps `working, starting, writing, finishing`, cli-pi llmgateway `glm-5.3-flash` PASS with `working` only (`scratch/bot-187-verdict.md`) |

### Deviations and findings

| Item | Note |
|------|------|
| Files beyond the table | The send's new message, effect and action live in `state/messages.rs`, `keys/mod.rs`, `update/mod.rs` and `app.rs`, and `cli/mod.rs` exports the watched send. The input hint is in `components/chat_status.rs`. The fake CLI `tests/fixtures/bots`, five crate test files, the goldens and `design/chat-mockups.md` follow mechanically. Each is a direct caller, a type or a test of the change, and the spec's file table now names them |
| Second Esc | A second Esc while a stop runs does nothing, so Esc never leaves the input while a send is out. Ctrl+C still leaves it, and the status line names `Esc stop` while sending |
| Two runs of one bot | A bot holds one live lease, so two live runs of one bot never happen in practice. The scoped stop is proven with fabricated leases in the run-control test, and the live capture keeps a second bot's run alive instead |
| Queued line on a stop | A line queued behind a stopped send goes back into the input rather than out, since the operator just stopped the bot |
| Activity calls a stop failed | `runtime/lib/activity.ts` `runGroup` files a run with exit class `operator` under `failed`, so after a stop the status row reads `✗ <bot> failed`. That predates this phase, also hits the `stop` verb, and sits outside the file table, so it is reported, not fixed |
| Real executors write text | `cli-pi`, `cli-codex`, cursor, devin and vibe log plain text, so their sends stay on `working`. Only the stub's JSON could show the other steps live (`scratch/event-words.md`) |
<!-- /ANCHOR:log -->
