# Iteration 7: The non-agent terminal applications and ratatui

## Focus

The terminal applications the dispatch names beyond the agent CLIs, lazygit, gitui, k9s, btop, yazi, helix and zellij, plus ratatui itself, read for the layout, search, help and configuration patterns each is known for.

## Actions Taken

1. Opened the ratatui site and the lazygit, gitui, k9s, btop, yazi, helix and zellij repository pages, saving each under `sources/online-<name>.txt`.
2. Grepped every saved page for its licence line.
3. Grepped lazygit and gitui for filter, search, undo, keybinding, help and theme terms.
4. Grepped k9s for its skins and aliases paths, btop for mouse and menu terms, yazi for its which component and plugin system.
5. Grepped helix for its modal and selection features and zellij for its plugin system.
6. Grepped the ratatui page for its widget and layout vocabulary.

## Findings

1. lazygit is MIT-licensed and filters a view with `/`, then opens the filtered row with `Enter`, which is the same two-step the crate's command menu uses for its own filter. [SOURCE: https://github.com/jesseduffield/lazygit]
2. lazygit undoes the last action with `z` and redoes with `Shift+Z`, and its undo is built on the git reflog for commits and branches, where bots-tui has no undo of any operator action. [SOURCE: https://github.com/jesseduffield/lazygit]
3. lazygit exposes its keybindings as a user-editable file, where bots-tui's key table is compiled in. [SOURCE: https://github.com/jesseduffield/lazygit]
4. gitui is MIT-licensed and states its help is designed so the operator need not memorise a large hot-key set. [SOURCE: https://github.com/extrawurst/gitui]
5. gitui searches the commit log and diffs committed changes, where bots-tui has no search over any pane. [SOURCE: https://github.com/extrawurst/gitui]
6. gitui ships a themes document and a theme change path, so its palette is a documented surface rather than a constant. [SOURCE: https://github.com/extrawurst/gitui]
7. k9s is MIT-licensed and keeps a skins directory and an aliases file, so both the look and the navigation vocabulary are user data. [SOURCE: https://github.com/derailed/k9s]
8. btop is MIT-licensed and makes every button with a highlighted key clickable, with mouse scrolling in the process list. [SOURCE: https://github.com/aristocratos/btop]
9. btop has a menu for changing all config file options, so its configuration is editable inside the app. [SOURCE: https://github.com/aristocratos/btop]
10. yazi is MIT-licensed and ships a which/notify component with auto-completion for directory paths. [SOURCE: https://github.com/sxyazi/yazi]
11. yazi has a plugin system that can rewrite most of its UI, where bots-tui has no extension point. [SOURCE: https://github.com/sxyazi/yazi]
12. helix is MIT-licensed and is a modal editor with multiple selections and tree-sitter parsing. [SOURCE: https://github.com/helix-editor/helix]
13. zellij is MIT-licensed and is a terminal workspace with a WebAssembly plugin system. [SOURCE: https://github.com/zellij-org/zellij]
14. ratatui, the crate bots-tui already draws with, documents widgets and layouts as its two composition primitives, so a new surface is a widget inside a layout rather than a new renderer. [SOURCE: https://ratatui.rs/]

## Ruled Out

- Taking helix's modal editing as a target. bots-tui's composer is a chat draft, and a modal layer would change every existing key's meaning, which the 004 key map forbids.
- Taking zellij's WebAssembly plugin system as a target. It is a workspace host, not a single-screen app, and a plugin ABI is far outside a UI parity change.
- Taking btop's mouse support as a target. bots-tui's key map is keyboard-only by design and the 004 spec adds no pointer binding.

## Dead Ends

- The zellij and btop repository pages spend most of their bytes on GitHub navigation chrome, so only their licence and their headline feature are citable from them. No per-key detail can be taken from those two pages.
- The ratatui site documents its own API rather than a UI pattern, so it yields one composition fact and nothing about interaction.

## Edge Cases

- Ambiguous input: "best-regarded" again has no ranking source. The eight named in the dispatch topic were taken as the set.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: two of the eight pages yielded only a licence and a headline, which is recorded as a dead end rather than padded into findings.

## Sources Consulted

- https://ratatui.rs/
- https://github.com/jesseduffield/lazygit
- https://github.com/extrawurst/gitui
- https://github.com/derailed/k9s
- https://github.com/aristocratos/btop
- https://github.com/sxyazi/yazi
- https://github.com/helix-editor/helix
- https://github.com/zellij-org/zellij
- sources/online-ratatui.txt
- sources/online-lazygit.txt
- sources/online-gitui.txt
- sources/online-k9s.txt
- sources/online-btop.txt
- sources/online-yazi.txt
- sources/online-helix.txt
- sources/online-zellij.txt

## Assessment

- New information ratio: 1.0
- Questions addressed: which patterns the eight named non-agent terminal applications ship, and the licence each carries.
- Questions answered: none of the strategy's key questions, because the strategy carries no question lines under expansive depth.

## Reflection

- What worked and why: grepping each page for its licence first fixed the Plan seed column for every row in one pass, and the filter, undo and search terms then found the three patterns that map onto surfaces bots-tui already has.
- What did not work and why: the GitHub HTML pages for zellij and btop are mostly navigation chrome, so a term grep returns chrome rather than content. A raw README would have been the better fetch.
- What I would do differently: fetch `raw.githubusercontent.com` READMEs for repository sources next time, because the HTML page's signal-to-noise ratio is poor for a term grep.

## Recommended Next Focus

Read the crate's own accessibility and terminal-behaviour surfaces, no-colour, narrow terminals, resize and startup, against what the surveyed UIs do, so the low-cost rows are grounded in our code rather than in a general claim.
