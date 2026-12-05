# Step 1 screens: direction B and the polish pass

Real frames of the release binary at commit `75b3b13a07b`, taken with the child's capture
harness (`scratch/capture/capture.sh --set step-1 --no-window`). Each shot ran in its own
private tmux server against the crate's fake CLI and was rendered to PNG in SF Mono. The `.txt`
beside each PNG is the same frame as text.

| Shot | Size | What it shows |
|---|---|---|
| `emulated/01-activity-132x30.png` | 132x30 | Bots pane, Activity list and detail pane, three ruled panes one column apart |
| `emulated/02-activity-107x30.png` | 107x30 | Activity list and detail pane, counts on the Activity title, the bot and its state on the detail title |
| `emulated/03-activity-100x30.png` | 100x30 | The narrowest width the detail pane draws at |
| `emulated/04-activity-80x24.png` | 80x24 | The list alone in one ruled pane between the tab strip and the status bar |
| `emulated/05-inbox-100x30.png` | 100x30 | Inbox list and the ask block filled inside the detail pane's rule |
| `emulated/06-chat-80x24.png` | 80x24 | Plain transcript on the page and the composer between its two rules |
