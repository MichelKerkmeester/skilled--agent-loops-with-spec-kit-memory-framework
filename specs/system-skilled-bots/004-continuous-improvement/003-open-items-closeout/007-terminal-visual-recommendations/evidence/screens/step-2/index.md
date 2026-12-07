# Step 2 screens: the Activity fold, the compact bots column and every defined bot

Real frames of the release binary at commit `775d76dc1a2`, taken with the child's capture
harness (`scratch/capture/capture.sh --set step-2 --no-window`; shots 01 and 06 rerun with
`--only`, because the first 01 run timed out before the Activity tab drew and the first 06 run
sent its keys before the list landed). Each shot ran in its own private tmux server against the
crate's fake CLI and was rendered to PNG in SF Mono. The `.txt` beside each PNG is the same frame
as text.

| Shot | Size | What it shows |
|---|---|---|
| `emulated/01-activity-132x30.png` | 132x30 | The full bots column with names, the list and the detail pane |
| `emulated/02-activity-107x30.png` | 107x30 | The compact column, one tile and glyph per bot in attention order, with the detail pane still beside the list |
| `emulated/05-activity-120x30.png` | 120x30 | The compact column at a common laptop width |
| `emulated/03-activity-100x30.png` | 100x30 | No column: the list and the detail pane as before |
| `emulated/04-activity-80x24.png` | 80x24 | The list outgrows the pane, so Scheduled, Done, Stopped and Recurring fold to one line each |
| `emulated/06-activity-80x24-heading.png` | 80x24 | The selection on the Scheduled heading opens its group |

The fake CLI's status payload carries no `checkout` field, so the never-run bot is not in these
frames; `tests/panes/column.rs` and the gallery's `sidebar` state `a bot that never ran` draw it.
At 107 columns the Activity title is cut with an ellipsis, because the compact column takes seven
columns from the list.
