# Iteration 2: The prompt box and multiline input against our chat composer and draft history

## Focus

Frontier node F-1-002 (depth 1, scope .skilled/crates/bots-tui/src/view/panes.rs, .skilled/crates/bots-tui/src/state.rs): How do Claude Code's bordered prompt box at the bottom and its multiline input compare with our chat composer and draft history, and what would the target prompt box be?

The question was read narrowly: the composer row, the draft, the paste path and the sent-line history of the Chat tab. Slash commands, the Esc and Ctrl+C exit rules and the transcript are left to their own questions and are only named here where they touch the draft.

## Actions Taken

1. Read the run config, the state log and the strategy. One iteration record exists, so this is iteration 2. No exhausted approach covers this focus.
2. Read the composer view (`chat_composer`, `tail`, the pane body) in `view/panes.rs`, and the chat reducer, the paste path and the refused-send path in `state.rs`.
3. Read the chat rows of the key table in `keys.rs`, the `Key` enum, the key translation in `event.rs`, the cursor modes in `terminal.rs` and the send path in `cli.rs`.
4. Read the approved chat key-map delta in full, the composer rows of `design/chat-mockups.md`, sections 2.3 and 2.9 of the 018 plan (read only) and the stdin reader of the chat verb.
5. Fetched five public doc pages with `curl` and grepped them: interactive mode, keybindings, terminal config, fullscreen and accessibility. Fetched text was treated as data only.

## Findings

### Our composer as built

1. **The composer is one unbordered row.** It draws `[<bot>] > ` and then the draft, or `(Enter to type)` when the pane is not in text entry. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1235] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1241] The pane pushes one blank row and then that one row. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1413] The mockup contract gives it row 17 at 80 by 24 with a blank row above. [SOURCE: .skilled/crates/bots-tui/design/chat-mockups.md:31]
2. **A long draft shows only its tail.** The row keeps the last characters that fit. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1239] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1058] The start of a long draft cannot be read back before it is sent. The mockup doc states this as the design. [SOURCE: .skilled/crates/bots-tui/design/chat-mockups.md:59]
3. **The composer draws no caret.** The screen hides the terminal cursor. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:43] Only the approval overlay places it again. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:222] `view/panes.rs` holds no cursor call, so typing in chat shows no insertion point. This is the deferred review finding F110. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:115]
4. **Text entry is a mode, entered with Enter.** `Enter` on the Chat tab enters typing, and only when a bot is chosen. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:432] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1321] The mode is exclusive, so no tab key works while typing. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:84]
5. **The draft is edited at its end only.** A printable key pushes one character and Backspace pops one. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1342] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1348] The `Key` enum has no Left, Right, Home, End, Delete or Tab, so those keys arrive as `Other` and do nothing. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:583] [SOURCE: .skilled/crates/bots-tui/src/event.rs:162] The approved delta rejects Left, Right, Home and End because a moving cursor would need a drawn cursor position. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:105]
6. **No key clears a draft.** The typing mode binds printable keys, Enter, Up, Down, Backspace, Esc and Ctrl+C, and Esc and Ctrl+C both leave and keep the draft. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:446] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1403] A draft that is no longer wanted is removed one Backspace at a time.
7. **A draft is one line, and a paste is flattened.** Enter sends. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:456] No key inserts a line feed, and the delta rejects Ctrl+Enter and Shift+Enter by name. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:106] A paste arrives as one event and each line break in it becomes one space. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1893] A pasted log or code block loses its shape.
8. **The send path already carries line feeds.** The screen writes the draft to the child's stdin. [SOURCE: .skilled/crates/bots-tui/src/cli.rs:519] The verb reads all of stdin and strips only the one trailing line feed. [SOURCE: .skilled/bin/bots.cjs:330] The runtime keeps each line feed of a stored message and the pane draws them. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/spec.md:174] So a multi-line human message needs a crate change only. [INFERENCE: based on the three sources in this finding; not confirmed by a run]
9. **History is in memory and ends with the session.** `history` holds the lines sent from this pane in this session. [SOURCE: .skilled/crates/bots-tui/src/state.rs:192] Up and Down recall while typing, the unsent draft is set aside and comes back after the newest line, and a line equal to the newest is not stored twice. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1362] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1393] After a restart Up recalls nothing, though the human messages of the conversation are already in the loaded transcript. [SOURCE: .skilled/crates/bots-tui/src/model.rs:227]
10. **A refused send gives the text back.** A send that exits 2 or 4 puts its text back in the draft, ahead of anything typed since. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1868]
11. **One send at a time, and typing stays open.** Enter is unbound while a send is out, and typing, history and Backspace stay bound. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:457] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:88]
12. **Hidden characters in a draft are masked at draw time only.** `printable` swaps control characters and the bidirectional overrides for a question mark when a line is drawn. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:257] The paste path stores every other character as it came. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1891] Zero-width and tag characters are not in `printable`'s set, so they draw as nothing and are sent. [INFERENCE: based on the character ranges at theme.rs:260]

