# Iteration 6: The online agent CLIs

## Focus

The best-regarded open-source agent terminal UIs online, read for patterns worth taking and for the licence each pattern carries. The reducer's next-focus still named a visited frontier node, so the dispatch topic's online-survey angle takes precedence and that choice is recorded here.

## Actions Taken

1. Searched for the terminal UI documentation and repositories of opencode, crush, Codex CLI, gemini-cli and aider.
2. Opened `https://opencode.ai/docs/cli/tui/` and saved it under `sources/online-opencode-tui.txt`.
3. Opened the crush, Codex CLI and gemini-cli repository pages and saved them under `sources/online-crush.txt`, `sources/online-codex.txt` and `sources/online-gemini-cli.txt`.
4. Opened `https://aider.chat/docs/` and `https://github.com/Aider-AI/aider` and saved them under `sources/online-aider.txt` and `sources/online-aider-gh.txt`.
5. Grepped each saved page for its licence line and for the interaction terms the dispatch names: multiline, diff, markdown, syntax, theme, session, permission.

## Findings

1. opencode's TUI accepts four newline chords, `Shift+Enter`, `Ctrl+Enter`, `Alt+Enter` and `Ctrl+J`, where bots-tui binds only `Ctrl+J`. [SOURCE: https://opencode.ai/docs/cli/tui/]
2. opencode separates steering from queueing: `Enter` steers the active session while it works, and `Ctrl+X` then `Enter` queues the prompt for later. [SOURCE: https://opencode.ai/docs/cli/tui/]
3. opencode uses a leader key, `Ctrl+X`, with mnemonic chords for model, agent, new session, session list, close tab, undo, redo and editor, so one prefix carries a whole second key layer. [SOURCE: https://opencode.ai/docs/cli/tui/]
4. opencode's `/undo` reverts the latest user message and the work that followed it and returns the reverted prompt to the composer, and `/redo` restores it. [SOURCE: https://opencode.ai/docs/cli/tui/]
5. opencode's `!` at the start of an empty prompt enters shell mode, and `Esc` leaves it without running a command. [SOURCE: https://opencode.ai/docs/cli/tui/]
6. opencode's `@` searches files and narrows as the operator keeps typing, and accepts a line range as `@path#20-45`. [SOURCE: https://opencode.ai/docs/cli/tui/]
7. opencode's `/btw` asks a side question that is not added to the conversation, shows a footer indicator while it runs, opens the answer in a dialog and copies it on `C`. [SOURCE: https://opencode.ai/docs/cli/tui/]
8. opencode's `Ctrl+P` opens a command palette for every action available in the current view, which is a superset of bots-tui's five-verb menu. [SOURCE: https://opencode.ai/docs/cli/tui/]
9. opencode has tabs, with `Ctrl+Tab` and `Ctrl+Shift+Tab` to move, `Ctrl+X` then `W` to close one and `Ctrl+Shift+T` to reopen the last closed tab. [SOURCE: https://opencode.ai/docs/cli/tui/]
10. crush is MIT-licensed and previews each theme live as the operator moves through the theme list, so a theme choice is seen before it is taken. [SOURCE: https://github.com/charmbracelet/crush]
11. crush uses language servers for extra context and keeps multiple work sessions per project. [SOURCE: https://github.com/charmbracelet/crush]
12. Codex CLI is Apache-2.0 and its TUI carries a paste-burst state machine, the pattern of coalescing a burst of paste events into one insertion. [SOURCE: https://github.com/openai/codex]
13. gemini-cli is Apache-2.0 and renders diffs in its terminal UI. [SOURCE: https://github.com/google-gemini/gemini-cli]
14. aider is Apache-2.0 and its terminal UI is built on rich and prompt_toolkit, with diff review, undo of AI changes and voice-to-code. [SOURCE: https://github.com/Aider-AI/aider]

## Ruled Out

- Reading opencode's DeepWiki page as a source. It is a generated summary of the repository rather than the project's own documentation, and the official TUI page carries the same facts with a stable URL.
- Taking opencode's tab model as a target. bots-tui already has four tabs and a second tab layer would duplicate the existing tab bar rather than improve it.

## Dead Ends

- The Codex CLI repository page lists the TUI directory but not its file contents, so no per-file pattern can be cited from it. Only the paste-burst state machine is citable from the changelog line.
- The aider documentation landing page carries no licence or UI detail; the repository page had to be fetched separately for both.

## Edge Cases

- Ambiguous input: "best-regarded" has no ranking source. The five named in the dispatch topic were taken as the set, and each is cited by its own documentation or repository page.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: the Codex CLI TUI directory page yielded only a directory listing, so that one source is thinner than the others and is recorded as a dead end for per-file detail.

## Sources Consulted

- https://opencode.ai/docs/cli/tui/
- https://github.com/charmbracelet/crush
- https://github.com/openai/codex
- https://github.com/google-gemini/gemini-cli
- https://github.com/Aider-AI/aider
- https://aider.chat/docs/
- sources/online-opencode-tui.txt
- sources/online-crush.txt
- sources/online-codex.txt
- sources/online-gemini-cli.txt
- sources/online-aider.txt
- sources/online-aider-gh.txt

## Assessment

- New information ratio: 1.0
- Questions addressed: which interaction patterns the five leading agent CLIs ship, and the licence each carries.
- Questions answered: none of the strategy's key questions, because the strategy carries no question lines under expansive depth.

## Reflection

- What worked and why: opencode's TUI page is written as a task walkthrough rather than a key table, so it names the operator's intent beside each key, which is exactly the shape a parity row needs. Saving each page before grepping it meant the licence line and the feature terms could be read from one file each.
- What did not work and why: the Codex CLI TUI directory page returned a GitHub shell with no file list, so the per-file detail had to be dropped rather than guessed.
- What I would do differently: fetch a repository's raw README rather than its HTML page next time, because the HTML page spends most of its bytes on navigation chrome.

## Recommended Next Focus

Survey the terminal UI frameworks and the non-agent terminal applications the dispatch names, ratatui, lazygit, gitui, k9s, btop, yazi, helix and zellij, for the layout, search and help patterns they are known for.
