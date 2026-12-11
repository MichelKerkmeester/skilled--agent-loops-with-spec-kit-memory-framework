# Coverage scenario runs: bots terminal app, live tmux

Run on 2026-12-11 against `.skilled/skills/system-skilled-bots/runtime/bots-tui/target/debug/bots-ui`. Throwaway paths are shown as `<tmp>`. Every frame below is `tmux capture-pane -p` output from a detached session, with the trailing padding spaces inside a frame trimmed and nothing else changed.

**World, both scenarios.** `<tmp>/repo` is a fresh `git init` holding `bots/config.json` (`{"identity": "acme/widget"}`) and one bot, `bots/manual-ok/BOT.md`, copied verbatim from `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/bots/manual-ok/BOT.md`. The task named `bots/alpha` and the fixtures carry no `alpha` folder, so the nearest manual-trigger fixture was copied under its own id. `SKILLED_BOTS_STATE_ROOT` pointed at a second `mktemp` directory, empty at launch.

| Scenario | What it proves | Verdict |
| --- | --- | --- |
| A | A failed status read draws the read error on Activity, Inbox and Routines, and Chat never claims an empty repository | PASS |
| B | The footer keeps `Enter send`, `? every key` and `Ctrl+D exit` at 120x40, 60x20 and 40x20, and the empty Inbox drops `Enter open` and `↑↓ select` | PASS |

## A. A failed status read reaches every tab

**Launch.** 120 columns by 40 rows, `--skilled-tree /nonexistent-tree`, three seconds to settle.

```bash
tmux new-session -d -x 120 -y 40 -s tui-a \
  "env TERM=xterm-256color SKILLED_BOTS_STATE_ROOT=<tmp>/state \
   <bin> --repo <tmp>/repo --skilled-tree /nonexistent-tree"
sleep 3
tmux capture-pane -p -t tui-a
```

**Keys, in order.** `M-4` was not pressed first. The screen opens on Chat, so the launch frame is the Chat capture. Then `M-1`, `M-2`, `M-3`, `M-4` (Alt+1 to Alt+4), each followed by 1.2 s and one capture. Two `C-d` presses closed the session.

```text
tmux send-keys -t tui-a M-1 ; sleep 1.2 ; tmux capture-pane -p -t tui-a
tmux send-keys -t tui-a M-2 ; sleep 1.2 ; tmux capture-pane -p -t tui-a
tmux send-keys -t tui-a M-3 ; sleep 1.2 ; tmux capture-pane -p -t tui-a
tmux send-keys -t tui-a M-4 ; sleep 1.2 ; tmux capture-pane -p -t tui-a
tmux send-keys -t tui-a C-d ; tmux send-keys -t tui-a C-d
```

**Launch frame, Chat tab.** Row 1 carries `status failed`, row 18 carries the read's error, and no tab body claims an empty repository.

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                        status failed
                          bots: status --json exited 1: node:internal/modules/cjs/loader:1607
                                         Alt+1 2 3      Activity Inbox Routines
                                         ?              every key
                                         Esc /          command menu
                                         click          any tab, row, button
 Alt+1..4 tabs  ↑↓ scroll  ? help  Ctrl+D exit    ✗ bots: status --json exited 1: node:internal/modules/cjs/loader:1607
```

**Alt+1, Activity.**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                        status failed
 ╭────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
 │ No rows yet. The last read failed.                                                                                 │
 │ bots: status --json exited 1:                                                                                      │
 │ node:internal/modules/cjs/loader:1607                                                                              │
 Alt+1..4 tabs  ↑↓ select  ? help  Ctrl+D exit    ✗ bots: status --json exited 1: node:internal/modules/cjs/loader:1607
```

**Alt+2, Inbox.**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                        status failed
 ╭────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
 │ No rows yet. The last read failed.                                                                                 │
 │ bots: status --json exited 1:                                                                                      │
 │ node:internal/modules/cjs/loader:1607                                                                              │
 Enter open  Alt+1..4 tabs  ? help  Ctrl+D exit   ✗ bots: status --json exited 1: node:internal/modules/cjs/loader:1607
```

**Alt+3, Routines.**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                        status failed
 ╭────────────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
 │ No rows yet. The last read failed.                                                                                 │
 │ bots: status --json exited 1:                                                                                      │
 │ node:internal/modules/cjs/loader:1607                                                                              │
 Alt+1..4 tabs  ↑↓ select  ? help  Ctrl+D exit    ✗ bots: status --json exited 1: node:internal/modules/cjs/loader:1607
```

**Alt+4, Chat.**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                        status failed
                          bots: status --json exited 1: node:internal/modules/cjs/loader:1607
                                         Alt+1 2 3      Activity Inbox Routines
                                         ?              every key
                                         Esc /          command menu
                                         click          any tab, row, button
 Alt+1..4 tabs  ↑↓ scroll  ? help  Ctrl+D exit    ✗ bots: status --json exited 1: node:internal/modules/cjs/loader:1607
