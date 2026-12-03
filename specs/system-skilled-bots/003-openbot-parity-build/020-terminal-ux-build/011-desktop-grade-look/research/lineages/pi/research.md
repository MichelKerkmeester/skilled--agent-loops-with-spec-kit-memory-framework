# Desktop-Grade Look for the skilled bots Terminal App — Research Synthesis

**Lineage:** pi (cli-pi / deepseek-v4.1-flash-1017) · **Session:** fanout-pi-1796327330447-r5kr8h · **Spec:** specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look · **Iterations:** 12 of 12 · **Stop reason:** maxIterationsReached

## 1. Research Metadata

| Field | Value |
|---|---|
| Objective | Find and rank changes that make the bots-tui terminal app read like a dedicated desktop app while it stays a terminal app, in the way Warp does |
| Method | Source-first audit of the built crate, public Warp documentation, ten read-only context repos, public TUI references and terminal protocol specifications; no build, test suite or measurement was run |
| Scope | `.skilled/crates/bots-tui`, the 009 visual redesign, the 010 UI architecture, the terminal-screen reference, ten context repos, and public documentation |
| Iterations | 12: six evidence iterations, four verification iterations, one degradation matrix, one ranking pass |
| Findings | 117 recorded findings; 24 opportunities proposed, 18 surviving, 3 retired, 4 referred to the operator |
| Evidence limits | No frame was rendered and no terminal was exercised. Every product claim cites a crate line; every context-repo claim cites a path and line; every public claim cites a URL |

## 2. Executive Summary

The built app is already structurally desktop-like. It has a persistent bots sidebar from 132 columns, a tabbed top bar with a right-aligned count or warning, a master-detail body with a fixed detail band, a status row, a two-line key footer, a command palette and a framed composer. What it lacks is a second visual dimension: every surface is one flat paper, every card is text, every selection is a weight, and there is no pointer path at all. [SOURCE: .skilled/crates/bots-tui/src/layout/frame.rs:72] [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:50]

Warp's desktop impression comes from layered signals rather than one trick: colour-coded blocks with a gutter, dividers and compact spacing, dimmed inactive regions, a global palette, metadata badges and sticky headers. Most of that is drawable in cells. Warp's own font, ligature, blur, hover-menu and background-image features are not, and neither are sixel or kitty graphics on Warp or on the Orca phone. [SOURCE: https://docs.warp.dev/terminal/blocks/block-basics.md] [SOURCE: https://www.arewesixelyet.com/] [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:36]

The highest-value work is small and concentrated. One prerequisite (a surface role set) unlocks six small changes that together change the screen's first impression: a chrome-filled top bar, a hairline under the pane title, raised overlays and detail columns, a full-row selection band, and synchronized output. Eleven further changes are wide-screen row work or optional polish; three candidates turned out to be already built.

The research also found a deliberate constraint that must not be broken: the app never invents a terminal background. Surfaces are `Reset` at the sixteen-colour tier and under `NO_COLOR` mono, and a light/dark pair is opt-in, because the app cannot learn the terminal's background without an OSC 11 query. [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:645]

## 3. Research Question & Objectives

How can the bots-tui ratatui app look like a dedicated desktop app while remaining a terminal app, in the way Warp looks like a desktop app, and which changes are worth making first?

The six seeded sub-questions were: the built state after the 009 redesign and 010 style sheet; Warp's public visual grammar; the visual language of two context-repo groups; the public TUI references; and the terminal protocols plus phone and mono degradation. All six are answered in iterations 1 to 6. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/research/lineages/pi/deep-research-strategy.md:1]

## 4. Method

Each iteration read one frontier node, cited every claim to a crate line, a context-repo path and line, or a public URL, and recorded a narrative, a delta and a gateway record. The reducer refreshed the registry, dashboard and strategy after every iteration. Iterations 7 to 12 switched from breadth to synthesis and verification: each opportunity was checked against its real call site, re-scored, and walked through four grids and mono. Three were retired as already built, and four were referred to the operator.

The method has one limitation worth stating plainly: cost is a judgement over file and test surface, not a measured effort. A cost that says S means one to three files and one test, M means a struct or layout change with several call sites, and L means a new dimension such as a theme flag or a custom backend.

## 5. The Built Screen

Chrome is five full-width bands: a one-row top bar, a one-row rule, the body, a one-row status row and two footer rows, with `CHROME_ROWS = 5` sizing the body. There is no outer bezel; the terminal window is the app window. [SOURCE: .skilled/crates/bots-tui/src/layout/frame.rs:72] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:19]

