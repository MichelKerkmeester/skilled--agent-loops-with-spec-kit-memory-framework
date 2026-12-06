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

## Step 3 (release binary from `6045d0e01d4`, and the BOT-124 rerun after its turn 2 fix in `3a717ed4eae`)

| Scenario | Executor/model | Result | Evidence |
|---|---|---|---|
| BOT-121 | external cli-pi, llmgateway glm-5.3-flash (rerun of the step 2 FAIL) | PASS | `s3-121-external/stdout.txt`: every expected signal held after the wording fix |
| BOT-123 | stub (cli-codex stand-in) | PASS | `s3-123-stub/stdout.txt`: `Alt+J` reaches `pb-zeta` after the walk fix |
| BOT-123 | external cli-pi, llmgateway glm-5.3-flash | PASS | `s3-123-external/stdout.txt` |
| BOT-124 | stub (cli-codex stand-in) | PASS | `s3-124-stub/stdout.txt` |
| BOT-124 | external cli-pi, llmgateway glm-5.3-flash | FAIL | `s3-124-external/stdout.txt`: the selection stood on pb-note, which counts as seen, and the model did not fail its run. Turn 2 now moves the selection to pb-fail first and the external pb-fail body times out |
| BOT-124 | stub, rerun | PASS | `s3b-124-stub/stdout.txt`: bold on the fresh row, gone once shown; it suggests reading bold off the selected row, a wording point and no defect |
| BOT-124 | external cli-pi, llmgateway glm-5.3-flash, rerun | PASS | `s3b-124-external/stdout.txt` |
| BOT-125 | stub (cli-codex stand-in) | PASS | `s3-125-stub/stdout.txt` |
| BOT-125 | external cli-pi, llmgateway glm-5.3-flash | PASS | `s3-125-external/stdout.txt`: `◑` held under both switches, the default stepped `⠴` then `⠇`; receipts name `glm-5.3-flash`. The external bot has no shell tool, so its run lasted 2.2 s, not the 8 s the body asks for; both reads still landed during the run |
| BOT-126 | stub (cli-codex stand-in) | PASS | `s3-126-stub/stdout.txt` |
| BOT-126 | external cli-pi, llmgateway glm-5.3-flash | PASS | `s3-126-external/stdout.txt` |

## Step 4 (release binary from `b524a2edafb`)

| Scenario | Executor/model | Result | Evidence |
|---|---|---|---|
| BOT-127 | stub (cli-codex stand-in) | PASS | `s4-127-stub/stdout.txt`: tiles `PA`, `PB`, `A1`, `A2`, `D`, each with `○` |
| BOT-127 | external cli-pi, llmgateway glm-5.3-flash | PASS | `s4-127-external/stdout.txt`: same tiles; no bot runs in this scenario, so no dispatch names the model |
| BOT-128 | stub (cli-codex stand-in) | PASS | `s4-128-stub/stdout.txt` |
| BOT-128 | external cli-pi, llmgateway glm-5.3-flash | PASS | `s4-128-external/stdout.txt` |
| BOT-129 | stub (cli-codex stand-in) | PASS | `s4-129-stub/stdout.txt`: the frame's fills changed after the switch, the composer read `abcdefghi`, no `11;rgb` text. It found the playbook's fixed `tmux -L bots-follow` socket colliding with the parallel external run, and the turn 2 and 3 reads differing only on the `read <age> ago` clock; the scenario now names a per-run socket and excludes that label (wording only, not rerun) |
| BOT-129 | external cli-pi, llmgateway glm-5.3-flash | PASS | `s4-129-external/stdout.txt`; the scenario sends nothing to a model |
| BOT-130 | stub (cli-codex stand-in) | PASS, 3 signals SKIP | `s4-130-stub/stdout.txt`: `stop` after `run`, the confirm line and the CLI's refusal held. SKIP with blocker for the progress line (`activity --json` names no `progress`), the count (`status --json` names no `waitingElsewhere`) and the run landing in Stopped (this tree's CLI has no `stop`): the runtime fields arrive with child 005 |
| BOT-130 | external cli-pi, llmgateway glm-5.3-flash | PASS, same 3 signals SKIP | `s4-130-external/stdout.txt`: the same signals held and the same three skipped on the same blockers |