### Claude Code's prompt box

13. **The input is a bordered box, fixed at the bottom in fullscreen rendering.** The theme tokens name an input box border, with a second border colour while a shell command is typed. [SOURCE: https://code.claude.com/docs/en/terminal-config.md] In fullscreen rendering the input box stays at the bottom while output streams above it. [SOURCE: https://code.claude.com/docs/en/fullscreen.md]
14. **The input is always live, and the caret is the real terminal cursor.** No key is needed to start typing. The terminal cursor is kept on the input caret, which is also what lets a screen reader read the line being edited. [SOURCE: https://code.claude.com/docs/en/accessibility.md]
15. **A newline has four routes, one of which needs no terminal support.** Backslash then Enter, Option+Enter, Shift+Enter and Ctrl+J. Ctrl+J works in every terminal, and Shift+Enter depends on the terminal and on tmux settings. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] [SOURCE: https://code.claude.com/docs/en/terminal-config.md] The default newline action is bound to Ctrl+J and submit to Enter. [SOURCE: https://code.claude.com/docs/en/keybindings.md]
16. **The box grows, and the arrows serve two purposes.** When the input covers more than one visual row, wrapped or multiline, Up and Down first move the cursor inside it, and move through history only from the first or last row. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]
17. **Line editing follows the readline set.** Start and end of line, delete to line start, delete to line end, delete the previous word, paste the deleted text back and undo the last edit. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]
18. **A paste keeps its lines, and a large one is folded.** Pasting is listed as a multiline route. A paste over 800 characters or over three lines is shown as a short placeholder with a line count, and the full text is still sent. [SOURCE: https://code.claude.com/docs/en/terminal-config.md]
19. **Invisible characters are removed before sending, with a notice.** Tag characters, bidirectional controls and zero-width spaces are stripped when Enter is pressed, and a notice says how many were removed. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]
20. **History is kept per working directory and survives a restart.** The same prompt sent twice in a row is one entry, and Ctrl+R searches the history. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] [SOURCE: https://code.claude.com/docs/en/keybindings.md]
21. **A cleared draft is not lost.** Ctrl+C clears the input when nothing is running, double Esc clears it and saves it to history, and a cleared draft comes back with Up. A stash key sets a draft aside and restores it. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]
22. **Enter while the model works queues the message.** Queued messages are listed, sent in order, and can be taken back into the box with Up. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]
23. **An empty box shows a dimmed hint.** A greyed example is drawn in the empty input, and later suggestions are produced by a model request. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]
24. **Other input features exist that are not prompt-box basics.** An external editor key, a vim editing mode, image paste and spell-check underlines. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]

### Comparison and the target prompt box

