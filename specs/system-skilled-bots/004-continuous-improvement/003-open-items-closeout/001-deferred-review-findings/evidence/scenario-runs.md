# Scenario Runs

Each scenario this child added ran twice under Q146: once with the stub executor and once with a real external executor CLI. A cli-pi DeepSeek V4.1 Flash worker drove every run in a detached tmux session started with `env -i` and only `HOME`, `PATH`, `TERM` and `LLMGATEWAY_API_KEY`, on a throwaway state root with the `local/bots-playbook` identity. The captures sit in the gitignored run folders under `.skilled/skills/.state/vibe-runs/c001/` of this worktree, and the orchestrator read each verdict against them.

| Scenario | Executor | Verdict | Evidence |
|---|---|---|---|
| BOT-089 | stub (stand-in `codex`, sleeps 4 s, exits 1) | PASS | Run `scen-089-stub-run2`. Switch to `side` 0.8 s after the send, failure 4.8 s later. After the failure the composer on `side` read `❯ Enter to type`, then `❯   Message pb-chat` once focused (`turn-3-focused.txt:26`), with the notice row `bots: chat --message exited 1: partial output`. `Up` drew `❯ run the report`. Reads: `pb-chat` holds `run the report` and `failed: crash`, `side` holds `hello side` and `failed: crash`, both `exit=0` (`final.txt`) |
| BOT-089 | external: cli-pi, llmgateway `glm-5.3-flash`, 4 s budget | PASS | Run `scen-089-external-run3`, rerun after review r1 to keep its receipts. The caption read `pb-chat · 2 messages · working` at the switch, so the failure landed after `side` was on screen. Composer on `side` `❯ Enter to type`, then `❯   Message pb-chat` once focused (`turn-3b-focus.txt:26`), notice row `bots: chat --message exited 1: Warning: No models match pattern "opencode-go/hy4-flash-free"`, `Up` drew `❯ run the report` (`turn-4a-after-up.txt:26`). Reads: `pb-chat` holds `run the report` and `failed: timeout`, `side` holds `hello side` and `failed: timeout` and no `run the report`, both `exit=0` (`final.txt:40`, `final.txt:69`). Receipt of the failed send `dispatch-20261205T153134Z-bb25a12a.completion.json`: `"kind":"cli-pi"`, `"model":"glm-5.3-flash"`, argv `--model llmgateway/glm-5.3-flash`, `"exitStatus":143`; the run record's exit reason is `timeout` |
| BOT-090 | stub (stand-in `codex` prints six 99-character links) | PASS | Run `scen-090-stub-run`. Six whole link rows drew. Count `opens=6 closes=6 single=0 bytes=14455`, `exit=0` (`final.txt:12`) |
| BOT-090 | external: cli-pi, llmgateway `glm-5.3-flash` | PASS | Run `scen-090-external-run`. The model repeated the six links. Count `opens=6 closes=6 single=0 bytes=18656`, `exit=0` (`final.txt:35`). Receipt `"model":"glm-5.3-flash"`, `"exitStatus":0` (`dispatch-*.intent.json`, `dispatch-*.completion.json`) |

## Earlier runs that do not count

| Run | Verdict | Why it does not count |
|---|---|---|
| `scen-089-stub-run` | PASS after a second attempt, against the first wording | The worker's first attempt sent `Enter` 50 ms after the typed line, so no send went out (a paste-burst read of the fast keys is inferred, not traced) (`final.txt` holds an empty `pb-chat`). Its second attempt passed except the notice-row wording |
| `scen-089-external-run2` | PASS, replaced by run 3 | It kept no receipt, and its worker doubted the model from the pi warning on screen. Run 3 repeats it with the receipts kept |
| `scen-089-external-run` | FAIL against the first wording | The first wording expected the composer focused right after the picker and the row to end `Enter send again`. Choosing from the picker leaves the composer at rest, and a focused empty composer offers no resend key. The behaviour under test held: `run the report` never stood in `side`'s draft. The scenario was corrected (Turn 3 focuses the composer, the row is matched by its sentence, two triage notes added) and both variants were rerun above |

## Notes

- Every external run printed a pi warning `No models match pattern "opencode-go/hy4-flash-free"` from the local pi settings. It is not the dispatched model: the BOT-089 run 3 and BOT-090 external receipts each name `glm-5.3-flash` with `--model llmgateway/glm-5.3-flash`, and the BOT-090 run answered. In BOT-089 the 4 s budget stopped the send (signal 143, reason `timeout`), so that run proves the timeout and the failed-line path, not how far the model got with its answer, which the scenario does not test. Whether the warning should be silenced is a pi configuration question outside this lane.
- BOT-090 counted one pair per link row because the transcript fit one screen and `PgUp` and `End` repainted no link cell. The pass rule asks for equal opens and closes, at least six, and no pair around one character.