## Q163 (release binary at `f7e222f807d`, the mode-2031 follow through the crate's own parser)

BOT-129 was rewritten for Q163, so both rows below replace its step 4 rows. BOT-130 is unchanged by Q163 and keeps its step 4 rows, its three runtime-field signals SKIP until child 005 merges. Each worker ran the scenario from `scratch/doc-briefs/brief-run-bot-129.md` in a detached tmux session under `env -i`. This lane recounted the external run's logs and reads: `out-1.bin` holds one `ESC[?2031h` and one `ESC[?2031l`, `out-2.bin` none, `out-3.bin` one `ESC]11;?`, and the composer rows read `abc`, `abcdefghi` and `abcdefghijkl` with no `997` in any read.

| Scenario | Executor/model | Result | Evidence |
|---|---|---|---|
| BOT-129 | stub (cli-codex stand-in) | PASS | `q163-129-stub/stdout.txt`: turn 1 fills `48;2;48;48;48` to `48;2;218;218;218` and back, composer `abcdefghi` then `abcdefghijkl`, no `997` or `[?`, `2031h` at byte 369 and `2031l` at 11576; turn 2 no colour change and no `2031h`; turn 3 no change and `ESC]11;?` once. The worker reran all turns on one binary after the release build changed mid-run, and redid a turn 2 it had first sent with keys |
| BOT-129 | external cli-pi, llmgateway glm-5.3-flash | PASS | `q163-129-external/stdout.txt`: the same signals, `2031h` at byte 455 and `2031l` at 15877; turn 3 rerun after a first attempt quit on one `Ctrl+D`; the scenario sends nothing to a model |

## Q164 (release binary from the Q164 working tree, the pseudo-terminal interposer in front of crossterm)