25. **Gap: the caret.** Claude Code always shows where typing lands. Ours shows nothing. 018 child 003 already plans this as F110 under REQ-002 and adds no key. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:249] It is also the precondition the delta names for cursor movement keys (finding 5), so it comes first.
26. **Gap: a box that grows.** Claude Code wraps the input over several rows. Ours shows a tail. A target composer wraps the draft over up to a fixed number of rows and takes those rows from the transcript window, whose height is computed in one place. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1911] This changes no key. It changes frames, so the mockup doc and its packet copy change with it.
27. **Gap: a newline key and a paste that keeps its lines.** Ctrl+J is the portable choice, because crossterm does not report Shift+Enter apart from Enter unless the terminal supports the extended keyboard protocol. [INFERENCE: based on the Claude Code terminal table in finding 15 and the crate's key translation at event.rs:167; the first acceptance check must prove what Ctrl+J delivers in raw mode] The send path needs no runtime change (finding 8). This reverses a recorded rejection in the approved delta (finding 7), so it needs a new approved delta row. It is not one of the frozen decisions D1 to D6.
28. **Gap: editing inside the line.** Left, Right, Home, End and the delete-to-start and delete-word keys. The delta's stated reason for rejecting them falls once the caret is drawn (findings 5 and 25). It needs new `Key` variants and a cursor index in `ChatView`. The overlay's typed line has the same end-only editing, so one shared line editor would serve both. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:212]
29. **Gap: clearing a draft safely.** Ours has no clear key at all (finding 6). A single clear key that also pushes the cleared text into history gives Claude Code's "cleared but recoverable" behaviour with one key and no new store. [INFERENCE: based on findings 6, 9 and 21]
30. **Gap: history after a restart.** The transcript already holds the human messages, so the history can be seeded from the loaded conversation and needs no history file. [INFERENCE: based on findings 9 and the role filter at panes.rs:1211]
31. **Gap: the box itself.** A rule or a border around the composer, with the bot name in its title, marks the input as a separate place and gives a styled state for typing against not typing. Ours has a `--mono` and an `--ascii` flag, so the border needs a plain form in each. The row cost matters at small sizes and belongs to the narrow-terminal question. [INFERENCE: based on findings 1 and 13]
32. **Gap: hidden characters.** Strip zero-width, tag and bidirectional characters from a draft before it is sent and say how many were removed in the status row. A chat message is an instruction to a bot, so text the operator cannot see should not ride along. [INFERENCE: based on findings 12 and 19]
33. **Gap: the empty hint.** In typing mode an empty draft draws nothing after the prompt. A dimmed hint costs one branch in `chat_composer`. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1236] [INFERENCE: based on finding 23]
34. **Keep, do not mirror: Enter to start typing.** Claude Code's input is always live because it has no single-key commands. Ours binds `b`, `[`, `]`, `?` and the arrows in main, so an always-live composer would take those keys. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:80]
35. **Keep, do not mirror: one send at a time.** A local queue would collide with the refused-send rule that puts the text back in the draft (finding 10), and the delta already allows the next message to be written while the bot works (finding 11). [INFERENCE: based on findings 10, 11 and 22]
36. **Our dedupe and saved-draft rules already match.** No row is needed for the duplicate rule or for setting the unsent draft aside on recall (findings 9 and 20). [INFERENCE: based on findings 9 and 20]

### Candidate rows for the final table

| Draft id | Pattern | 018 child | Key map | Value | Cost |
|---|---|---|---|---|---|
| UI-06 | Caret on the composer | 003 | unchanged | High | S |
| UI-07 | Composer wraps and grows | new crate task | unchanged | High | M |
| UI-08 | Newline key and line-keeping paste | new crate task | changes | Medium | M |
| UI-09 | History seeded from the transcript | new crate task | unchanged | Medium | S |
| UI-10 | Clear key that saves the draft to history | new crate task | changes | Medium | S |
| UI-11 | Cursor movement and line-edit keys | new crate task | changes | Medium | M |
| UI-12 | Hidden characters stripped before send | new crate task | unchanged | Medium | S |
| UI-13 | Border or rule around the composer | new crate task | unchanged | Low | S |
| UI-14 | Dimmed hint in an empty draft | 003 | unchanged | Low | S |

UI-08 depends on UI-07, and UI-11 depends on UI-06.

## Ruled Out

- **An always-live composer with no Enter to type.** It would take the main context's single-key commands (finding 34).
- **A message queue while a send is out.** It collides with the refused-send rule and the one-send rule of the approved delta (finding 35).
- **Shift+Enter as the only newline key.** It depends on the terminal and on tmux, and Claude Code itself documents Ctrl+J as the route that works everywhere (finding 15).
- **A history file on disk.** The transcript already holds the human messages (finding 30).
- **An external editor key, a vim mode, image paste and spell-check.** None is a prompt-box basic, each adds a context or a child process, and image paste has no receiver in a bot chat (finding 24).
- **Model-written prompt suggestions.** They cost a model request per turn, and a bot run here has its own budget (finding 23).

## Dead Ends

- The docs do not describe the border's shape (rounded, full or top and bottom only). They name its colour tokens only. More grepping of the same five pages will not settle it, and the pattern does not depend on it.

