# Iteration 9: Verifying the rhythm, surface and type opportunities

## Focus
Verification. Check DG-09 and DG-11 to DG-16 against the rhythm helper, the ink/role model, the theme resolver and the emphasis call sites; fix the surface prerequisite's exact shape and re-score the group.

## Actions Taken
1. Read `pane::rhythm` and its three call sites, and the composer framing rule.
2. Read `Look::role`, `filled` and `banded`, the `Ink` and `Role` types, and the sheet's test sweeps.
3. Read the detail and composer paint paths in `pane_frame`.
4. Counted every bold/dim call site in the crate.

## Findings
1. The rhythm helper already implements the policy DG-09 describes: one blank row between blocks, only as far as the rows allow, with a final row kept under the list. What is missing is only a name and a constant, so DG-09 drops from Medium/M to Low/S and should not lead. [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:213] [SOURCE: .skilled/crates/bots-tui/src/screens/activity.rs:251]
2. DG-11 is confirmed S: the composer's top rule already renders as its own one-row paragraph at `first - 1`, so a blank row above it is a guard on that row index and a check that the caret stays inside the pane. [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:169] [SOURCE: .skilled/crates/bots-tui/src/state.rs:3751]
3. DG-12 is mostly additive, not architectural: `Look::role` already resolves an optional background ink through `Role::on`, and its mono path rebuilds the style with weights only, so every new surface role is Reset under mono without any extra code. `filled` and `banded` already exist to ask whether a background draws at this tier. The cost stays M because the ink enum, the inks struct, the role struct, the sheet values, the `Colors` struct, `NO_COLOUR`, `Colors::all` and the sheet's two test sweeps all move together. [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:632] [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:660] [SOURCE: .skilled/crates/bots-tui/src/style/mod.rs:32]
4. The 16-colour tier should carry no surface fill at all: a named ANSI colour would override the operator's own palette, which is why openhuman's System theme leaves its surfaces at `Reset`. Surfaces should therefore be `Reset` at C16, real values at C256 and Rgb, and Reset under mono, with borders and glyphs carrying hierarchy at the low tiers. [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:11] [SOURCE: openhuman-main/crates/openhuman-tui/src/theme.rs:61]
5. DG-13 is confirmed L: the only tier input today is the environment, parsed once into `Options.tier`, and there is no `--tier` or `--theme` flag. A light/dark pair needs a new option, a second sheet pair, a resolver branch and tests, so it should follow DG-12 rather than ship with it. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:134] [SOURCE: .skilled/crates/bots-tui/src/lib.rs:174]
6. DG-15 is confirmed S: the detail column is already rendered as a `Paragraph` with the `detail` role into its own rectangle, so giving that role a raised background fills the column and leaves the list untouched; the dock uses the same paragraph and inherits it. [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:146] [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:162]
7. DG-14 is confirmed S for the same reason as DG-15: the overlay's paragraph already takes a role style, and the palette clears its rectangle before drawing, so a raised role fills both surfaces without a layout change. [SOURCE: .skilled/crates/bots-tui/src/components/overlay_panel.rs:148] [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:41]
8. DG-16 is retired: the crate already keeps every weight in the sheet. The only bold and dim calls outside it are in `look.rs` itself, and components name roles rather than weights, so "remove ad-hoc bold" has nothing to remove. A lint test could guard the discipline, but it is not a visual change and should not be ranked. [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:35] [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:557]
9. Group score after revision: DG-14 and DG-15 at 3.0 each, DG-12 at 1.5 as the prerequisite, DG-13 at 1.0, DG-09 and DG-11 at 1.0, DG-16 retired. The dependency order is DG-12 first, then DG-14 and DG-15 together, then DG-13 when a light terminal is a real target. [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:638]

## Questions Answered
- Which rhythm, surface and type opportunities survive verification, and how do they score?

## Questions Remaining
- Focus, palette and protocol verification (iteration 10); the phone and mono matrix (iteration 11); the final roadmap (iteration 12).

## Ruled Out
- DG-16: the weight discipline already exists; only a lint guard could be added, and it changes no pixel.
- A 16-colour surface fill: it would override the operator's palette; low tiers must use borders and glyphs.

## Dead Ends
- Looking for ad-hoc weight calls in components produced none; the sheet is already the single source.
- Looking for a second theme pair in the sheet produced none; the sheet holds one value per tier, so a pair is a new dimension, not a new value.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: DG-09's original framing implied the rhythm policy was missing, but the helper already implements it; the finding records the correction.
- Missing dependencies: DG-14 and DG-15 need DG-12's raised ink; DG-13 needs DG-12's pair structure.
- Partial success: none.

## Sources Consulted
- .skilled/crates/bots-tui/src/layout/pane.rs
- .skilled/crates/bots-tui/src/screens/activity.rs
- .skilled/crates/bots-tui/src/screens/inbox.rs
- .skilled/crates/bots-tui/src/screens/routines.rs
- .skilled/crates/bots-tui/src/components/pane_frame.rs
- .skilled/crates/bots-tui/src/state.rs
- .skilled/crates/bots-tui/src/style/look.rs
- .skilled/crates/bots-tui/src/style/mod.rs
- .skilled/crates/bots-tui/src/style/sheet.rs
- .skilled/crates/bots-tui/src/lib.rs
- /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs

## Assessment
- New information ratio: 0.50
- Questions addressed: rhythm, surface and type feasibility
- Questions answered: none new; one downgrade, one retirement, one tier rule

## Reflection
- What worked and why: reading `Look::role`'s mono branch proved that a surface role cannot leak colour into mono, which removed the biggest imagined risk from DG-12 in one read.
- What did not work and why: assuming the rhythm policy was absent was wrong; the helper already encodes it, and only a constant is missing.
- What I would do differently: read the style resolver before costing any surface change, because it decides both the mono fallback and the tier fallback for free.

## Recommended Next Focus
Focus, palette and protocol verification: DG-17 to DG-24 against the selection call sites, the palette layout, the composer caret and the draw loop, including the exact shape of synchronized output and the OSC 8 escape writer.
