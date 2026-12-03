# Iteration 4: Context-repo visual language, group B (hermes-muse, OpenMausBot, rakazo, tinychannels, turnstone)

## Focus
Frontier node F-1-004. The second context group's desktop and web visual language, which of them ship a terminal UI, and what their surface, border, focus, type and scrollbar models offer a cell grid that group A did not.

## Actions Taken
1. Listed each repo and located its theme, token and UI surfaces.
2. Read OpenMausBot's theme role schema and role help, rakazo's token set and its appearance and type-scale tests, and turnstone's terminal colour layer, spinner and form-control CSS.
3. Checked hermes-muse and tinychannels for any theme or TUI layer and recorded the negative result.

## Findings
1. OpenMausBot's theme schema is the most complete role map for a terminal app: `frame` is the top bar and rail around the app, `panel` is the sidebar, `raised` is content surfaces, `raised-hover` a hovered row or button, `card` cards and the bot bubble, `inset` sunken fields, `composer` and `composer-ring` the message box, `menu`, `menu-hover` and `menu-active` the command surfaces, `hairline` borders, `edge` the line where two panes meet, `scrollbar` thumbs, three ink levels, `accent`, and `focus` the keyboard focus ring. A cell app can adopt this vocabulary almost verbatim; only the hover and alpha roles need replacing. [SOURCE: OpenMausBot-main/shared/theme.ts:30] [SOURCE: OpenMausBot-main/shared/theme.ts:42]
2. OpenMausBot derives surfaces, lines and text from a base `canvas` and `accent`, with optional per-scheme variants and per-role overrides, so a theme is a small seed plus derivations rather than 30 hand-picked colours. The terminal analogue is Orca's mix rule: define text and background, then derive dim, hairline and selected fills by mixing. [SOURCE: OpenMausBot-main/shared/theme.ts:59]
3. rakazo shows that elevation polarity flips by scheme: in dark, card `#232323` is lighter than background `#0a0a0a` with dialog `#161616` between them; in light, card `#f2f2f2` is darker than background `#ffffff`. A single "raised means lighter" rule is wrong in one scheme, so a sheet must state elevation direction per scheme. [SOURCE: rakazo-main/packages/ui-tokens/src/tokens.css:6] [SOURCE: rakazo-main/packages/ui-tokens/src/tokens.css:9] [SOURCE: rakazo-main/packages/ui-tokens/src/tokens.css:65]
4. rakazo's accent and ring are separate roles: accent is a translucent fill (`#f5f5f51a` dark, `#1c1c1c0f` light), while ring is a saturated blue (`#1884fc`). A terminal has no alpha, so the accent fill must be pre-blended to a solid per tier, and the ring is a role the bots-tui sheet does not have at all. [SOURCE: rakazo-main/packages/ui-tokens/src/tokens.css:24] [SOURCE: rakazo-main/packages/ui-tokens/src/tokens.css:31] [SOURCE: rakazo-main/packages/ui-tokens/src/tokens.css:80]
5. rakazo treats the scrollbar as a first-class themed part with `scrollbar` and `scrollbar-hover` tokens. bots-tui has no scrollbar, only an `↑`/`↓` count marker, so a scrolled pane gives no continuous position feedback. [SOURCE: rakazo-main/packages/ui-tokens/src/tokens.css:45] [SOURCE: .skilled/crates/bots-tui/src/components/scroll_marker.rs:26]
6. rakazo's readability tests are a useful acceptance model: faint text must reach 3:1 on background, card and muted surfaces, secondary text must sit at least 1.0 above faint, and card/background separation must be at least the iOS grouped palette's. These are checkable over a sheet's tier colours without rendering. [SOURCE: rakazo-main/packages/ui-tokens/src/appearance.test.ts:141]
7. rakazo's type scale is a fixed named set with line heights (caption 11/16, label 12/16, body-sm 13/18, body 14/20, body-lg 15/22, heading3 17/24, heading2 22/28, heading1 26/32, display 32/40) and a test that every line height is at least its font size. A terminal cannot set sizes, but the discipline maps to a small named set of emphasis and row roles instead of ad-hoc bold calls. [SOURCE: rakazo-main/packages/ui-tokens/src/type-scale.test.ts:7]
8. turnstone is the only repo in this group shipping a terminal UI layer: `turnstone/ui/colors.py` resolves 16 ANSI colours plus bold, dim and italic to empty strings when `NO_COLOR` is present or stdout is not a TTY, and `show_controls` renders control characters as Control Pictures so external text cannot rewrite the screen. That is the same mono-first discipline bots-tui uses, with an extra output-sanitisation rule. [SOURCE: turnstone-main/turnstone/ui/colors.py:13] [SOURCE: turnstone-main/turnstone/ui/colors.py:15] [SOURCE: turnstone-main/turnstone/ui/colors.py:66]
9. turnstone's terminal spinner is ten Braille frames at 12.5 fps, written to stderr in DIM and cleared with `\r\033[2K`, which animates a single cell without repainting the screen. bots-tui's working marker is the static `◑`, so movement is currently carried by words rather than by the glyph. [SOURCE: turnstone-main/turnstone/ui/spinner.py:12] [SOURCE: turnstone-main/turnstone/ui/spinner.py:28]
10. turnstone's web form language is flat and monospace with a 1px border, a small radius and an accent `:focus-visible` ring (`border-color: var(--accent)` plus `0 0 0 2px var(--accent-dim)`). In cells the 1px border becomes a box-drawing hairline and the two-pixel glow can only become a second border cell or a bold accent underline. [SOURCE: turnstone-main/turnstone/shared_static/ui-base.css:32] [SOURCE: turnstone-main/turnstone/shared_static/ui-base.css:44]
11. hermes-muse ships a dashboard plugin bundle and a desktop `plugin.js` with no theme or token stylesheet in the repository, and tinychannels is a Rust message bus, client, conformance and runtime with no TUI crate and no ANSI styling. Neither offers a transferable surface model, so no recommendation is drawn from them rather than inventing one. [SOURCE: hermes-muse-main/dashboard/manifest.json:1] [SOURCE: tinychannels-main/Cargo.toml:1]

