# Iteration 4: The state glyph set and the 24-column budget (frontier nodes F-2-007 and F-2-009)

## Focus

Frontier node F-2-007 (depth 2, scope `.skilled/crates/bots-tui/src/view`, `.skilled/crates/bots-tui/src/theme.rs`): which single-character state glyph set can carry Orca's eleven agent states at 24 columns without colour, and what does each glyph read as under `--ascii` and `TERM=dumb`.

The node is a column-budget question, so the iteration read the row builder, the clipper, the state vocabulary and the glyph table, then did the arithmetic at 24 columns. That arithmetic also settles F-2-009, the inset question, because a one-column margin, a two-column focus prefix and a one-column marker all come out of the same 24 columns.

## Actions Taken

1. Read `activity_row_line` in `src/view/panes.rs` for the three spans and the column widths.
2. Read `clip_spans` for the truncation rule and the ellipsis.
3. Read `state_word` for where the state vocabulary comes from.
4. Read `state_color` and the `RunState` match arms in `src/theme.rs`.
5. Read `Theme`'s public methods to see which styling helpers exist.
6. Read `ascii_symbol` for the last-pass ASCII sweep.
7. Read `activity_detail` for the detail card's field count.
8. Did the 24-column arithmetic against the row builder.

## Findings

1. The activity row is three spans: a two-column prefix (the focus mark plus a space, or two spaces), a one-column state marker, then one columns span holding a space, the bot id padded to 17, the state word padded to 12 and the time. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:739]

2. `clip_spans` truncates the whole line to the width with an ellipsis, so at 24 columns the prefix and marker take three, the bot id takes seventeen, and the state word is cut to two characters plus the ellipsis. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:200]

3. The state word is the raw runtime string, defaulting to `missing` when empty, so the crate does not own the vocabulary and cannot shorten it at draw time. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:718]

4. The crate's `RunState` has eight variants, not eleven: Working, Done, Failed, NeedsYou, Stopped, Scheduled, Recurring and Unknown. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:240]

5. Orca's eleven states collapse onto the crate's eight with three losses: monitoring is a mode of working, permission and waiting both land on NeedsYou, and interrupted lands on Stopped while idle, unverifiable and unconfirmed all land on Unknown. [INFERENCE: based on theme.rs:240 and agent-row-display.ts:47]

6. The glyph table is already one character per state in both columns, so the 24-column budget is satisfied by construction; what is missing is not a new glyph but the guarantee that the glyph is the primary carrier. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:52]

7. `Theme::muted()` and `Theme::state_style()` do not exist yet: the theme exposes only `colors()`, `marker()`, `focus_mark()` and `rule()`, so VR-01's quiet-state styling is genuinely new surface rather than a rename. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:181]

8. The ASCII pass is a last-resort sweep: `ascii_symbol` maps any remaining non-ASCII cell symbol to an ASCII stand-in, so a glyph added without an explicit ASCII row still degrades safely. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:288]

9. The selected row's reverse video sits on top of the mark as well as the text, so the row still reads without colour, but reverse video is the only selection signal today. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:752]

10. The detail column is six labelled field rows (bot, identity, state, at, actor, runId) plus a `Detail` caption and a blank row, so the card is eight rows tall at most. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:779]

11. Terminal translation: the glyph set that carries Orca's eleven states at 24 columns is the crate's existing eight, because the three extra Orca states are modes rather than states and `RunState` is the closed vocabulary the runtime reports into. [INFERENCE: based on theme.rs:52 and agent-row-display.ts:47]

12. Terminal translation: the column order is the defect, not the glyph count. Putting the 17-wide bot id before the 12-wide state word means the state word is always the first thing clipped, so the fix is to move the state word before the bot id at narrow widths rather than to shorten the word. [INFERENCE: based on panes.rs:739 and panes.rs:200]

13. Terminal translation: under `--ascii` the eight glyphs are `*`, `+`, `x`, `!`, `-`, `o`, `r` and `?`, all one column and all ASCII, so `TERM=dumb` needs no further fallback beyond the existing sweep. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:52]

14. Terminal translation: the inset question and the glyph question are the same 24-column budget. A one-column left margin plus a two-column focus prefix plus a one-column marker leaves 20 columns for content at 24 wide, so any inset beyond one column must be paid for by dropping a column, not by shrinking the margin. [INFERENCE: based on panes.rs:739 and visual-spec.md:99]

## Ruled Out

- Adding three glyphs for Orca's monitoring, permission and interrupted states: the crate's `RunState` is the closed vocabulary the runtime reports into, so a new glyph would have no state to attach to.
- Shortening the state word to fit 24 columns: the word is the runtime's own string and the crate cannot rewrite it, so the fix has to be column order.

## Dead Ends

- Treating the 24-column row as a glyph-count problem: eliminated, the glyph table is already one column per state and the clipping happens in the columns span.
- Treating the inset as a separate design decision from the glyph: eliminated, both spend the same 24 columns.

## Edge Cases

- Ambiguous input: the node asks for a glyph set "for Orca's eleven states", which presumes the crate has eleven. Selected interpretation: the crate has eight and the mapping is the answer. Deferred alternative: a future state-vocabulary expansion, which is not this unit's to make.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none. All eight planned reads succeeded.

## Sources Consulted

- .skilled/crates/bots-tui/src/view/panes.rs:200
- .skilled/crates/bots-tui/src/view/panes.rs:718
- .skilled/crates/bots-tui/src/view/panes.rs:739
- .skilled/crates/bots-tui/src/view/panes.rs:752
- .skilled/crates/bots-tui/src/view/panes.rs:779
- .skilled/crates/bots-tui/src/theme.rs:52
- .skilled/crates/bots-tui/src/theme.rs:181
- .skilled/crates/bots-tui/src/theme.rs:240
- .skilled/crates/bots-tui/src/theme.rs:288
- specs/system-skilled-bots/context/orca-main/mobile/src/worktree/agent-lineage/agent-row-display.ts:47
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:99

## Assessment

- New information ratio: 0.86
- Questions addressed: the F-2-007 glyph-set question and the F-2-009 inset question
- Questions answered: both

## Reflection

- What worked and why: doing the arithmetic instead of judging the design turned the glyph question into a column-budget question, which is why finding 12 could name the column order as the defect rather than proposing a shorter word.
- What did not work and why: nothing failed, but reading `Theme`'s methods last meant the absence of `muted()` and `state_style()` was a surprise rather than a known gap; it should have been the first read.
- What I would do differently: read the public surface of the module before its internals, so the missing helpers are known before the row builder is read.

## Recommended Next Focus

The context repos under `specs/system-skilled-bots/context`, OpenBot-main above all, for any terminal interface, chat surface or approval surface. The Orca half is read on both platforms and the crate half is bounded, and the brief's second part has not been started. The frontier's remaining node F-2-008 is the approval card, which the context repos will inform better than a crate-only read.
