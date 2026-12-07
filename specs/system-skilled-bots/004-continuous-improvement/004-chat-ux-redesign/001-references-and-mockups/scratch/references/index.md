# References for the chat redesign

This folder holds what the mockups were drawn from: Claude Code as captured in a tmux pane, Warp's terminal UI as read in its source, and today's bots chat as captured from the release binary on the stub. Nothing from either product was copied. Every row below is a pattern studied and redrawn in this project's own values.

## Claude Code captures

Claude Code v2.1.337 ran in a 132x30 tmux pane in an empty scratch folder, and `tmux capture-pane -e -p` saved each state with its colours. A scan for account names, keys and tokens found none.

| File | State |
|------|-------|
| `claude-code/01-empty-input.ans` | Empty input between two rules, the mode hint under it |
| `claude-code/02-typed-draft.ans` | A typed draft in the input |
| `claude-code/03-slash-menu.ans` | The `/` menu: name column, description column, a `❯` on the selected row |
| `claude-code/04-working-spinner.ans` | The working line: spinner glyph, a verb, elapsed time and effort, `esc to interrupt` in the hint row |
| `claude-code/05-finished-reply.ans` | A finished reply: your line on a grey band, the reply behind a `⏺` gutter, a done line with the time taken |
| `claude-code/06-streaming.ans` | A reply while it streams |
| `claude-code/07-long-reply-done.ans` | A long reply once done |
| `claude-code/08-long-reply-80x24.ans` | The same pane resized to 80x24 |

Patterns taken from these, as patterns only:

| Pattern | Where it shows | Licence |
|---------|----------------|---------|
| Your line on a full-width grey band, no box around the transcript | `05-finished-reply.ans`, row 7, and `04-working-spinner.ans`, row 18 | Proprietary, pattern only |
| A one-cell gutter mark for the reply, its text indented two cells | `05-finished-reply.ans`, rows 9 to 14 | Proprietary, pattern only |
| A working line above the input: moving glyph, a verb, elapsed seconds, a sub-line under it | `04-working-spinner.ans`, rows 23 and 24 | Proprietary, pattern only |
| The input as one row between two rules, a hint row under it | `01-empty-input.ans`, rows 26 to 30 | Proprietary, pattern only |
| A done line after each reply with the time it took | `05-finished-reply.ans`, row 16 | Proprietary, pattern only |
| A command menu above the input in two columns, the selected row marked | `03-slash-menu.ans`, rows 21 to 25 | Proprietary, pattern only |

## Warp patterns

Read from the clone at `MEGA/Development/Skilled/specs/system-skilled-bots/context/warp-master`. `crates/warp_tui` takes the workspace licence, `AGPL-3.0-only` (`crates/warp_tui/Cargo.toml:7`, root `Cargo.toml:27`). Only `crates/warpui` and `crates/warpui_core` are MIT, under the root `LICENSE-MIT`. Every row below comes from `warp_tui`. The spinner frame time, the menu row cap and the input row cap were checked against the source. The other rows are as a read-only study agent reported them, with their lines named.

| Pattern | File and lines | Licence |
|---------|----------------|---------|
| The input in a bordered box, one cell of side padding and one padding row inside each border | `crates/warp_tui/src/terminal_session_view.rs:460-469`, `:2832-2852` | AGPL-3.0, pattern only |
| The input grows to six text rows, then scrolls inside a box capped at ten | `crates/warp_tui/src/terminal_session_view.rs:186-188` (checked) | AGPL-3.0, pattern only |
| An accent prompt glyph in its own column, one cell before the text | `crates/warp_tui/src/input/view.rs:687-705` | AGPL-3.0, pattern only |
| The placeholder drawn one cell after the cursor, so the cursor never hides its first letter | `crates/warp_tui/src/input/view.rs:595-608` | AGPL-3.0, pattern only |
| Your message on a full-width accent tint, with a bold prompt glyph on its first line | `crates/warp_tui/src/agent_block_sections.rs:27-75`, `src/tui_builder.rs:269-283` | AGPL-3.0, pattern only |
| One blank row above every block and between its sections | `crates/warp_tui/src/transcript_view.rs:42-47`, `src/agent_block.rs:1936-1951` | AGPL-3.0, pattern only |
| The reply carries no band, glyph or indent; the blank rows and your band set it apart | `crates/warp_tui/src/agent_block.rs:1741-1758` | AGPL-3.0, pattern only |
| Tool rows as a state glyph and a label, dim while in flight | `crates/warp_tui/src/agent_block_sections.rs:79-118` | AGPL-3.0, pattern only |
| A spinner of four dot glyphs at 80 ms a frame, resting on one glyph when done | `crates/warp_tui/src/warping_indicator.rs:28-73` (checked) | AGPL-3.0, pattern only |
| The working row between the transcript and the input: spinner, label, elapsed seconds, the stop key | `crates/warp_tui/src/warping_indicator.rs:83-130` | AGPL-3.0, pattern only |
| One clock drives the spinner, the label shimmer and the counter, so they move together | `crates/warp_tui/src/warping_indicator.rs:90-92` | AGPL-3.0, pattern only |
| A one-row status line of fields joined by bullets and pipes | `crates/warp_tui/src/terminal_session_view/statusline.rs:124-190` | AGPL-3.0, pattern only |
| The command menu shows at most ten rows, with an arrow row when more are hidden | `crates/warp_tui/src/inline_menu.rs:44` (checked), `:1189-1228` | AGPL-3.0, pattern only |
| The selected menu row as a solid accent fill with bold text, no marker glyph | `crates/warp_tui/src/tui_builder.rs:235-250` | AGPL-3.0, pattern only |

The Q150 index in `003-open-items-closeout/007-terminal-visual-recommendations/scratch/q150/index.md` lists the earlier Warp rows on fills and inks. They still apply and are not repeated here.

## Today's chat

`today/` holds the bots chat as the release binary draws it at the head this packet started from (`run-meta.txt`). The frames came from a copy of the 008 capture harness in `today/harness/`, with a shot list of the chat states only. Empty, rows, typing and loading are each drawn at 132x30 and 80x24.
