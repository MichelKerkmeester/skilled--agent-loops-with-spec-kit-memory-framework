# Iteration 2: How Warp makes a terminal read as a desktop app

## Focus
Frontier node F-1-002. Public-source read of Warp's docs for the visual grammar that gives it a desktop feel — blocks, the input editor, the command palette, tabs, split panes, themes and surfaces, typography, focus, hover and text selection — and which of those a ratatui app can draw in cells.

## Actions Taken
1. Fetched Warp's documentation sitemap to locate the blocks, appearance, tabs, split-pane, editor and palette pages.
2. Read the markdown versions of `terminal/blocks/block-basics`, `terminal/appearance/blocks-behavior`, `terminal/appearance/themes`, `terminal/windows/tabs`, `terminal/windows/vertical-tabs`, `terminal/windows/split-panes`, `terminal/command-palette`, `terminal/editor`, `terminal/appearance/input-position`, `terminal/appearance/pane-dimming`, `terminal/appearance/text-fonts-cursor`, `terminal/more-features/text-selection` and `terminal/blocks/sticky-command-header`.
3. Cross-checked every pattern against the crate's actual primitives (frame bands, sheet roles, composer, palette) before claiming feasibility.

## Findings
1. Warp's primary visual unit is the Block: a command and its output grouped, colour-coded, with a non-zero exit giving the block a red background and a red sidebar. That is a two-channel design, fill plus gutter, which ratatui can draw exactly with `Style::bg` and a one-column gutter glyph; it is the strongest single pattern for making a terminal look like a desktop app. [SOURCE: https://docs.warp.dev/terminal/blocks/block-basics.md]
2. Warp separates blocks with horizontal dividers by default and offers a Compact mode that condenses inter-block spacing. This is a rhythm system with one toggle, not a per-widget margin: the analogue in bots-tui is a block-start rule plus a spacing constant in `style/metrics.rs`. [SOURCE: https://docs.warp.dev/terminal/appearance/blocks-behavior.md]
3. Warp's input editor is a desktop-style editor in a terminal: cursor movement, click-to-place, multi-line editing, word selection, soft wrapping, copy-on-select, bracket autocompletion and a configurable input position (start at top, pin to top, pin to bottom). The transferable parts are pinning, wrapping and a visible caret; font, click-to-place and IDE selection need a pointer and a real widget toolkit. [SOURCE: https://docs.warp.dev/terminal/editor.md] [SOURCE: https://docs.warp.dev/terminal/appearance/input-position.md]
4. Warp's command palette is a global search surface with typed filters (`w:`, `p:`, `n:`, `files:`, `actions:`, `sessions:`), keyboard navigation with a visible selection state, and a fixed last item ("Ask AI"). A ratatui palette can reproduce all of this; bots-tui's palette already has a filter line, a marked selection and a confirm line, so the gap is scoped prefixes and a fixed action row. [SOURCE: https://docs.warp.dev/terminal/command-palette.md]
5. Tabs derive their colours from the active theme, gain an `X` on hover, support drag-reorder, double-click rename and pinning; vertical tabs go further with rich metadata per row (cwd, Git branch, diff stats, agent status badge, unread dot) and a hover detail sidecar. The desktop feel comes from the badge and metadata row, not from the tab shape itself, and a terminal can draw the badge and metadata; hover needs a mouse path. [SOURCE: https://docs.warp.dev/terminal/windows/tabs.md] [SOURCE: https://docs.warp.dev/terminal/windows/vertical-tabs.md]
6. Split panes are rectangular and the active pane is marked by a triangle in its top-left corner; inactive panes can be dimmed and focus can follow the mouse. A single-pane TUI can echo the focus marker and the inactive dim (a per-region dim patch) without implementing a split tree, and bots-tui already has pane titles and a divider to hang them on. [SOURCE: https://docs.warp.dev/terminal/windows/split-panes.md] [SOURCE: https://docs.warp.dev/terminal/appearance/pane-dimming.md]
7. Warp's surface model is theme-first: fifteen-plus named themes, custom themes, a theme creator driven by a background image, OS light/dark sync, and an "enforce minimum contrast" setting that tweaks named colours to meet accessibility. The transferable parts are a theme token set with a light/dark pair and a contrast floor enforced by test; background images and blur are not cell-drawable and are out of scope for a terminal app. [SOURCE: https://docs.warp.dev/terminal/appearance/themes.md] [SOURCE: https://docs.warp.dev/terminal/appearance/text-fonts-cursor.md]
8. Warp's typography settings are font type, weight, size, line height, thin strokes and ligatures. Almost none of this is available to a TUI (the terminal owns the font), so the only honest transfers are weight choice and the minimum-contrast discipline; a TUI cannot widen line height or enable ligatures per app. [SOURCE: https://docs.warp.dev/terminal/appearance/text-fonts-cursor.md]
9. Warp's text selection is semantic, not character-based: double-click selects URLs, file paths, emails, IPs and numbers as units, and rectangular selection copies a column block. Both require a pointer; a TUI without mouse capture gets neither, and with mouse capture it would still need OSC 52 to put the selection on the system clipboard. [SOURCE: https://docs.warp.dev/terminal/more-features/text-selection.md]
10. Warp's sticky command header pins the running command to the top while a long block is scrolled, and clicking it jumps to the block's start. The cell analogue is a sticky one-row header inside a scroll region, which ratatui can do by reserving a row and redrawing it from scroll state; bots-tui's chat already tracks scroll position with count markers, so the hook exists. [SOURCE: https://docs.warp.dev/terminal/blocks/sticky-command-header.md]
11. The overall desktop illusion in Warp is layered, not one trick: window chrome (tab bar plus toolbar), per-block surfaces and colour coding, dimming for inactive regions, hover affordances, a global command palette, and rich text editing. A terminal can reproduce chrome, surfaces, dimming, palette and sticky rows; it cannot reproduce native hover menus, font control, blur or image backgrounds. [SOURCE: https://docs.warp.dev/terminal/windows/vertical-tabs.md] [SOURCE: https://docs.warp.dev/terminal/appearance/themes.md]

## Questions Answered
- From public sources only, how does Warp make a terminal look like a desktop app: command blocks and their headers, the input editor, the command palette, tabs and panes, themes and surfaces, spacing and typography, focus and hover, and which of these can a ratatui app draw in cells, with a URL for every claim?

## Questions Remaining
- 4 of 6 seeded questions remain open: context-repo group A, group B, TUI references, and terminal protocols plus phone/mono degradation.

## Ruled Out
- Treating Warp's font/ligature/blur/background-image settings as transferable: they are terminal-owned or GPU-composited and cannot be drawn in cells.
- Treating hover affordances as a styling change: every hover pattern in Warp depends on a pointer path the crate does not have.

## Dead Ends
- Warp's custom-theme creator from a background image: a TUI cannot render an arbitrary image behind glyphs without kitty/sixel, and the phone grid would lose it; recorded as not transferable.
- Drag-and-drop reordering of tabs or panes: requires a pointer and a reorder model, and is out of scope for a read-only terminal UI.

## Edge Cases
- Ambiguous input: none; the node named public sources only.
- Contradictory evidence: Warp's docs describe hover and click everywhere while also documenting keyboard equivalents; the desktop look is not pointer-only, which matters for a keyboard-first TUI.
- Missing dependencies: none; every page was reachable in markdown form.
- Partial success: none.

## Sources Consulted
- https://docs.warp.dev/terminal/blocks/block-basics.md
- https://docs.warp.dev/terminal/appearance/blocks-behavior.md
- https://docs.warp.dev/terminal/appearance/themes.md
- https://docs.warp.dev/terminal/windows/tabs.md
- https://docs.warp.dev/terminal/windows/vertical-tabs.md
- https://docs.warp.dev/terminal/windows/split-panes.md
- https://docs.warp.dev/terminal/command-palette.md
- https://docs.warp.dev/terminal/editor.md
- https://docs.warp.dev/terminal/appearance/input-position.md
- https://docs.warp.dev/terminal/appearance/pane-dimming.md
- https://docs.warp.dev/terminal/appearance/text-fonts-cursor.md
- https://docs.warp.dev/terminal/more-features/text-selection.md
- https://docs.warp.dev/terminal/blocks/sticky-command-header.md
- .skilled/crates/bots-tui/src/components/palette_panel.rs
- .skilled/crates/bots-tui/src/components/composer.rs
- .skilled/crates/bots-tui/src/style/metrics.rs

## Assessment
- New information ratio: 0.95
- Questions addressed: F-1-002 Warp visual grammar
- Questions answered: F-1-002

## Reflection
- What worked and why: fetching the `.md` variants of Warp's docs removed the documentation shell and gave citable prose with stable URLs, so every claim has a public source that a later reader can open.
- What did not work and why: the first HTML fetch returned mostly navigation chrome; the docs' own "append .md" hint was the fix and should have been looked for first.
- What I would do differently: fetch the `llms.txt` index before individual pages, to see the whole documentation surface in one call.

## Recommended Next Focus
Frontier node F-1-003: the desktop and web visual language of orca-main, OpenBot-main, OpenGhost-main, openhuman-main and buzz-main — chrome, sidebars, tab strips, cards, spacing, surfaces, borders, type and focus — and which parts a terminal can echo in cells.
