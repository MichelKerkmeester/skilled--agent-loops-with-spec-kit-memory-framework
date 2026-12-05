# Scenario runs (Q146)

Each of this child's six scenarios ran twice on 2026-12-05, driven by an external DeepSeek worker through `pi-worker.sh`, never by a Claude agent. The worker ran the scenario's own block inside a detached tmux server started with `env -i` (HOME, PATH, TERM and `LLMGATEWAY_API_KEY` only), on its own socket, at the size the scenario names. No log prints `exit=3`, `child-write-refused` or `No API key`. Each worker's report is copied under `scenario-runs/`, `BOT-<id>-stub.txt` for the stub executor and `BOT-<id>-pi.txt` for the external `cli-pi` bot. The run folders are `.skilled/skills/.state/vibe-runs/c006/scen-<id>-<variant>-run/`, gitignored.

| Scenario | Executor | Result | Evidence |
|---|---|---|---|
| BOT-100 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-100-stub.txt`: both parks `exit=5`; `Alt+N` from Chat opened `Permission needed  pb-ask-a`, then `pb-ask-b`, then wrapped to `pb-ask-a`; after one `y` the `pb-ask-b` prompt opened by itself within one second with `2 Inbox (1)`; after the second the status row read `nothing waits on you`. Rerun after the oldest-first fix. |
| BOT-100 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-100-pi.txt`: every turn signal seen, the receipt names `--model llmgateway/glm-5.3-flash`. The worker's first pass missed the three-second `nothing waits on you` toast between tool calls and its second pass captured it. |
| BOT-101 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-101-stub.txt`: `Bots 2` with `pb-zed` above `pb-alpha`, `Alt+J` and `Alt+K` alternated the caption between the two bots and wrapped, the click at column 7 row 8 made the caption read `pb-alpha`. Rerun after the world gave `pb-alpha` a run. |
| BOT-101 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-101-pi.txt`: `bots: pb-alpha run ... completed` with `exit=0` and the park `exit=5`; the column read `Bots 2`, `pb-zed` then `pb-alpha`; the keys and the click moved the caption and the `▌` mark; the receipt names `llmgateway/glm-5.3-flash`. |
| BOT-102 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-102-stub.txt`: the `pb-note` run printed `exit=0`, the column line read `pb-note ... new` and the tab bar `1 Activity (1)`, and both cleared once `pb-note` was shown. Rerun after the later-named-bot fix. |
| BOT-102 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-102-pi.txt`: `bots: pb-note run ... completed`, `exit=0`; four polls later `1 Activity (1)` and `pb-note              new`; after `Alt+J` no `new` and no count; both runs' receipts name `llmgateway/glm-5.3-flash` with `exitStatus` 0. |
| BOT-103 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-103-stub.txt`: park `exit=5`, failing run `exit=1`, the byte count printed `asks=1 failed=1 count=0`. Third run, after the failure-notice and run-id fixes. |
| BOT-103 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-103-pi.txt`: the failing run ended `failed: timeout (class environment)`, the wrapped bytes held `bots: pb-fail run failed` once, and the count printed `asks=1 failed=1 count=0` with `exit=0`. |
| BOT-104 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-104-stub.txt`: park `exit=5`, Activity line 1 led with `Enter answer ·`, `Enter` opened the `pb-ask` prompt, Inbox line 1 led with `Enter open ·`, line 2 read `/ commands · ? help · Ctrl+D exit` on both tabs. |
| BOT-104 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-104-pi.txt`: the same four lines, the prompt carried the question the model parked, and `record.json` names `"model": "glm-5.3-flash"` with `exitStatus` 0. |
| BOT-105 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-105-stub.txt`: both replies drew a row holding `the handbook (https://example.com/docs)`, no row held `[the handbook]` or `](https://`, and the raw transcript kept the markdown link. The optional Cmd-click was not sent, since tmux cannot deliver it. |
| BOT-105 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-105-pi.txt`: the same drawn and raw signals over two model turns, the receipt names `--model llmgateway/glm-5.3-flash`. |

## Earlier runs that failed

The first stub runs of BOT-100, BOT-101, BOT-102 and BOT-103, and the second of BOT-103, failed, and their reports are kept as `scenario-runs/BOT-<id>-stub-try<n>.txt`. Three were code defects, now fixed with a test each and recorded in `red-runs.md`: the walk followed the newest-first inbox order, a bot a later status read named never read as unseen, and a failure notice rang as a question and then a second time from the status read. BOT-101's was the scenario's world: the column lists only the bots a run or an install has given a status row, so `pb-alpha` now runs once before the park. BOT-100's Turn 1 expected `Message pb-chat`, which the screen cannot show in that world, because with no bot chatted to it opens on the first bot in id order; the line now reads `Message pb-ask-a`.

## Scenarios this child changed in wording only

| Scenario | Executor | Result | Evidence |
|---|---|---|---|
| BOT-070 | stub executor (cli-codex stand-in) | FAIL, not on the changed text | `scenario-runs/BOT-070-stub.txt`. This child changed only the notice wording. tmux carried no `TERM_PROGRAM`, so the plain bell fired once (`bell 18:40:40`) and no notice text could be read. Three other signals failed on defects this child did not touch: the screen opens on `pb-ask` rather than `pb-chat`, the block never enables `pb-ask` so Turn 4's ask exits 1 with `definition-unapproved`, and the `✓ pb-chat done` line never draws on the Chat tab. |
| BOT-075 | stub executor (cli-codex stand-in) | FAIL, not on the changed text | `scenario-runs/BOT-075-stub.txt`. Line 2 read `/ commands · ? help · Ctrl+D exit` at 60 and 40 columns, the text this child changed. Three other signals failed: `1 bot` at 24x8 missed one column while the header read `0 bots`, the `✓ pb-chat done` line never draws on the Chat tab, and line 1 at 40 columns drops `↑↓ jk select` because a line draws in one column less than the frame. The last is now corrected in the scenario. |

## Notes

- Runs made before a later code change still hold for their scenario: BOT-104 and BOT-105 read no notice, walk or seen-run code, and BOT-100's stub rerun ran after the oldest-first fix it tests.
- Several pi runs printed `Warning: No models match pattern "opencode-go/hy4-flash-free"`. It comes from the host's pi settings and changed no exit or reply.
- The BOT-104 external worker reported a `/doctor:setup` directive injected into its session and did not run it.
