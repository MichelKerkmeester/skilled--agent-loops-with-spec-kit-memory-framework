# Iteration 2: The crate as built, the VR rows and the sibling children (frontier node F-1-006)

## Focus

Frontier node F-1-006 (depth 1, scope `.skilled/crates/bots-tui`, `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build`): against the bots-tui crate as built, the current VR rows and the sibling children 001 to 007, which Orca and terminal-app traits can be adopted with no new dependency and no key change, which need a change to a VR row and which collide with a sibling row.

The node is the crate-side half of the brief, so the iteration read the crate's theme, frame split, header, tabs, footer and list geometry first, then the current redesign's own target statements, then the VR row table and the sibling TX ownership map. The point was to find what is already claimed before proposing anything, because the operator's four complaints are all crate-side and most of them are already owned by a VR row.

## Actions Taken

1. Read `src/theme.rs` for the two palettes, the glyph table, `Theme::marker`, `focus_mark` and `rule`.
2. Read `src/view/mod.rs` `bands` and the seven-band split.
3. Read `src/view/header.rs` `title`, `flag` and `listener_flag`.
4. Read `src/view/tabs.rs` `TABS`, `segments`, `tab_line` and `draw`.
5. Read `src/view/footer.rs` `SEPARATOR`, `key_line`, `status_text`.
6. Read `src/view/panes.rs` `geometry` and the rule loop.
7. Read `design/visual-spec.md` sections 3 to 10 and the VR row table in `spec.md`.
8. Read the TX id ownership of sibling children 001 to 007 and the TX ranking in the 016 survey.

## Findings

1. The crate's theme carries thirteen colour roles and a `MONO` palette that resets every one of them, so in mono the glyph and the word carry every meaning and no role can be the only signal. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21]

2. The glyph table is eight states with a Unicode and an ASCII column: working `·`/`*`, done `✓`/`+`, failed `✗`/`x`, needs_you `!`/`!`, stopped `–`/`-`, scheduled `○`/`o`, recurring `↻`/`r`, unknown `?`/`?`. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:52]

3. The frame splits into seven bands with fixed rows: header 1, tabs 1, rule 1, body `h - 7`, banner 1, status 1, footer 2, so at 24x8 the body is one row and no list row can show. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:81]

4. The header is one line, `bots · N bots · index <age>`, with the warning flag right-aligned on the same row. [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:64]

5. The tab bar is a separate row of four bracketed segments with the active one reversed, and the brackets alone carry the mark so the row reads with colour and reverse video both off. [SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:28]

6. The footer is two key lines built from `keys.rs` by priority 1 to 4, joined by ` · `, with no distinction between a key and its verb, so nothing tells the eye which word is the key. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:76]

7. The status row draws the first line of the last error, else `N working · read <age>`, and only the first line, so a runtime message cannot move the cursor. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:120]

8. The list and detail split begins at 120 columns with a full-height `│` rule and a detail column, so below 120 columns the detail is never shown at all. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283]

9. The rule loop draws the `│` for every row of the body height regardless of how much detail content exists, which is why a short detail leaves twenty or more rows of rule beside nothing. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:375]

10. The current redesign already targets five chrome rows with `body = rows - 5`, one top bar replacing the title and tab rows, the `❯` focus mark, a `━` active-tab underline, rounded card corners, muted verbs in the footer and the banner joined to the status row. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:85]

11. The redesign's palette pins seven roles with measured contrast at or above 3:1 on both `#1e1e1e` and `#fafafa`, and moves the quiet states (scheduled, recurring, stopped, unknown) to the muted style because blue measures 1.77:1 on a dark terminal. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:49]

12. The VR rows already own the four complaint areas: VR-01 theme roles and glyphs, VR-02 five bands and `body_rows`, VR-03 top bar and tab underline with its narrow fitting order, VR-04 status row priority and the notice, VR-05 footer key and verb styling with labels unchanged, VR-06 list panes, VR-07 detail card, VR-08 empty and first-run states, VR-09 chat headers and composer, VR-10 docked panels. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118]

13. Sibling TX ownership is already partitioned: 001 owns the key map (TX-02, 03, 05, 06, 11, 12, 13, 15, 16, 17, 18, 19, 24, 26, 27, 28), 002 the status signals (TX-01, 07, 08, 21, 23), 003 composer editing (TX-02, 10, 11, 13, 27), 004 navigation and help (TX-03, 09, 14, 20, 24, 26), 005 rendering and theme (TX-04, 17, 19), 006 history and search (TX-05, 12, 16, 18, 22, 25) and 007 composer extras (TX-06, 15, 28). [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md]