The top bar is typographic: the brand, a digit plus label per tab, a muted digit, a bold active label, and a right-aligned count or warning. The active tab is marked by weight plus a heavy `━` run on the rule row beneath it, and the rule meets the sidebar divider with `┬` or `┯`. [SOURCE: .skilled/crates/bots-tui/src/components/tab_bar.rs:22] [SOURCE: .skilled/crates/bots-tui/src/components/rule.rs:32]

The only drawn vertical line is the sidebar divider, one `│` column with a blank column each side from 132 columns. Cards are not boxes: the detail page is a column of lines separated by blank rows, and a docked panel's only frame is a full-width bold rule. "No box anywhere" is the approved design. [SOURCE: .skilled/crates/bots-tui/src/layout/frame.rs:104] [SOURCE: .skilled/crates/bots-tui/src/components/detail_block.rs:273] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:209]

There is no surface system. Every role is an ink plus weight; only the bot initial tile and the operator turn band carry a background, and `row_selected` is a weight patch with no ink. Typography is bold or dim plus italic, the glyph set is 24 Unicode symbols with ASCII stand-ins, and no Nerd Font codepoint is used. Selection is a `❯` plus bold. There is no mouse, hover or hit-testing, and the terminal guard enables only raw mode, the alternate screen, bracketed paste, the hidden cursor and the title stack. [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:50] [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:79] [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:36]

The palette and composer are the most desktop-like parts: a docked command menu with a filter line, a marked selection, a confirm line and a "Nothing matches" state, and a composer of two muted rules that only bold the `❯` while typing. The caret is the terminal's own cursor, placed at the composer cell. [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:29] [SOURCE: .skilled/crates/bots-tui/src/components/composer.rs:51] [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:196]

## 6. Warp's Public Visual Grammar

Warp's primary unit is the Block: a command and its output grouped, colour-coded, with a non-zero exit giving the block a red background and a red sidebar. Blocks are separated by horizontal dividers by default, with a Compact mode that condenses spacing. A sticky command header pins the running command while a long block scrolls. [SOURCE: https://docs.warp.dev/terminal/blocks/block-basics.md] [SOURCE: https://docs.warp.dev/terminal/appearance/blocks-behavior.md] [SOURCE: https://docs.warp.dev/terminal/blocks/sticky-command-header.md]

