# Scenario Runs

Each scenario this child added ran twice under Q146: once with the stub executor and once with a real external executor CLI. A cli-pi DeepSeek V4.1 Flash worker drove every run in a detached tmux session started with `env -i` and only `HOME`, `PATH`, `TERM` and `LLMGATEWAY_API_KEY`, on a throwaway state root with the `local/bots-playbook` identity. The captures sit in the gitignored run folders under `.skilled/skills/.state/vibe-runs/c001/` of this worktree, and the orchestrator read each verdict against them.

| Scenario | Executor | Verdict | Evidence |
|---|---|---|---|
| BOT-089 | stub (stand-in `codex`, sleeps 4 s, exits 1) | PASS | Run `scen-089-stub-run2`. Switch to `side` 0.8 s after the send, failure 4.8 s later. After the failure the composer on `side` read `❯ Enter to type`, then `❯   Message pb-chat` once focused (`turn-3-focused.txt:26`), with the notice row `bots: chat --message exited 1: partial output`. `Up` drew `❯ run the report`. Reads: `pb-chat` holds `run the report` and `failed: crash`, `side` holds `hello side` and `failed: crash`, both `exit=0` (`final.txt`) |
| BOT-089 | external: cli-pi, llmgateway `glm-5.3-flash`, 4 s budget | PASS | Run `scen-089-external-run2`. Switch 0.9 s after the send, failure 4.05 s after it. Composer on `side` `❯ Enter to type`, then `❯   Message pb-chat` (`turn-3b-focused.txt:26`), notice row `bots: chat --message exited 1: …`, `Up` drew `❯ run the report`. Reads: `pb-chat` holds `run the report` and `failed: timeout`, `side` holds `hello side` and `failed: timeout`, both `exit=0` (`final.txt:45`, `final.txt:74`). This run kept no receipt; the first external run of the same block recorded `"model":"glm-5.3-flash"` and `"exitStatus":143` (`scen-089-external-run/receipt-*.json`) |
| BOT-090 | stub (stand-in `codex` prints six 99-character links) | PASS | Run `scen-090-stub-run`. Six whole link rows drew. Count `opens=6 closes=6 single=0 bytes=14455`, `exit=0` (`final.txt:12`) |
| BOT-090 | external: cli-pi, llmgateway `glm-5.3-flash` | PASS | Run `scen-090-external-run`. The model repeated the six links. Count `opens=6 closes=6 single=0 bytes=18656`, `exit=0` (`final.txt:35`). Receipt `"model":"glm-5.3-flash"`, `"exitStatus":0` (`dispatch-*.intent.json`, `dispatch-*.completion.json`) |

## Earlier runs that do not count

| Run | Verdict | Why it does not count |
|---|---|---|
| `scen-089-stub-run` | PASS after a second attempt, against the first wording | The worker's first attempt sent `Enter` 50 ms after the typed line, so no send went out (a paste-burst read of the fast keys is inferred, not traced) (`final.txt` holds an empty `pb-chat`). Its second attempt passed except the notice-row wording |
| `scen-089-external-run` | FAIL against the first wording | The first wording expected the composer focused right after the picker and the row to end `Enter send again`. Choosing from the picker leaves the composer at rest, and a focused empty composer offers no resend key. The behaviour under test held: `run the report` never stood in `side`'s draft. The scenario was corrected (Turn 3 focuses the composer, the row is matched by its sentence, two triage notes added) and both variants were rerun above |

## Notes

- Every external run printed a pi warning `No models match pattern "opencode-go/hy4-flash-free"` from the local pi settings. It is not the dispatched model: the BOT-090 external receipt and its child session name `llmgateway/glm-5.3-flash` and the run answered. Whether the warning should be silenced is a pi configuration question outside this lane.
- BOT-090 counted one pair per link row because the transcript fit one screen and `PgUp` and `End` repainted no link cell. The pass rule asks for equal opens and closes, at least six, and no pair around one character.
