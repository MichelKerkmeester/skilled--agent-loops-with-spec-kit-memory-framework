# Iteration 7: The opportunity set — 24 desktop-grade changes (DG-01 to DG-24)

## Focus
Synthesis. With all six seeded questions answered, consolidate the evidence into a first opportunity set across chrome, blocks, rhythm, surfaces, type, focus, palette and protocols. Each opportunity carries an area, a value, a cost, what it does on a phone grid and under `NO_COLOR` mono, at least one citation, and a plan seed naming the crate files and a first acceptance check.

## Actions Taken
1. Re-read the registry's 66 key findings and the six iteration files as one corpus.
2. Grouped every candidate by the eight allowed areas, rejecting anything that needed a new key binding, a bot capability, a web view or a real desktop app.
3. Wrote the first-pass set of 24 opportunities with value and cost, and a plan seed for each.

## Findings
1. The evidence organises into three layers, not one: structural chrome (top bar, panes, dividers), block treatment (gutters, cards, separators) and interaction feedback (selection, focus, caret, pointer). Warp and the desktop UIs invest in all three; bots-tui has structure but almost no block treatment and only weight-based interaction feedback. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:209] [SOURCE: https://docs.warp.dev/terminal/blocks/block-basics.md]
2. The single highest-leverage missing primitive is a surface role set. Every other surface-level change (top-bar chrome, active tab fill, raised dialogs, detail panel, selection band) is blocked on the sheet having background inks with tier values and a mono Reset; adding them first makes the rest cheap. [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:484] [SOURCE: openhuman-main/crates/openhuman-tui/src/theme.rs:14] [SOURCE: OpenMausBot-main/shared/theme.ts:30]
3. The second shared primitive is a selection fill. Five separate components patch selection with the same weight-only role, so one new `selection` ink plus a shared patch helper changes lists, sidebar, palette and picker together. [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:50] [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:132] [SOURCE: Orca token `--accent` in orca-main/docs/reference/plugin-theme-tokens.md:22]
4. Rhythm changes are cheap but low-yield on their own: a named spacing scale and a pane inset improve the desktop picture, yet neither changes what a reader sees first. They should follow the surface and selection work, not lead it. [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:19] [SOURCE: https://docs.warp.dev/terminal/appearance/blocks-behavior.md]
5. Protocol work splits cleanly into "safe now" and "conditional": synchronized output is a one-line, universally ignored-if-unsupported improvement, while OSC 8 links need a raw escape writer because ratatui has no hyperlink API, and images are unavailable on Warp and the phone. [SOURCE: ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/crossterm-0.29.0/src/command.rs:186] [SOURCE: https://github.com/Alhadis/OSC8-Adoption] [SOURCE: https://www.arewesixelyet.com/]
6. Several candidates were cut before ranking: a Nerd Font icon set (risky on desktops, and 009 deliberately avoided private-use glyphs), half-block meters (no meter exists in the app), and a group-separator rule (costs a row on the phone for little gain). Cutting them early keeps the ranked list honest. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:84]

## Opportunity Set

| ID | Change | Area | Value | Cost | On a phone grid | In `NO_COLOR` mono |
|---|---|---|---|---|---|---|
| DG-01 | Fill the top-bar row with a chrome surface, keeping the rule row as the seam to the body | chrome | High | S | Fill works at every width; drop it at ≤24 cols to save contrast | Fill vanishes; the heavy active-tab rule carries the state |
| DG-02 | Paint the active tab's label run with a tab-active surface; inactive tabs stay on the bar | chrome | High | M | Compact form draws digits; fill only in full forms | Bold label plus the heavy underline only |
| DG-03 | Inset the body from the window with a hairline gutter at both edges from 100 cols | chrome | Medium | S | Dropped below 80 cols | Rule glyph works |
| DG-04 | Draw a hairline under the pane title row with a right-aligned meta count | chrome | High | S | Costs one row; draw from 20 body rows | Rule plus bold title |
| DG-05 | Add a muted `Bots N` sidebar header and a full-width fill behind the marked bot row | chrome | High | S | Sidebar is absent below 132 cols | `▌` mark plus bold |
| DG-06 | Give each list row a one-column state gutter: a background tint at Rgb, `▌` elsewhere | blocks | High | M | Keep the glyph, drop the tint at ≤46 cols | `▌` and the state marker carry it |
| DG-07 | Box the open ask as a titled `Ask` card at ≥100 cols | blocks | Medium | M | No border below 100; the dock keeps the text | Border works; conflicts with 009 "no box anywhere" |
| DG-08 | Replace the blank line between detail blocks with a hairline rule at ≥100 cols | blocks | Medium | S | No extra row; the rule replaces the blank | Rule works |
| DG-09 | Add a named spacing scale (`SPACE_0/1/2`) and use it for row and group gaps | rhythm | Medium | M | Scale collapses to 0/1 under 24 body rows | No effect |
| DG-10 | Inset the main pane's content by one column at ≥100 cols | rhythm | Medium | S | Dropped | No effect |
| DG-11 | Add one blank row above the composer's top rule at ≥20 body rows | rhythm | Low | S | Dropped under the keyboard | No effect |
| DG-12 | Add `chrome`, `canvas`, `raised`, `hairline`, `selection` and `focus` surface inks and roles with 16/256/Rgb tiers and Reset at mono | surfaces | High | M | Rgb gives real surfaces; 16-colour falls back to borders | All Reset; borders and glyphs carry |
| DG-13 | Add a light/dark surface pair behind `--theme light|dark|system`, defaulting to system | surfaces | High | L | Orca is dark; system default invents nothing | No effect |
| DG-14 | Give overlay panels and the palette a raised fill and a plain border | surfaces | High | M | Panel already covers the body; no cost | Border only |
| DG-15 | Give the detail column and the dock the raised fill so the split reads as two surfaces | surfaces | High | S | Dock gets the same fill | Divider carries the split |
| DG-16 | Add `strong`, `quiet` and `whisper` emphasis roles and remove ad-hoc bold/dim calls | type | Medium | S | No effect | Bold/dim |
| DG-17 | Fill the selected row's full width with the selection surface, keeping `❯` and bold | focus | High | M | Visible at 20 cols | `❯` plus bold only |
| DG-18 | Draw a focus ring as a bold accent edge on the pane or overlay holding the keys | focus | Medium | S | One column | Bold edge |
| DG-19 | Add an opt-in `--mouse` flag for row click and wheel scroll | focus | Medium | L | Costs the tap that opens the keyboard | Same |
| DG-20 | Add scoped palette filters (`b:`, `i:`, `r:`) and a fixed last action row | palette | Medium | M | Prefixes are optional; typing costs taps | Same |
| DG-21 | Show the selected command's help in a preview column at ≥120 cols | palette | Medium | M | Hidden | Text only |
| DG-22 | Draw a block caret at the composer position and turn the composer rule accent while typing | palette | High | S | Orca sets a bar caret; an app-drawn caret still reads | Reverse-video cell |
| DG-23 | Wrap each draw in synchronized output (DEC 2026) | protocols | High | S | xterm.js supports 2026 | No effect |
| DG-24 | Wrap URLs and file paths in OSC 8 links in the detail and composer | protocols | Medium | L | The phone has an OSC 8 tap handler | Label stays, link inactive |

### Plan seeds

- **DG-01** `style/sheet.rs` (chrome ink + role), `components/header.rs` (row style), `style/look.rs` (surface apply). First check: a header test asserts every top-bar cell carries the chrome background at C256/Rgb and `Reset` under mono.
- **DG-02** `components/tab_bar.rs` (active run style), `components/header.rs`, `style/sheet.rs`. First check: a tab-bar test shows the active run filled and inactive runs unfilled at 80 columns; the mono frame is byte-identical to today's.
- **DG-03** `layout/frame.rs` (gutter columns), `components/rule.rs` (edge join). First check: a frame test asserts the body starts at column 2 and loses 4 columns at 100+, and is unchanged at 80.
- **DG-04** `components/pane_frame.rs` (rule row under the title), `style/metrics.rs` (the row cost). First check: a pane test shows the rule at ≥20 body rows and the same list height below that.
- **DG-05** `components/sidebar.rs` (header + fill), `style/sheet.rs`. First check: a sidebar test shows `Bots N` and a filled marked row at 140 columns.
- **DG-06** `components/activity_row.rs`, `components/inbox_row.rs`, `components/routine_row.rs`, `style/sheet.rs`. First check: a row test asserts one gutter cell with the state background at Rgb and `▌` in mono.
- **DG-07** `components/detail_block.rs`, `components/panel.rs`. First check: the ask draws a titled plain border at 120 columns and no border at 92.
- **DG-08** `components/detail_block.rs` (`page`). First check: `page` emits a rule line between blocks at ≥100 columns and a blank line below.
- **DG-09** `style/metrics.rs`, `components/detail_block.rs`, `screens/*.rs`. First check: a metrics test pins the three constants; a golden frame at 140x40 is unchanged.
- **DG-10** `layout/pane.rs` (`geometry`). First check: a geometry test shows the inset at 120 columns and none at 80.
- **DG-11** `components/pane_frame.rs`, `components/composer.rs`. First check: a composer test shows the blank row at ≥20 body rows and its absence below.
- **DG-12** `style/look.rs` (`Ink`, `Inks`, `Role`), `style/sheet.rs`, `style/mod.rs` (`Colors`, `NO_COLOUR`). First check: a sheet test sweeps every new ink across all three tiers and asserts `Reset` under mono.
- **DG-13** `lib.rs` (`Args`, env), `style/sheet.rs`, `style/mod.rs` (`Theme`). First check: an args test selects light/dark/system; mono still resolves every colour to `Reset`.
- **DG-14** `components/overlay_panel.rs`, `components/palette_panel.rs`, `components/panel.rs`. First check: an overlay golden shows the raised background at Rgb and only the border in mono.
- **DG-15** `components/pane_frame.rs` (detail rect), `layout/pane.rs`. First check: a pane test asserts the detail rect background at Rgb and no background in mono.
- **DG-16** `style/look.rs`, `style/sheet.rs`, components. First check: a grep gate finds no `.bold()`/`.dim()` call outside `style/`.
- **DG-17** `style/sheet.rs`, `components/activity_row.rs`, `components/inbox_row.rs`, `components/routine_row.rs`, `components/sidebar.rs`, `components/picker_row.rs`, `components/palette_panel.rs`. First check: each row test asserts the selection background at Rgb and `Reset` in mono.
- **DG-18** `components/pane_frame.rs`, `components/composer.rs`, `components/overlay_panel.rs`, `style/sheet.rs`. First check: the composer shows the accent edge while typing and not when idle.
- **DG-19** `terminal.rs` (`Mode`), `event.rs`, `keys.rs`, `app.rs`. First check: an event test maps a click row to selection; the flag is off by default.
- **DG-20** `components/palette_panel.rs`, `state.rs`. First check: a palette test filters by `b:` and always shows the fixed last row.
- **DG-21** `layout/palette.rs`, `components/palette_panel.rs`. First check: a layout test shows the preview column at 140 and not at 80.
- **DG-22** `components/composer.rs`, `components/pane_frame.rs` (caret), `style/sheet.rs`. First check: a composer test asserts a styled caret cell at the caret column.
- **DG-23** `app.rs` (draw loop), `terminal.rs`. First check: a fake backend records `BeginSynchronizedUpdate`/`EndSynchronizedUpdate` around each frame.
- **DG-24** `text/mod.rs` (span writer), `components/detail_block.rs`, `components/composer.rs`. First check: a frame test finds `ESC ]8;;` immediately before and after a URL run.

## Questions Answered
- None of the six seeded questions is reopened; this iteration consolidates them.

## Questions Remaining
- Which of the 24 survive verification against the crate's actual call sites, and how do they rank? Iterations 8-11.

## Ruled Out
- A Nerd Font icon set: risky on desktops and deliberately avoided by 009.
- Half-block meters: the app has no meter to draw.
- A group-separator rule in list panes: costs a row on the phone for little gain.

## Dead Ends
- Looking for an existing surface or background role in the sheet produced none beyond the tile and turn band, which confirms DG-12 must come first.
- Looking for a shared selection helper produced five independent call sites, which confirms DG-17's shape.

## Edge Cases
- Ambiguous input: 24 opportunities is more than a roadmap; the set is deliberately broader than the final ranking so iterations 8-11 can cut.
- Contradictory evidence: DG-07 (a card border) conflicts with the approved 009 "no box anywhere"; recorded as an operator decision rather than silently included.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- All six iteration files and their cited sources
- .skilled/crates/bots-tui/src/style/sheet.rs
- .skilled/crates/bots-tui/src/style/look.rs
- .skilled/crates/bots-tui/src/style/metrics.rs
- .skilled/crates/bots-tui/src/components/*.rs
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md

## Assessment
- New information ratio: 0.45
- Questions addressed: cross-question synthesis and opportunity formation
- Questions answered: none

## Reflection
- What worked and why: grouping by the eight allowed areas forced every candidate to name its surface and its fallback, which is why the cut list appeared naturally.
- What did not work and why: starting from components produced component-shaped ideas; re-reading the reference evidence first produced the three-layer model. The order matters.
- What I would do differently: derive the opportunity list from the reference models (Warp blocks, Orca tokens, Zellij components) before reading the crate, then check each against the crate.

## Recommended Next Focus
Verify the chrome and block opportunities (DG-01 to DG-08) against their exact call sites in the crate, confirm each plan seed's files and first acceptance check, and assign the first stable rank.
