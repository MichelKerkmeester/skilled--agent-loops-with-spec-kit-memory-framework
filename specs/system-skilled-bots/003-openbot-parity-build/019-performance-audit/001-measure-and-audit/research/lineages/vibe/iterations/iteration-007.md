# Iteration 7: Screen surface — hang-up and orphan behaviour

## Focus
What the screen does when its terminal goes away. Baseline rows read: `ui-dead-tty` (`exit-after-close` >= 30 s, censored; `exited` 0; `cpu-after-close` 29980 ms), against `ui-idle`'s 240 ms of CPU over a whole soak.

## Actions Taken
1. Read `event.rs` for the input thread's loop, its poll arm and `map_event`.
2. Read `app.rs` `run` for the main loop's wake-up and its exit paths.
3. Read `scratch/harness/pty-open.py` `scenario_dead_tty` for what the case actually closes and measures.
4. Read the `ui-dead-tty` row against `ui-idle`'s CPU figure.

## Findings
1. `ui-dead-tty` records `exited` 0 and a censored `exit-after-close` of at least 30 s, so the screen did not exit inside the 30 s window after its terminal closed. (baseline case `ui-dead-tty`) The `>=` prefix means the true value is larger, so the screen may never exit at all.
2. It burned 29980 ms of CPU in that same 30 s window, about one full core, so the hang-up is a spin rather than a wait. (baseline case `ui-dead-tty`) Against `ui-idle`'s 240 ms over a whole soak, that is two orders of magnitude more CPU in half a minute (baseline case `ui-idle`).
3. The input thread only sleeps when `crossterm::event::poll` returns `Ok(false)`; when it returns `Ok(true)` with an event `map_event` drops, the loop polls again immediately with no backoff. [SOURCE: .skilled/crates/bots-tui/src/event.rs:103] [SOURCE: .skilled/crates/bots-tui/src/event.rs:191] `map_event` drops every event that is not a key, a paste or a resize, so a terminal that keeps reporting a focus or mouse event spins the thread at full speed.
4. The main loop is not the spinner: it wakes every 250 ms on `recv_timeout` and `continue`s without drawing when no message and no signal is pending. [SOURCE: .skilled/crates/bots-tui/src/app.rs:308] That is four wake-ups a second, which cannot produce 29980 ms of CPU in 30 s.
5. The screen's exit path depends on `poll` returning `Err` or `read` failing, and both send `InputClosed`, which becomes `Effect::Quit { code: 0 }`; a terminal that keeps answering `poll` with `Ok(true)` never reaches either branch. [SOURCE: .skilled/crates/bots-tui/src/event.rs:114] [SOURCE: .skilled/crates/bots-tui/src/state.rs:877] So the hang-up is an unhandled state, not a slow exit.

## Ruled Out
- The main loop as the source of the 29980 ms: it wakes four times a second and does not draw on a timeout.
- A slow but eventual exit: the row is censored at 30 s with `exited` 0, so no exit was observed inside the window.

## Dead Ends
- The exact event crossterm reports on a closed pty cannot be established from the code alone, and this lineage may not run the case, so the trigger stays a named gap rather than a confirmed event kind.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: the harness records the outcome but not the event kind that produced it.
- Partial success: none.

## Sources Consulted
- `.skilled/crates/bots-tui/src/event.rs:103`, `:114`, `:184`, `:191`
- `.skilled/crates/bots-tui/src/app.rs:308`
- `.skilled/crates/bots-tui/src/state.rs:877`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/pty-open.py:372`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (cases `ui-dead-tty`, `ui-idle`)

## Assessment
- New information ratio: 0.90
- Questions addressed: What does the bots-ui screen cost at idle, per redraw and with large inboxes, and how does it behave on hang-up and orphan?
- Questions answered: What does the bots-ui screen cost at idle, per redraw and with large inboxes, and how does it behave on hang-up and orphan?

## Reflection
- What worked and why: reading the poll arm's three branches showed that only one of them sleeps, which explains a full-core spin without needing the event kind.
- What did not work and why: trying to name the exact event crossterm reports on a closed pty has no evidence path here, because the harness records the outcome and not the event.
- What I would do differently: read the harness scenario before the crate, so the censored row is understood as "no exit observed" rather than "exited at 30 s".

## Recommended Next Focus
The suites surface: where the npm suite's 206114.9 ms and 2697.46 s of summed test time go, reading the ten slowest files against the suite's own wall time to see how much is parallelism and how much is serial.
