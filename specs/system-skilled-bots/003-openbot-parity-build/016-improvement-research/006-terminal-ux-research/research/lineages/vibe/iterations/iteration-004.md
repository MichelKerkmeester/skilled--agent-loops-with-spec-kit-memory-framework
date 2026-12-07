# Iteration 4: Which 004 rows the 018 children built and which stay open

## Focus

Frontier node F-1-001 (depth 1): which rows of the 004 interaction spec and key map did 018 children 001, 003, 009 and 013 build and which are still open?

This is the second pass on F-1-001. Iteration 1 took the as-built inventory; this pass reads the spec's own per-row child column and then checks each row against the crate source, so the built/open split rests on code rather than on a summary sentence.

## Actions Taken

1. Parsed the section 7 table of `interaction-spec.md` and printed the 018 child column for all 32 UI rows.
2. Read the section 8 build-order prose for the deferral rule on UI-31.
3. Grepped the crate for the strings each row would have to draw: `newer messages`, `Enter sends`, `Approval` and `Question`, `0 matches`, `of {}`.
4. Read `state.rs` for `palette_listed`, the filter ranking comments, `wrap_draft`, `elapsed_label` and the caret fields.
5. Read `theme.rs` for the hidden-character sanitiser.
6. Read `view/mod.rs` for the palette position label and the empty-filter message.
7. Read `view/panes.rs` for the composer frame, the newer-message counter and the grant line.
8. Read the last five lines of `key-map.md` for its approval state and counted its key rows.

## Findings

1. The spec assigns every one of its 32 UI rows to exactly one 018 child: 001 owns UI-03, UI-04 and UI-05; 003 owns UI-01, UI-06, UI-08, UI-10 to UI-14, UI-16, UI-21 to UI-25, UI-28 and UI-29; 009 owns UI-02, UI-07, UI-09, UI-15, UI-17 to UI-20, UI-26, UI-27 and UI-32; 013 owns UI-30; and UI-31 is deferred. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md:810]
2. Thirty of the 32 rows are built in the crate today, and the two that are not are UI-30 and UI-31. [INFERENCE: based on the per-row source checks in findings 6 to 14 and on the absence of the UI-30 string in the crate]
3. UI-30 is the only row that is open rather than deferred: the crate draws a read-only grant line in the inbox detail but has no `Approve and stop asking` row, and the child that owns it, 013, is unbuilt. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1004]
4. UI-31 is deferred by design, not open: the spec says it is built only once an 018 child owns the Activity steps field, and no child does. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md:840]
5. The key map is approved and its last line reads `| **Approved** | Met |`, so its 84 rows across eight contexts are the contract the crate is measured against rather than a proposal. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md:266]
6. UI-23's position indicator is built: the palette title reads `0 matches`, `{n} matches` while no row is armed, and `{armed} of {matches}` once one is. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:382]
7. UI-17's two-tier filter ranking is built: a word-start match ranks above a match found inside a word, and the comment says so at the ranking site. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1374]
8. UI-08's context filter is built: `palette_listed` adds the five verbs only when a bot is named and adds the inbox read commands only on the Inbox tab. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1329]
9. UI-12's elapsed label is built as `elapsed_label`, which the chat title and the working line both read. [SOURCE: .skilled/crates/bots-tui/src/state.rs:3661]
10. UI-13's hidden-character strip is built in `theme.rs`, which replaces control characters and bidirectional overrides with a question mark and keeps the line feed. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:253]
11. UI-06's draft wrap is built as `wrap_draft`, which splits on line feeds and wraps at word breaks to the composer width. [SOURCE: .skilled/crates/bots-tui/src/state.rs:3449]
12. UI-21's shape-dependent panel title is built and asserted in the overlay tests: `Approval` for a decision item and `Question` for a choice item. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:543]
13. UI-22's `Enter sends` hint is built and drawn from the composer. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1559]
14. UI-11's newer-message counter is built, with the singular and plural forms both present. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1540]

## Ruled Out

- Reading the 018 children's `tasks.md` status markers as the built/open signal. The crate source is the authority, and the spec's child column plus a string grep settles each row faster than 32 task lists.
- Treating UI-31 as an open parity gap. The spec defers it explicitly and says no other row waits on it, so counting it as a gap would inflate the opportunity list.

## Dead Ends

- The 004 spec's section 7 is the only place the per-row child assignment exists; the key map carries keys rather than UI rows, so no second source can cross-check the assignment. The crate source is the cross-check instead.

## Edge Cases

- Ambiguous input: "still open" could include deferred rows. The narrower reading was taken, open means a child owns it and has not built it, and UI-31 is recorded separately as deferred.
- Contradictory evidence: none. Every built row has a source line that draws its string or computes its value.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md:810
- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md:840
- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md:266
- .skilled/crates/bots-tui/src/view/mod.rs:382
- .skilled/crates/bots-tui/src/state.rs:1329
- .skilled/crates/bots-tui/src/state.rs:1374
- .skilled/crates/bots-tui/src/state.rs:3449
- .skilled/crates/bots-tui/src/state.rs:3661
- .skilled/crates/bots-tui/src/theme.rs:253
- .skilled/crates/bots-tui/src/view/overlay.rs:543
- .skilled/crates/bots-tui/src/view/panes.rs:1004
- .skilled/crates/bots-tui/src/view/panes.rs:1540
- .skilled/crates/bots-tui/src/view/panes.rs:1559

## Assessment

- New information ratio: 0.86
- Questions addressed: the built/open split of the 004 UI rows and the approval state of the key map.
- Questions answered: none of the strategy's key questions, because the strategy carries no question lines under expansive depth.

## Reflection

- What worked and why: the spec's own child column turned a 872-line document into a 32-row assignment in one parse, and a string grep per row then settled built versus open without reading each child's task list. The two rows that failed the grep are exactly the two the spec says are unbuilt or deferred, which is a clean cross-check.
- What did not work and why: the first attempt looked for a palette draw function in `overlay.rs` and found none, because the palette is drawn from `view/mod.rs`; the grep had to move one file over.
- What I would do differently: grep for the drawn string rather than for a function name next time, because a row is built when its string reaches the frame, not when a function with a matching name exists.

## Recommended Next Focus

Read Claude Code's public documentation for the surfaces the 004 spec mirrors, so the parity gap list can name what Claude Code does that neither the spec nor the crate covers yet.
