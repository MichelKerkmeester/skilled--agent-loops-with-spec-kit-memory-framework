# Iteration 1: Claude Code terminal UI against bots-tui as built today

## Focus

Frontier node F-1-002. What the public Claude Code documentation says about each UI area the topic names, and which of those still differ from the bots-tui crate after the 004 parity rows the 018 children built. The baseline is the code as it stands, not the 004 plan: a 004 row counts as built only where the crate shows it.

## Actions Taken

1. Read the crate README key table, glyph table and flags, and the 004 `key-map.md` and `research/research.md` UI-01 to UI-32 rows.
2. Read the implementation summaries of 018 children 001, 003, 009 and 013 for the UI rows each one names.
3. Probed the crate source for each 004 row (caret, wrap, bell, title, elapsed label, hidden-character strip, history seed, status row, newer marker, help panel, grant row, activity detail).
4. Fetched the public Claude Code docs pages `interactive-mode`, `terminal-config`, `fullscreen`, `statusline`, `keybindings` and `settings` as markdown with curl.

## Findings

1. Built baseline: 018 child 001 built UI-03, UI-04 and UI-05 and child 009 built UI-02, UI-07, UI-09, UI-15, UI-17, UI-18, UI-19, UI-20, UI-26, UI-27 and UI-32; the code also carries the bell, the newer-messages marker, the elapsed send label, the hidden-character strip, the history seed, the terminal title, the empty-draft hint, the framed composer and the env-driven mono. UI-30 is not built (013 is Draft, "Nothing is built yet") and UI-31 is not built (the Activity detail still has six fields and no steps). [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/implementation-summary.md:49] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:780] [SOURCE: .skilled/crates/bots-tui/src/app.rs:175] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1537] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:273] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1089]
2. Transcript text is drawn as plain wrapped text: `chat_text_lines` wraps each line and the pane draws `ChatLine::Text` with `clip`, so a bot reply with markdown headings, lists, emphasis or fenced code shows its raw markup. Claude Code renders responses as markdown with syntax-highlighted code blocks, a highlight it lets the person toggle in the theme picker. [SOURCE: .skilled/crates/bots-tui/src/state.rs:3615] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1495] [SOURCE: https://code.claude.com/docs/en/interactive-mode#theme-and-display]
3. There is no transcript viewer or search: the Chat tab scrolls with Up, Down, PgUp and PgDn only. Claude Code's transcript mode (Ctrl+O) adds less-style keys: `/` search with `n`/`N`, `g`/`G` top and bottom, `{`/`}` jump between prompts, half and full page keys, and `[` writes the conversation to native scrollback while `v` opens it in `$EDITOR`. [SOURCE: .skilled/crates/bots-tui/README.md:132] [SOURCE: https://code.claude.com/docs/en/fullscreen#search-and-review-the-conversation]
4. There is no jump to the top or bottom of the transcript: our newer marker names PgDn only. Claude Code binds Ctrl+Home and Ctrl+End, and Ctrl+End re-enables auto-follow, with a hint that adapts to what the keyboard can send. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1537] [SOURCE: https://code.claude.com/docs/en/fullscreen#scroll-the-conversation]
5. History has no search and does not outlive the conversation: history is an in-memory `Vec<String>` seeded from the loaded conversation's human lines. Claude Code keeps prompt history per working directory across sessions and adds Ctrl+R reverse search with a match list and preview. [SOURCE: .skilled/crates/bots-tui/src/state.rs:236] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1089] [SOURCE: https://code.claude.com/docs/en/interactive-mode#reverse-search-with-ctrl-r] [SOURCE: https://code.claude.com/docs/en/interactive-mode#command-history]
6. Draft editing stops at caret moves: ours binds Left, Right, Home, End, Backspace and a Ctrl+U that clears the whole draft. Claude Code adds readline keys Ctrl+A, Ctrl+E, Ctrl+K, Ctrl+W, Ctrl+Y, Alt+B, Alt+F, Alt+D and Ctrl+_ undo, and its Ctrl+U deletes to the line start. [SOURCE: .skilled/crates/bots-tui/README.md:138] [SOURCE: .skilled/crates/bots-tui/README.md:142] [SOURCE: https://code.claude.com/docs/en/interactive-mode#text-editing]
7. No external editor route: Claude Code opens the prompt in the default editor with Ctrl+G or Ctrl+X Ctrl+E; ours has no such key, so a long message is typed in the composer only. [SOURCE: .skilled/crates/bots-tui/README.md:136] [SOURCE: https://code.claude.com/docs/en/interactive-mode#general-controls]
8. Newline entry has one route: ours binds Ctrl+J only. Claude Code also takes backslash-Enter in every terminal and Shift+Enter natively where the terminal reports it (kitty keyboard protocol terminals such as iTerm2, WezTerm, Ghostty, Kitty). crossterm can ask for that report through its keyboard enhancement flags. [SOURCE: .skilled/crates/bots-tui/README.md:141] [SOURCE: https://code.claude.com/docs/en/interactive-mode#multiline-input] [SOURCE: https://docs.rs/crossterm/latest/crossterm/event/struct.PushKeyboardEnhancementFlags.html]
9. A draft cannot be stashed or queued: Enter is unbound while a send is out, and no key stashes a draft. Claude Code queues a message typed while it works and shows queued text in gray until it is taken up, and Ctrl+S stashes and restores a draft. Queuing here would be the operator's own next line to the same bot, never a bot acting for another. [SOURCE: .skilled/crates/bots-tui/README.md:137] [SOURCE: https://code.claude.com/docs/en/interactive-mode#queue-messages-while-claude-works] [SOURCE: https://code.claude.com/docs/en/interactive-mode#general-controls]
10. Notifications are a bell only: ours rings BEL once when the open count rises, behind `--bell`. Claude Code sends a desktop notification in Ghostty, Kitty and iTerm2 when it detects them and a bell elsewhere. [SOURCE: .skilled/crates/bots-tui/src/app.rs:175] [SOURCE: .skilled/crates/bots-tui/README.md:115] [SOURCE: https://code.claude.com/docs/en/terminal-config#get-a-terminal-bell-or-notification]
11. Two palettes only: ours has System (the 16 named ANSI colours) and Mono. Claude Code ships dark, light, daltonized and ANSI-only presets, an auto option that follows the terminal's light or dark background, and custom themes that override named colour tokens. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:38] [SOURCE: https://code.claude.com/docs/en/terminal-config#match-the-color-theme]
12. The status row is fixed text: with no error it draws `<n> working · read <age>`. Claude Code's status line is a person-supplied command fed session JSON on stdin. A command-driven line would make bots-ui run a user program, which the crate's no-state-file rule does not cover; it is a rejection candidate rather than a gap to close. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:112] [SOURCE: .skilled/crates/bots-tui/README.md:21] [SOURCE: https://code.claude.com/docs/en/statusline]
13. Progress is a static glyph with a seconds count on a one-second tick: the working line draws the `·` marker and `working… 12s`. Claude Code shows an animated spinner with a tip line under it while it works. [SOURCE: .skilled/crates/bots-tui/src/event.rs:27] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:55] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1496] [SOURCE: https://code.claude.com/docs/en/settings]
14. No mouse: the crate has no mouse capture. Claude Code's fullscreen renderer scrolls on the wheel, clicks the jump-to-bottom button and copies a selection on release, and documents how to keep native selection. [SOURCE: .skilled/crates/bots-tui/src/event.rs:190] [SOURCE: https://code.claude.com/docs/en/fullscreen#use-the-mouse]
15. Tool calls and run steps are not shown: with UI-31 unbuilt, a bot reply's state is read from its first words and the Activity detail lists six fields. Claude Code folds each tool call to one line, expands it in transcript mode and offers a quiet `/focus` view. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1438] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:780] [SOURCE: https://code.claude.com/docs/en/fullscreen#search-and-review-the-conversation]
16. A dim sticky header is missing: while scrolled up, Claude Code shows the most recent prompt that scrolled above the view in a dim header row. Ours shows a count of earlier messages at the top instead. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1485] [SOURCE: https://code.claude.com/docs/en/fullscreen#scroll-the-conversation]
17. Narrow-terminal marker shortening is already at parity: our newer marker drops the noun, then the key, and never wraps, which matches Claude Code shortening its jump hint rather than wrapping. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1533] [SOURCE: https://code.claude.com/docs/en/fullscreen#auto-follow]
18. User keybinding files are out of reach: Claude Code reads a keybindings JSON with per-context bindings. bots-ui opens no state file of its own by design, so a keybinding file is a rejection candidate. [SOURCE: .skilled/crates/bots-tui/README.md:21] [SOURCE: https://code.claude.com/docs/en/keybindings]

## Questions Answered

- The F-1-002 question is answered for every area the topic names except startup time, which the public pages do not state as a number.

## Questions Remaining

- Startup time: no public figure was found; our own startup path should be measured rather than compared.
- Which agent and non-agent open-source TUIs (F-1-004, F-1-006) offer patterns with MIT or Apache-2.0 code we can lift.

## Ruled Out

- A user status-line command and a keybinding file: both need bots-ui to run or read a person's file, against the crate's "opens no state file" rule.

## Dead Ends

- None this iteration.

## Edge Cases

- Ambiguous input: "what still differs after that work" read as the code as built, so 004 rows that the plan scheduled but the crate lacks (UI-30, UI-31) count as differences.
- Contradictory evidence: none. 003-screen-fixes names no UI ids, so its rows were read from the code.
- Missing dependencies: no WebFetch tool in this session; pages were fetched with curl from the public docs host as markdown.
- Partial success: startup time has no public number.

## Sources Consulted

- .skilled/crates/bots-tui/README.md, src/view/panes.rs, src/state.rs, src/theme.rs, src/view/footer.rs, src/event.rs, src/app.rs, src/lib.rs
- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md and research/research.md
- specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/{001,003,009,013}/implementation-summary.md
- https://code.claude.com/docs/en/interactive-mode
- https://code.claude.com/docs/en/terminal-config
- https://code.claude.com/docs/en/fullscreen
- https://code.claude.com/docs/en/statusline
- https://code.claude.com/docs/en/keybindings
- https://code.claude.com/docs/en/settings

## Assessment

- New information ratio: 0.83
- Questions addressed: F-1-002
- Questions answered: F-1-002

## Reflection

- What worked and why: reading the code for each 004 row before the docs kept the gap list to what is really missing, because two of the 32 rows were planned but never built.
- What did not work and why: the 018 summaries do not list every UI id they built, so the code, not the summaries, had to settle the baseline.
- What I would do differently: fetch each docs page as markdown first; the `.md` form carries the key tables whole.

## Recommended Next Focus

Frontier node F-1-004: the agent TUIs Codex CLI, opencode, crush, gemini-cli and aider, their licences, and which of the gaps above each one solves in a form a ratatui crate can take.
