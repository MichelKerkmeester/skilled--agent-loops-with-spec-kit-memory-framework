# Cut 2 comparison shots retaken

Run on 2026-12-05 in worktree 657. Both binaries were built with `cargo build --release --locked` from `git archive` copies of `.skilled/crates/bots-tui` at `2c389fca444` (cut 2 base) and `eb97668426e` (cut 2 end), each with its own target folder in the session scratch folder. The harness is this child's copy in `scratch/capture/`, run with `--set before --no-window`, `BC_BIN`, `BC_SHOTS`, `BC_OUT` and 008's Menlo `render.py`.

## The shot list

`scratch/capture/shots-cut2.tsv` comes from `scratch/capture/make-cut2.py`. It keeps the 87 rows of 020.008's before list and takes the steps and the expected text from 020.008's after list for the same state, because the after list was written against the redesigned screen. Size, scenario, env and args are identical on all 87 rows (`diff` of fields 1 to 8 printed nothing). Shot 29, chat-no-bot, has no after row, because start-up always chooses a bot, so it keeps its before row and never settles.

## Counts

| Run | Binary | Settled | Nosettle | Taken at timeout | Record |
|---|---|---|---|---|---|
| Old list | end `eb97668426e` | 25 | 3 | 59 | `old-list-end-run.tsv` |
| New list | end `eb97668426e` | 76 | 10 | 1 (shot 29) | `new-list-end-run.tsv` |
| New list | base `2c389fca444` | 76 | 10 | 1 (shot 29) | `new-list-base-run.tsv` |

The old list reproduces the 59 timeouts AC-013 recorded. The new list settles 86 of 87 on each binary.

## AC-013 equality

Each set counts 87 `.ans` files. The mask is `perl -pe 's/\b[0-9]+[smhd]\b/AGE/g'` for ages, plus `until HH:MM` for the wall-clock expiry and `/tmp/bc.ROOT` for the run's temp root.

- Ages masked: 81 of 87 equal.
- Ages, clock and root masked: 84 of 87 equal. Shots 46 and 47 differ only by the expiry time and 63 only by the temp root, as at the first comparison.
- The three left are nosettle shots, which are saved the moment their text shows and before the frame stops: 33 and 34 differ by one spinner frame (`⠧` against `⠇`, `⠹` against `⠋`), and 01, activity-loading, by whether the inbox read had landed when the frame was saved (`Inbox (2)` against `Inbox`). `residual-diffs.txt` holds the lines. They differ by timing, not by what either binary draws.

BSD `sed` has no `\b`, so a mask written as `sed -E 's/[0-9]+[smhd]\b/…/'` masks nothing on macOS. The counts above use `perl`.
