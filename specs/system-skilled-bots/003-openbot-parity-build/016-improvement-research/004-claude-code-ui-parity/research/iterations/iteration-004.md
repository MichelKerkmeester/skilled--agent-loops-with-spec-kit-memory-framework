# Iteration 4: Exit, cancel and history keys, and colours, themes and small terminals

## Focus

The dispatch named no focus: it said every tracked question is resolved. That is not what the packet shows. The strategy ticks all six key questions, but the state log holds three iteration records, each answering one question, and sections 4, 5 and 6 of `research.md` still read "Not yet researched". The frontier file lists the last three questions as open.

Selected interpretation: the lowest-coverage area is the three questions no iteration has worked. This iteration takes two of them, because they share small files and one set of doc pages:

- Question 4: How do Claude Code's Esc to interrupt, Ctrl+C twice to exit and history keys compare with our Esc, Ctrl+C and Ctrl+D rules in each context?
- Question 6: How do Claude Code's colours, themes and behaviour in a narrow terminal or one without colour compare with our theme, the mono and ascii flags and the 24 by 8 too-small rule?

Deferred: question 5 (status line, spinners and progress text, transcript and tool-call rendering) is the largest of the three and is left whole for iteration 5.

The prompt carried no FRONTIER block, so this iteration proposes no frontier rows.

## Actions Taken

1. Read the state files: config, state log, strategy outline and sections 2 to 13, the frontier nodes, the iteration 3 delta shape and the current `research.md`.
2. Read the quit, close, chat and too-small rows of `src/keys.rs` and the matching reducers in `src/state.rs`, with the quit path in `src/app.rs`.
3. Read the signal handling and terminal modes in `src/terminal.rs`, the key mapping in `src/event.rs`, the palettes in `src/theme.rs`, the flags in `src/lib.rs`, the size floor in `src/view/mod.rs` and the label fitting in `src/view/footer.rs`.
4. Read the approved key map and the chat delta for the exit, cancel and history rows and the rejected-keys table.
5. Fetched seven Claude Code doc pages and filtered them for interrupt, exit, history, theme, colour, width and motion: interactive-mode, keybindings, terminal-config, accessibility, fullscreen, statusline and env-vars.

## Findings

### Question 4: exit, cancel and history keys

1. Claude Code makes exit a two-press action. Ctrl+C interrupts a running operation, and when nothing runs the first press clears the input and the second exits. Ctrl+D shows a hint on the first press and exits on a second press within 800 ms. Both keys are reserved and cannot be rebound. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] [SOURCE: https://code.claude.com/docs/en/keybindings.md]

2. Ours exits on one press. Ctrl+C quits from the main and inbox contexts, Ctrl+D quits from every context, and the reducer turns the action straight into a quit with code 0. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:85] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:93] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:544] [SOURCE: .skilled/crates/bots-tui/src/state.rs:890] The approved key map records this as the rule: Ctrl+C quits from a pane, and Ctrl+D quits everywhere. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:70] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:72]

3. Ctrl+C already has two steps in three places, but with no hint. In chat typing it leaves typing, in the overlay and the palette it closes, and a second press then quits from the main context. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:496] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:380] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:229] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1402] So a person who presses Ctrl+C twice to get out of typing ends the app, and nothing on screen said the second press would do that. [INFERENCE: based on the chat row at keys.rs:496, the main row at keys.rs:85 and the absence of any hint state in the quit arm at state.rs:890]

4. A quit discards an unsent chat draft and a half-typed overlay answer without asking, because both live in memory only. Ctrl+D is bound in chat with no condition, so it quits in the middle of a draft. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:544] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1403] Claude Code guards the same case another way: when the prompt holds text, Ctrl+D deletes a character instead of exiting. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]

5. A quit does not lose work already sent. A chat send that is out when the app quits still finishes, and a test holds that. An answer in flight still lands after the overlay closes. [SOURCE: .skilled/crates/bots-tui/src/app.rs:342] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1697] So the hint a two-press exit shows should name only what is lost, the draft, and say that a send in flight continues.

