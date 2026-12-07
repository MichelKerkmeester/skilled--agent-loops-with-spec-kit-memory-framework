# Iteration 6: Screen surface — redraw cost and the large inbox

## Focus
What one frame costs, what a held key costs, and what a 5000-item inbox does to the screen. Baseline rows read: `ui-redraw` (0.5 ms cpu-per-key at 200 keys and 20 keys/s, 4.1 MB max-rss), `ui-inbox-large` (first-frame 90 ms, 13.8 MB max-rss, 30 ms cpu), `ui-idle` (4.3 MB) as the empty-inbox baseline.

## Actions Taken
1. Read `view/panes.rs` for the inbox pane's row window and its per-frame scans.
2. Read `view/mod.rs` `draw` for the frame composition.
3. Read `app.rs` for the `Redraw` effect and the repaint.
4. Web search for ratatui's buffer diff cost and its changed-cell flush.
5. Read the three screen baseline rows against each other.

## Findings
1. The inbox pane draws only the visible window, from `start` to `start + visible` clamped to the item count, so 5000 items do not cost 5000 drawn rows and the 90 ms first frame is the JSON parse and the model build rather than the draw. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:913] (baseline case `ui-inbox-large`)
2. The pane still walks every item once per frame to count the open ones, so a 5000-item inbox pays a 5000-element scan on every frame even though it draws about twenty rows. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:858] That is the one per-frame cost that scales with inbox size.
3. A frame with no change is nearly free: ratatui renders into a cell buffer and flushes only the cells that differ, and the published benchmark for a no-change diff at 16 rows is about 2.3 microseconds. [SOURCE: https://github.com/ratatui/ratatui/pull/2276] [SOURCE: https://ratatui.rs/faq/] So the draw is not where the screen's cost lives, which matches `ui-redraw`'s 0.5 ms per key (baseline case `ui-redraw`).
4. `ui-inbox-large`'s 13.8 MB against `ui-idle`'s 4.3 MB is the 5000-item payload held in memory, about 9.5 MB for 5000 items or roughly 1.9 KB per item. (baseline cases `ui-inbox-large`, `ui-idle`) That is the largest screen memory figure in the baseline and it is data, not a leak.
5. A `Redraw` effect blanks both buffers before the next draw, so that one frame paints every cell; an ordinary key does not, because ratatui's diff sends only the changed cells. [SOURCE: .skilled/crates/bots-tui/src/app.rs:132] [SOURCE: https://ratatui.rs/faq/] The full repaint is therefore a deliberate on-demand cost, not a per-key one.

## Ruled Out
- The draw as the screen's cost centre: a no-change diff is about 2.3 microseconds and `ui-redraw` is 0.5 ms per key.
- A leak behind `ui-inbox-large`'s 13.8 MB: the figure is the 5000-item payload, and the pane draws a window of it.

## Dead Ends
- The 90 ms first frame cannot be split between JSON parse and model build from the baseline, because the harness records only the first frame's arrival.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- `.skilled/crates/bots-tui/src/view/panes.rs:858`, `:913`
- `.skilled/crates/bots-tui/src/app.rs:132`
- `.skilled/crates/bots-tui/src/view/mod.rs:214`
- https://github.com/ratatui/ratatui/pull/2276
- https://ratatui.rs/faq/
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (cases `ui-redraw`, `ui-inbox-large`, `ui-idle`)

## Assessment
- New information ratio: 0.90
- Questions addressed: What does the bots-ui screen cost at idle, per redraw and with large inboxes, and how does it behave on hang-up and orphan?
- Questions answered: none fully; the redraw and large-inbox halves are answered, hang-up is not.

## Reflection
- What worked and why: reading the row window before the draw call showed the pane is already windowed, which moves the 90 ms from the draw to the parse without a measurement.
- What did not work and why: trying to price the parse from the baseline fails, because the harness records only the first frame's arrival.
- What I would do differently: fetch the ratatui diff figure before reading the pane, because it settles the draw question in one source and frees the code read for the per-frame scans.

## Recommended Next Focus
The hang-up and orphan half of the screen surface: what `ui-dead-tty`'s censored `exit-after-close` of at least 30 s and its 29980 ms of `cpu-after-close` mean, and whether the screen spins after its terminal is gone.
