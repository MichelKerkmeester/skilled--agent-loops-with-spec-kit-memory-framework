# Iteration 10: Verifying the focus, palette and protocol opportunities

## Focus
Verification. Check DG-17 to DG-24 against the selection call sites, the palette layout, the composer caret and the draw loop; settle synchronized output and OSC 8; re-score the group.

## Actions Taken
1. Read every selection patch site and the row builders that carry them.
2. Read the composer caret path and the composer rule role switch.
3. Read the palette filter, the palette layout and the entry line.
4. Re-read the crossterm command surface and ratatui's backend contract for the two protocol changes.

## Findings
1. DG-17 is confirmed M: a full-width selection band means every span of the row (focus mark, state marker, name, gap and age) must carry the background, because a `Paragraph` only paints cells its spans cover. The current patch touches only the name, so the change is a row-level style, not a one-line patch. [SOURCE: .skilled/crates/bots-tui/src/components/activity_row.rs:107] [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:109]
2. DG-22 is retired: the app already positions the terminal's own cursor at the composer caret, and the composer rule already switches to the accent role while typing. The phone sets a bar caret with no blink, so the caret already reads as a desktop text cursor. [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:196] [SOURCE: .skilled/crates/bots-tui/src/components/composer.rs:51] [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/terminal-webview-html/theme.ts:31]
3. DG-18 drops from Medium to Low: the composer already signals typing through its rule, and the overlay already places the caret, so only a focus edge for the palette or an overlay remains, and those already dim the body behind them. [SOURCE: .skilled/crates/bots-tui/src/components/overlay_panel.rs:118]
4. DG-23 is confirmed S and safe: crossterm exposes begin and end synchronized update as two commands, and a terminal that does not know DEC 2026 ignores the private mode, so the change cannot break a frame. The guard must no-op when the output is not a terminal so the test backends keep working. [SOURCE: ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/crossterm-0.29.0/src/command.rs:186] [SOURCE: .skilled/crates/bots-tui/src/app.rs:262]
5. DG-24 is confirmed L: ratatui's backend receives a slice of cells, not runs, so an OSC 8 opener cannot be attached to a run without a custom backend that batches a line and inserts escapes, or writing those lines outside the frame. The phone's tap handler makes the payoff real, but the cost is not small. [SOURCE: ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:246] [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/document/surface-input/osc-link-tap.ts:25]
6. DG-19 is confirmed L: there is no mouse mode, no pointer event mapping and no hit-testing, so the flag needs a terminal mode, an event decoder, a row-to-target map, a key-map guard and a documented cost to text selection and the phone keyboard. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:36] [SOURCE: .skilled/crates/bots-tui/src/event.rs:1]
7. DG-20 is M, not S: the palette filter already matches word starts and accepts a two-word verb-plus-target form, so a scoped prefix has to fit that grammar and reset the armed row; a fixed last row also changes the window arithmetic. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1634] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1643]
8. DG-21 is M: the palette is one full-width panel docked under a rule, so a preview column needs a horizontal split inside that panel, a new width threshold and a rule between the columns. [SOURCE: .skilled/crates/bots-tui/src/layout/palette.rs:90] [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:86]
9. Group score after revision: DG-23 leads at 3.0; DG-17 at 1.5; DG-18, DG-20 and DG-21 at 1.0; DG-19 and DG-24 at 0.67; DG-22 retired. With this, the highest-scoring changes overall are DG-01, DG-04, DG-14, DG-15 and DG-23, all at 3.0 and all small. [SOURCE: .skilled/crates/bots-tui/src/app.rs:233]

## Questions Answered
- Which focus, palette and protocol opportunities survive verification, and how do they score?

## Questions Remaining
- The phone and mono matrix for every surviving opportunity (iteration 11), and the final roadmap (iteration 12).

## Ruled Out
- DG-22 app-drawn caret: the terminal cursor is already positioned at the caret and the phone draws it as a bar.
- A quick OSC 8 implementation: it needs a custom backend, not an escape helper.

## Dead Ends
- Looking for a run-level hook in ratatui's backend produced none; the backend contract is cell-based.
- Looking for an existing mouse mode produced none; the guard's mode list is raw, alternate screen, bracketed paste, cursor and title only.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: the palette already has a filter grammar, so DG-20 looked cheaper than it is; the two-word form and armed-row reset make it M.
- Missing dependencies: DG-17 and DG-18 need DG-12's selection and focus inks; DG-23 needs a non-TTY guard.
- Partial success: none.

## Sources Consulted
- .skilled/crates/bots-tui/src/components/activity_row.rs
- .skilled/crates/bots-tui/src/components/palette_panel.rs
- .skilled/crates/bots-tui/src/components/pane_frame.rs
- .skilled/crates/bots-tui/src/components/composer.rs
- .skilled/crates/bots-tui/src/components/overlay_panel.rs
- .skilled/crates/bots-tui/src/state.rs
- .skilled/crates/bots-tui/src/layout/palette.rs
- .skilled/crates/bots-tui/src/app.rs
- .skilled/crates/bots-tui/src/terminal.rs
- .skilled/crates/bots-tui/src/event.rs
- ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/crossterm-0.29.0/src/command.rs
- ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs
- /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/terminal-webview-html/theme.ts
- /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/document/surface-input/osc-link-tap.ts

## Assessment
- New information ratio: 0.45
- Questions addressed: focus, palette and protocol feasibility
- Questions answered: none new; one retirement, three revisions

## Reflection
- What worked and why: reading the caret path last would have saved a plan seed, because the terminal cursor was already positioned; verification caught a fully built feature.
- What did not work and why: assuming the palette filter was a bare substring made DG-20 look cheaper than it is; its grammar already supports a two-word form.
- What I would do differently: for every "add a caret or focus signal" idea, read the existing focus path first, because this crate already spends care on it.

## Recommended Next Focus
The phone and mono matrix: for every surviving opportunity, state the exact behaviour at 24-46 columns, at 16 rows with the keyboard open, at 140 columns, and under `NO_COLOR` mono, and flag any that cannot hold.
