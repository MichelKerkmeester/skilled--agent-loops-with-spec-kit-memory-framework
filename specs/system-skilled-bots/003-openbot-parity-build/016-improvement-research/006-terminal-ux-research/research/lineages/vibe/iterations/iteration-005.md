# Iteration 5: What Claude Code's public docs still show beyond the 004 spec

## Focus

Claude Code's public documentation for the terminal surfaces the 004 spec mirrors, read to find what Claude Code does that neither the 004 spec nor the crate covers yet. The reducer's next-focus still named the visited frontier node F-1-003, and the dispatch topic's remaining angles take precedence over a re-read of a node already answered, so this iteration works the Claude Code angle and records that choice here.

## Actions Taken

1. Searched for Claude Code's interactive-mode, slash-command and status-line documentation and confirmed the official pages under `docs.claude.com`.
2. Opened `https://docs.claude.com/en/docs/claude-code/interactive-mode` and saved the page text under `sources/claude-code-im.txt`.
3. Opened `https://docs.claude.com/en/docs/claude-code/statusline` and saved it under `sources/claude-code-status.txt`.
4. Opened `https://docs.claude.com/en/docs/claude-code/slash-commands` and saved it under `sources/claude-code-slash.txt`.
5. Parsed the shortcut table out of the interactive-mode page and read every row whose key is a control or Alt chord.
6. Parsed the status-line page for the JSON field names it feeds a status script.

## Findings

1. Claude Code binds `Ctrl+R` to a reverse search of the command history, where bots-tui has no history search at all. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
2. Claude Code binds `Ctrl+O` to toggle a transcript viewer, and inside that viewer `?` lists the shortcuts available there, where bots-tui's `?` opens a static key panel and there is no transcript viewer. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
3. Claude Code binds `Ctrl+T` to toggle a task checklist and `Ctrl+B` to background running tasks, where bots-tui has neither a task checklist nor a background-task surface. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
4. Claude Code binds `Ctrl+S` to stash or restore the prompt, where bots-tui's `Ctrl+U` clears the draft and keeps it as history but has no stash. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
5. Claude Code binds `Ctrl+G` to open the prompt in the default text editor, where bots-tui has no external-editor escape from its composer. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
6. Claude Code carries readline-style line editing: `Ctrl+E` to the end of the line, `Ctrl+K` delete to end, `Ctrl+U` delete to line start, `Ctrl+W` delete to the previous whitespace, `Ctrl+Y` paste the deleted text, `Alt+B` and `Alt+F` word motion, `Alt+D` delete a word and `Ctrl+_` undo the last edit; bots-tui binds only `Left`, `Right`, `Home`, `End` and `Backspace`. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
7. Claude Code binds `Ctrl+T` to toggle syntax highlighting for code blocks, which presumes a code-block renderer that bots-tui does not have. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
8. Claude Code binds `Shift+Tab` to cycle permission modes, where bots-tui has no permission-mode concept in the screen. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
9. Claude Code's double `Esc` clears the input and saves the draft to history so `Up` recalls it, and on an empty input opens a rewind menu; bots-tui's `Esc` leaves typing and keeps the draft but has no rewind. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
10. Claude Code's `Ctrl+X Ctrl+K` stops all background subagents and needs a second press within 3 seconds to confirm, a two-press confirm pattern bots-tui uses only for exit. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
11. Claude Code's status line renders in its own row above the built-in footer badges and is fed a JSON object whose fields include the model display name, the context window used percentage, the total cost in USD, the git worktree and the total lines added and removed; bots-tui's status row draws only a working count and a read age. [SOURCE: https://docs.claude.com/en/docs/claude-code/statusline]
12. Claude Code's status line is user-configurable through a `statusLine` command in settings, and a `/statusline` command generates the script from a natural-language request; bots-tui's status row is fixed in code. [SOURCE: https://docs.claude.com/en/docs/claude-code/statusline]
13. Claude Code documents a fullscreen renderer distinct from a classic renderer, with `Ctrl+E` toggling show-all content in the classic renderer only, where bots-tui has one renderer. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]
14. Claude Code's `Up` and `Down` in a multiline prompt first move the cursor within the prompt and only navigate history once the cursor is on the first or last visual row, which is the same rule bots-tui's UI-18 already implements. [SOURCE: https://docs.claude.com/en/docs/claude-code/interactive-mode]

## Ruled Out

- Reading the third-party Claude Code cheatsheets that ranked above the official pages in search. The dispatch requires a public source per claim and the official documentation carries the same facts with a stable URL.
- Treating every Claude Code key as a parity target. Several bind to surfaces bots-tui does not have and must not grow, such as background subagents, so only the interaction pattern is transferable.

## Dead Ends

- The slash-commands page now redirects to a skills page and no longer carries a flat command table, so it yields no per-command row to compare. The interactive-mode page's shortcut table is the usable source.

## Edge Cases

- Ambiguous input: the reducer's next-focus named a frontier node this run had already answered twice. The dispatch topic's remaining angles were treated as the stronger signal, per the focus-precedence rule, and the choice is recorded here rather than silently taken.
- Contradictory evidence: none. Every claim comes from one official page.
- Missing dependencies: none. All three pages opened.
- Partial success: the slash-commands page no longer holds a command table, so that one angle is recorded as a dead end rather than a finding.

## Sources Consulted

- https://docs.claude.com/en/docs/claude-code/interactive-mode
- https://docs.claude.com/en/docs/claude-code/statusline
- https://docs.claude.com/en/docs/claude-code/slash-commands
- sources/claude-code-im.txt
- sources/claude-code-status.txt
- sources/claude-code-slash.txt

## Assessment

- New information ratio: 1.0
- Questions addressed: what Claude Code's documented terminal interactions cover that the 004 spec and the crate do not.
- Questions answered: none of the strategy's key questions, because the strategy carries no question lines under expansive depth.

## Reflection

- What worked and why: parsing the shortcut table out of the page rather than reading the prose gave fourteen comparable rows in one pass, and the status-line page's JSON field list turned a vague "richer status line" into named fields a plan can target.
- What did not work and why: the first fetch sliced the page to 2500 characters and lost the table, so the page had to be saved whole before parsing. A truncated fetch is worse than no fetch for a table.
- What I would do differently: save each page to the lineage's `sources/` folder before parsing it, so a later iteration can re-read the same evidence without a second network call.

## Recommended Next Focus

Survey the best-regarded open-source terminal UIs online, starting with the agent CLIs, and record for each pattern worth taking its URL, its licence and how it maps to a ratatui crate.
