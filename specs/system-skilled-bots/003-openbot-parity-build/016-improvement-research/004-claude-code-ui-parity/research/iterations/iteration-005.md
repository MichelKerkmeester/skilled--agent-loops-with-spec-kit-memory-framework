# Iteration 5: Status line, progress text, transcript and tool-call rendering (question 5), and the final ranking

## Focus

The state summary says all six questions are resolved and gives no next focus. The record says otherwise: iterations 1 to 4 answered five questions, iteration 4 deferred question 5, and `research.md` section 5 read "Not yet researched". So this iteration works question 5, the lowest-coverage area: Claude Code's status line, spinners and progress text, transcript and tool-call rendering against our header, tabs, banner and the activity and chat panes. It then finishes the synthesis: the Recommendations table is ranked by value against cost and renumbered from UI-01.

## Actions Taken

1. Read the config, the state log, the strategy and `research.md` in full.
2. Read `src/view/header.rs`, `src/view/banner.rs` and `src/view/tabs.rs` whole, and the status row, activity row, chat title, chat line and composer code in `src/view/footer.rs` and `src/view/panes.rs`.
3. Read the chat window, the scroll field, the tick, the terminal modes and the activity row model in `src/state.rs`, `src/event.rs`, `src/terminal.rs` and `src/model.rs`.
4. Downloaded six public Claude Code doc pages with curl and grepped them: statusline, interactive-mode, fullscreen, terminal-config, settings and accessibility.
5. Rewrote section 5 of `research.md`, added five rows and re-ranked the table to 32 rows.

## Findings

1. **The header is a fixed line, where Claude Code has a bar the user fills.** Ours draws the bot count and the index age on the left and a stale or failed flag on the right. [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:83] [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:87] Claude Code's status line is a bar at the bottom that runs a script the user configures and prints what it returns, on one or more lines, with colour. [SOURCE: https://code.claude.com/docs/en/statusline.md] A user script is not a pattern to mirror here: it runs a shell command on every refresh, and our header has one reader and one job.

2. **Our status row is blank unless something failed.** The frame always reserves one status row. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:59] It draws the first line of the newest error and nothing else. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:75] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:109] Claude Code uses its bottom bar for a standing, at-a-glance read of the session. [SOURCE: https://code.claude.com/docs/en/statusline.md] The gap is small, because the header and the banner already carry the counts, but the row is free on every tab.

3. **Both refresh without a key, on different triggers.** Claude Code updates the bar on events, batches fast changes over 300 ms and takes an optional timer for time-based text. [SOURCE: https://code.claude.com/docs/en/statusline.md] Ours ticks once a second and the tick drives the reads. [SOURCE: .skilled/crates/bots-tui/src/event.rs:27] [SOURCE: .skilled/crates/bots-tui/src/state.rs:635] A one-second tick is enough to drive a counter with no new timer.

4. **Progress is a static word with no sense of time.** A send in flight adds "sending" to the chat title and draws one working line under the newest human message. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1088] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1220] The send state holds the text only, with no start time. [SOURCE: .skilled/crates/bots-tui/src/state.rs:198] A working row on Activity prints "now" in its time column instead of an age. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:555] Claude Code shows a spinner while it works, with a one-line tip under it. [SOURCE: https://code.claude.com/docs/en/settings.md] The spinner has its own colour token and an animated gradient. [SOURCE: https://code.claude.com/docs/en/terminal-config.md] A setting reduces or removes the animation, and screen reader mode draws progress as static text. [SOURCE: https://code.claude.com/docs/en/accessibility.md] The pages read do not say whether the spinner line shows elapsed time, so that is UNKNOWN. The target below, an elapsed count, is our own way to show liveness with no animation. It keeps the rule from iteration 4 that nothing moves under `--mono` and `--ascii`, because a count is text.

5. **Scrolling up gives no sign of what is below.** The chat window scrolls by display lines counted from the bottom. [SOURCE: .skilled/crates/bots-tui/src/state.rs:196] When messages are cut off above, a marker at the top counts them. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1194] The line kinds hold no marker for messages below the window. [SOURCE: .skilled/crates/bots-tui/src/state.rs:502] A send returns the window to the bottom. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1434] Claude Code pauses auto-follow when the reader scrolls up, floats a marker with a count of new messages over the bottom edge, and shortens that marker on a narrow terminal. [SOURCE: https://code.claude.com/docs/en/fullscreen.md] What our window does when a read lands while it is scrolled up is handled at one branch whose body this iteration did not read, so whether the view holds its place is UNKNOWN. [SOURCE: .skilled/crates/bots-tui/src/state.rs:731] Reading that branch would settle it.

6. **We render no tool call, because the screen is given none.** A transcript line is a label, a line of text, the working line, a note or a blank. [SOURCE: .skilled/crates/bots-tui/src/state.rs:502] A bot message's state is read from the first words of its text. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1148] The Activity detail column draws six fields and no step. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:610] The activity row the screen receives has no step field. [SOURCE: .skilled/crates/bots-tui/src/model.rs:80] Claude Code folds tool calls into one-line summaries, expands one on a click, and has a transcript viewer that shows tool use in detail with a time and a model on each assistant message. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] [SOURCE: https://code.claude.com/docs/en/fullscreen.md] The pattern worth taking is the one-line summary per step. It needs the status verb to send a run's steps, so the work is larger than the crate.

7. **The message label already matches.** Each label carries the sender, the bot and a UTC clock time. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1134] Claude Code's viewer puts a time on each assistant message. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md] No row is needed.