## Questions Answered
- Which visual language of the desktop and web UIs in hermes-muse-main, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main (window chrome, sidebars, tab strips, cards, spacing scale, surface and elevation colours, borders, type scale, focus and hover states) can a terminal echo in cells, which of them ship a terminal UI, and what would each look like in bots-tui?

## Questions Remaining
- 2 of 6 seeded questions remain open: TUI references, and protocols plus phone/mono degradation.

## Ruled Out
- Drawing conclusions from hermes-muse or tinychannels: neither carries a theme or TUI layer, so their silence is recorded rather than interpreted.
- A single elevation direction: dark raises by lightening and light raises by darkening, so one rule cannot cover both.

## Dead Ends
- Copying rakazo's alpha accent values verbatim: a cell has no alpha, so the value has to be composited against the surface it lands on for each tier.
- Copying the nine-step type scale: a terminal has one cell size, so only emphasis levels survive.

## Edge Cases
- Ambiguous input: none; the node named five repos.
- Contradictory evidence: OpenMausBot derives from a canvas while rakazo ships explicit per-scheme values; both are valid, and the derivation is the more portable model for a sheet.
- Missing dependencies: none.
- Partial success: two of five repos carry no visual system; recorded as no-evidence, not as a failure.

## Sources Consulted
- OpenMausBot-main/shared/theme.ts
- rakazo-main/packages/ui-tokens/src/tokens.css
- rakazo-main/packages/ui-tokens/src/appearance.test.ts
- rakazo-main/packages/ui-tokens/src/type-scale.test.ts
- turnstone-main/turnstone/ui/colors.py
- turnstone-main/turnstone/ui/spinner.py
- turnstone-main/turnstone/shared_static/ui-base.css
- hermes-muse-main/dashboard/manifest.json
- tinychannels-main/Cargo.toml
- .skilled/crates/bots-tui/src/components/scroll_marker.rs

## Assessment
- New information ratio: 0.88
- Questions addressed: F-1-004 context group B
- Questions answered: F-1-004

## Reflection
- What worked and why: searching for terminal UI code inside each repo first found turnstone's ANSI layer quickly and prevented treating five web UIs as equivalent evidence.
- What did not work and why: the initial token search missed OpenMausBot's `shared/theme.ts` because it is named theme, not token; a name-based search had to be widened to `*theme*`.
- What I would do differently: check for a TUI layer and a token file per repo in one pass, then read only the repos that have one.

## Recommended Next Focus
Frontier node F-1-005: the public TUI references (Textual apps, Charm lipgloss apps, opencode, Zellij, btop, Yazi, lazygit, ratatui showcase) for how they draw chrome, cards, elevation, spacing, focus, mouse, palettes and input editors.