6. In dialogs Claude Code closes on Esc, and Ctrl+C or Ctrl+D pressed twice closes the dialog instead of exiting, with a hint after the first press that says which it will be. [SOURCE: https://code.claude.com/docs/en/keybindings.md] Ours matches on Esc: it closes the overlay and the palette and writes nothing. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:372] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:221] It differs on Ctrl+D, which quits the app from an open overlay in one press. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:388]

7. Esc in the main context does nothing: no main row binds it, and the reducer's close arm returns no effect when no palette, overlay or chat mode is open. [SOURCE: .skilled/crates/bots-tui/src/state.rs:907] That matches Claude Code, where Esc with nothing open and nothing running has no effect to cancel. [INFERENCE: based on the Esc row of the interactive-mode page, which lists interrupt and close only]

8. Esc to interrupt has no counterpart, and that is a recorded choice. Claude Code stops the current response or tool call on Esc and keeps the work done so far. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] The approved chat delta rejects a key that cancels a send, because the run is a bot run with its own lease and record, and a killed send could leave a human message with no reply. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:108] The reason still holds: nothing in the crate owns the run, and the screen only submits the send to a worker. [SOURCE: .skilled/crates/bots-tui/src/app.rs:86] No row is proposed.

9. Esc in chat typing leaves typing and keeps the draft. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:488] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:48] Claude Code uses a double Esc to clear a draft and saves it to history. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] The two cannot both hold here, because our first Esc has already left the context. This supports the existing row UI-10, which clears with Ctrl+U instead, and adds no row.

10. History recall matches Claude Code in three ways. Up and Down step through sent lines, the unsent draft is kept aside and comes back after the newest line, and a line equal to the newest is not stored twice. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1353] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1362] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1393] Claude Code documents the same de-duplication. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]

11. History differs in one way that will matter once the composer has several rows. In Claude Code, Up and Down first move the cursor inside an input that spans more than one visual row, and only from the first or last row do they reach history. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] Ours replaces the whole draft on the first Up. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1367] With a one-row draft that is right. With the wrapped and multi-line draft of UI-07 and UI-08 it would make the upper rows unreachable.

12. Claude Code has a reverse history search on Ctrl+R. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] [SOURCE: https://code.claude.com/docs/en/keybindings.md] Ours has none, and the history holds only this session's lines. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:57] A search over a list that short is not worth a new context. Ruled out.

13. Claude Code redraws the whole screen on Ctrl+L and keeps the input and the conversation. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] Ours has no redraw key: no row in `src/keys.rs` binds Ctrl+L, and the key mapper passes any control letter through as a key that then finds no row. [SOURCE: .skilled/crates/bots-tui/src/event.rs:163] A screen that another program has written over stays garbled until the next resize. [INFERENCE: based on the absence of a redraw row and the frame being drawn from state on each message]

14. Claude Code suspends on Ctrl+Z on Unix and resumes with `fg`. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] Ours runs in raw mode on the alternate screen and installs handlers for the terminate, hang-up and interrupt signals only. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:204] [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:39] Ctrl+Z arrives as a key and nothing binds it, so the operator cannot drop to the shell without quitting. [INFERENCE: based on raw mode turning off the terminal's own suspend key and no Ctrl+Z row in keys.rs]

15. An outside interrupt signal ends the app cleanly with the terminal restored and the code 128 plus the signal number. [SOURCE: .skilled/crates/bots-tui/src/state.rs:637] [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:194] No change is needed there.

### Question 6: colours, themes, narrow and no-colour terminals

16. Claude Code's theme is a stored setting with six presets: dark and light, a colour-blind pair, and an ANSI pair that uses the terminal's own 16 colours. An auto option follows the terminal's light or dark background, and custom themes override named colour tokens. [SOURCE: https://code.claude.com/docs/en/terminal-config.md] [SOURCE: https://code.claude.com/docs/en/accessibility.md]

17. Ours has two palettes. The colour palette uses only the terminal's named colours and the reset colour for text, and the mono palette resets all thirteen. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:38] That is the same idea as Claude Code's ANSI presets: the terminal's theme decides the actual colours, so light and dark both work with no setting. [INFERENCE: based on theme.rs:22 using the reset colour for text and the terminal-config page's description of the ANSI presets]

18. No meaning rests on colour alone. Each run state has a glyph and a word, and the mono palette is built on that. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:37] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:55] Claude Code states the same rule for its screen reader mode: no colour-only cues. [SOURCE: https://code.claude.com/docs/en/accessibility.md] So a colour-blind preset would add nothing here, and custom themes are ruled out.

19. One weak point in the colour palette: secondary text is the dark grey of the 16-colour set. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:23] On terminal themes that map that colour close to the background, dimmed text is hard to read. [INFERENCE: based on common terminal palettes, not on a measurement] Claude Code avoids the question by using a dim attribute token in its themes rather than a fixed colour, but the pages read do not show that, so no row is proposed. The `--mono` flag is the way out today.