Its input editor is a desktop editor in a terminal: click-to-place, multi-line editing, word selection, soft wrapping, copy-on-select, bracket completion and three input positions. Its command palette is a global search with typed filters, keyboard navigation, a visible selection and a fixed last item. [SOURCE: https://docs.warp.dev/terminal/editor.md] [SOURCE: https://docs.warp.dev/terminal/command-palette.md]

Its surface model is theme-first, with many named themes, custom themes, a theme creator from a background image, OS light/dark sync and a minimum-contrast setting. Its typography settings (font, weight, size, line height, ligatures) are terminal-owned and not transferable to a TUI. Its smart and rectangular selection depend on a pointer. [SOURCE: https://docs.warp.dev/terminal/appearance/themes.md] [SOURCE: https://docs.warp.dev/terminal/appearance/text-fonts-cursor.md] [SOURCE: https://docs.warp.dev/terminal/more-features/text-selection.md]

What a cell grid can echo: per-block fill and gutter, dividers and compact spacing, a global palette with typed filters, metadata badges, a sticky header row, and dimmed inactive regions. What it cannot: font control, ligatures, blur, hover menus and background images.

## 7. Context-Repo Visual Language, Group A

Orca's theme contract is a semantic token set with mix-derived fallbacks: muted foreground is foreground 70 percent into background, accent 12 percent, border 16 percent. Its tab strip has its own surface, active fill and active indicator, and hover and selection have a dedicated accent fill. [SOURCE: orca-main/docs/reference/plugin-theme-tokens.md:10] [SOURCE: orca-main/docs/reference/plugin-theme-tokens.md:53]

openhuman's Rust TUI is the closest existing precedent: a `Palette` of background, surface, text, muted, border, accent, success, warning and error across System, Dark, Light and Mono, with System leaving surfaces at `Reset`. Its web tokens define an eight-step surface ladder, and its `--surface-hover` exists because hover must read on elevated cards. [SOURCE: openhuman-main/crates/openhuman-tui/src/theme.rs:14] [SOURCE: openhuman-main/app/src/styles/tokens.css:22]

OpenBot enforces elevation by test: frame darker than panel, panel darker than cards, and accent distinct from popover and background. buzz derives a complete terminal palette from its app theme, including background, foreground, cursor and sixteen ANSI colours. OpenGhost applies system, light or dark before first paint and pushes colours to the native title bar, which a TUI cannot do. [SOURCE: OpenBot-main/app/tests/design-tokens.test.ts:57] [SOURCE: buzz-main/desktop/src/shared/theme/terminal-palette.ts:24] [SOURCE: OpenGhost-main/theme.js:6]

## 8. Context-Repo Visual Language, Group B

OpenMausBot's role schema maps almost verbatim to a cell app: frame, panel, raised, raised-hover, card, inset, control, composer, composer-ring, menu, menu-hover, menu-active, hairline, edge, scrollbar, three ink levels, accent and focus. It derives surfaces from a canvas and an accent with per-scheme variants. [SOURCE: OpenMausBot-main/shared/theme.ts:30] [SOURCE: OpenMausBot-main/shared/theme.ts:59]

rakazo shows that elevation polarity flips by scheme: in dark the card is lighter than the background, in light it is darker. It separates a translucent accent fill from a saturated ring colour, themes the scrollbar, and tests faint text at 3:1, secondary text at least 1.0 above faint, and card/background separation at least the iOS grouped palette. Its type scale is a fixed named set with line heights. [SOURCE: rakazo-main/packages/ui-tokens/src/tokens.css:6] [SOURCE: rakazo-main/packages/ui-tokens/src/tokens.css:65] [SOURCE: rakazo-main/packages/ui-tokens/src/appearance.test.ts:141]

turnstone is the only repo in this group with a terminal layer: sixteen ANSI colours that collapse to empty strings under `NO_COLOR` or a non-TTY, control-character sanitisation through Control Pictures, and a Braille spinner. hermes-muse and tinychannels carry no visual system and are recorded as no-evidence rather than interpreted.

## 9. TUI References and Licences

Textual's theme is a small semantic palette with derived muted variants, and its CSS carries borders, padding, text styles and `:focus`, `:hover`, `:disabled`, `:dark` and `:light` pseudo-classes plus scrollbar colours. lipgloss mirrors the crate's tier model with ANSI 16, ANSI 256, truecolor and a one-bit ASCII profile. [SOURCE: https://textual.textualize.io/guide/design/] [SOURCE: https://textual.textualize.io/guide/CSS/] [SOURCE: https://github.com/charmbracelet/lipgloss]

lazygit signals focus through border colour (`activeBorderColor` vs `inactiveBorderColor`), uses a selection background with a documented bold-only alternative, defaults to rounded borders and gates Nerd Font glyphs behind `NerdFontsVersion`. Zellij made a single title line above each pane the default frame from 0.45.0, and defines themes per UI component rather than as one role list. [SOURCE: https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md#L171-L212] [SOURCE: https://zellij.dev/documentation/options.html] [SOURCE: https://zellij.dev/documentation/themes.html]

opencode models TUI elevation explicitly with `background.raised` at base, high and max, plus a contextual `@dialog` surface, and keeps theme selection on the terminal client with system, dark and light modes. btop documents truecolor by preference, automatic 24-bit to 256-colour conversion, a forced 16-colour TTY mode and a synchronized-output setting. Yazi adds mouse, OSC 52 and kitty, iTerm2 and sixel image previews where the terminal allows. [SOURCE: https://opencode.ai/docs/themes.md] [SOURCE: https://github.com/aristocratos/btop#readme] [SOURCE: https://github.com/sxyazi/yazi#readme]

Licences: lipgloss, lazygit, Yazi, Zellij, opencode, ratatui and Textual are MIT; btop and Posting are Apache-2.0. Pattern reuse carries attribution obligations only. [SOURCE: https://api.github.com/repos/charmbracelet/lipgloss] [SOURCE: https://api.github.com/repos/aristocratos/btop]

## 10. Terminal Protocols, Phone Grids and Mono

OSC 8 hyperlinks are broadly supported (Alacritty, foot, Ghostty, iTerm2, kitty, Konsole, WezTerm, Windows Terminal, xterm.js 5.0, VS Code, tmux 3.4, Zellij 0.21). ratatui has no hyperlink API, so a link needs a raw escape around a cell run. Synchronized output (DEC private mode 2026) is exposed by crossterm 0.29 as begin and end commands and is handled by xterm.js; a terminal that does not know the mode ignores it. [SOURCE: https://github.com/Alhadis/OSC8-Adoption] [SOURCE: https://github.com/contour-terminal/vt-extensions/blob/master/synchronized-output.md] [SOURCE: ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/crossterm-0.29.0/src/command.rs:186]

Styled underlines are SGR `4:0` to `4:5` plus SGR `58`/`59` for underline colour. ratatui 0.30 carries `Style::underline_color` only behind an `underline-color` feature flag and has no curly, dotted or dashed variant. Sixel is supported by iTerm2, WezTerm, foot and Windows Terminal, but not by Warp (closed as not planned) or kitty, and xterm.js only through an add-on. [SOURCE: https://sw.kovidgoyal.net/kitty/underlines/] [SOURCE: https://www.arewesixelyet.com/]

Truecolor detection already matches the convention, and Orca sets `TERM=xterm-256color` and `COLORTERM=truecolor` for every PTY. `NO_COLOR` as present and non-empty is implemented exactly, so mono resets all thirteen colours; the tile falls back to brackets and the turn to its marker. Nerd Font glyphs are bundled on the Orca phone but cannot be assumed on a desktop terminal. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:134] [SOURCE: https://no-color.org/] [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/fonts/terminal-font-face-css.mjs:24]

The phone's grid floor is 20 columns and 8 rows while the app refuses below 24 columns, so a larger phone text size shows `Too small` rather than a degraded screen. Five chrome rows leave a three-row body at the floor and eleven at a 16-row keyboard-open grid; the dock needs 28 body rows, the composer frame 8, the chat ask fold 28 and the sidebar 132 columns. On the phone, block treatment is therefore limited to per-row chips and the selection band. [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/src/shared/terminal/viewport/terminal-viewport.ts:1] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:12] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:49]

## 11. Recommendations — the ranked roadmap

The shipping order is dependency-first, then score. Score is `High=3 / Medium=2 / Low=1` over `S=1 / M=2 / L=3`; it is a tie-breaker within a wave, not the roadmap.

### Wave 0 — the prerequisite

| Rank | DG | Change | Area | Value | Cost | Phone | Mono | Plan seed |
|---|---|---|---|---|---|---|---|---|
| 1 | DG-12 | Surface role set: `chrome`, `canvas`, `raised`, `hairline`, `selection`, `focus`, with `Reset` at C16 and mono | surfaces | High | M | Rgb gives real surfaces; C16 keeps borders | All Reset; borders and glyphs carry | `style/look.rs`, `style/sheet.rs`, `style/mod.rs`; first check: the sheet sweep maps every new ink across three tiers and asserts Reset under mono |

### Wave 1 — the desktop impression

| Rank | DG | Change | Area | Value | Cost | Phone | Mono | Plan seed |
|---|---|---|---|---|---|---|---|---|
| 2 | DG-01 | Fill the top-bar row with the chrome surface | chrome | High | S | Draws; one row of chrome | No fill; heavy under-tab rule carries | `components/header.rs` (paragraph style); first check: every top-bar cell carries the chrome background at C256/Rgb and Reset under mono |
| 3 | DG-04 | Replace the blank row under the pane title with a hairline | chrome | High | S | Draws; no row cost | Rule glyph | `components/pane_frame.rs`, `layout/pane.rs`; first check: the rule spans the list width only and the list height is unchanged |
| 4 | DG-14 | Give overlay panels and the palette the raised fill | surfaces | High | S | Fills the overlay | Border only | `components/overlay_panel.rs`, `components/palette_panel.rs`; first check: the overlay golden shows the raised background at Rgb and only the border in mono |
| 5 | DG-15 | Give the detail column and the dock the raised fill | surfaces | High | S | Fills the dock at 28+ rows | Divider carries | `components/pane_frame.rs`; first check: the detail rect background at Rgb and none in mono |
| 6 | DG-17 | Fill the selected row full width with the selection surface | focus | High | M | Visible at 20 columns | `❯` plus bold only | `style/sheet.rs`, `components/activity_row.rs`, `components/sidebar.rs`, `components/palette_panel.rs`; first check: each row test asserts the selection background at Rgb and Reset in mono |
| 7 | DG-23 | Wrap each draw in synchronized output | protocols | High | S | xterm.js supports 2026 | No effect | `app.rs`, `terminal.rs`; first check: a fake backend records begin and end around each frame, and the guard no-ops off a TTY |

### Wave 2 — the wide-screen row work

| Rank | DG | Change | Area | Value | Cost | Phone | Mono | Plan seed |
|---|---|---|---|---|---|---|---|---|
| 8 | DG-03 | Inset the body with a hairline gutter at both edges from 100 columns | chrome | Medium | S | Dropped below 80 | Rule glyph | `layout/frame.rs`, `components/rule.rs`; first check: the body starts at column 2 and loses 4 columns at 100+, unchanged at 80 |
| 9 | DG-05 | Fill the marked bot row in the sidebar | chrome | Medium | S | Absent below 132 | Mark plus bold | `components/sidebar.rs`; first check: the marked row is filled at 140 columns |
| 10 | DG-06 | Put a state chip behind the row's marker cell | blocks | Medium | S | One cell of 42 | Marker glyph | `components/activity_row.rs`, `components/inbox_row.rs`, `style/sheet.rs`; first check: one gutter cell carries the state background at Rgb and the mark in mono |
| 11 | DG-08 | Replace the blank line between detail blocks with a hairline at 100+ | blocks | Medium | S | Dock only | Rule glyph | `components/detail_block.rs`; first check: `page` emits a rule at 100+ and a blank below |
| 12 | DG-02 | Fill the active tab's label run | chrome | High | M | Compact-bare digits only; fill dropped | Bold label plus heavy rule | `components/tab_bar.rs`, `components/header.rs`; first check: the active run is filled at 80 columns and the mono frame is byte-identical |
| 13 | DG-09 | Add a named spacing constant and use it in `rhythm` | rhythm | Low | S | No visual change | No change | `style/metrics.rs`, `layout/pane.rs`; first check: the constants are pinned and a 140x40 golden is unchanged |

### Wave 3 — optional polish

| Rank | DG | Change | Area | Value | Cost | Phone | Mono | Plan seed |
|---|---|---|---|---|---|---|---|---|
| 14 | DG-11 | One blank row above the composer rule at 20+ body rows | rhythm | Low | S | Dropped | No change | `components/pane_frame.rs`; first check: present at 20+ body rows, absent below |
| 15 | DG-18 | A focus edge for the palette or overlay holding the keys | focus | Low | S | Overlay only | Bold edge | `components/palette_panel.rs`, `components/overlay_panel.rs`; first check: the edge draws while the panel holds the keys |
| 16 | DG-20 | Scoped palette prefixes and a fixed last action row | palette | Medium | M | Optional; typing costs taps | No change | `components/palette_panel.rs`, `state.rs`; first check: a prefix filters and the fixed row always draws |
| 17 | DG-21 | A palette preview column at 120+ | palette | Medium | M | Hidden | Text only | `layout/palette.rs`, `components/palette_panel.rs`; first check: the column draws at 140 and not at 80 |
| 18 | DG-13 | A light/dark surface pair behind an opt-in theme option | surfaces | High | L | System uses Reset; dark pair on request | No effect | `lib.rs`, `style/sheet.rs`, `style/mod.rs`; first check: the option selects a pair and mono still resets |

### What each first-wave item would need to be wrong

- **DG-12** fails if the sheet sweep misses a tier or a mono frame changes.
- **DG-01** fails if the chrome fill reads as a second body on a light terminal, or if muted text drops under 3:1 on the fill.
- **DG-04** fails if the rule takes the only separating row at eight body rows.
- **DG-14** and **DG-15** fail if the raised fill pushes muted or secondary text under 3:1 on a light background.
- **DG-17** fails if a filled row hides the state chip or the focus mark, or if the mono frame changes.
- **DG-23** fails if any supported terminal shows a stale or torn frame, or if a non-TTY path emits the sequence.

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|---|---|---|---|
| DG-10 pane inset | Every non-sidebar split already insets its list by one column; the sidebar split is deliberately flush because the divider is the margin | .skilled/crates/bots-tui/src/layout/pane.rs:96 | 8 |
| DG-16 emphasis roles | Every weight already lives in the sheet; components name roles, not weights | .skilled/crates/bots-tui/src/style/sheet.rs:35 | 9 |
| DG-22 app-drawn caret | The terminal cursor is already positioned at the composer caret, and the phone draws it as a bar | .skilled/crates/bots-tui/src/components/pane_frame.rs:202 | 10 |
| A Nerd Font icon set | Risky on desktops, and the 009 design deliberately avoided private-use glyphs | specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:84 | 5, 7 |
| Half-block meters | The app has no meter to draw | .skilled/crates/bots-tui/src/components/status_line.rs:216 | 7 |
| A list group-separator rule | Costs a row on the phone for little gain | .skilled/crates/bots-tui/src/style/metrics.rs:19 | 7 |
| Copying Warp's font, ligature and blur settings | Terminal-owned or GPU-composited; not drawable in cells | https://docs.warp.dev/terminal/appearance/text-fonts-cursor.md | 2 |
| Hover states as pure styling | Every hover pattern needs a pointer path the crate does not have | .skilled/crates/bots-tui/src/terminal.rs:36 | 1, 2 |
| An eight-step surface ladder | Three surfaces and two rules are the most a cell grid and a phone can carry | openhuman-main/app/src/styles/tokens.css:22 | 3 |
| A 16-colour surface fill | A named ANSI colour would override the operator's palette | .skilled/crates/bots-tui/src/style/look.rs:645 | 9 |
| A custom theme creator from an image | A TUI cannot render an image behind glyphs without kitty or sixel | https://www.arewesixelyet.com/ | 2, 5 |
| Relying on sixel or kitty graphics | Warp does not support sixel, kitty refuses it, and the phone has neither | https://sw.kovidgoyal.net/kitty/graphics-protocol/ | 6 |

## Divergence Map

- **Frontier.** Six depth-1 nodes seeded, six answered, none pruned, no depth-2 growth (the run-wide node cap of six was already filled by the seed, so the block reported no child slots).
- **Pivots.** None. No divergent pivot was taken and no pivot was failed.
- **Saturation.** None declared; the run reached its 12-iteration cap with the last three iterations used for ranking and falsification rather than evidence.
- **Remaining frontier.** None inside this topic. Four operator decisions remain outside it (see Section 13).

## 12. Open Questions

1. Does the operator want a boxed `Ask` card (DG-07) against the approved "no box anywhere" decision?
2. Is a light terminal a real target now, or does the light/dark pair (DG-13) wait for the theme work the 009 design named?
3. Is an opt-in `--mouse` (DG-19) worth the phone keyboard and text-selection cost the 009 design already weighed?
4. Is an OSC 8 link (DG-24) worth a custom backend so that item ids and paths become tappable on the phone?
5. Which first-wave item lands first is an ordering question for the implementation packet, not a research question; DG-12 blocks the rest.

## 13. Operator Decisions

| DG | Change | The decision | Evidence |
|---|---|---|---|
| DG-07 | Boxed `Ask` card | A border against the approved no-box design | specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:209 |
| DG-13 | Light/dark pair | Whether a light terminal is a real target now | specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:209 |
| DG-19 | `--mouse` | Row click and wheel scroll at the cost of the phone's keyboard tap and text selection | specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:324 |
| DG-24 | OSC 8 links | Tappable links on the phone at the cost of a custom backend | https://github.com/Alhadis/OSC8-Adoption |

## 14. Verification Plan

Every recommendation carries a first acceptance check in its plan seed. Beyond those, the two global checks are:

1. **Tier sweep.** A sheet test walks every ink and role at C16, C256, Rgb and mono, and asserts that a surface role resolves to `Reset` at C16 and mono and to a real value at C256 and Rgb. [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:660]
2. **Mono frame diff.** The mono gallery frames are captured before and after each wave; any pixel change must be explained by a named weight or glyph. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:84]

The research itself ran no build, no test suite and no measurement, as the brief required. The checks above are descriptions for the implementation packet.

## 15. Risks and Limits

- The contrast claims for the new surfaces are derived from the reference values, not measured on the crate's tier values; the implementation must re-check them at C256 and Rgb.
- Cost is a judgement over file and test surface, not a measured effort.
- The phone grids are the crate's thresholds, not a device matrix; a real phone may sit between them.
- The research did not exercise any terminal, so the synchronized-output and OSC 8 behaviour rests on specifications and source, not observation.
- Two reference looks (sixel and kitty graphics) were deliberately not adopted, which caps how rich the screen can become without leaving the cell model.

## 16. References

- .skilled/crates/bots-tui/src — frame, style, components, layout, screens, text, terminal, app, lib
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md
- .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md
- https://docs.warp.dev/terminal/blocks/block-basics.md and the Warp pages cited per iteration
- https://docs.warp.dev/terminal/appearance/blocks-behavior.md
- https://docs.warp.dev/terminal/appearance/themes.md
- https://textual.textualize.io/guide/design/ and /guide/CSS/
- https://github.com/charmbracelet/lipgloss
- https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md
- https://zellij.dev/documentation/options.html and /themes.html
- https://opencode.ai/docs/themes.md
- https://github.com/aristocratos/btop#readme
- https://github.com/sxyazi/yazi#readme
- https://github.com/Alhadis/OSC8-Adoption
- https://github.com/contour-terminal/vt-extensions/blob/master/synchronized-output.md
- https://sw.kovidgoyal.net/kitty/underlines/ and /graphics-protocol/
- https://www.arewesixelyet.com/
- https://no-color.org/
- https://github.com/ryanoasis/nerd-fonts
- Context repos: orca-main, OpenBot-main, OpenGhost-main, openhuman-main, buzz-main, hermes-muse-main, OpenMausBot-main, rakazo-main, tinychannels-main, turnstone-main (read-only, under the context folder)

## 17. Appendix: Iteration Log and Evidence Index

| Iteration | Focus | Findings | newInfoRatio | Status |
|---|---|---|---|---|
| 1 | F-1-001 built state audit | 11 | 0.90 | complete |
| 2 | F-1-002 Warp public grammar | 11 | 0.95 | complete |
| 3 | F-1-003 context group A | 10 | 0.92 | complete |
| 4 | F-1-004 context group B | 11 | 0.88 | partial-success |
| 5 | F-1-005 TUI references and licences | 11 | 0.93 | complete |
| 6 | F-1-006 protocols, phone, mono | 12 | 0.90 | complete |
| 7 | Opportunity set DG-01 to DG-24 | 6 + 24 observations | 0.45 | insight |
| 8 | Chrome and block verification | 10 | 0.55 | insight |
| 9 | Rhythm, surface and type verification | 9 | 0.50 | insight |
| 10 | Focus, palette and protocol verification | 9 | 0.45 | insight |
| 11 | Phone and mono matrix | 9 | 0.40 | insight |
| 12 | Final ranking and falsifiers | 8 | 0.30 | insight |

**Evidence index.** Each iteration's narrative is `iterations/iteration-NNN.md`, its structured delta `deltas/iter-NNN.jsonl`, and the canonical record is the append-gateway ledger and its `deep-research-state.jsonl` projection. The reducer registry is authoritative for question state and key findings; the dashboard and strategy are reducer-owned.

**Convergence.** The run ended on the iteration cap, not on convergence. The last three iterations produced synthesis rather than new external evidence, which is why the final ratios fall to 0.40 and 0.30; the topic's six questions are answered and the remaining items are decisions, not unknowns.
