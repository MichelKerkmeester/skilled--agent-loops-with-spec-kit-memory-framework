# Iteration 5: Screen surface — the idle loop and the 100 ms poll

## Focus
The `bots-ui` crate's idle behaviour: what the event loop does when nothing happens, what the 100 ms poll and the 1 s tick cost, and what one tick sets in motion. Baseline rows read: `ui-idle` (ready 88 ms, 0 % cpu, 4.3 MB, rss-slope 0 with first 3.6 MB and last 4.3 MB at 75 s warm-up, 14.78 wake-ups/s, 240 ms cpu-time).

## Actions Taken
1. Read `event.rs` for the poll interval, the tick interval and the loop body.
2. Read `app.rs` for the message handler and the draw path.
3. Read `state.rs` `refresh`, `issue_fetch` and the `Msg::Tick` arm.
4. Read `cli.rs` for the child wait loop and its poll.
5. Read `scratch/harness/measure.mjs` `setupScreenFixture` and `writeShim` to see what the screen's children actually are.

## Findings
1. The event loop polls crossterm every 100 ms and emits a tick every 1 s, so an idle screen wakes about eleven times a second before it does any work at all. [SOURCE: .skilled/crates/bots-tui/src/event.rs:24] [SOURCE: .skilled/crates/bots-tui/src/event.rs:27] [SOURCE: .skilled/crates/bots-tui/src/event.rs:103] The measured 14.78 wake-ups/s in `ui-idle` sits just above that floor, so the poll is the dominant idle wake-up source on this surface (baseline case `ui-idle`).
2. The gap between the 11/s floor and the measured 14.78/s is about 3.8 wake-ups a second, which is the draw path and the worker channel rather than the poll itself. (baseline case `ui-idle`) That is a small residual, so the poll interval is the one number worth changing on this surface.
3. Every tick issues up to three fetches, and each fetch spawns a `bots` child process, so a screen left open runs up to three CLI invocations per second. [SOURCE: .skilled/crates/bots-tui/src/state.rs:951] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1735] [SOURCE: .skilled/crates/bots-tui/src/app.rs:144] `issue_fetch` refuses a second fetch while one is in flight, so a slow CLI throttles the tick rather than piling children up.
4. The screen's own footprint is small: 4.3 MB RSS and 240 ms of CPU across the soak, against 93.2 to 102.4 MB for a kept-alive job. [SOURCE: .skilled/crates/bots-tui/src/event.rs:24] (baseline cases `ui-idle`, `soak-intake-idle`, `soak-listener-idle`) The screen is not a memory problem; its cost is the children it starts.
5. The baseline's screen rows understate the real cost, because the harness replaces `bots.cjs` in the screen tree with a shim, so the per-tick child cost is not inside the 0 % CPU and 240 ms figures. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs:1641] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs:1045] A real screen on a real checkout pays three CLI startups a second on top of what `ui-idle` records.

## Ruled Out
- Treating `ui-idle`'s 0 % CPU as the screen's whole cost: the shim replaces the CLI, so the child cost is outside the measurement.
- A memory problem on the screen: 4.3 MB with a flat slope is the smallest footprint of the four surfaces.

## Dead Ends
- The real per-tick child cost cannot be derived from the baseline, because the shim is what the screen talks to; it stays an inference from `cli-status-json`'s 268.2 ms.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: the screen rows measure the screen binary against a shim, not against the real CLI; recorded as a measurement caveat.
- Partial success: none.

## Sources Consulted
- `.skilled/crates/bots-tui/src/event.rs:24`, `:27`, `:103`
- `.skilled/crates/bots-tui/src/app.rs:144`
- `.skilled/crates/bots-tui/src/state.rs:951`, `:1735`
- `.skilled/crates/bots-tui/src/cli.rs:31`, `:272`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs:1045`, `:1641`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (cases `ui-idle`, `soak-intake-idle`, `soak-listener-idle`, `cli-status-json`)

## Assessment
- New information ratio: 0.90
- Questions addressed: What does the bots-ui screen cost at idle, per redraw and with large inboxes, and how does it behave on hang-up and orphan?
- Questions answered: none fully; the idle half is answered, redraw and hang-up are not.

## Reflection
- What worked and why: reading the loop body rather than the constants alone showed that the poll and the tick are two separate wake-up sources, which is what makes the 14.78/s figure legible.
- What did not work and why: trying to price the per-tick children from the baseline fails, because the harness shim is what the screen calls.
- What I would do differently: read the harness fixture before the crate next time, so the measurement caveat is known before the numbers are interpreted.

## Recommended Next Focus
The redraw half of the screen surface: what one frame costs, what `ui-redraw`'s 0.5 ms per key means for a held key, and what `ui-inbox-large`'s 90 ms first frame and 13.8 MB say about drawing 5000 items.