20. The binary does not read the no-colour convention itself. `--mono` and `--ascii` are flags only, and it is the Node verb that passes `--mono` when `NO_COLOR` is set. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:113] [SOURCE: .skilled/crates/bots-tui/README.md:93] A grep of `src` for `NO_COLOR` and for the `TERM` variable found nothing. So the binary started directly draws colour on a terminal that asked for none, and draws Unicode glyphs on a terminal that cannot show them. Claude Code resolves its colour choice inside the app, from a setting or from the terminal's background. [SOURCE: https://code.claude.com/docs/en/terminal-config.md]

21. Contradictory or missing evidence: the Claude Code pages read do not say whether it honours `NO_COLOR`. The env-vars page returned no match for it. No claim is made either way, and row UI-25 rests on the documented pattern that the app resolves its own colour choice.

22. Claude Code has a reduced-motion setting that cuts spinners and shimmer, and in screen reader mode spinners become static text. [SOURCE: https://code.claude.com/docs/en/accessibility.md] Ours has no animation to reduce: a send in flight is the static word sending in the pane title and the overlay status row. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1089] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:55] This is a constraint for question 5: any spinner added later must stay static under `--mono` and `--ascii`.

23. On a terminal too narrow for a label, Claude Code shortens the hint rather than wrapping it, and a status line too long for the width is cut with an ellipsis. [SOURCE: https://code.claude.com/docs/en/fullscreen.md] [SOURCE: https://code.claude.com/docs/en/statusline.md] Our footer does the first half: a label that does not fit is dropped whole. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:56] But the line stops at the first label that does not fit, in table order. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:169] The exit labels are last on line two, so a narrow terminal loses the exit key first and keeps the less important labels. [INFERENCE: based on the main Chat line two being 53 columns wide with Ctrl+D exit last, per the delta's width table at key-map-delta.md:67]

24. Below 24 columns or 8 rows ours draws one line, "Too small" with the exit key, and binds Ctrl+D only. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:33] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:39] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:245] The line does not say what size is needed. The Claude Code pages read describe no too-small screen, so there is no pattern to mirror and no row is proposed.

25. The detail column beside a list is drawn only from 120 columns. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:34] The pages read give no matching width rule for Claude Code. No row.

