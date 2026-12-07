# Iteration 3: Context-repo visual language, group A (orca, OpenBot, OpenGhost, openhuman, buzz)

## Focus
Frontier node F-1-003. The desktop and web UIs of orca-main, OpenBot-main, OpenGhost-main, openhuman-main and buzz-main: window chrome, sidebars, tab strips, cards, spacing, surface and elevation colours, borders, type scale and focus states — and which parts a cell grid can echo in bots-tui.

## Actions Taken
1. Located each repo's theme and token surfaces: Orca's plugin theme-token reference and mobile theme, OpenBot's `theme.css` and its design-token tests, OpenGhost's `theme.js`, openhuman's `tokens.css` and its Rust TUI `theme.rs`, and buzz's desktop theme directory.
2. Read the token ladders, the elevation assertions and the TUI palette struct with line numbers.
3. Compared each source's surface, border, focus and hover model against the bots-tui sheet.

## Findings
1. Orca's theme contract is a full semantic token set, not a colour list: `--background`, `--card`, `--popover`, `--sidebar`, `--tab-bar`, `--border`, `--ring`, `--accent` and their foreground pairs, with fallbacks expressed as mixes — muted foreground is foreground 70% into background, accent is foreground 12% into background, border is foreground 16% into background. A terminal can carry the same structure if surfaces become background fills and borders become box-drawing runs; the mixing formula is the transferable idea. [SOURCE: orca-main/docs/reference/plugin-theme-tokens.md:10]
2. Orca's tab strip has its own surface and its own active state: `--tab-bar` is the strip behind tabs, `--tab-active` is the active tab fill, `--tab-active-foreground` its text, and `--tab-active-indicator` a line marking the active tab. bots-tui has the indicator (the heavy rule) but no strip and no active fill, so its top bar reads as text on the page rather than a chrome surface. [SOURCE: orca-main/docs/reference/plugin-theme-tokens.md:53]
3. Orca gives hover and selection a dedicated fill: `--accent` is documented as "Hover and selected fills", `--sidebar-accent` covers sidebar rows, and `--worktree-sidebar-active` may be translucent and paints over the sidebar. bots-tui's selection is a weight patch with no fill, so a selected row does not occupy the row visually. [SOURCE: orca-main/docs/reference/plugin-theme-tokens.md:22] [SOURCE: orca-main/docs/reference/plugin-theme-tokens.md:38]
4. openhuman's Rust TUI is the closest existing precedent: a `Palette` struct with `background`, `surface`, `text`, `muted`, `border`, `accent`, `success`, `warning` and `error`, and four themes System, Dark, Light and Mono. Dark and Light use explicit RGB, System leaves every surface `Reset` and leans on ANSI names, and Mono resets all nine. That is exactly the shape bots-tui's `Colors` would need to gain surfaces. [SOURCE: openhuman-main/crates/openhuman-tui/src/theme.rs:14] [SOURCE: openhuman-main/crates/openhuman-tui/src/theme.rs:36]
5. openhuman's web tokens define an eight-step surface ladder with a written reason per step: canvas, surface, muted, subtle, strong, hover, overlay and chrome, plus line, line-strong, line-subtle and line-chrome. A terminal cannot spend eight backgrounds without turning into a paint sample; three surfaces (chrome, canvas, card) and two rules (hairline, strong) are the useful subset. [SOURCE: openhuman-main/app/src/styles/tokens.css:22] [SOURCE: openhuman-main/app/src/styles/tokens.css:52]
6. openhuman's `--surface-hover` exists specifically because hover must read on elevated cards, not only on the canvas; the comment records that an earlier value was identical to the card and left "the white card floating on white". The terminal equivalent is a selection fill that differs from both the canvas and any card fill, with bold as the mono fallback. [SOURCE: openhuman-main/app/src/styles/tokens.css:29]
7. OpenBot enforces its elevation model in tests rather than prose: in both light and dark the frame is darker than the panel and the panel darker than cards, `--accent` must differ from `--popover` and `--background`, and in dark the secondary and muted fills must be lighter than cards. This is the kind of contract a sheet can carry as a test over its tier palettes. [SOURCE: OpenBot-main/app/tests/design-tokens.test.ts:57] [SOURCE: OpenBot-main/app/tests/design-tokens.test.ts:73] [SOURCE: OpenBot-main/app/tests/design-tokens.test.ts:96]
8. OpenBot's measured lightness steps are small: light background 0.983, card 1.000, sidebar 0.948; dark background 0.182, card 0.212, sidebar 0.156. Cards are lighter than the canvas in both schemes and the sidebar darker, which in a 256-colour terminal is one or two index steps, and in 16 colours has to become a border or a glyph instead. [SOURCE: OpenBot-main/app/src/theme.css:10] [SOURCE: OpenBot-main/app/src/theme.css:12] [SOURCE: OpenBot-main/app/src/theme.css:36] [SOURCE: OpenBot-main/app/src/theme.css:59]
9. buzz derives its terminal palette from the app theme instead of hand-writing one: `TerminalPalette` carries background, foreground, cursor, cursorText and sixteen ANSI colours, with a luminance comparison to detect light versus dark and a `mix` toward black or white to build the bright variants. bots-tui already projects the sheet into three tiers, but it has no background, foreground or cursor pair and no light variant, so the projection is incomplete. [SOURCE: buzz-main/desktop/src/shared/theme/terminal-palette.ts:24] [SOURCE: buzz-main/desktop/src/shared/theme/terminal-palette.ts:133] [SOURCE: buzz-main/desktop/src/shared/theme/terminal-palette.ts:139]
10. OpenGhost applies system/light/dark before first paint and pushes the chosen colours to the native title bar, with an optional glass backdrop. The honest TUI analogue of "before first paint" is the System default that invents nothing, and the title-bar analogue is writing the terminal title plus, at most, an OSC 11 background query — not pushing colours into a terminal that owns its own chrome. [SOURCE: OpenGhost-main/theme.js:6] [SOURCE: OpenGhost-main/theme.js:47]

