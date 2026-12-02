# Iteration 3: Navigation, help, theming and layout patterns of the best non-agent TUIs

## Focus

Frontier node F-1-006. What lazygit, gitui, k9s, btop, yazi, helix, zellij and the ratatui and Textual showcases do better than bots-tui for navigation, discoverability, help, theming, layout, scrollback and resize, under which licence, and which ratatui crate carries each pattern.

## Actions Taken

1. Read the licence and language of each repository from the public GitHub API.
2. Read lazygit's keybinding and config docs, the gitui, k9s, btop, zellij and yazi READMEs, helix's keymap and editor docs, Textual's command palette, toast and themes docs and the awesome-ratatui list.
3. Read the crates.io licence of each widget crate a pattern would need.
4. Re-read our help panel, command menu matching, command list and resize path to compare.

## Findings

1. lazygit (MIT, Go) opens a keybindings menu on `?` that lists each key with its description for the focused view, and its `/` searches or filters the current view by text in every panel. Our help panel is a read-only grid of key labels, and our list filter is the menu command `filter <text>`, which keeps rows whose bot id contains the text. [SOURCE: https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/keybindings/Keybindings_en.md] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1543] [SOURCE: .skilled/crates/bots-tui/src/state.rs:682]
2. lazygit cycles the focused view through normal, half and fullscreen with `+` and `_`. Our detail band appears only from 120 columns, so on an 80-column terminal the Activity and Inbox detail is never shown beside the list and cannot be enlarged. [SOURCE: https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/keybindings/Keybindings_en.md] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36]
3. lazygit applies `darkTheme` or `lightTheme` overrides by the terminal's background, and gitui (MIT, Rust ratatui) states it works on light and dark terminals out of the box. Ours draws one System palette whose dim colour is ANSI DarkGray on any background. [SOURCE: https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/Config.md] [SOURCE: https://raw.githubusercontent.com/gitui-org/gitui/master/README.md] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:23]
4. k9s (Apache-2.0, Go) navigates by a `:` command line with aliases, filters with `/` including inverse `!` and fuzzy `-f`, keeps breadcrumbs at the bottom, goes back with Esc and to the last command with `-`. Ours drills from an Activity row to the inbox or a routine's last run with no breadcrumb and no back key, and our filter matches bot ids only. [SOURCE: https://raw.githubusercontent.com/derailed/k9s/master/README.md] [SOURCE: .skilled/crates/bots-tui/README.md:153] [SOURCE: .skilled/crates/bots-tui/src/state.rs:682]
5. helix (MPL-2.0, so no code may be lifted) shows an info box with the next keys after a prefix key such as Space, on by default through `auto-info`; yazi (MIT, Rust ratatui) ships the same which-key component. bots-tui binds no chord, so a which-key box only earns its place if a leader key is added for new features. [SOURCE: https://raw.githubusercontent.com/helix-editor/helix/master/book/src/keymap.md] [SOURCE: https://raw.githubusercontent.com/helix-editor/helix/master/book/src/editor.md] [SOURCE: https://raw.githubusercontent.com/sxyazi/yazi/main/README.md] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:911]
6. btop (Apache-2.0, C++) makes every button with a highlighted key clickable and scrolls lists and menus with the mouse wheel. bots-tui reads no mouse event at all. [SOURCE: https://raw.githubusercontent.com/aristocratos/btop/main/README.md] [SOURCE: .skilled/crates/bots-tui/src/event.rs:190]
7. yazi runs async tasks with real-time progress and cancellation and has a notify component. Ours shows a working row per run on Activity and nothing transient when a run finishes. [SOURCE: https://raw.githubusercontent.com/sxyazi/yazi/main/README.md] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:99]
8. Textual (MIT, Python) matches palette commands fuzzily, letters in order anywhere in the name, and highlights the matched letters; its `notify` shows toasts with a severity and a timeout. Our menu matches word starts first and substrings after and highlights nothing, and our only transient notice is the status row line. [SOURCE: https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/command_palette.md] [SOURCE: https://raw.githubusercontent.com/Textualize/textual/main/docs/widgets/toast.md] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1427]
9. The 004 design chose word-start ranking over fuzzy matching so a typo never arms a close match (UI-17); fuzzy subsequence matching would reopen that rule, so only the match highlight is worth taking from Textual. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md:152] [INFERENCE: based on Textual fuzzy palette docs and UI-17]
10. zellij (MIT, Rust) shows mode-dependent key hints in a status bar with a compact variant, which our two footer lines with label priority already match after UI-24; this is parity, not a gap. [SOURCE: https://zellij.dev/documentation/plugins.html] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:1238]
11. Resize is at parity: our screen redraws on each resize message and drops to a one-line too-small screen below 24 by 8, the same floor-and-reflow shape the showcase apps use; nothing to take. [SOURCE: .skilled/crates/bots-tui/src/state.rs:872] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:34]
12. Ratatui crates and licences for these patterns: `tui-markdown` (MIT OR Apache-2.0) renders markdown to ratatui text, `ratatui-textarea` (MIT) is an editor widget with emacs keys, undo and search, `tui-scrollview` (MIT OR Apache-2.0) scrolls a larger area, `pulldown-cmark` and `syntect` are MIT, `two-face` and `diffy` are MIT OR Apache-2.0, `textwrap` is MIT, and `throbber-widgets-tui` is Zlib, so a spinner should be written in-crate rather than lifted from it. [SOURCE: https://crates.io/api/v1/crates/tui-markdown] [SOURCE: https://crates.io/api/v1/crates/ratatui-textarea] [SOURCE: https://crates.io/api/v1/crates/throbber-widgets-tui] [SOURCE: https://raw.githubusercontent.com/ratatui/awesome-ratatui/main/README.md]
13. Theme presets need no file: lazygit, k9s, btop and Textual let a person pick among built-in themes. bots-tui could add built-in presets chosen on argv, which keeps the crate's rule of reading no state file of its own. [SOURCE: https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/design.md] [SOURCE: https://raw.githubusercontent.com/aristocratos/btop/main/README.md] [SOURCE: .skilled/crates/bots-tui/README.md:21]

## Questions Answered

- F-1-006: the takeable patterns are an actionable or filterable help list, a zoom key for the detail, background-aware palettes, a back key with breadcrumbs, mouse wheel and click, transient toasts, match highlighting in the menu and built-in theme presets; resize and footer hints are already at parity.

## Questions Remaining

- What the nine context repos ship as terminal or text UIs, and what each does better than ours.

## Ruled Out

- Fuzzy subsequence matching in the command menu: reopens the UI-17 typo rule.
- Lifting code from helix (MPL-2.0) or throbber-widgets-tui (Zlib).
- Skin or theme files read from a config directory, as k9s and btop do: the crate reads no state file of its own.

## Dead Ends

- Textual's `guide/themes.md` path does not exist; the themes page is `guide/design.md`.

## Edge Cases

- Ambiguous input: "ratatui showcase apps" read as the awesome-ratatui list plus the widget crates a pattern needs.
- Contradictory evidence: none.
- Missing dependencies: no WebFetch; curl against public hosts and the crates.io API.
- Partial success: none.

## Sources Consulted

- https://github.com/jesseduffield/lazygit docs/keybindings/Keybindings_en.md, docs/Config.md
- https://github.com/gitui-org/gitui README.md
- https://github.com/derailed/k9s README.md
- https://github.com/aristocratos/btop README.md
- https://github.com/sxyazi/yazi README.md
- https://github.com/helix-editor/helix book/src/keymap.md, book/src/editor.md
- https://zellij.dev/documentation/plugins.html
- https://github.com/ratatui/awesome-ratatui README.md and crates.io API for nine crates
- https://github.com/Textualize/textual docs/guide/command_palette.md, docs/widgets/toast.md, docs/guide/design.md
- .skilled/crates/bots-tui/src/state.rs, src/keys.rs, src/theme.rs, src/view/panes.rs, src/view/footer.rs, src/view/mod.rs, src/event.rs, README.md

## Assessment

- New information ratio: 0.73
- Questions addressed: F-1-006
- Questions answered: F-1-006

## Reflection

- What worked and why: checking each pattern against an approved 004 rule (UI-17, UI-24) stopped two patterns from reopening settled design.
- What did not work and why: several patterns (themes, mouse) repeat what iteration 1 already found from Claude Code, so they add sources, not new gaps.
- What I would do differently: start from our weakest surfaces (detail at 80 columns, help) and look for each in the showcases.

## Recommended Next Focus

The nine context repos under specs/system-skilled-bots/context: every terminal or text UI each ships and what it does better than bots-tui, with a path and line for each claim, and the evidence for each repo that ships none.