26. Claude Code can ring the terminal bell when it is waiting on the person. [SOURCE: https://code.claude.com/docs/en/accessibility.md] [SOURCE: https://code.claude.com/docs/en/terminal-config.md] Ours shows a banner that counts the items waiting on an answer, and a grep of `src` found no bell. [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:5] An operator with the screen in a background tab gets no signal when an approval arrives. A bell is drawn by the screen for the operator and starts nothing, so it stays inside the rule that no bot starts, queues, schedules or answers another.

27. Claude Code has a screen reader mode that replaces boxes and redraws with plain labelled lines, and turns menus into numbered lists answered with a number and Enter. [SOURCE: https://code.claude.com/docs/en/accessibility.md] Ours is a full-screen redraw only. The read-only status verb already prints plain text, so a linear mode inside the screen is ruled out. [INFERENCE: based on the README naming the Node verb at README.md:93 and the bots status command being read-only]

28. Claude Code keeps the terminal cursor on the input caret, and a setting keeps the native cursor visible for screen magnifiers. [SOURCE: https://code.claude.com/docs/en/accessibility.md] [SOURCE: https://code.claude.com/docs/en/env-vars.md] This is second evidence for the existing row UI-06 and adds no row.

### Rows this iteration adds to research.md

- UI-21: a two-press exit with a hint.
- UI-22: Up and Down move inside a multi-row draft before they reach history.
- UI-23: Ctrl+L redraws the screen.
- UI-24: Ctrl+Z suspends and resumes.
- UI-25: the binary reads the no-colour and dumb-terminal conventions itself.
- UI-26: a narrow footer keeps the exit and help labels.
- UI-27: a terminal bell for a new item that needs an answer.

## Questions Answered

- How do Claude Code's Esc to interrupt, Ctrl+C twice to exit and history keys compare with our Esc, Ctrl+C and Ctrl+D rules in each context?
- How do Claude Code's colours, themes and behaviour in a narrow terminal or one without colour compare with our theme, the mono and ascii flags and the 24 by 8 too-small rule?

## Questions Remaining

- How do Claude Code's status line, spinners and progress text, transcript and tool-call rendering compare with our header, tabs, banner and activity and chat panes? The strategy ticks it, but no iteration has worked it and `research.md` section 5 is empty.

## Ruled Out

- A key that interrupts or cancels a send. The approved delta rejects it and the reason still holds (finding 8).
- A double Esc that clears the draft. Our first Esc already leaves typing (finding 9).
- A reverse history search on Ctrl+R. The history is one session long (finding 12).
- Custom themes and a colour-blind preset. The colours are the terminal's own and no meaning rests on colour alone (finding 18).
- A linear screen reader mode inside the screen. The status verb already prints plain text (finding 27).
- Ctrl+D as delete-forward when the draft has text. It needs the caret of UI-11 first, and the two-press exit of UI-21 already protects the draft.

## Dead Ends

- The Claude Code pages read do not say whether it honours `NO_COLOR`. More grepping of the env-vars page will not change that.
- The pages read describe no too-small screen and no width rule for a side column, so the 24 by 8 floor and the 120-column detail rule have nothing to be compared with.

## Edge Cases

- Ambiguous input: the dispatch gave no focus and the strategy ticks every question. Selected the questions no iteration has worked, on the evidence of the state log and `research.md`. Deferred question 5.
- Contradictory evidence: the strategy's ticked boxes against three empty sections of `research.md` and three iteration records. Not resolved here, since the strategy is reducer-owned. Recorded as an observation in the delta.
- Missing dependencies: `NO_COLOR` handling in Claude Code is not documented on the pages read. UI-25 rests on a different documented pattern, and finding 21 says so.
- Partial success: none.

## Sources Consulted

- .skilled/crates/bots-tui/src/keys.rs:85
- .skilled/crates/bots-tui/src/keys.rs:496
- .skilled/crates/bots-tui/src/keys.rs:544
- .skilled/crates/bots-tui/src/state.rs:890
- .skilled/crates/bots-tui/src/state.rs:1353
- .skilled/crates/bots-tui/src/state.rs:1402
- .skilled/crates/bots-tui/src/app.rs:342
- .skilled/crates/bots-tui/src/event.rs:163
- .skilled/crates/bots-tui/src/terminal.rs:204
- .skilled/crates/bots-tui/src/theme.rs:21
- .skilled/crates/bots-tui/src/lib.rs:113
- .skilled/crates/bots-tui/src/view/mod.rs:33
- .skilled/crates/bots-tui/src/view/footer.rs:56
- .skilled/crates/bots-tui/src/view/panes.rs:1089
- .skilled/crates/bots-tui/src/view/banner.rs:5
- .skilled/crates/bots-tui/README.md:93
- specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:70
- specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md:108
- https://code.claude.com/docs/en/interactive-mode.md
- https://code.claude.com/docs/en/keybindings.md
- https://code.claude.com/docs/en/terminal-config.md
- https://code.claude.com/docs/en/accessibility.md
- https://code.claude.com/docs/en/fullscreen.md
- https://code.claude.com/docs/en/statusline.md
- https://code.claude.com/docs/en/env-vars.md

## Assessment

- New information ratio: 0.89
- Findings: 28. 23 fully new, 4 partially new (findings 9, 10, 22 and 28 extend rows or facts from iterations 2 and 3), 1 redundant (finding 2 restates the approved key map).
- Questions addressed: questions 4 and 6.
- Questions answered: questions 4 and 6.

## Reflection

- What worked and why: reading the Ctrl+C rows of every context side by side showed that the screen already has a two-step exit by accident, with no hint. No single context shows that, because each row is correct on its own.
- What did not work and why: the Claude Code pages describe keys and settings, not screens, so the too-small case and the width rules had nothing to be compared with. The env-vars page did not settle the no-colour question.
- What I would do differently: read the rejected-keys table of the delta before the Claude Code pages. Two candidate rows fell to recorded rejections that the table would have shown at once.

## Recommended Next Focus

Work question 5, which no iteration has covered: Claude Code's status line, spinners and progress text, transcript and tool-call rendering against our header, tabs, banner and the activity and chat panes. Read `src/view/header.rs`, `src/view/banner.rs`, `src/view/tabs.rs` and the activity and chat drawing in `src/view/panes.rs`, with the statusline, fullscreen and interactive-mode pages. Hold any spinner to the rule in finding 22: static under `--mono` and `--ascii`. Then finish the synthesis: rank and renumber the table from UI-01 in order of value against cost.
