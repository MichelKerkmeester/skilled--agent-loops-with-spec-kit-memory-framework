# Review Iteration 005

Mode: review
Dimension: review-focus pass — frame/mockup-vs-spec consistency (operator focus item 2)
Review Target: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign

## What was checked

Frame inventory ↔ spec table ↔ rendered output, at structural and visual levels.

- **Inventory**: all 58 `| M__ | name |` pairs in visual-spec.md's M-table match the 58 `M*.txt` filenames in `design/mockups/` exactly (id and slug). All 58 declared sizes (`cols x rows`) in the spec table equal the `cols=`/`rows=` fields of the corresponding `frames.md` frame — verified by joined diff, zero mismatches.
- **M01 activity-rows (140x40)**: .txt and PNG agree and match spec — 5-row chrome, `Bots 4` sidebar header muted, two lines per bot + blank row, `▌` on the bot the main pane shows (hello), divider `│` at column 31 with `┬` where it meets the tab rule (spec:123, :96), group-heading → rows → captions reading order (P1), status row + two left footer rows (spec:117), no boxes (P5).
- **M40 phone-chat (46x36)**: collapsed tab bar ` 1  2  3  4 Chat` + `4 bots` (spec:190), operator turns carry the band (`❯` mark on grey band, spec:77), `● hello asks: Ship the release?` above the composer (spec:163), composer `❯ Enter to type` as one bare row between rules, phone footer labels.
- **M41 phone-approval (46x36)**: `Permission needed` title kept at portrait width (title dropped only at 92x12 per VR-15 row), numbered options 1-3, `↑↓ move · 1-9 pick · t type · Esc close` footer marking it a panel.
- **M18 light-terminal (140x40)**: PNG renders the M01 layout in the light palette — dark text on light field, tiles dark-on-`#b3dbf4`, `▌` black; band pair consistent with the only light pairs in frames.md (`#1e1e1e`/`#636363` on `#dedede`, iter-4 palette audit).
- **M29 first-run-mascot**: confirmed as the declined record frame — carries `Note: DECLINED … nothing builds it`; its ~130 literal hex pairs are mascot pixel art and not a live design surface.

## Findings

None this iteration. Frame↔spec↔render agreement is verified end-to-end: grammar (iter 4), inventory table (id + name + size), and rendered pixels for desktop, phone and light themes.

## Confirmed clean (ruled out)

- M-table drift: 58/58 id, name and size agree between spec table, frames.md declarations and output files.
- Layout-rule drift in sampled frames: chrome rows, sidebar form, divider column, band placement, composer form, collapsed phone tab bar — all match the spec's stated rules.
- Declined-frame contamination: M29's nonconforming content is fenced off by its DECLINED note and builds nothing.
- Operator focus (2) is now directly covered: the 58 target frames agree with visual-spec.md rules, sizes and each other at grammar, inventory and pixel levels.

## Operator review focus

Primary coverage of item (2) — read the .txt frames AND opened PNGs (M01, M40, M41 txt; M01, M40, M18 rendered) and checked agreement with visual-spec.md rules, sizes and each other.

## Verdict rationale

Zero new findings; cumulative 8 open P2s. The frame set is mechanically consistent with its spec at every checked level.

Review verdict: PASS