8. **The terminal tab says nothing about our state.** The terminal guard sets four modes, raw input, the alternate screen, bracketed paste and the hidden cursor, and none sets a title. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:43] A grep of `terminal.rs`, `app.rs`, `event.rs` and `lib.rs` for a title escape found none. The other source files were not searched. Claude Code puts a status glyph in front of the tab title, or reports working, waiting or done through a terminal protocol where the terminal supports one. [SOURCE: https://code.claude.com/docs/en/terminal-config.md] With the bell of the earlier row, a title mark covers the case of a screen in a background tab.

9. **The banner and the tab bar need no change.** The banner counts open items and is not drawn while a panel is open. [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:53] Claude Code hides its status line the same way during the help menu and a permission prompt. [SOURCE: https://code.claude.com/docs/en/statusline.md] The active tab is marked by brackets as well as reverse video. [SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:28] The pages read describe no tab bar in Claude Code, so there is nothing to mirror.

10. **A narrow header may overdraw itself.** The title and the flag are drawn into the same row, left and right aligned, with no clip call. [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:101] [INFERENCE: based on the two render calls sharing one area, a flag can cover the end of the title on a narrow frame] This was not run. Claude Code cuts a status line that is too wide with a mark. [SOURCE: https://code.claude.com/docs/en/statusline.md] A frame test at 24 columns with a stale flag would confirm it. No row is added on an unconfirmed reading.

11. **The table is final: 32 rows, ranked.** Five rows come from this question. The order is High value at small cost first, then High at medium cost, Medium at small, Medium at medium, Low at small, Medium at large and Low at medium. Inside a band a row that others depend on goes first, so the caret leads. [INFERENCE: based on the Value and Cost cells of all 32 rows and the dependencies their plan seeds name]

## Questions Answered

- How do Claude Code's status line, spinners and progress text, transcript and tool-call rendering compare with our header, tabs, banner and activity and chat panes?

## Questions Remaining

None of the six. Four narrower points stay UNKNOWN and are named where they arise: digit-to-pick in Claude Code, whether Ctrl+J reaches our screen as its own key, whether Claude Code honours `NO_COLOR`, and what our chat window does when a read lands while it is scrolled up.

## Ruled Out

- A status line script the user configures. It runs a shell command on each refresh, and the header has one job.
- An animated spinner or a shimmer. Nothing on the screen moves today, and a count shows liveness under every flag.
- A tip line under the working line. The two footer lines already teach the keys.
- A separate transcript viewer with search and jump-to-prompt keys. The conversation is a file the detail column already names, and the viewer would add a context and at least six keys.
- Click to expand a folded line. The screen reads no mouse event.

## Dead Ends

- The pages read do not say whether the spinner line carries elapsed time or a token count. More grepping of the same six pages will not settle it.
- The pages read describe no tab bar and no fixed header, so our tabs and header title have nothing to be compared with.

## Edge Cases

- Ambiguous input: the dispatch gave no focus. Selected the one question no iteration had worked, as iteration 4 recommended. No alternative was deferred.
- Contradictory evidence: the strategy ticks question 5 and the state summary counts six of six answered, while the answered list holds five and no iteration record names question 5. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/deep-research-strategy.md:67] The iteration records are the better evidence, so the question was treated as open. This record now answers it.
- Missing dependencies: no WebFetch tool in this run. The pages were downloaded with curl from the same public URLs.
- Partial success: none.

## Sources Consulted

- .skilled/crates/bots-tui/src/view/header.rs:83, :87, :101
- .skilled/crates/bots-tui/src/view/banner.rs:53
- .skilled/crates/bots-tui/src/view/tabs.rs:28
- .skilled/crates/bots-tui/src/view/footer.rs:75, :109
- .skilled/crates/bots-tui/src/view/mod.rs:59
- .skilled/crates/bots-tui/src/view/panes.rs:555, :610, :1088, :1134, :1148, :1194, :1220
- .skilled/crates/bots-tui/src/state.rs:196, :198, :502, :635, :731, :1434
- .skilled/crates/bots-tui/src/event.rs:27
- .skilled/crates/bots-tui/src/terminal.rs:43
- .skilled/crates/bots-tui/src/model.rs:80
- https://code.claude.com/docs/en/statusline.md
- https://code.claude.com/docs/en/interactive-mode.md
- https://code.claude.com/docs/en/fullscreen.md
- https://code.claude.com/docs/en/terminal-config.md
- https://code.claude.com/docs/en/settings.md
- https://code.claude.com/docs/en/accessibility.md

## Assessment

- New information ratio: 0.86
- Questions addressed: question 5
- Questions answered: question 5
- Eight findings are new and three are partly new, since the tick, the label and the ranking build on earlier iterations.

## Reflection

- What worked and why: reading the line kinds of the transcript beside the activity row model showed that tool-call rendering is a data gap and not a drawing gap. The view alone would have suggested a drawing task.
- What did not work and why: the docs describe the spinner through its settings, not its content, so the progress text itself could not be compared.
- What I would do differently: read the scrolled-up branch of the fetch handler before writing the scroll finding, which would have removed one UNKNOWN.

## Recommended Next Focus

The run ends here at its fifth iteration. For the plan that follows: confirm the four UNKNOWN points above with one test each, and take the operator's choices that the table depends on, which are the slash key in the 009 delta, the standing-grant gate in 013 and the scroll keys the 001 overlay needs.
