# Scenario runs (Q146)

Each new scenario ran twice on 2026-12-05, driven by an external DeepSeek V4.1 Flash worker through `pi-worker.sh`, never by a Claude agent. The worker ran the scenario's own block inside a detached tmux server started with `env -i` (HOME, PATH with a working node first, TERM and EXECUTOR only), so no executor word reached the ancestry or the environment: the logs print no `exit=3`, no `child-write-refused` and no `No API key`. Both scenarios' real-window turns are the operator's alone, so every row's window turns are SKIP with the blocker "operator window only", and the verdict below is the headless part's, judged by the scenario's own Pass / Fail rules. The logs are in `scenario-runs/` (the `.txt` copies; `*.log` is gitignored).

| Scenario | Executor | Result | Evidence |
|---|---|---|---|
| BOT-089 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-089-stub.txt`: the send answered `pb-chat › stub done` with `exit=0`, and the three headless greps (caption at 140x40, caption at 46x36, `Message pb-chat` at 92x12) each printed `1` with `exit=0`. Window turns 1 to 5 SKIP, operator window only. |
| BOT-089 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-089-pi.txt`: the three pi preconditions printed a path, `ready` and `1`. The send answered with a non-empty model reply and `exit=0`, and the three headless greps each printed `1` with `exit=0`. Window turns SKIP, operator window only. |
| BOT-090 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-090-stub.txt`: the park exited 5, the send answered `stub done`, and the seven headless greps (05, 10, 15, 16, 27, 40, 42) each printed `1` with `exit=0`. Window turns 1 to 4 SKIP, operator window only. |
| BOT-090 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-090-pi.txt`: the pi preconditions printed a path, `ready` and `1`, the stub park exited 5, pb-chat answered with a non-empty model reply and `exit=0`, and the seven greps each printed `1` with `exit=0`. The worker read the route `llmgateway` / `glm-5.3-flash` from the pi session file of that run. Window turns SKIP, operator window only. |

## Notes

- Both pi runs printed `Warning: No models match pattern "opencode-go/hy4-flash-free"` from the pi child. It comes from the host's pi model settings, did not change the send's exit or reply, and is not graded by either scenario.
- BOT-090's shot 15 greps the tab word `Routines`, because the throwaway world defines no routine, so its pane draws `No routine yet` rather than routine rows. An operator who wants routine rows in that shot adds a cron bot to the world.
- BOT-090's asking bot parks with a decision line and no option lines, because `Approve once` draws only on an item without `STUB:option` lines.