14. Collision: a new colour role or a new glyph cannot be added by this unit alone, because 005 owns rendering and theme through TX-04, TX-17 and TX-19, and the redesign's own contract says the `Colors` field list does not change so 005's `--theme` overrides still apply field by field. A new role would break that field-by-field contract. [INFERENCE: based on visual-spec.md:63 and 005's TX-17 ownership]

15. Collision: any footer label change collides with 001's approved key map and with VR-05, which asserts every label is unchanged, so the footer work available to this unit is styling only. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:122]

16. Collision: any new key collides with 001's approved key map; a needed key change must be named as one for 001 and not made here, which the unit's own D2 states. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:14]

17. The empty-space complaint is structural rather than cosmetic: the seven-band split gives the body `h - 7`, and the detail column only exists at 120 columns or more, so on a 140x40 terminal with few rows the body is 33 rows of which the list uses only as many as it has rows and the remainder is blank. [INFERENCE: based on mod.rs:81 and panes.rs:283]

18. The redesign's five-band target recovers two rows at every size and shows one list row at 24x8, but it does not say what fills the remaining body rows on a large terminal with a short list: its empty-state rule covers empty, loading, error, filter-miss and first-run only, and a list with three rows in a 33-row body is none of those. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:116]

## Ruled Out

- Proposing a new colour role for the crate: it collides with 005's field-by-field `--theme` override contract (finding 14), so any colour work must reuse the seven pinned roles.
- Proposing a footer label change: it collides with 001's key map and VR-05 (finding 15).
- Reading `src/state.rs` end to end (6400 lines): the frame geometry, the header, the tabs and the footer already answer the node's question, and `body_rows` is cited from the redesign's own target rather than re-derived.

## Dead Ends

- The before-captures index at `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md` does not exist: child 008 is not built. The visual-spec's `### Current` sections cite the same before shots by number, so they were used as the fallback evidence. Recorded so no later iteration re-opens the path.
- Treating the seven-band split as a styling problem: it is a row-budget problem, and VR-02 already owns the fix.

## Edge Cases

- Ambiguous input: the node asks which traits "can be adopted", which could mean new work or existing coverage. Selected interpretation: existing coverage first, because a trait already owned by a VR row is not adoptable again. Deferred alternative: a full re-derivation of the VR rows, which the packet already holds.
- Contradictory evidence: none between the crate and the redesign; the redesign's `### Current` sections match the code read.
- Missing dependencies: the 008 before-captures index is absent because child 008 is not built. Fallback used: the visual-spec's `### Current` sections, which cite the same before shots by number. Confidence impact: the before state is known only through the redesign's own description, not through the images.
- Partial success: none. All eight planned reads succeeded.

## Sources Consulted

- .skilled/crates/bots-tui/src/theme.rs:21
- .skilled/crates/bots-tui/src/theme.rs:52
- .skilled/crates/bots-tui/src/view/mod.rs:81
- .skilled/crates/bots-tui/src/view/header.rs:64
- .skilled/crates/bots-tui/src/view/tabs.rs:28
- .skilled/crates/bots-tui/src/view/footer.rs:76
- .skilled/crates/bots-tui/src/view/footer.rs:120
- .skilled/crates/bots-tui/src/view/panes.rs:283
- .skilled/crates/bots-tui/src/view/panes.rs:375
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:49
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:85
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:116
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:122
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:14
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md
- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md:99

## Assessment

- New information ratio: 0.89
- Questions addressed: the F-1-006 crate, VR row and sibling collision question
- Questions answered: the F-1-006 question, in the sense that the adoptable set and the collision set are now named

## Reflection

- What worked and why: reading the crate's frame split before the redesign meant the empty-space complaint resolved to a row budget (`h - 7`) rather than to a taste question, which is why finding 17 could be stated as arithmetic instead of opinion.
- What did not work and why: the before-captures index was assumed present because the brief names it; child 008 is not built, so the path is a missing dependency. The visual-spec's `### Current` sections were the right fallback but the assumption cost a call.
- What I would do differently: read the sibling TX ownership map before the crate, because knowing that 005 owns theme and 001 owns the key map would have stopped the colour-role and footer-label lines of inquiry before they were opened.

## Recommended Next Focus

The Orca desktop visual system. The mobile half is read and the crate half is bounded, and the Orca Look table still needs a desktop source for every trait. The desktop `main.css` token blocks, the sidebar and worktree list, the tabs and panes, the status dots and badges, the command palette and the dialogs are all unread.