```

**Checks.**

- Activity, Inbox and Routines each draw `No rows yet. The last read failed.` with the error under it. None of the three frames carries a `Loading` line, checked with `grep -n Loading` over all four captures, no match.
- The Chat frame does not carry `No bots in this repository yet.`, checked with `grep -n` over all four captures, no match. It draws the same read error instead, so a failed read is not reported as an empty repository.
- **Verdict: PASS.**

**Exit.** The first `C-d` drew `Second Ctrl+D quits` on the status bar and the second closed the session, `tmux has-session -t tui-a` then exits 1.

## B. The footer keeps its keys at 120, 60 and 40 columns

**Launch.** Same world, the real Skilled tree, 120 by 40.

```bash
tmux new-session -d -x 120 -y 40 -s tui-b \
  "env TERM=xterm-256color SKILLED_BOTS_STATE_ROOT=<tmp>/state \
   <bin> --repo <tmp>/repo --skilled-tree <repo root>"
sleep 3
```

**Keys, in order.** Capture on Chat at 120x40, then `resize-window` to 60x20 and to 40x20 with a capture after each, then back to 120x40, then `M-2` (Alt+2) for the empty Inbox. Two `C-d` presses closed the session.

```text
tmux resize-window -t tui-b -x 120 -y 40 ; tmux capture-pane -p -t tui-b
tmux resize-window -t tui-b -x 60  -y 20 ; sleep 1.5 ; tmux capture-pane -p -t tui-b
tmux resize-window -t tui-b -x 40  -y 20 ; sleep 1.5 ; tmux capture-pane -p -t tui-b
tmux resize-window -t tui-b -x 120 -y 40 ; sleep 1.2 ; tmux send-keys -t tui-b M-2
sleep 1.5 ; tmux capture-pane -p -t tui-b
tmux send-keys -t tui-b C-d ; tmux send-keys -t tui-b C-d
```

**Chat at 120x40.** `tmux display -p '#{window_width}x#{window_height}'` reads `120x40`. Last row, 69 columns:

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                          read 2s ago
      │   ╭─ manual-ok ─────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯   Message manual-ok                                                                                   │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     0 messages  ·  Enter send  Ctrl+J new line  Esc leave
 Enter send   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit
```

**Chat at 60x20.** `actual=60x20`. Last row, 48 columns:

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat
                  manual-ok · 1 bot ready
                         No run yet
           type + Enter   send to manual-ok
           Alt+1 2 3      Activity Inbox Routines
           ?              every key
           Esc /          command menu
           click          any tab, row, button
   ╭─ manual-ok ────────────────────────────────────────╮
   │ ❯   Message manual-ok                              │
   ╰────────────────────────────────────────────────────╯
     0 messages
 Enter send  Esc leave  ? every key  Ctrl+D exit
```

**Chat at 40x20.** `actual=40x20`. Last row, 37 columns:

```text
 1  2  3  4 Chat            read 3s ago
   manual-ok · 0 messages
                 ? help
   ╭─ manual-ok ────────────────────╮
   │ ❯   Message manual-ok          │
   ╰────────────────────────────────╯
     0 messages
 Enter send  ? every key  Ctrl+D exit
```

**Inbox, empty, at 120x40.** `actual=120x40`. Last row, 50 columns:

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                          read 1s ago
   M ○│ │ Nothing needs you
      │ │ A bot that needs an answer appears here.
 Alt+1..4 tabs   / commands   ? help   Ctrl+D exit
```

**Checks.**

- `Enter send` is on the last row at all three widths.
- `Ctrl+D exit` is on the last row at all three widths.
- `? every key` is last row at all three widths, so it is kept at 40x20 where `Esc leave` is already gone. The rule holds in both directions, the help key never leaves before the typing exit key.
- `Esc leave` is on the last row at 120x40 and 60x20, and gone at 40x20. Only the last width forces a choice, and it drops `Esc leave` first.
- The empty Inbox last row carries neither `Enter open` nor `↑↓ select`.
- **Verdict: PASS.**

**Exit.** As in A, one `C-d` drew `Second Ctrl+D quits` beside the keys and the second closed the session, `tmux has-session -t tui-b` then exits 1.

## What the two runs also showed

- On the Chat tab with a failed status read, the composer hint and the welcome heading are gone. Only the error line stands where the heading would be, so no pane in either scenario drew a welcome that claims an empty repository.
- All three data panes report the status read's own failure (`bots: status --json exited 1`) rather than a per pane verb failure, and the header reads `status failed`. One read feeds the three panes, and the message names it.
- The errored Inbox still carries `Enter open` on its last row, because the suppression keys off the empty pane state and an unknown pane is not empty. That is outside this scenario's pass condition and is recorded here as an observation, not a verdict.
- Width cost the Chat frame more than the keys. At 60x20 the header dropped `read 2s ago`, and at 40x20 the tab row folded to ` 1  2  3  4 Chat            read 3s ago`, the welcome block folded to the single line `? help`, and the composer meta row lost its inline `Enter send  Ctrl+J new line  Esc leave` hint. The footer kept its three keys at every width.
