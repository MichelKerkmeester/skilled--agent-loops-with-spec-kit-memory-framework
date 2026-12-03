# Iteration 6: Terminal protocols, phone grids and mono degradation

## Focus
Frontier node F-1-006. Which terminal protocols can make a TUI look richer — OSC 8 links, kitty graphics, sixel, synchronized output, undercurl and styled underlines, truecolor and Nerd Font detection and fallback, box drawing — which emulators support each, what crossterm and ratatui expose, and what degrades on the Orca phone grid and under `NO_COLOR` mono.

## Actions Taken
1. Read the OSC 8 specification gist and the community adoption list.
2. Read the synchronized-output specification, the kitty styled-underlines and graphics-protocol documentation, and the sixel support table.
3. Read `NO_COLOR`, the truecolor-detection convention and the Nerd Fonts project's glyph description.
4. Read the crate's pinned `crossterm` 0.29 and `ratatui` 0.30 sources from the local cargo registry for what they actually expose.
5. Read the Orca phone terminal's spawn environment, viewport bounds, bundled fonts, OSC handlers and the xterm.js input handler for protocol support.

## Findings
1. OSC 8 hyperlinks are a small escape pair (`ESC ] 8 ; ; URL ESC \` around the label), and adoption is now broad: Alacritty, foot, Ghostty, hterm, iTerm2, kitty, Konsole, mintty, WezTerm, Windows Terminal, xterm.js since 5.0 and VS Code since 1.72, plus tmux 3.4 and Zellij 0.21. bots-tui has no hyperlink path, and ratatui exposes no hyperlink API at all, so a link would have to be written as a raw escape around a cell run. [SOURCE: https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda] [SOURCE: https://github.com/Alhadis/OSC8-Adoption] [SOURCE: ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:246]
2. Synchronized output (DEC private mode 2026) holds the last rendered frame while an app writes a batch, and support can be probed with `CSI ? 2026 $ p`: a reply of `0` means unsupported, `1`/`2` supported. crossterm 0.29 ships `BeginSynchronizedUpdate` and `EndSynchronizedUpdate`, and xterm.js handles 2026 in its input handler, so the phone supports it; bots-tui never uses it. [SOURCE: https://github.com/contour-terminal/vt-extensions/blob/master/synchronized-output.md] [SOURCE: ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/crossterm-0.29.0/src/command.rs:186] [SOURCE: https://github.com/xtermjs/xterm.js/blob/master/src/common/InputHandler.ts#L2036]
3. Styled underlines are SGR `4:0` to `4:5` (none, straight, double, curly, dotted, dashed) plus SGR `58`/`59` for the underline colour, detectable through the terminfo `Su` capability. ratatui 0.30 carries `Style::underline_color` only behind an `underline-color` feature flag, and has no curly/dotted/dashed variant, so undercurl would need a raw SGR write. [SOURCE: https://sw.kovidgoyal.net/kitty/underlines/] [SOURCE: ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:246]
4. Image protocols are the least portable richness: sixel is supported by iTerm2, WezTerm, foot and Windows Terminal but explicitly unsupported by Warp (issue closed as not planned) and by kitty (which has its own graphics protocol), and xterm.js supports it only through an add-on. A terminal app cannot assume images on any given desktop, and the phone gets none by default. [SOURCE: https://www.arewesixelyet.com/] [SOURCE: https://sw.kovidgoyal.net/kitty/graphics-protocol/]
5. Truecolor detection is already conventional and correct in the crate: `COLORTERM` of `truecolor` or `24bit` selects RGB, a `TERM` containing `256color` selects the indexed tier, everything else the sixteen words. Orca sets `TERM=xterm-256color` and `COLORTERM=truecolor` for every PTY, so the phone lands on RGB. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:134] [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/src/main/providers/local-pty/local-pty-spawn-environment.ts:64]
6. `NO_COLOR` is defined as "present and not an empty string (regardless of its value)", which is exactly what the crate implements, so a mono screen resets all thirteen colours. Under mono the two background fills (the bot tile and the operator turn band) disappear, and the design already accounts for it: the tile falls back to `[H]` and the turn to the `❯` alone. [SOURCE: https://no-color.org/] [SOURCE: .skilled/crates/bots-tui/src/lib.rs:124] [SOURCE: .skilled/crates/bots-tui/src/components/sidebar.rs:185]
7. Nerd Fonts are patched fonts carrying more than 10,000 extra glyphs, mostly in the private-use ranges, so a terminal without one draws those codepoints as tofu or as a fallback face of the wrong width. The Orca phone terminal bundles its own "Orca Nerd Font Symbols" face covering `U+E000-F8FF`, `U+F0000-FFFFD` and `U+100000-10FFFD`, plus a symbols subset for `U+23F4-23F7`; a desktop terminal cannot be assumed to have either. [SOURCE: https://github.com/ryanoasis/nerd-fonts] [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/fonts/terminal-font-face-css.mjs:24]
8. The phone's grid floor is lower than the app's: Orca clamps a terminal viewport to at least 20 columns and 8 rows, while bots-tui refuses to draw below 24 columns, so a phone at a larger text size shows `Too small · Ctrl+D exit` rather than a degraded screen. The 009 design records this as an accepted outcome. [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/src/shared/terminal/viewport/terminal-viewport.ts:1] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:12] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:286]
9. The phone's client supports more than the app uses: xterm.js 6.1 with the WebGL renderer and the Unicode11 add-on, OSC 8 links since 5.0, an OSC 52 clipboard handler registered by Orca, DEC mode 2026, and SGR underline-style attributes. It has no native sixel or kitty graphics. [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/package.json:32] [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/document/engine/osc52-clipboard-bridge.ts:8]
10. Orca forces hyperlink support for the shell it spawns (`FORCE_HYPERLINK=1`) precisely because support probes reject some terminals by name; the phone also registers an OSC 8 tap handler that maps a cell to a URL or file link. So a bots-tui link would be both visible and tappable on the phone, and only conditionally useful on a desktop terminal. [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/src/main/providers/local-pty/local-pty-spawn-environment.ts:68] [SOURCE: /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/document/surface-input/osc-link-tap.ts:25]
11. The chrome budget dominates the small grids: five chrome rows leave a body of three rows at the 8-row floor and nineteen at 24 rows; the docked detail needs 28 body rows, the framed composer 8, the chat ask fold 28, and the sidebar 132 columns. Every richer element therefore has to be conditional or it eats the list on a phone. [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:19] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:49] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:78]
12. Under mono, hierarchy has only four channels left: glyph, weight, position and box-drawing. The design already leans on all four (state glyphs, bold names, right-aligned ages, rules), which is why the mono screens remain legible; any new surface or elevation idea must name its mono fallback or it will disappear. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:84] [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:79]

## Questions Answered
- Which terminal protocols let a TUI look richer (OSC 8 links, kitty graphics, sixel, synchronized output mode 2026, undercurl and coloured underlines, truecolor and Nerd Font detection and fallback, box drawing), which emulators support each, what do crossterm and ratatui support, and what degrades on the phone grids of the Orca mobile app's terminal and under NO_COLOR mono?

## Questions Remaining
- None of the six seeded questions remains open. Iterations 7-12 switch from breadth to ranking and verification.

## Ruled Out
- Relying on sixel or kitty graphics for any core visual: Warp does not support sixel, kitty refuses it, and the phone has neither.
- Using private-use Nerd Font glyphs as a primary channel: they are safe on the Orca phone but not on arbitrary desktop terminals.
- Dropping to a 20-column layout: the app's floor is 24 and its key hints and lists do not exist below it.

## Dead Ends
- Probing terminal support at startup for every protocol: DECRQM replies arrive among keystrokes and add an input path; the crate's tier detection and safe-default sequences already cover the cases that matter.
- Undercurl as a state channel: ratatui cannot express it, and half the terminals ignore SGR 4:3.

## Edge Cases
- Ambiguous input: none; the node named the protocols.
- Contradictory evidence: sixel is "supported" by xterm.js only through an add-on while the phone ships without it; recorded as not available on the phone.
- Missing dependencies: the kitty graphics page is navigation-heavy; the protocol's kitty-only nature is still citable from its own documentation and the sixel table.
- Partial success: none; all protocol sources were reachable.

## Sources Consulted
- https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda
- https://github.com/Alhadis/OSC8-Adoption
- https://github.com/contour-terminal/vt-extensions/blob/master/synchronized-output.md
- https://sw.kovidgoyal.net/kitty/underlines/
- https://sw.kovidgoyal.net/kitty/graphics-protocol/
- https://www.arewesixelyet.com/
- https://no-color.org/
- https://github.com/ryanoasis/nerd-fonts
- https://github.com/xtermjs/xterm.js/blob/master/src/common/InputHandler.ts
- ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/crossterm-0.29.0/src/command.rs
- ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs
- /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/src/main/providers/local-pty/local-pty-spawn-environment.ts
- /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/fonts/terminal-font-face-css.mjs
- /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/mobile/src/terminal/document/engine/osc52-clipboard-bridge.ts
- /Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration/specs/system-skilled-bots/context/orca-main/src/shared/terminal/viewport/terminal-viewport.ts
- .skilled/crates/bots-tui/src/lib.rs
- .skilled/crates/bots-tui/src/style/metrics.rs
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md

## Assessment
- New information ratio: 0.90
- Questions addressed: F-1-006 protocols and degradation
- Questions answered: F-1-006

## Reflection
- What worked and why: reading the pinned crate sources from the cargo registry gave an exact answer to "what does crossterm/ratatui support" that no public summary could, and reading Orca's spawn environment settled the phone's tier and link support in one file.
- What did not work and why: several documentation sites are client-rendered and returned navigation only; the protocol specs on GitHub and the sixel support table were the reliable sources.
- What I would do differently: check the local dependency sources first for capability questions, then the protocol specifications, and treat emulator support tables as the last mile.

## Recommended Next Focus
With all six seeded questions answered, the next focus is synthesis: consolidate the evidence into ranked opportunities (DG-NN) across chrome, blocks, rhythm, surfaces, type, focus, palette and protocols, with phone and mono behaviour and a plan seed for each.