BOT-129 was rewritten for Q164 (the stdin and resize signals, turn 2's report to a screen that does not follow) and BOT-130's greps and stop wording were corrected, so the rows below replace both scenarios' earlier rows; BOT-130's three runtime-field signals now run, since child 005 is merged. Each worker ran from `scratch/doc-briefs/brief-run-bot-129.md` or `brief-run-bot-130.md` in a detached tmux session under `env -i`. Run folders sit under `.skilled/skills/.state/vibe-runs/c007/<tag>/`.

| Scenario | Executor/model | Result | Evidence |
|---|---|---|---|
| BOT-129 | stub (cli-codex stand-in), first Q164 build | FAIL, fixed | `q164-129-stub/stdout.txt`: the dark report split for 0.1 s was flushed after the then 50 ms prefix hold and wedged crossterm (`jkl` lost, frame stayed light, quit keys swallowed), and turn 2's report to a `--theme dark` screen wedged stock crossterm. Fixed red first (`evidence/red/interposer-slow-split-and-unasked.txt`): a longer report prefix waits with no limit, and the interposer goes in on every terminal |
| BOT-130 | external cli-pi, llmgateway glm-5.3-flash, first Q164 build | FAIL, scenario defect | `q164-130-external/stdout.txt`: menu, confirm, progress line and `1 waiting elsewhere` held; the stopped run drew under Failed and both greps printed nothing on pretty-printed JSON. The greps were rewritten; the Failed group is the runtime's record of an operator stop (`run-control/stop-ends-a-live-run.md`), so the scenario's Stopped wording was corrected |
| BOT-129 | stub (cli-codex stand-in) | PASS | `q164b-129-stub/stdout.txt`: stdin `/dev/ttys010` vs ctty `/dev/ttys009`; fills `48;2;48;48;48` to `48;2;218;218;218` and back; composer `abcdefghi` then `abcdefghijkl`; no `997` or `[?`; `2031h=1` at byte 455, `2031l=1` at 28568; widest row 99 at 100 columns and 119 at 120; turn 2 no change, no `2031h`, stdin `/dev/ttys016` vs ctty `/dev/ttys009`, two `Ctrl+D` quit; turn 3 no change and `ESC]11;?` once (repeated once after a read caught the conversation loading) |
| BOT-129 | external cli-pi, llmgateway glm-5.3-flash | PASS | `q164c-129-external/stdout.txt` (the `q164b` attempt returned an empty report, a worker failure): the same signals, `2031h` at byte 455 and `2031l` at 25095, widest row 119 at 120 columns, turn 2 two `Ctrl+D` quit after the report; the scenario sends nothing to a model |
| BOT-130 | stub (cli-codex stand-in), before the wording fix | PASS on every crate signal | `q164b-130-stub/stdout.txt`: `no output yet`, `1 waiting elsewhere`, `stop` after `run`, the confirm line, both greps (`"waitingElsewhere":[{"identity":"local/bots-playbook-other","waiting":1}]`, `"progress":{"outputBytes":0,...}`); it named the Stopped wording as the defect |
| BOT-130 | external cli-pi, llmgateway glm-5.3-flash, before the wording fix | FAIL on the wording only | `q164b-130-external/stdout.txt`: every crate signal held, the progress line also as `last output 0s ago · 766 B`; the stop drew under Failed with `stopped-by-operator`, against the then Stopped wording |
| BOT-130 | stub (cli-codex stand-in) | PASS | `q164c-130-stub/stdout.txt`, on the corrected text: working row `no output yet`, `1 waiting elsewhere`, menu, confirm, after `y` `Failed 1` with `stopped-by-operator · by michelkerkmees…` and the bar `✗ pb-slow failed`, both greps |
| BOT-130 | external cli-pi, llmgateway glm-5.3-flash | PASS | `q164c-130-external/stdout.txt`, on the corrected text: the same signals, progress `"outputBytes":830`; the literal ten-second Turn 1 read caught a finished run (glm-5.3-flash converged in 3.36 s), so a refreshed live run was read |

Two notes. Both BOT-129 runs measured 119 cells where the scenario then said 120, because the frame keeps one blank page column; the number was corrected to 119 after both runs, with no rerun. All passing runs above used the build before the last teardown change (the copy thread drains the master and the restore flushes the slave before closing it); that change touches only the way out and is covered by `tests/interposer.rs` and the 36 pty cases, and no scenario was rerun on it.

## Review r2 (release binary from the r2 working tree on top of `e3ac1552ef9`, built 07:33)

This build carries the teardown change and the r2 fixes, so it closes the note above. Only BOT-129 was rerun; no scenario text changed.

| Scenario | Executor/model | Result | Evidence |
|----------|----------------|--------|----------|
| BOT-129 | stub (cli-codex stand-in) | PASS | `r2-129-stub/stdout.txt`: stdin `/dev/ttys008` vs ctty `/dev/ttys003`; fills `48;2;48;48;48` to `48;2;218;218;218` and back; composer `abcdefghi` then `abcdefghijkl`; no `997` or `[?`; `2031h=1` at byte 455, `2031l=1` at 22362; widest row 119 at 120 columns; turn 2 one differing row (the age label), no `2031h`, two `Ctrl+D` quit; turn 3 no change and `ESC]11;?` once |
| BOT-129 | external cli-pi, llmgateway glm-5.3-flash | PASS | `r2-129-external/stdout.txt`: stdin `/dev/ttys027` vs ctty `/dev/ttys045` (turn 2 `/dev/ttys003` vs `/dev/ttys000`); the same fills and composer rows; `2031h` at byte 455, `2031l` at 15377; widest row 119; turn 2 no colour change and no `2031h`; turn 3 `ESC]11;?` once; no `child-write-refused` and no exit 3 |
