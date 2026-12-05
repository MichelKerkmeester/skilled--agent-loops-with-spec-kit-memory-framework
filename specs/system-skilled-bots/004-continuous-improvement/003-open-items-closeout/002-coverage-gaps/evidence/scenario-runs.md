# Scenario runs (Q146)

Each of this child's two scenarios ran twice on 2026-12-05, driven by an external DeepSeek V4.1 Flash worker through `pi-worker.sh`, never by a Claude agent. The worker ran the scenario's own block inside a detached tmux server started with `env -i` (HOME, PATH with a working node first, TERM and EXECUTOR only), so no executor word reached the ancestry or the environment: the logs print no `exit=3`, no `child-write-refused` and no `No API key`. Both scenarios' real-window turns are the operator's alone, so every row's window turns are SKIP with the blocker "operator window only", and the verdict below is the headless part's, judged by the scenario's own Pass / Fail rules. The logs are in `scenario-runs/` (the `.txt` copies; `*.log` is gitignored).

The rows below are the review r1 reruns, made after the two scenarios changed (BOT-095's shot 15 check, BOT-094's expected reply per executor and its moved source anchors) and after both were renumbered from BOT-089 and BOT-090, the ids child 001 holds. The worker receipts are `.skilled/skills/.state/vibe-runs/closeout-002/w-run094.outcome` and `w-run095.outcome`, both `exit_code=0 outcome=finished executor=cli-pi`.

| Scenario | Executor | Result | Evidence |
|---|---|---|---|
| BOT-094 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-094-stub.txt`: build, enable and send each `exit=0`, the send answered `pb-chat › stub done`, and the three headless greps (caption at 140x40, caption at 46x36, `Message pb-chat` at 92x12) each printed `1` with `exit=0`. The kill printed `exit=1`, the expected end. Window turns 1 to 5 SKIP, operator window only. |
| BOT-094 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-094-pi.txt`: the three pi preconditions printed a path, `ready` and `1`. The send answered with a non-empty model reply (`pb-chat › Hello! 👋 How can I help you today?`) and `exit=0`, the state root names `llmgateway/glm-5.3-flash`, and the three headless greps each printed `1` with `exit=0`. Window turns SKIP, operator window only. |
| BOT-095 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-095-stub.txt`: the park exited 5 with the waiting-on-a-decision line, the send answered `pb-chat › stub done` with `exit=0`, and the seven headless greps (05, 10, 15 on `No routine yet`, 16, 27, 40, 42) each printed `1` with `exit=0`, over seven frames of 140x40. Window turns 1 to 4 SKIP, operator window only. |
| BOT-095 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-095-pi.txt`: the pi preconditions printed a path, `ready` and `1`, the stub park exited 5, pb-chat answered with a non-empty model reply and `exit=0`, and the seven greps each printed `1` with `exit=0`. This scenario prints no per-call route line, so the route rests on the model listing the scenario reads. Window turns SKIP, operator window only. |

## Notes

- Both pi runs printed `Warning: No models match pattern "opencode-go/hy4-flash-free"` from the pi child. It comes from the host's pi model settings, did not change the send's exit or reply, and is not graded by either scenario.
- BOT-095's shot 15 greps the Routines pane's empty title `No routine yet`, because the tab word `Routines` sits on every screen's tab bar and could not fail. The throwaway world defines no routine, so the pane draws that title.
- BOT-095's asking bot parks with a decision line and no option lines, because `Approve once` draws only on an item without `STUB:option` lines.
- The first runs, made under the ids BOT-089 and BOT-090 before the review, also read PASS on all four rows. Their copies were replaced by these reruns; their gitignored `.log` files remain beside them.
