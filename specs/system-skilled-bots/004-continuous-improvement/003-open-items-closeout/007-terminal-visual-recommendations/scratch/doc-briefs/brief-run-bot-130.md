# Run playbook scenario BOT-130, variant VARIANT_HERE

You are a test runner. Run one manual testing playbook scenario for real and report PASS, FAIL or SKIP. Change no file in the repository. Write only under your run folder.

- Repository: `/Users/michelkerkmeester/worktrees/public/656-openbot-closeout-crate`
- Scenario: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/run-progress-elsewhere-and-stop.md`. Read it whole first. Its section 3 holds the bash block and the two turns.
- Variant: `VARIANT=VARIANT_HERE`.
- Run folder: `.skilled/skills/.state/vibe-runs/c007/RUN_TAG-run` (make it). Put the block, every pane capture, both grep outputs and a short log there.
- The release binary is already built at `.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui`. The block's `cargo build` line must still run and print `exit=0`.
- The runtime now emits `progress` in `bots activity --json`, `waitingElsewhere` in `bots status --json` and has a `bots stop` verb. Run every signal; a signal may be SKIP only when its grep really prints nothing, and then quote the empty grep.

How to run it:

1. Copy the scenario's first bash block into `RUN_TAG-run/block.sh` byte for byte, except its last line `"$W/pui"`, which you leave out.
2. Write `RUN_TAG-run/launch.sh` that starts a detached tmux server with a clean environment: `env -i HOME="$HOME" PATH="$PATH" TERM=xterm-256color LLMGATEWAY_API_KEY="$LLMGATEWAY_API_KEY" VARIANT=VARIANT_HERE tmux -L RUN_TAG-outer new-session -d -s RUN_TAG -x 100 -y 30 bash`. Run `bash RUN_TAG-run/launch.sh`. Type `cd <repository>; source RUN_TAG-run/block.sh; echo "$W" > RUN_TAG-run/world.txt` into window 0 with `tmux -L RUN_TAG-outer send-keys` and wait for it to finish. Then type `"$W/pui"` there to open the screen at 100 by 30, and press `Alt+1` (send `Escape`, then `1`).
3. Open a second window in the same server with `tmux -L RUN_TAG-outer new-window -t RUN_TAG`. Do not source the block again there, because that makes a second world. Use the world path in `RUN_TAG-run/world.txt`: in window 1 run `"<world>/pbots" run pb-slow &` as Turn 1 says, and then the activity grep with the same `<world>/pbots`.
4. Do Turn 1 and Turn 2 exactly as the scenario says, reading window 0 with `tmux -L RUN_TAG-outer capture-pane -p -t RUN_TAG:0`. Save each read into the run folder.
5. Quit the screen with `Ctrl+D` twice, run the scenario's last block in window 0 (with `W` still set), then kill the `RUN_TAG-outer` server.

Report in your final answer:

- A first line `Verdict: PASS`, `Verdict: FAIL` or `Verdict: SKIP`.
- A table of each expected signal against what you saw, quoting the working row, the tab strip's right end, the menu rows, the confirm line, the status bar after `y` and both grep outputs.
- Any refusal by the recursion guard, `child-write-refused` or exit 3 is a SKIP with that blocker, never a PASS.
