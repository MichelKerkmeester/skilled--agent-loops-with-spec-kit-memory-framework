# Run playbook scenario BOT-129, variant VARIANT_HERE

You are a test runner. Run one manual testing playbook scenario for real and report PASS, FAIL or SKIP. Change no file in the repository. Write only under your run folder.

- Repository: `/Users/michelkerkmeester/worktrees/public/656-openbot-closeout-crate`
- Scenario: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/theme-follow.md`. Read it whole first. Its section 3 holds the bash block and the three turns.
- Variant: `VARIANT=VARIANT_HERE`.
- Run folder: `.skilled/skills/.state/vibe-runs/c007/RUN_TAG-run` (make it). Put the block, every pane capture, every log count and a short log there.
- The release binary is already built at `.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui`. The block's `cargo build` line must still run and print `exit=0`.

How to run it:

1. Copy the scenario's first bash block into `RUN_TAG-run/block.sh` byte for byte.
2. Write `RUN_TAG-run/launch.sh` that starts a detached tmux session named `RUN_TAG` with a clean environment: `env -i HOME="$HOME" PATH="$PATH" TERM=xterm-256color LLMGATEWAY_API_KEY="$LLMGATEWAY_API_KEY" VARIANT=VARIANT_HERE tmux -L RUN_TAG-outer new-session -d -s RUN_TAG bash`. Run `bash RUN_TAG-run/launch.sh`. Then type `cd <repository>; source RUN_TAG-run/block.sh` into that session with `tmux -L RUN_TAG-outer send-keys`.
3. The block defines `T`, `light`, `dark_head`, `dark_tail`, `fds` and `start`. Do the three turns exactly as the scenario's Turn 1, Turn 2 and Turn 3 say, calling the same tmux commands the block defines, from inside that session, including `fds 1` and `fds 2` and the resize to 120 columns in turn 1. Save `before.txt`, `light.txt`, `dark.txt`, `wide.txt`, the turn 2 and turn 3 reads and copies of `$W/stdin-1.txt`, `$W/ctty-1.txt`, `$W/stdin-2.txt` and `$W/ctty-2.txt` into the run folder. Kill the scenario's tmux server after each turn.
4. Run the scenario's last block to remove the world, then kill the `RUN_TAG-outer` server.

Report in your final answer:

- A first line `Verdict: PASS`, `Verdict: FAIL` or `Verdict: SKIP`.
- For each turn, a table of each expected signal against what you saw, quoting the composer rows, the count of differing lines, the four terminal names, the widest row of `wide.txt` and the log counts.
- Any refusal by the recursion guard, `child-write-refused` or exit 3 is a SKIP with that blocker, never a PASS.