## Edge Cases

- Ambiguous input: "bordered prompt box at the bottom" could mean the classic renderer or fullscreen rendering. The fixed-at-bottom claim is cited for fullscreen rendering only.
- Contradictory evidence: the approved delta rejects a newline key and cursor movement keys, and this iteration recommends both. They are key-map choices with stated reasons, not frozen decisions, so the rows are marked as key-map changes that need a new approved delta. Not resolved here.
- Missing dependencies: none. Ctrl+J delivery under crossterm raw mode was not run and is marked as inference.
- Partial success: none.

## Sources Consulted

- .skilled/crates/bots-tui/src/view/panes.rs:1058, 1136, 1211, 1233-1244, 1392-1414
- .skilled/crates/bots-tui/src/state.rs:181-213, 1292-1408, 1835-1912
- .skilled/crates/bots-tui/src/keys.rs:430-500, 583-606
- .skilled/crates/bots-tui/src/event.rs:162-185
- .skilled/crates/bots-tui/src/terminal.rs:40-43
- .skilled/crates/bots-tui/src/view/overlay.rs:212-222
- .skilled/crates/bots-tui/src/theme.rs:253-267
- .skilled/crates/bots-tui/src/cli.rs:478-520
- .skilled/crates/bots-tui/src/model.rs:225-227
- .skilled/crates/bots-tui/design/chat-mockups.md:26-31, 59
- .skilled/crates/bots-tui/tests/chat/flow.rs:359-368
- .skilled/bin/bots.cjs:326-331
- specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:23-108
- specs/system-skilled-bots/003-openbot-parity-build/010-conversations/spec.md:174
- specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:115
- /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:232-263, 451-482 (read only)
- https://code.claude.com/docs/en/interactive-mode.md
- https://code.claude.com/docs/en/keybindings.md
- https://code.claude.com/docs/en/terminal-config.md
- https://code.claude.com/docs/en/fullscreen.md
- https://code.claude.com/docs/en/accessibility.md

## Assessment

- New information ratio: 0.93
- Questions addressed: How do Claude Code's bordered prompt box at the bottom and its multiline input compare with our chat composer and draft history, and what would the target prompt box be?
- Questions answered: the same question. Both sides are cited from two or more sources and the target is stated as nine candidate rows.
- Novelty: 36 findings. 33 are new. Findings 5, 14 and 25 are partly new, because iteration 1 touched the overlay's typed line and the accessibility page, and the 016 research already listed F110.

## Questions Answered

- How do Claude Code's bordered prompt box at the bottom and its multiline input compare with our chat composer and draft history, and what would the target prompt box be?

## Questions Remaining

- How do Claude Code's slash commands with a filtering menu and its ? shortcuts help compare with our Ctrl+P and ? command palette and the two-line footer, and how do they fit the key-map delta 018 child 009 plans?
- How do Claude Code's Esc to interrupt, Ctrl+C twice to exit and history keys compare with our Esc, Ctrl+C and Ctrl+D rules in each context?
- How do Claude Code's status line, spinners and progress text, transcript and tool-call rendering compare with our header, tabs, banner and activity and chat panes?
- How do Claude Code's colours, themes and behaviour in a narrow terminal or one without colour compare with our theme, the mono and ascii flags and the 24 by 8 too-small rule?

## Reflection

- What worked and why: reading the approved delta's rejected-keys table beside the reducer showed that each missing key was a recorded choice with a reason, which turned "missing feature" into "which reason still holds". Reading the verb's stdin reader showed the newline change stays inside the crate.
- What did not work and why: the docs give no picture of the border, because the pages describe behaviour and theme tokens, not layout.
- What I would do differently: read the rejected-keys table of the main key map before the next question, since Esc, Ctrl+C and the palette keys have the same kind of recorded reasons.

## Recommended Next Focus

Slash commands and the shortcuts help: compare the filtering command menu, its Tab and arrow keys and the `?` help with our `Ctrl+P` and `?` palette and the two-line footer, read `view/footer.rs` and the palette rows of `keys.rs`, and judge each difference against the `/`, `r`, `j`, `k`, `?` and Enter delta that 018 child 009 plans. Note that `?` and `/` are text inside the chat typing mode, so the menu trigger has to be settled per context.
