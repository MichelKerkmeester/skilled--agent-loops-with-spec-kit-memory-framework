# Iteration 2: Agent terminal UIs worth borrowing from

## Focus

Frontier node F-1-004. Which patterns of Codex CLI, opencode, crush, gemini-cli and aider close the gaps iteration 1 found, under which licence, and how each maps to the bots-tui ratatui crate. The licence decides whether code may be lifted (MIT or Apache-2.0 only) or only the interaction mirrored.

## Actions Taken

1. Read licence, language and default branch of each repository from the public GitHub API.
2. Listed the Codex CLI TUI source tree and read its `Cargo.toml` dependencies and the module doc comments of its markdown, diff, status, pager, editor, palette and notification modules.
3. Fetched the opencode TUI, keybinds and themes docs, the gemini-cli keyboard shortcut and theme docs, the aider commands and notifications docs and the crush README, and listed crush's dialog and animation modules and read its permission dialog keys.

## Findings

1. Codex CLI is the closest structural match and its code may be lifted: its TUI is Rust on ratatui and crossterm, the same stack as bots-tui, under Apache-2.0. [SOURCE: https://github.com/openai/codex] [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/Cargo.toml] [SOURCE: .skilled/crates/bots-tui/Cargo.toml:19]
2. Codex renders the transcript as markdown: `markdown_render.rs` turns `pulldown-cmark` events into styled ratatui lines with tables, task lists and wrapping, and highlights code with `syntect` and `two-face`. Ours draws `ChatLine::Text` as plain clipped text, so this is the direct pattern for markdown and code blocks in the Chat tab. [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/markdown_render.rs] [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/Cargo.toml] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1495]
3. Codex renders unified diffs with a right-aligned line number, a `+`/`-` gutter and optional syntax highlight per file change, using `diffy`. bots-tui draws no diff anywhere; a diff view would apply where a needs-you item or a run carries a file change. [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/diff_render.rs] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:179]
4. Codex keeps the busy state on one live row above the composer, with its own clock, the interrupt hint and short inline context, so the layout does not churn; a shimmer module animates it. Ours puts a static working line at the end of the transcript and redraws once a second. [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/status_indicator_widget.rs] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1496] [SOURCE: .skilled/crates/bots-tui/src/event.rs:27]
5. Codex posts desktop notifications with OSC 9 or OSC 777, picks the protocol and body limit per detected terminal (Ghostty, iTerm2, Kitty, WezTerm), wraps the sequence for tmux and falls back to BEL. Ours writes BEL only. This is a small, liftable module for the `--bell` path. [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/notifications/osc.rs] [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/notifications/mod.rs] [SOURCE: .skilled/crates/bots-tui/src/app.rs:175]
6. Codex opens the draft in `$VISUAL` then `$EDITOR` through a temp file seeded with the draft and reads the result back. bots-tui already leaves and re-enters raw mode for Ctrl+Z, which is the same terminal hand-off an editor needs. [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/external_editor.rs] [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:5]
7. Codex has a transcript pager overlay that shares the conversation viewport, with scrolling, selection and search. It is the ratatui shape of Claude Code's transcript mode. [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/pager_overlay.rs] [SOURCE: .skilled/crates/bots-tui/README.md:132]
8. Codex maps each wanted colour to the closest one the terminal's colour level can show and ships a theme picker. Ours has a fixed ANSI palette and Mono. [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/terminal_palette.rs] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21]
9. opencode (MIT, TypeScript) binds a leader key, Ctrl+X by default, for two-key chords such as Ctrl+X E to edit the prompt in `$EDITOR`, and its theme `system` mode follows the terminal's appearance when it can read the palette. Being TypeScript, it gives patterns, not code, to a Rust crate. [SOURCE: https://opencode.ai/docs/keybinds/] [SOURCE: https://opencode.ai/docs/tui/] [SOURCE: https://opencode.ai/docs/themes/] [SOURCE: https://github.com/anomalyco/opencode]
10. gemini-cli (Apache-2.0, TypeScript) names each action and gives it several default keys, for example newline on Ctrl+Enter, Alt+Enter, Shift+Enter and Ctrl+J, with Ctrl+R reverse search, Ctrl+G external editor, word moves and undo. It toggles markdown rendering with Alt+M, collapses a large paste into a `[Pasted Text: X lines]` placeholder that Ctrl+O expands, and ships ANSI and ANSI Light themes. [SOURCE: https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/reference/keyboard-shortcuts.md] [SOURCE: https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/themes.md] [SOURCE: .skilled/crates/bots-tui/README.md:141]
11. aider (Apache-2.0, Python prompt_toolkit) keeps Up for moving inside a multi-line message and Ctrl-P for history, Ctrl-R reverse search, Ctrl-X Ctrl-E for the editor and Meta-Enter for a newline, and offers a multiline mode that swaps Enter and Meta-Enter. It notifies when it waits on input through the OS notifier or a custom command. [SOURCE: https://aider.chat/docs/usage/commands.html] [SOURCE: https://aider.chat/docs/usage/notifications.html] [SOURCE: .skilled/crates/bots-tui/README.md:140]
12. crush is under FSL-1.1-MIT, so nothing may be lifted from it today. Its permission dialog offers Allow, Allow for session and Deny with letter shortcuts, Tab and Left/Right cycling, and shows a diff split or unified by terminal width with a toggle; its themes preview live while browsing and revert on Esc. [SOURCE: https://raw.githubusercontent.com/charmbracelet/crush/main/LICENSE.md] [SOURCE: https://raw.githubusercontent.com/charmbracelet/crush/main/internal/ui/dialog/permissions.go] [SOURCE: https://raw.githubusercontent.com/charmbracelet/crush/main/README.md] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:283]
13. The session-scope grant in crush's and Claude Code's approval prompts maps onto the unbuilt UI-30 grant row, which 013 owns; it is not a new row here, and any form of it stays the operator's own grant to one bot, never one bot answering for another. [INFERENCE: based on crush permissions.go AllowForSession and 013-grants-and-skills implementation-summary.md:49]
14. Library mapping for a ratatui crate: markdown via `pulldown-cmark` (MIT), highlighting via `syntect` (MIT) with `two-face` (MIT or Apache-2.0) syntaxes, diffs via `diffy` (MIT or Apache-2.0), wrapping via `textwrap` (MIT), all of which Codex already pairs with ratatui. The exact licence of each crate should be read from crates.io before adding it. [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/Cargo.toml] [INFERENCE: crate licences as commonly published; confirm on crates.io]

## Questions Answered

- F-1-004: Codex CLI is the source to lift from (Apache-2.0, ratatui); opencode, gemini-cli and aider give patterns (keys, themes, editor, paste placeholders, notifications); crush gives patterns only under FSL.

## Questions Remaining

- Which navigation, help and theming patterns of the non-agent TUIs (F-1-006) add to this.
- What the nine context repos ship as terminal UIs.

## Ruled Out

- Lifting code from crush: FSL-1.1-MIT is not MIT or Apache-2.0 today.
- Lifting code from opencode, gemini-cli or aider into Rust: licences allow it but the languages differ, so only the patterns carry.

## Dead Ends

- GitHub code search needs authentication; module listings and raw files were read instead.

## Edge Cases

- Ambiguous input: the opencode repository moved; the API resolves `sst/opencode` to `anomalyco/opencode`, MIT.
- Contradictory evidence: none.
- Missing dependencies: no WebFetch tool; curl against public hosts was used.
- Partial success: crate licences in finding 14 are inferred, not fetched.

## Sources Consulted

- https://github.com/openai/codex and codex-rs/tui files named above
- https://github.com/anomalyco/opencode, https://opencode.ai/docs/tui/, /keybinds/, /themes/
- https://github.com/charmbracelet/crush LICENSE.md, README.md, internal/ui/dialog/permissions.go, internal/ui/anim/anim.go
- https://github.com/google-gemini/gemini-cli docs/reference/keyboard-shortcuts.md, docs/cli/themes.md
- https://aider.chat/docs/usage/commands.html, https://aider.chat/docs/usage/notifications.html
- .skilled/crates/bots-tui/Cargo.toml, README.md, src/view/panes.rs, src/view/overlay.rs, src/app.rs, src/theme.rs, src/event.rs, src/terminal.rs

## Assessment

- New information ratio: 0.82
- Questions addressed: F-1-004
- Questions answered: F-1-004

## Reflection

- What worked and why: reading module doc comments from the Codex tree gave a precise, citable map of each pattern in the same stack as ours.
- What did not work and why: HTML docs sites (aider, opencode) needed tag stripping; raw markdown sources were faster.
- What I would do differently: read crate licences from crates.io in the same pass.

## Recommended Next Focus

Frontier node F-1-006: lazygit, gitui, k9s, btop, yazi, helix, zellij and the ratatui and Textual showcases, for navigation, discoverability, help, theming, layout, scrollback and resize.
