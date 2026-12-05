# Scenario runs

Each run was made by a `pi-worker.sh` DeepSeek worker in a detached tmux session started under
`env -i` (HOME, PATH, TERM and the llmgateway key only), with a scratch state root and the
`local/bots-playbook` identity. The run folders sit under `.skilled/skills/.state/vibe-runs/c007/` (gitignored runtime state):
`<tag>/stdout.txt` is the worker's report and `<tag>-run/` its captures.

## Step 1 (release binary from the step 1 working tree, before `b16676a1ced`)

| Scenario | Executor/model | Result | Evidence |
|---|---|---|---|
| BOT-120 | stub (cli-codex stand-in) | PASS | `s1-120-stub/stdout.txt`: all five turns' signals quoted |
| BOT-120 | external cli-pi, llmgateway glm-5.3-flash | PASS | `s1-120-external/stdout.txt`: the dispatch receipt names `pi` and the observability log `glm-5.3-flash` |
| BOT-066 | stub (cli-codex stand-in) | PASS | `s1-066-stub/stdout.txt`; it found the dock at 90x30 (fixed red-first in step 2) and the stale `line 1`/`line 2` wording (fixed) |
| BOT-066 | external | SKIP | The scenario defines no external variant: `detail-view.md` has no `VARIANT` switch, so `s1-066-external` ran the stub again (its receipt names the codex stand-in). Blocker: no external variant in the scenario |
| BOT-070 | stub (cli-codex stand-in) | PASS | `s1-070-stub/stdout.txt` |
| BOT-070 | external cli-pi, llmgateway glm-5.3-flash | PASS | `s1-070-external/stdout.txt`: all eight signals drawn; toasts last 2 to 3 s by the tick |
| BOT-076 | stub (cli-codex stand-in) | PASS | `s1-076-stub/stdout.txt`; it noted `r` typed into the composer and the stale `TOP_ROWS` 20 (both fixed in step 2) |
| BOT-076 | external | SKIP | The scenario defines no external variant (`phone-grid.md` has no `VARIANT` switch); `s1-076-external` ran the stub and failed only on the stale `TOP_ROWS` 20 the playbook then claimed, fixed in `775d76dc1a2`. Blocker: no external variant in the scenario |

## Step 2 (release binary built from `775d76dc1a2` before step 3 edits began; one worker notes step 3 source files changed during its turns, which the binary did not include)

| Scenario | Executor/model | Result | Evidence |
|---|---|---|---|
| BOT-121 | stub (cli-codex stand-in) | PASS | `s2-121-stub/stdout.txt` |
| BOT-121 | external cli-pi, llmgateway glm-5.3-flash | FAIL | `s2-121-external/stdout.txt`: at 80x12 the open Done group showed three of its four rows, because eight text rows hold nine lines. The screen was right and the scenario wording was wrong; the wording now says as many rows as the pane holds |
| BOT-122 | stub (cli-codex stand-in) | PASS | `s2-122-stub/stdout.txt`; its exit needed SIGTERM because the two `Ctrl+D` presses were sent too far apart for the quit window, as the external run also found |
| BOT-122 | external cli-pi, llmgateway glm-5.3-flash | PASS | `s2-122-external/stdout.txt`: the receipt names `glm-5.3-flash` |
| BOT-123 | stub (cli-codex stand-in) | FAIL | `s2-123-stub/stdout.txt`: `Alt+J` stalled on `pb-note` on the Activity tab and never reached `pb-zeta`. Fixed red-first in step 3 (`red/walk-skips-rowless-bot.txt`), and turn 2 now reaches `pb-zeta` on the Chat tab |
| BOT-123 | external cli-pi, llmgateway glm-5.3-flash | FAIL | `s2-123-external/stdout.txt`: the same stall, traced to `show_bot` keeping the selection; same fix |
