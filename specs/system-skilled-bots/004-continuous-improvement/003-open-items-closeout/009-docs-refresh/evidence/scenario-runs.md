# Scenario Runs: Phase 9: docs-refresh

Each run was driven by a `pi-worker.sh` DeepSeek worker. The worker called `run-scenario.sh`, which ran the scenario's bash block in a detached tmux session under `env -i` with HOME, PATH, TERM and LLMGATEWAY_API_KEY only, then judged the log against the scenario's Expected lines. Each verdict below was checked again against its log by the lane writer. The external variant defines a bot on `pi` with llmgateway GLM 5.3 Flash; setup starts no bot run, so the model is never called.

The doc refresh changes one operator-visible behaviour, the channel setup sheet printed without inline code marks, so BOT-184 is its scenario. Three existing scenarios had expectations corrected by the alignment, BOT-040's ten row keys, BOT-043's licence and closed stdin, and BOT-057's live skill sizes, so each was run once on the stub to confirm the new text. None defines an executor variant.

| Scenario | Executor | Result | Evidence |
|---|---|---|---|
| BOT-184 | stub executor (cli-codex stand-in), first run | FAIL | Sheet count `1`, `exit=5`, the four steps and `secret value for telegram:`, `0` backticks and `0` configs held, but the anchored first-step grep printed `0`: the pseudo-terminal writes `^D` and two backspaces ahead of step 1. The scenario now matches the step without the line-start anchor. Log: `runs/BOT-184-stub.txt`. |
| BOT-184 | pi llmgateway/glm-5.3-flash, first run | FAIL | The same output and the same `0` from the anchored grep, for the same pseudo-terminal echo. Log: `runs/BOT-184-external.txt`. |
| BOT-184 | stub executor (cli-codex stand-in) | PASS | `1`, `exit=5`, `1. Open BotFather at https://t.me/BotFather and send /newbot.` and the other three steps, `secret value for telegram:`, then `1` bare first step, `0` backticks, `0` configs, `SCENARIO-DONE exit=0`. Log: `runs/BOT-184-stub-r2.txt`. |
| BOT-184 | pi llmgateway/glm-5.3-flash | PASS | The same lines: `1`, `exit=5`, the four bare steps, `1`, `0`, `0`. Log: `runs/BOT-184-external-r2.txt`. |
| BOT-040 | stub (no executor runs a model) | PASS | `bots: no activity`, the four groups `needs_you`, `done`, `stopped`, `failed` in order, and each JSON row keyed `botId,identity,state,at,actor,runId,schedule,reason,detail,progress`. Log: `runs/BOT-040-stub.txt`. |
| BOT-043 | stub binary | PASS | `bots: ui-unavailable` exit 4, `bots: ui-not-built` exit 4 with the build command, the stub's `exit=7`, `6:license = "MIT AND Apache-2.0"`, and no copied header. Log: `runs/BOT-043-stub.txt`. |
| BOT-057 | stub (no executor runs a model) | PASS | Exit 0 at 16,384 and 20,480 bytes, `skill-too-large` exit 4 at 16,385, the list refusal at 20,481, both parse refusals at exit 4, and the two shipped fixtures printing `FAIL: skills-too-large` and `FAIL: skills-over-budget` at exit 1. Log: `runs/BOT-057-stub.txt`. |
