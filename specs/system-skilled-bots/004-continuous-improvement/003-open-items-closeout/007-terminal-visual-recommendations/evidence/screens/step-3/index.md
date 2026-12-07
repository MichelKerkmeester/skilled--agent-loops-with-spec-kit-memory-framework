# Step 3 screens: markdown structure in a chat reply

Real frames of the release binary at commit `6045d0e01d4`, taken with the child's capture
harness (`scratch/capture/capture.sh --set step-3 --no-window`; shots 01 and 02 rerun with
`--only` after the chat payload was renamed to the bot the screen opens on). Each shot ran in its
own private tmux server against the crate's fake CLI and was rendered to PNG in SF Mono. The
`.txt` beside each PNG is the same frame as text.

| Shot | Size | What it shows |
|---|---|---|
| `emulated/01-chat-blocks-132x30.png` | 132x30 | A reply with a table aligned under a bold header and a rule, a quote behind a bar, two task items with their marks and a thematic break as a rule |
| `emulated/02-chat-blocks-80x24.png` | 80x24 | The same reply on a small terminal |
| `emulated/03-activity-107x30.png` | 107x30 | The Activity list beside the compact column after step 3 |
| `emulated/04-activity-80x24.png` | 80x24 | The folded Activity list after step 3 |

The fake CLI's activity payload carries no `reason` and its bots no unseen run, so the reason
line and the bold fresh done row are not in these frames; the gallery's `activity_row` states
`failed with a reason` and `done, not yet seen` draw them. `--no-motion` changes no still frame.

At 80x24 the reply is taller than the pane, so the frame shows it from its start and its last
line needs a scroll. That is how a long reply has drawn since before this change.
