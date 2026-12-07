# Review r1 scenario reruns (Q146)

The three scenarios the r1 fixes touch ran again on 2026-12-05, each twice, against a release binary built at 19:36:39 from the working tree just before commit `42a7fb3062c`, while four style and layout files of the next child's work were still uncommitted under `bots-tui/src/` (`layout/frame.rs`, `style/look.rs`, `style/metrics.rs`, `style/sheet.rs`). Review r2 named that gap, and `../r2/scenario-runs.md` reruns the three from a clean build of `5ffd6c9cdcf`. Each run was driven by an external DeepSeek worker through `pi-worker.sh`, never by a Claude agent. Each worker ran the scenario's block in a detached tmux server started with `env -i` (HOME, PATH, TERM and `LLMGATEWAY_API_KEY` only) on its own socket. The prompts are the ones the first runs used with a new run folder (`.skilled/skills/.state/vibe-runs/c006/prompts/r1-scen-<id>-<variant>.md`, gitignored). Each report is copied under `scenario-runs/`.

| Scenario | Executor | Result | Evidence |
|---|---|---|---|
| BOT-100 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-100-stub.txt`: Turn 3b showed `> half` while typing, `pb-ask-b` after the first `Alt+N`, then `pb-ask-a` with `> half` still in its line; after `Esc` and `Alt+N` the prompt opened with no typed line. Every other turn held, the closing inbox read listed no open item. |
| BOT-100 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-100-pi.txt`: the same Turn 3b lines (`turn-3b-back.txt` holds `> half`), the receipt names `--model llmgateway/glm-5.3-flash`, both completions `exitStatus: 0`. |
| BOT-101 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-101-stub.txt`: the column order, `Alt+J`, `Alt+K` and the click held after the order-hold change. |
| BOT-101 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-101-pi.txt`: the same signals; the receipt names `llmgateway/glm-5.3-flash`. |
| BOT-070 | stub executor (cli-codex stand-in) | PASS | `scenario-runs/BOT-070-stub.txt`: ` ✓ pb-chat done` drew once after the send and gave way to the read age; the rest of the scenario held. |
| BOT-070 | external cli-pi, llmgateway/glm-5.3-flash | PASS | `scenario-runs/BOT-070-pi.txt`: the model's reply landed, the finish line drew once, every turn held. |

Every external run printed `No models match pattern "opencode-go/hy4-flash-free"` from the host pi settings. Q153 fixes that line on the integration branch, which this worktree does not hold yet; no exit code or signal changed.
