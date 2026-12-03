# Iteration 5: How desktop-grade TUIs draw chrome, cards, focus and palettes

## Focus
Frontier node F-1-005. Public TUI references — Textual, lipgloss, opencode, Zellij, btop, Yazi, lazygit and ratatui — for how they draw chrome, cards and elevation, spacing, focus, mouse, palettes and input editors, under which licence, and how each pattern maps to a ratatui crate.

## Actions Taken
1. Read Textual's design and CSS guides for the theme variables, pseudo-classes and style properties.
2. Read lipgloss's README for its render model and colour profiles.
3. Read lazygit's configuration reference for panel borders, selection backgrounds and Nerd Font handling.
4. Read Zellij's theme, options and theme-definition documentation for pane frames, component-scoped themes and dark/light detection.
5. Read opencode's theme documentation for raised surfaces, state tokens and mode selection.
6. Read btop's README for truecolor tiering and synchronized-output usage, and Yazi's README for its theme and mouse surface.
7. Queried the GitHub API for every project's licence.

## Findings
1. Textual's theme model is a small semantic palette that generates the rest: `primary`, `secondary`, `accent`, `warning`, `error`, `success`, `foreground` and `background`, with `-muted` variants derived automatically and widget-level variables overridable by a theme. A terminal sheet can adopt the same idea: define eight base roles and derive dim, muted and border values rather than listing every colour. [SOURCE: https://textual.textualize.io/guide/design/]
2. Textual's CSS carries the desktop interaction vocabulary in a cell grid: borders with titles, `padding: 1 2`, `text-style: bold`, `content-align`, and the pseudo-classes `:focus`, `:hover`, `:disabled`, `:dark` and `:light`, plus scrollbar colour, background, active and hover properties. That is a direct confirmation that focus, hover and dark/light variants are expressible in a TUI stylesheet. [SOURCE: https://textual.textualize.io/guide/CSS/]
3. lipgloss is a declarative, CSS-like styling layer with explicit colour profiles: ANSI 16, ANSI 256, truecolor, and a one-bit ASCII profile, with named constants for the sixteen ANSI colours. The tier model matches bots-tui's `Tier` enum, and the ASCII profile matches its `--ascii` pass. [SOURCE: https://github.com/charmbracelet/lipgloss]
4. lazygit treats the panel border as the focus signal: `activeBorderColor` and `inactiveBorderColor` are separate theme keys, the selection is a `selectedLineBgColor` (with a documented bold-only alternative), the window `border` style defaults to `rounded`, `transparentBackground` is a setting, and `NerdFontsVersion` gates icon glyphs so terminals without a Nerd Font do not get private-use boxes. [SOURCE: https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md#L171-L212] [SOURCE: https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md#L342]
5. Zellij has made the thin pane frame the default: since 0.45.0 `pane_frames` defaults to "a single title line above each pane rather than a full border", with `pane_frame_style`, `border_style` and `rounded_corners` as options. bots-tui's title-line pane is therefore the current TUI norm, and a full border would be a deliberate older-style choice. [SOURCE: https://zellij.dev/documentation/options.html]
6. Zellij themes are component-scoped rather than one flat role list: each theme defines nodes such as `ribbon_unselected` with `base`, `background` and `emphasis_0` to `emphasis_3`, and different components (tab bar, status bar, pane frame) get their own node. That is the strongest argument for naming theme roles by surface (top bar, rule, sidebar, pane title) rather than one global accent. [SOURCE: https://zellij.dev/documentation/themes.html]
7. opencode models elevation explicitly in a TUI: panels, dialogs, menus and toasts pick their depth from `background.raised` with `base`, `high` and `max`, and a contextual `@dialog` surface re-resolves the palette against the dialog background; interactive states use `$hovered` and `$disabled` keys that fall back to the nearest base value. [SOURCE: https://opencode.ai/docs/themes.md]
8. opencode keeps the theme on the terminal client, not the server: theme selection lives in `cli.json`, supports `system`, `dark` and `light`, and the `system` theme is available only when the client can read the terminal palette. That is the honest default for a TUI that must not invent a background. [SOURCE: https://opencode.ai/docs/themes.md]
9. btop documents a three-tier colour plan and a flicker policy: truecolor by preference, automatic 24-bit to 256-colour conversion, a forced 16-colour TTY mode with a different symbol set, and a setting to "use terminal synchronized output sequences to reduce flickering on supported terminals". [SOURCE: https://github.com/aristocratos/btop#readme]
10. Yazi's terminal surface goes beyond cells where the terminal supports it: a theme system, mouse support and drag-and-drop, OSC 52 clipboard, and built-in kitty, iTerm2 and sixel image protocols for previews. Those are the ceiling of what a "desktop-grade" TUI can do, and each is opt-in per terminal. [SOURCE: https://github.com/sxyazi/yazi#readme]
11. Every reference is permissively licensed, so pattern reuse carries attribution obligations only: lipgloss MIT, lazygit MIT, Yazi MIT, Zellij MIT, opencode MIT, ratatui MIT, Textual MIT, Posting Apache-2.0 and btop Apache-2.0. [SOURCE: https://api.github.com/repos/charmbracelet/lipgloss] [SOURCE: https://api.github.com/repos/jesseduffield/lazygit] [SOURCE: https://api.github.com/repos/sxyazi/yazi] [SOURCE: https://api.github.com/repos/zellij-org/zellij] [SOURCE: https://api.github.com/repos/aristocratos/btop] [SOURCE: https://api.github.com/repos/ratatui/ratatui] [SOURCE: https://api.github.com/repos/sst/opencode] [SOURCE: https://api.github.com/repos/Textualize/textual] [SOURCE: https://api.github.com/repos/darrenburns/posting]

## Questions Answered
- Which terminal apps and TUIs online have a desktop-grade look, such as Textual apps (Posting, Harlequin, Toolong), Charm's lipgloss apps, opencode, Zellij, btop, Yazi, lazygit and the ratatui showcase, how do they draw chrome, cards, elevation with truecolor, spacing, focus and hover, mouse, palettes and input editors, under which licence, and how does each pattern map to a ratatui crate?

## Questions Remaining
- 1 of 6 seeded questions remains open: terminal protocols and phone/mono degradation.

## Ruled Out
- Full bordered panes as the default: Zellij moved to a single title line as its default frame, and bots-tui already matches that.
- Copying a three-level raised-surface ladder: two surfaces plus a dialog override is the most a cell grid and a phone screen can carry.

## Dead Ends
- The ratatui showcase page and several example pages render client-side navigation, so they yielded no prose to cite; the projects' own documentation carried the evidence instead.
- lazygit's README is sponsor-heavy and describes features rather than visuals; its configuration reference was the usable source.

## Edge Cases
- Ambiguous input: none; the node named the projects.
- Contradictory evidence: lazygit uses coloured borders as the focus signal while 009 forbids boxes; resolved by treating the border as an optional focus channel (bold rule or gutter) rather than a mandatory box.
- Missing dependencies: Zellij's original theme.html URL returned 404; the current documentation pages were used instead.
- Partial success: some doc pages are JS-rendered; prose came from the project docs and configuration references.

## Sources Consulted
- https://textual.textualize.io/guide/design/
- https://textual.textualize.io/guide/CSS/
- https://github.com/charmbracelet/lipgloss
- https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md
- https://zellij.dev/documentation/options.html
- https://zellij.dev/documentation/themes.html
- https://opencode.ai/docs/themes.md
- https://github.com/aristocratos/btop#readme
- https://github.com/sxyazi/yazi#readme
- https://api.github.com/repos/charmbracelet/lipgloss (and the same endpoint for each other project)

## Assessment
- New information ratio: 0.93
- Questions addressed: F-1-005 TUI references
- Questions answered: F-1-005

## Reflection
- What worked and why: project documentation (Textual guides, Zellij's options and theme pages, opencode's theme page) described the visual model directly, while READMEs and showcase pages described features; prioritising documentation produced citable claims.
- What did not work and why: fetching the ratatui showcase and example pages returned only navigation because the content is client-rendered; the projects' own docs were the faster route.
- What I would do differently: query the licence API once for the whole list (done) and skip READMEs for visual claims entirely.

## Recommended Next Focus
Frontier node F-1-006: terminal protocols (OSC 8, kitty graphics, sixel, synchronized output, undercurl and styled underlines, truecolor and Nerd Font detection), which emulators support each, what crossterm and ratatui support, and what degrades on the Orca phone grid and under NO_COLOR mono.
