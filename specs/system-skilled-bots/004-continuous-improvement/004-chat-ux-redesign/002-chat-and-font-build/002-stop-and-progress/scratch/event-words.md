# Event words a run log ends on

`readRunProgress` in `runtime/lib/run-control.ts` reports the top-level `type` word of the last whole JSON line in a run's `stdout.log`. The chat send maps that word to a step through `SEND_STEPS` in `.skilled/bin/bots.cjs`. Read on 2026-12-07.

## Which executor writes which format

From `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts`, the `logFormat` of each executor:

| Executor | Log format |
|----------|------------|
| `cli-claude-code` | `claude-stream-json` |
| `cli-opencode` | `opencode-json` |
| `cli-deepseek-harness` | `dsh-json` |
| `cli-codex`, `cli-cursor`, `cli-devin`, `cli-pi`, `cli-mistral-vibe` | `text` |

## Words each format writes

| Format | Source | Top-level words |
|--------|--------|-----------------|
| `claude-stream-json` | the stub run: `runtime/tests/fixtures/stub-executor/claude-stub.cjs`, its `events` array | `system`, `assistant`, `result`. A tool call sits inside an `assistant` event and its result arrives as a `user` event |
| `opencode-json` | `readOpencodeFinalText` in `runtime/lib/dispatch.ts` reads `text` events with a `part` | `step_start`, `text`, `step_finish` |
| `dsh-json` | `readDshFinalText` in `runtime/lib/dispatch.ts` | `text`, `final` |
| `text` | no JSON lines | none, so the step stays `working` |

## Runs read

- **Stub chat send.** The test "writes one step line per new event type…" in `runtime/tests/cli-chat.vitest.ts` runs the claude stub with `STUB:event-gap=1` and sees `system`, `assistant` and `result`, which become `starting`, `writing` and `finishing`.
- **Real executor sends.** Three real bot runs on this Mac, all on `deepseek-flash` through a text-format executor: `local%2Fbots-drain-probe/runs/20261124T150904Z-d4b0003d`, `local%2Fbots-model-probe/runs/20261124T144005Z-31faf449` and `skilled-scratch%2Fbots-live-consumer/runs/20261122T230742Z-513cb828`, under `.skilled/skills/.state/system-skilled-bots/` in the primary checkout. Each `stdout.log` holds plain text (`PONG`, one prose line) and no JSON line, so `lastEvent` is null and the step stays `working`.

No real run on a JSON executor was read. The `claude-stream-json` words come from the stub, and the `opencode-json` and `dsh-json` words come from the readers in code. A `cli-claude-code` send cannot be run from this session, because the recursion guard refuses that executor inside a Claude process tree.

## The step map as built

| Word | Step |
|------|------|
| `system` | starting |
| `assistant`, `text` | writing |
| `user`, `tool`, `tool_use`, `tool_result` | using a tool |
| `result`, `final` | finishing |
| any other word, such as `step_start` or `step_finish`, or none | working |