## Questions Answered
- Which visual language of the desktop and web UIs in orca-main, OpenBot-main, OpenGhost-main, openhuman-main and buzz-main (window chrome, sidebars, tab strips, cards, spacing scale, surface and elevation colours, borders, type scale, focus and hover states) can a terminal echo in cells, and what would each look like in bots-tui?

## Questions Remaining
- 3 of 6 seeded questions remain open: context group B, TUI references, and protocols plus phone/mono degradation.

## Ruled Out
- An eight-step surface ladder in a terminal: at three or more background fills and a phone grid, the tiers collapse into each other and 16-colour mode loses them entirely.
- Pushing app colours into the terminal's title bar or chrome: the terminal owns those surfaces; only the title text is writable.

## Dead Ends
- Copying Orca's translucent overlay and glass values: a cell has no alpha, and the terminal's own background is unknown without an OSC 11 query.
- Copying OpenBot's oklch values directly: a TUI palette is an ANSI or RGB index, and the oklch gamut does not survive quantisation to 256 colours without a measured conversion.

## Edge Cases
- Ambiguous input: none; the node named five repos and their visual tokens.
- Contradictory evidence: openhuman's TUI theme leaves surfaces at `Reset` in System mode while its web tokens define a rich surface ladder; resolved by treating the TUI version as the constraint-respecting precedent and the web ladder as the intent.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- orca-main/docs/reference/plugin-theme-tokens.md
- orca-main/mobile/src/theme/mobile-theme.ts
- OpenBot-main/app/src/theme.css
- OpenBot-main/app/tests/design-tokens.test.ts
- OpenGhost-main/theme.js
- openhuman-main/crates/openhuman-tui/src/theme.rs
- openhuman-main/app/src/styles/tokens.css
- buzz-main/desktop/src/shared/theme/terminal-palette.ts
- .skilled/crates/bots-tui/src/style/sheet.rs
- .skilled/crates/bots-tui/src/style/mod.rs

## Assessment
- New information ratio: 0.92
- Questions addressed: F-1-003 context group A
- Questions answered: F-1-003

## Reflection
- What worked and why: looking for a Rust TUI theme first (openhuman) produced a precedent that already respects cell constraints, which made it easy to separate transferable structure from web-only values.
- What did not work and why: reading the whole Orca token document cost more than needed; the table rows that matter are the surface, border, tab and accent rows, and a grep for those names would have reached them in one call.
- What I would do differently: extract the token name lists with `grep -n` first, then read only the rows whose fallback rule matters.

## Recommended Next Focus
Frontier node F-1-004: the second context group (hermes-muse, OpenMausBot, rakazo, tinychannels, turnstone), including which of them ship a terminal UI and what their visual language offers that group A did not.
