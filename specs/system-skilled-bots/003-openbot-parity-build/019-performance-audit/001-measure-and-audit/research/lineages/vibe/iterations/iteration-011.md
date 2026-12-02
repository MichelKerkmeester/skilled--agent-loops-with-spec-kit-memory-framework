# Iteration 11: Screen surface — the hang-up contradiction, resolved and bounded

## Focus
The contradiction between the crate's own hang-up test and the baseline's `ui-dead-tty` row: the test asserts a SIGHUP exit, the baseline records none, and the two must be reconciled before any recommendation rests on either. Baseline row read: `ui-dead-tty` (`exited` 0, `exit-after-close` >= 30 s, `cpu-after-close` 29980 ms).

## Actions Taken
1. Read `pty_smoke.rs` `hangup_the_screen_exits_when_its_terminal_hangs_up` and `start_held_screen` for how the test gives the child its terminal.
2. Read `pty-open.py`'s module docstring and its controlling-terminal check.
3. Read `terminal.rs` for the modes the screen enables, to see which events `map_event` could drop.
4. Read `data.rs`'s worker loop to rule it out as the spinner.
5. Read `event.rs` `map_event` again against the enabled modes.

## Findings
1. The crate's own test asserts the screen exits with code 128 + SIGHUP, and it gives the child the pty as its controlling terminal with `setsid()` followed by `TIOCSCTTY`, allowing 3 s for the exit. [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1235] [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1126] [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1067]
2. The harness states in its own docstring that it never calls `setsid` and never claims the terminal, so the pty stays a plain pair of file descriptors and closing the master sends no hang-up signal. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/pty-open.py:2] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/pty-open.py:5]
3. The two are therefore not contradictory: `ui-dead-tty` measures a terminal that is not the controlling terminal, where no SIGHUP is delivered, and the crate's test measures the controlling-terminal case, where it is. (baseline case `ui-dead-tty`) Both results are true of different situations, and the baseline's 29980 ms belongs to the no-SIGHUP one.
4. The no-SIGHUP case has no exit path in the code: the only branches that end the input thread are `poll` returning `Err` and `read` failing, and the only branch that ends the loop is a `Quit` effect. [SOURCE: .skilled/crates/bots-tui/src/event.rs:114] [SOURCE: .skilled/crates/bots-tui/src/state.rs:877] The crate's test covers the SIGHUP path only, so the path the baseline exercises is untested.
5. The worker thread is not the spinner: it blocks on `jobs.recv()` and returns when the sender drops. [SOURCE: .skilled/crates/bots-tui/src/data.rs:198] The screen enables bracketed paste, the alternate screen and cursor hiding, and no mouse or focus reporting, so `map_event`'s dropped-event arm has no event kind to drop in this configuration. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:80] [SOURCE: .skilled/crates/bots-tui/src/event.rs:191]

## Ruled Out
- A contradiction between the test and the baseline: they measure different terminal relationships, and the harness says so in its own docstring.
- The worker thread as the spinner: it blocks on a channel receive.

## Dead Ends
- The exact crossterm return on a closed non-controlling pty cannot be established from the code, because the enabled modes leave no event kind for `map_event` to drop and no branch that would spin. The smallest next evidence is a probe that logs the `poll` and `read` results on a closed non-controlling pty; until then the 29980 ms is a measured fact with an unproven mechanism.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: the test asserts an exit and the baseline records none; resolved as two different terminal relationships, with the mechanism of the no-SIGHUP spin left open.
- Missing dependencies: no probe records the event kind, so the spin's cause stays unproven.
- Partial success: none.

## Sources Consulted
- `.skilled/crates/bots-tui/tests/pty_smoke.rs:1067`, `:1126`, `:1235`
- `.skilled/crates/bots-tui/src/event.rs:114`, `:191`
- `.skilled/crates/bots-tui/src/state.rs:877`
- `.skilled/crates/bots-tui/src/data.rs:198`
- `.skilled/crates/bots-tui/src/terminal.rs:80`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/pty-open.py:2`, `:5`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (case `ui-dead-tty`)

## Assessment
- New information ratio: 0.90
- Questions addressed: What does the bots-ui screen cost at idle, per redraw and with large inboxes, and how does it behave on hang-up and orphan?
- Questions answered: none fully; the contradiction is resolved, the mechanism is not.

## Reflection
- What worked and why: reading the harness docstring before the crate settled the contradiction in one line, because the harness states the terminal relationship it builds.
- What did not work and why: hunting the spin through the enabled modes found no droppable event kind, so the code alone cannot name the mechanism.
- What I would do differently: read the harness docstring first in iteration 7, which would have saved a whole iteration of mechanism hunting.

## Recommended Next Focus
The cross-surface ranking: which of the measured costs is worth a phase, reading the four surfaces against each other with value against cost, and which plan seed proves each one.
