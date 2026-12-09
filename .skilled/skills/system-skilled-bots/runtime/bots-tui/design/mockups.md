---
title: "Design: Terminal screen mockups"
description: "One ASCII frame per screen state at 80x24 and 120x40, drawn from the runtime's own JSON, so the shell, the panes and the overlays are fixed before any Rust is written."
trigger_phrases:
  - "terminal screen mockups"
  - "bots ui mockups"
  - "80x24 120x40 frames"
importance_tier: "important"
contextType: "implementation"
version: 1.0.0.0
---

# Terminal screen mockups

Every frame below is a state the screen can be in, drawn at the two sizes the packet fixes. A frame is a contract: the shell, the panes and the overlays are settled here, so a later phase draws cells rather than deciding layout.

The frames are ours. openhuman's client is the design reference and is GPL-3.0-only, so no frame reproduces its text or its code. Each section names the file and line range whose shape it follows. [SOURCE: specs/system-skilled-bots/context/openhuman-main/LICENSE:1-2]

---

## 1. THE FRAME GRAMMAR

| Row | 80x24 | 120x40 | Content |
|-----|-------|--------|---------|
| 1 | 1 | 1 | Tab strip: the brand, the four tabs with the open count on Inbox and the runs ended since last seen on Activity, then a flag, the count waiting elsewhere or the read age at its right |
| 2 | 2-23 | 2-39 | Body band, 22 rows at 80x24 and 38 at 120x40: the pane inside it, or the overlay panel over it |
| 3 | 2 | 2 | Pane top rule, the title drawn into it |
| 4 | 3-22 | 3-38 | Pane text, 20 rows at 80x24 and 36 at 120x40 |
| 5 | 23 | 39 | Pane bottom rule |
| 6 | 24 | 40 | Status bar left: the bound keys of the current context, the selected row's action first |
| 7 | 24 | 40 | Status bar right: one status line, the exit hint, a toast, the newest failure, a flag the strip could not hold or a finished run, and blank when none stands |

The body is 22 rows at 80x24 and 38 rows at 120x40, and the pane's own rule takes two of them, so a list draws 20 lines at 80x24 and 36 at 120x40, which is what `body_rows()` gives. A list body splits once the main region is `DETAIL_FROM`, 98 columns, wide: the list and the detail of the selected row each take half the region, one column apart, and beside the bots column the list keeps its fixed width and the detail takes the rest. A narrower list docks four lines of the same detail inside its own pane when the body has rows to spare. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/pane.rs:120-127] The split is the one openhuman draws for its transcript and composer, narrowed to a list and a detail pane. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:20-40]

One status bar row holds the keys at its left and one status line at its right, because the packet requires every bound key to be drawn in the frame that binds it and the bar is the one row the frame gives it. The keys are generated from the key table in context order, so a key with no label cannot be bound and the selected row's action leads the line. A key that does not fit is dropped whole by priority rather than wrapped, and the bar narrows its three-column gap to two before it drops one. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs:129-194]

At 80 columns a list tab draws `Enter answer` on a row that needs you, or `Enter open` on the inbox, then `Alt+1..4 tabs`, `↑↓ select`, `/ commands`, `? help` and `Ctrl+D exit`, and the Chat tab draws `↑↓ scroll` and `Enter type` in their place. Once a status line stands at the right end the keys give it the room, so with the same failure line the row keeps `Enter answer` and `Ctrl+D exit` at 80 columns and three more keys at 120x40. The answer keys appear only in the overlay contexts, where they are bound. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs:247-261]

Trailing blanks are trimmed in this document. Each frame is exactly 24, 40 or 7 lines, and its longest line is at most its width, so a reader can check the height and the ceiling without counting spaces.

---

## 2. THE STATE INDEX

| # | State | Components in the frame | What the frame settles |
|---|-------|-------------------------|------------------------|
| 1 | Shell, Activity tab, rows | Tab strip, activity, status bar | The seven groups in order, one glyph per group, the detail column at 120. The list is 17 lines against a 20-line page at 80x24, so that frame folds the four quiet groups to their headings and the 120x40 frame opens all seven |
| 2 | Shell, Inbox tab, open and expired items | Tab strip, inbox, status bar | An open item and an expired item side by side, the expired row with no glyph, `Enter open` in the status bar |
| 3 | Shell, Routines tab, rows | Tab strip, routines, status bar | The four-part sentence on two lines, the state line under it |
| 4 | Activity, loading | Activity | The first read, before any row exists |
| 5 | Activity, empty | Activity, detail column | The empty message, and the detail column with no selection |
| 6 | Activity, stale with the rows kept | Tab strip, activity, status bar | The pane title's `stale 2m`, the kept rows, the stderr line |
| 7 | Activity, error with no rows | Tab strip, activity, status bar | The stderr line in the body, no rows |
| 8 | Inbox, loading | Inbox | The first read of the inbox, before any item exists |
| 9 | Inbox, empty, banner hidden | Tab strip, inbox, status bar | The empty message in the pane, the Inbox tab with no count, and the status bar holding only the keys |
| 10 | Inbox, stale with the rows kept | Tab strip, inbox, status bar | The kept items, the pane title's `stale 2m`, the stderr line |
| 11 | Inbox, error with no rows | Tab strip, inbox, status bar | The stderr line in the body, no items |
| 12 | Routines, loading | Routines | The first read of the routines, before any routine exists |
| 13 | Routines, empty | Routines | The empty message that says what a routine is |
| 14 | Routines, stale with the rows kept | Tab strip, routines, status bar | The kept routines, the pane title's `stale 2m`, the stderr line |
| 15 | Routines, error with no rows | Tab strip, routines, status bar | The stderr line in the body, no routines |
| 16 | Header, status failed, rows kept | Tab strip, activity, status bar | `status failed` at the right of the tab strip, the rows kept, the stderr line |
| 17 | Decision overlay, idle | Decision overlay, status bar | The no-options shape: `t`, `n`, `y`, `Esc`, and no grant line |
| 18 | Decision overlay, typing | Decision overlay, status bar | The typed answer, the shortcuts paused, `Enter` and `Bksp` |
| 19 | Decision overlay, sending | Decision overlay, status bar | The in-flight lock: every answer key dimmed, `sending…` in the panel |
| 20 | Decision overlay, refused | Decision overlay, status bar | The refusal line, the keys unlocked |
| 21 | Decision overlay, gone | Decision overlay, status bar | The item closed under the overlay, every key but `Esc` and `Ctrl+C` disabled |
| 22 | Decision overlay, grant present | Decision overlay, status bar | The grant kind and rung drawn because the item carries them |
| 23 | Choice overlay, numbered options | Choice overlay, status bar | `1` to `9` pick, `n` denies, no `y` |
| 24 | Palette and help, filtered | Palette | The filter line, the commands it matches, the menu keys |
| 25 | Too-small screen, below 24 columns or 8 rows | Too-small screen | The one message drawn below 24 columns or 8 rows |
| 26 | Inbox, answered row | Tab strip, inbox, status bar | The answered row's outcome word in place of its state word and no `!` mark, kept until the next successful inbox read. The row is not counted as open, so the pane title and the Inbox tab count one open item |

---

## 3. THE FRAMES

Each section names the state, then draws it at 80x24 and at 120x40. The too-small screen is drawn at 30x7, a size below the 8-row floor. The message is 23 columns, so it fits whole at 23 columns.

<!-- Generated frame set for the 001 design packet. Every frame is exactly 80x24, 120x40 or 30x7 cells. -->

### Shell, Activity tab, rows

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Activity · 2 need you · 1 working · 1 failed ─────────────────────────────╮
 │ Needs you 2                                                                │
 │ ❯ ● hello                                                           2m ago │
 │     Ship the release?                                                      │
 │   ● digest                                                          9m ago │
 │     Which channel?                                                         │
 │                                                                            │
 │ Working 1                                                                  │
 │   ◑ nightly-report                                                     24s │
 │                                                                            │
 │ ▸ Scheduled 2                                                              │
 │ ▸ Done 1                                                                   │
 │ ▸ Stopped 1                                                                │
 │                                                                            │
 │ Failed 1                                                                   │
 │   ✗ nightly-report                                                  4m ago │
 │                                                                            │
 │ ▸ Recurring 2                                                              │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter answer   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Activity · 2 need you · 1 working · 1 failed ──────╮ ╭─ hello · 1 needs you ───────────────────────────────╮
  [H]●│ │ Needs you 2                                         │ │ Ship the release?                                   │
   D ●│ │ ❯ ● hello                                    2m ago │ │ Wants your approval · Alt+2 → inbox                 │
   N ◑│ │     Ship the release?                               │ │                                                     │
   A  │ │   ● digest                                   9m ago │ │ asked 2m ago · 21:12                                │
      │ │     Which channel?                                  │ │ by ada                                              │
      │ │                                                     │ │                                                     │
      │ │ Working 1                                           │ │ Activity 1                                          │
      │ │   ◑ nightly-report                              24s │ │   ✓ Done · 12m ago                                  │
      │ │                                                     │ │                                                     │
      │ │ Scheduled 2                                         │ │                                                     │
      │ │   ◌ digest                                    in 3h │ │                                                     │
      │ │   ◌ nightly-report                            in 4h │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Done 1                                              │ │                                                     │
      │ │   ✓ hello                                   12m ago │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Stopped 1                                           │ │                                                     │
      │ │   ⊘ archive                                  1h ago │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Failed 1                                            │ │                                                     │
      │ │   ✗ nightly-report                           4m ago │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Recurring 2                                         │ │                                                     │
      │ │   ↻ digest                                 every 6h │ │                                                     │
      │ │   ↻ nightly-report                      daily 02:00 │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
 Enter answer   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

### Shell, Inbox tab, open and expired items

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Inbox · 2 need you · 1 expired ───────────────────────────────────────────╮
 │ Permission needed 1                                                        │
 │ ❯ ● Ship the release?                                               2m ago │
 │     hello                                                                  │
 │ Waiting for you 1                                                          │
 │   ● Which channel?                                                  9m ago │
 │     digest                                                                 │
 │                                                                            │
 │ Expired 1                                                                  │
 │     Delete the old runs?                                            1d ago │
 │     archive                                                                │
 │                                                                            │
 │     Expired items stay listed and cannot be answered.                      │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Inbox · 2 need you · 1 expired ────────────────────╮ ╭─ hello · Wants your approval ───────────────────────╮
  [H]●│ │ Permission needed 1                                 │ │ Ship the release?                                   │
   D ●│ │ ❯ ● Ship the release?                        2m ago │ │                                                     │
   N ✗│ │     hello                                           │ │ asked 2m ago · 21:12                                │
   A  │ │ Waiting for you 1                                   │ │ expires in 23h · 26 Nov 21:12                       │
      │ │   ● Which channel?                           9m ago │ │                                                     │
      │ │     digest                                          │ │ Enter answers it.                                   │
      │ │                                                     │ │                                                     │
      │ │ Expired 1                                           │ │                                                     │
      │ │     Delete the old runs?                     1d ago │ │                                                     │
      │ │     archive                                         │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │     Expired items stay listed and cannot be         │ │                                                     │
      │ │     answered.                                       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

### Shell, Routines tab, rows

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Routines · 2 routines ────────────────────────────────────────────────────╮
 │ ❯ ✓ digest                                                        every 6h │
 │     tell · until the digest is sent                                        │
 │     next in 5d · 1 Dec 00:15                                               │
 │     enabled · last run completed                                           │
 │                                                                            │
 │   ✗ nightly-report                                             daily 02:00 │
 │     act · until the report is filed                                        │
 │     next in 5d · 1 Dec 02:00                                               │
 │     enabled · last run failed · 1 slot missed                              │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Routines · 2 routines ─────────────────────────────╮ ╭─ digest · every 6h ─────────────────────────────────╮
   H ●│ │ ❯ ✓ digest                                 every 6h │ │ the morning digest                                  │
  [D]●│ │     tell · until the digest is sent                 │ │                                                     │
   N ✗│ │     next in 5d · 1 Dec 00:15                        │ │ last run completed in 4d · 30 Nov 18:15             │
   A  │ │     enabled · last run completed                    │ │ last fire 30 Nov 18:15 · on time                    │
      │ │                                                     │ │                                                     │
      │ │   ✗ nightly-report                      daily 02:00 │ │                                                     │
      │ │     act · until the report is filed                 │ │                                                     │
      │ │     next in 5d · 1 Dec 02:00                        │ │                                                     │
      │ │     enabled · last run failed · 1 slot missed       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

### Activity, loading

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ Loading activity…  bots activity --json                                    │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
   H ●│ │ Loading activity…  bots activity --json                                                                     │
   D ●│ │                                                                                                             │
   N ✗│ │                                                                                                             │
   A  │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

### Activity, empty

**80x24**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                  read 0s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ No items yet                                                               │
 │ When a bot takes on something for you, it shows up here                    │
 │ with what it is doing and what it needs from you.                          │
 │                                                                            │
 │ Bots 4                                                                     │
 │                                                                            │
 │  H  hello                                                                  │
 │     Run ended 2m ago                                                       │
 │                                                                            │
 │  N  nightly-report ✗                                                       │
 │     ✗ Run failed 4m ago                                                    │
 │                                                                            │
 │  D  digest                                                                 │
 │     Run ended 9m ago                                                       │
 │                                                                            │
 │  A  archive                                                                │
 │     Run ended 1h ago                                                       │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                          read 0s ago
      │ ╭─────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
   H  │ │ No items yet                                                                                                │
   N ✗│ │ When a bot takes on something for you, it shows up here                                                     │
   D  │ │ with what it is doing and what it needs from you.                                                           │
   A  │ │                                                                                                             │
      │ │ Bots 4                                                                                                      │
      │ │                                                                                                             │
      │ │  H  hello                                                                                                   │
      │ │     Run ended 2m ago                                                                                        │
      │ │                                                                                                             │
      │ │  N  nightly-report ✗                                                                                        │
      │ │     ✗ Run failed 4m ago                                                                                     │
      │ │                                                                                                             │
      │ │  D  digest                                                                                                  │
      │ │     Run ended 9m ago                                                                                        │
      │ │                                                                                                             │
      │ │  A  archive                                                                                                 │
      │ │     Run ended 1h ago                                                                                        │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

### Activity, stale with the rows kept

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Activity · stale 2m ──────────────────────────────────────────────────────╮
 │ Needs you 2                                                                │
 │ ❯ ● hello                                                           2m ago │
 │     Ship the release?                                                      │
 │   ● digest                                                          9m ago │
 │     Which channel?                                                         │
 │                                                                            │
 │ Working 1                                                                  │
 │   ◑ nightly-report                                                     24s │
 │                                                                            │
 │ ▸ Scheduled 1                                                              │
 │ ▸ Done 1                                                                   │
 │ ▸ Stopped 1                                                                │
 │                                                                            │
 │ Failed 1                                                                   │
 │   ✗ nightly-report                                                  4m ago │
 │                                                                            │
 │ ▸ Recurring 1                                                              │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter answer  Ctrl+D exit       ✗ bots: activity --json exited 1: index locked
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Activity · stale 2m ───────────────────────────────╮ ╭─ hello · 1 needs you ───────────────────────────────╮
  [H]●│ │ Needs you 2                                         │ │ Ship the release?                                   │
   D ●│ │ ❯ ● hello                                    2m ago │ │ Wants your approval · Alt+2 → inbox                 │
   N ✗│ │     Ship the release?                               │ │                                                     │
   A  │ │   ● digest                                   9m ago │ │ asked 2m ago · 21:12                                │
      │ │     Which channel?                                  │ │ by ada                                              │
      │ │                                                     │ │                                                     │
      │ │ Working 1                                           │ │ Activity 1                                          │
      │ │   ◑ nightly-report                              24s │ │   ✓ Done · 12m ago                                  │
      │ │                                                     │ │                                                     │
      │ │ Scheduled 1                                         │ │                                                     │
      │ │   ◌ digest                                    in 3h │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Done 1                                              │ │                                                     │
      │ │   ✓ hello                                   12m ago │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Stopped 1                                           │ │                                                     │
      │ │   ⊘ archive                                  1h ago │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Failed 1                                            │ │                                                     │
      │ │   ✗ nightly-report                           4m ago │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Recurring 1                                         │ │                                                     │
      │ │   ↻ digest                                 every 6h │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
 Enter answer  Alt+1..4 tabs  ↑↓ select  ? help  Ctrl+D exit             ✗ bots: activity --json exited 1: index locked
```

### Activity, error with no rows

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ No rows yet. The last read failed.                                         │
 │ bots: activity --json exited 1: index locked                               │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 ? help  Ctrl+D exit             ✗ bots: activity --json exited 1: index locked
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
   H ●│ │ No rows yet. The last read failed.                                                                          │
   D ●│ │ bots: activity --json exited 1: index locked                                                                │
   N ✗│ │                                                                                                             │
   A  │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit           ✗ bots: activity --json exited 1: index locked
```

### Inbox, loading

**80x24**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                  read 0s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ Loading inbox…  bots inbox --json                                          │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                          read 0s ago
      │ ╭─────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
   H  │ │ Loading inbox…  bots inbox --json                                                                           │
   N ✗│ │                                                                                                             │
   D  │ │                                                                                                             │
   A  │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

### Inbox, empty, banner hidden

**80x24**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                  read 0s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ Nothing needs you                                                          │
 │ A bot that needs an answer appears here.                                   │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                          read 0s ago
      │ ╭─────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
   H  │ │ Nothing needs you                                                                                           │
   N ✗│ │ A bot that needs an answer appears here.                                                                    │
   D  │ │                                                                                                             │
   A  │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

### Inbox, stale with the rows kept

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Inbox · stale 2m ─────────────────────────────────────────────────────────╮
 │ Permission needed 1                                                        │
 │ ❯ ● Ship the release?                                               2m ago │
 │     hello                                                                  │
 │ Waiting for you 1                                                          │
 │   ● Which channel?                                                  9m ago │
 │     digest                                                                 │
 │                                                                            │
 │ Expired 1                                                                  │
 │     Delete the old runs?                                            1d ago │
 │     archive                                                                │
 │                                                                            │
 │     Expired items stay listed and cannot be answered.                      │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter open  ? help  Ctrl+D exit    ✗ bots: inbox --json exited 1: index locked
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Inbox · stale 2m ──────────────────────────────────╮ ╭─ hello · Wants your approval ───────────────────────╮
  [H]●│ │ Permission needed 1                                 │ │ Ship the release?                                   │
   D ●│ │ ❯ ● Ship the release?                        2m ago │ │                                                     │
   N ✗│ │     hello                                           │ │ asked 2m ago · 21:12                                │
   A  │ │ Waiting for you 1                                   │ │ expires in 23h · 26 Nov 21:12                       │
      │ │   ● Which channel?                           9m ago │ │                                                     │
      │ │     digest                                          │ │ Enter answers it.                                   │
      │ │                                                     │ │                                                     │
      │ │ Expired 1                                           │ │                                                     │
      │ │     Delete the old runs?                     1d ago │ │                                                     │
      │ │     archive                                         │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │     Expired items stay listed and cannot be         │ │                                                     │
      │ │     answered.                                       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
 Enter open  Alt+1..4 tabs  ↑↓ select  / commands  ? help  Ctrl+D exit      ✗ bots: inbox --json exited 1: index locked
```

### Inbox, error with no rows

**80x24**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                  read 0s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ No rows yet. The last read failed.                                         │
 │ bots: inbox --json exited 1: index locked                                  │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter open  ? help  Ctrl+D exit    ✗ bots: inbox --json exited 1: index locked
```

**120x40**

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                          read 0s ago
      │ ╭─────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
   H  │ │ No rows yet. The last read failed.                                                                          │
   N ✗│ │ bots: inbox --json exited 1: index locked                                                                   │
   D  │ │                                                                                                             │
   A  │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Enter open  Alt+1..4 tabs  ↑↓ select  / commands  ? help  Ctrl+D exit      ✗ bots: inbox --json exited 1: index locked
```

### Routines, loading

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ Loading routines…  bots routines --json                                    │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
   H ●│ │ Loading routines…  bots routines --json                                                                     │
   D ●│ │                                                                                                             │
   N ✗│ │                                                                                                             │
   A  │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

### Routines, empty

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ No routine yet                                                             │
 │ A routine is the four-part block in a BOT.md: what it                      │
 │ does, when it starts, whether it acts or tells, and when                   │
 │ it is done.                                                                │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
   H ●│ │ No routine yet                                                                                              │
   D ●│ │ A routine is the four-part block in a BOT.md: what it                                                       │
   N ✗│ │ does, when it starts, whether it acts or tells, and when                                                    │
   A  │ │ it is done.                                                                                                 │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

### Routines, stale with the rows kept

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Routines · stale 2m ──────────────────────────────────────────────────────╮
 │ ❯ ✓ digest                                                        every 6h │
 │     tell · until the digest is sent                                        │
 │     next in 5d · 1 Dec 00:15                                               │
 │     enabled · last run completed                                           │
 │                                                                            │
 │   ✗ nightly-report                                             daily 02:00 │
 │     act · until the report is filed                                        │
 │     next in 5d · 1 Dec 02:00                                               │
 │     enabled · last run failed · 1 slot missed                              │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 ? help  Ctrl+D exit             ✗ bots: routines --json exited 1: index locked
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Routines · stale 2m ───────────────────────────────╮ ╭─ digest · every 6h ─────────────────────────────────╮
   H ●│ │ ❯ ✓ digest                                 every 6h │ │ the morning digest                                  │
  [D]●│ │     tell · until the digest is sent                 │ │                                                     │
   N ✗│ │     next in 5d · 1 Dec 00:15                        │ │ last run completed in 4d · 30 Nov 18:15             │
   A  │ │     enabled · last run completed                    │ │ last fire 30 Nov 18:15 · on time                    │
      │ │                                                     │ │                                                     │
      │ │   ✗ nightly-report                      daily 02:00 │ │                                                     │
      │ │     act · until the report is filed                 │ │                                                     │
      │ │     next in 5d · 1 Dec 02:00                        │ │                                                     │
      │ │     enabled · last run failed · 1 slot missed       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit           ✗ bots: routines --json exited 1: index locked
```

### Routines, error with no rows

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ No rows yet. The last read failed.                                         │
 │ bots: routines --json exited 1: index locked                               │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 ? help  Ctrl+D exit             ✗ bots: routines --json exited 1: index locked
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─────────────────────────────────────────────────────────────────────────────────────────────────────────────╮
   H ●│ │ No rows yet. The last read failed.                                                                          │
   D ●│ │ bots: routines --json exited 1: index locked                                                                │
   N ✗│ │                                                                                                             │
   A  │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ │                                                                                                             │
      │ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit           ✗ bots: routines --json exited 1: index locked
```

### Header, status failed, rows kept

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat            status failed
 ╭─ Activity · 2 need you · 1 working · 1 failed ─────────────────────────────╮
 │ Needs you 2                                                                │
 │ ❯ ● hello                                                           2m ago │
 │     Ship the release?                                                      │
 │   ● digest                                                          9m ago │
 │     Which channel?                                                         │
 │                                                                            │
 │ Working 1                                                                  │
 │   ◑ nightly-report                                                     24s │
 │                                                                            │
 │ ▸ Scheduled 2                                                              │
 │ ▸ Done 1                                                                   │
 │ ▸ Stopped 1                                                                │
 │                                                                            │
 │ Failed 1                                                                   │
 │   ✗ nightly-report                                                  4m ago │
 │                                                                            │
 │ ▸ Recurring 2                                                              │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter answer  Ctrl+D exit         ✗ bots: status --json exited 1: index locked
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                    status failed
      │ ╭─ Activity · 2 need you · 1 working · 1 failed ──────╮ ╭─ hello · 1 needs you ───────────────────────────────╮
  [H]●│ │ Needs you 2                                         │ │ Ship the release?                                   │
   D ●│ │ ❯ ● hello                                    2m ago │ │ Wants your approval · Alt+2 → inbox                 │
   N ◑│ │     Ship the release?                               │ │                                                     │
   A  │ │   ● digest                                   9m ago │ │ asked 2m ago · 21:12                                │
      │ │     Which channel?                                  │ │ by ada                                              │
      │ │                                                     │ │                                                     │
      │ │ Working 1                                           │ │ Activity 1                                          │
      │ │   ◑ nightly-report                              24s │ │   ✓ Done · 12m ago                                  │
      │ │                                                     │ │                                                     │
      │ │ Scheduled 2                                         │ │                                                     │
      │ │   ◌ digest                                    in 3h │ │                                                     │
      │ │   ◌ nightly-report                            in 4h │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Done 1                                              │ │                                                     │
      │ │   ✓ hello                                   12m ago │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Stopped 1                                           │ │                                                     │
      │ │   ⊘ archive                                  1h ago │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Failed 1                                            │ │                                                     │
      │ │   ✗ nightly-report                           4m ago │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Recurring 2                                         │ │                                                     │
      │ │   ↻ digest                                 every 6h │ │                                                     │
      │ │   ↻ nightly-report                      daily 02:00 │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
 Enter answer  Alt+1..4 tabs  ↑↓ select  / commands  ? help  Ctrl+D exit   ✗ bots: status --json exited 1: index locked
```

### Decision overlay, idle

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Inbox · 2 need you · 1 expired ───────────────────────────────────────────╮
 │ Permission needed 1                                                        │
 │   ● Ship the release?                                               2m ago │
 │     hello                                                                  │
 │ Waiting for you 1                                                          │
 │   ● Which channel?                                                  9m ago │
 │     digest                                                                 │
 │                                                                            │
 │ Expired 1                                                                  │
 │     Delete the old runs?                                            1d ago │
 │     archive                                                                │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
  ────────────────────────────────────────────────────────────────────────────
  Permission needed  hello · 2m ago

  Ship the release?

    1. Approve once
    2. Deny
    3. Type an answer…

 ↑↓ move  1-9 pick  t type  n deny  y approve once  Esc close  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Inbox · 2 need you · 1 expired ────────────────────╮ ╭─ hello · Wants your approval ───────────────────────╮
  [H]●│ │ Permission needed 1                                 │ │ Ship the release?                                   │
   D ●│ │   ● Ship the release?                        2m ago │ │                                                     │
   N ◑│ │     hello                                           │ │ asked 2m ago · 21:12                                │
   A  │ │ Waiting for you 1                                   │ │ expires in 23h · 26 Nov 21:12                       │
      │ │   ● Which channel?                           9m ago │ │                                                     │
      │ │     digest                                          │ │ Enter answers it.                                   │
      │ │                                                     │ │                                                     │
      │ │ Expired 1                                           │ │                                                     │
      │ │     Delete the old runs?                     1d ago │ │                                                     │
      │ │     archive                                         │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │     Expired items stay listed and cannot be         │ │                                                     │
      │ │     answered.                                       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
      │  ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
      │  Permission needed  hello · 2m ago
      │
      │  Ship the release?
      │
      │    1. Approve once
      │    2. Deny
      │    3. Type an answer…
      │
 ↑↓ move   1-9 pick   t type   n deny   y approve once   Esc close   Enter pick   Ctrl+D exit
```

### Decision overlay, typing

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Inbox · 2 need you · 1 expired ───────────────────────────────────────────╮
 │ Permission needed 1                                                        │
 │   ● Ship the release?                                               2m ago │
 │     hello                                                                  │
 │ Waiting for you 1                                                          │
 │   ● Which channel?                                                  9m ago │
 │     digest                                                                 │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
  ────────────────────────────────────────────────────────────────────────────
  Permission needed  hello · 2m ago

  Ship the release?

    1. Approve once
    2. Deny
    3. Type an answer…

  typing · single-key shortcuts paused

  > ship it after the freeze

 type answer  Enter send  Bksp delete  Esc close  ←→ Home End move  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Inbox · 2 need you · 1 expired ────────────────────╮ ╭─ hello · Wants your approval ───────────────────────╮
  [H]●│ │ Permission needed 1                                 │ │ Ship the release?                                   │
   D ●│ │   ● Ship the release?                        2m ago │ │                                                     │
   N ◑│ │     hello                                           │ │ asked 2m ago · 21:12                                │
   A  │ │ Waiting for you 1                                   │ │ expires in 23h · 26 Nov 21:12                       │
      │ │   ● Which channel?                           9m ago │ │                                                     │
      │ │     digest                                          │ │ Enter answers it.                                   │
      │ │                                                     │ │                                                     │
      │ │ Expired 1                                           │ │                                                     │
      │ │     Delete the old runs?                     1d ago │ │                                                     │
      │ │     archive                                         │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │     Expired items stay listed and cannot be         │ │                                                     │
      │ │     answered.                                       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
      │  ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
      │  Permission needed  hello · 2m ago
      │
      │  Ship the release?
      │
      │    1. Approve once
      │    2. Deny
      │    3. Type an answer…
      │
      │  typing · single-key shortcuts paused
      │
      │  > ship it after the freeze
      │
 type answer   Enter send   Bksp delete   Esc close   ←→ Home End move   Ctrl+D exit
```

### Decision overlay, sending

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Inbox · 2 need you · 1 expired ───────────────────────────────────────────╮
 │ Permission needed 1                                                        │
 │   ● Ship the release?                                               2m ago │
 │     hello                                                                  │
 │ Waiting for you 1                                                          │
 │   ● Which channel?                                                  9m ago │
 │     digest                                                                 │
 │                                                                            │
 │ Expired 1                                                                  │
 │     Delete the old runs?                                            1d ago │
 ╰────────────────────────────────────────────────────────────────────────────╯
  ────────────────────────────────────────────────────────────────────────────
  Permission needed  hello · 2m ago

  Ship the release?

    1. Approve once
    2. Deny
    3. Type an answer…

  sending…  keys locked

 Esc close   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Inbox · 2 need you · 1 expired ────────────────────╮ ╭─ hello · Wants your approval ───────────────────────╮
  [H]●│ │ Permission needed 1                                 │ │ Ship the release?                                   │
   D ●│ │   ● Ship the release?                        2m ago │ │                                                     │
   N ◑│ │     hello                                           │ │ asked 2m ago · 21:12                                │
   A  │ │ Waiting for you 1                                   │ │ expires in 23h · 26 Nov 21:12                       │
      │ │   ● Which channel?                           9m ago │ │                                                     │
      │ │     digest                                          │ │ Enter answers it.                                   │
      │ │                                                     │ │                                                     │
      │ │ Expired 1                                           │ │                                                     │
      │ │     Delete the old runs?                     1d ago │ │                                                     │
      │ │     archive                                         │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │     Expired items stay listed and cannot be         │ │                                                     │
      │ │     answered.                                       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
      │  ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
      │  Permission needed  hello · 2m ago
      │
      │  Ship the release?
      │
      │    1. Approve once
      │    2. Deny
      │    3. Type an answer…
      │
      │  sending…  keys locked
      │
 Esc close   Ctrl+D exit
```

### Decision overlay, refused

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Inbox · 2 need you · 1 expired ───────────────────────────────────────────╮
 │ Permission needed 1                                                        │
 │   ● Ship the release?                                               2m ago │
 │     hello                                                                  │
 │ Waiting for you 1                                                          │
 │   ● Which channel?                                                  9m ago │
 │     digest                                                                 │
 │                                                                            │
 │ Expired 1                                                                  │
 │     Delete the old runs?                                            1d ago │
 ╰────────────────────────────────────────────────────────────────────────────╯
  ────────────────────────────────────────────────────────────────────────────
  Permission needed  hello · 2m ago

  Ship the release?

    1. Approve once
    2. Deny
    3. Type an answer…

  bots: answer-not-approver

 ↑↓ move  1-9 pick  Esc close  Ctrl+D exit          ✗ bots: answer-not-approver
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Inbox · 2 need you · 1 expired ────────────────────╮ ╭─ hello · Wants your approval ───────────────────────╮
  [H]●│ │ Permission needed 1                                 │ │ Ship the release?                                   │
   D ●│ │   ● Ship the release?                        2m ago │ │                                                     │
   N ◑│ │     hello                                           │ │ asked 2m ago · 21:12                                │
   A  │ │ Waiting for you 1                                   │ │ expires in 23h · 26 Nov 21:12                       │
      │ │   ● Which channel?                           9m ago │ │                                                     │
      │ │     digest                                          │ │ Enter answers it.                                   │
      │ │                                                     │ │                                                     │
      │ │ Expired 1                                           │ │                                                     │
      │ │     Delete the old runs?                     1d ago │ │                                                     │
      │ │     archive                                         │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │     Expired items stay listed and cannot be         │ │                                                     │
      │ │     answered.                                       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
      │  ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
      │  Permission needed  hello · 2m ago
      │
      │  Ship the release?
      │
      │    1. Approve once
      │    2. Deny
      │    3. Type an answer…
      │
      │  bots: answer-not-approver
      │
 ↑↓ move  1-9 pick  t type  n deny  y approve once  Esc close  Enter pick  Ctrl+D exit      ✗ bots: answer-not-approver
```

### Decision overlay, gone

**80x24**

```text
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat              read 0s ago
 ╭─ Inbox · 1 needs you · 1 expired ──────────────────────────────────────────╮
 │ Waiting for you 1                                                          │
 │   ● Which channel?                                                  9m ago │
 │     digest                                                                 │
 │                                                                            │
 │ Expired 1                                                                  │
 │     Delete the old runs?                                            1d ago │
 │     archive                                                                │
 │                                                                            │
 │     Expired items stay listed and cannot be answered.                      │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
  ────────────────────────────────────────────────────────────────────────────
  Permission needed  hello · 2m ago

  Ship the release?

  none

  This item is no longer open. Esc closes.

 Esc close   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Inbox · 2 need you · 1 expired ────────────────────╮ ╭─ hello · Wants your approval ───────────────────────╮
  [H]●│ │ Permission needed 1                                 │ │ Ship the release?                                   │
   D ●│ │   ● Ship the release?                        2m ago │ │                                                     │
   N ◑│ │     hello                                           │ │ asked 2m ago · 21:12                                │
   A  │ │ Waiting for you 1                                   │ │ expires in 23h · 26 Nov 21:12                       │
      │ │   ● Which channel?                           9m ago │ │                                                     │
      │ │     digest                                          │ │ Enter answers it.                                   │
      │ │                                                     │ │                                                     │
      │ │ Expired 1                                           │ │                                                     │
      │ │     Delete the old runs?                     1d ago │ │                                                     │
      │ │     archive                                         │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │     Expired items stay listed and cannot be         │ │                                                     │
      │ │     answered.                                       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
      │  ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
      │  Permission needed  hello · 2m ago
      │
      │  Ship the release?
      │
      │  none
      │
      │  This item is no longer open. Esc closes.
      │
 Esc close   Ctrl+D exit                                                              ✗ bots: item-answered-differently
```

### Decision overlay, grant present

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Inbox · 2 need you · 1 expired ───────────────────────────────────────────╮
 │ Permission needed 1                                                        │
 │   ● Ship the release?                                               2m ago │
 │     hello                                                                  │
 │ Waiting for you 1                                                          │
 │   ● Which channel?                                                  9m ago │
 │     digest                                                                 │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
  ────────────────────────────────────────────────────────────────────────────
  Permission needed  hello · 2m ago

  Ship the release?

    1. Approve once
    2. Approve and stop asking for send from hello until 22:14
    3. Deny
    4. Type an answer…

  send · asks because of its kind

 ↑↓ move  1-9 pick  t type  n deny  y approve once  Esc close  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Inbox · 2 need you · 1 expired ────────────────────╮ ╭─ hello · Wants your approval ───────────────────────╮
  [H]●│ │ Permission needed 1                                 │ │ Ship the release?                                   │
   D ●│ │   ● Ship the release?                        2m ago │ │                                                     │
   N ◑│ │     hello                                           │ │ asked 2m ago · 21:12                                │
   A  │ │ Waiting for you 1                                   │ │ expires in 23h · 26 Nov 21:12                       │
      │ │   ● Which channel?                           9m ago │ │ send · asks because of its kind                     │
      │ │     digest                                          │ │                                                     │
      │ │                                                     │ │ Enter answers it.                                   │
      │ │ Expired 1                                           │ │                                                     │
      │ │     Delete the old runs?                     1d ago │ │                                                     │
      │ │     archive                                         │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │     Expired items stay listed and cannot be         │ │                                                     │
      │ │     answered.                                       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
      │  ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
      │  Permission needed  hello · 2m ago
      │
      │  Ship the release?
      │
      │    1. Approve once
      │    2. Approve and stop asking for send from hello until 22:14
      │    3. Deny
      │    4. Type an answer…
      │
      │  send · asks because of its kind
      │
 ↑↓ move   1-9 pick   t type   n deny   y approve once   Esc close   Enter pick   Ctrl+D exit
```

### Choice overlay, numbered options

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Inbox · 2 need you · 1 expired ───────────────────────────────────────────╮
 │ Permission needed 1                                                        │
 │   ● Ship the release?                                               2m ago │
 │     hello                                                                  │
 │ Waiting for you 1                                                          │
 │   ● Which channel?                                                  9m ago │
 │     digest                                                                 │
 │                                                                            │
 │ Expired 1                                                                  │
 │     Delete the old runs?                                            1d ago │
 │     archive                                                                │
 ╰────────────────────────────────────────────────────────────────────────────╯
  ────────────────────────────────────────────────────────────────────────────
  Question  digest · 9m ago

  Which channel?

    1. email
    2. chat
    3. Deny
    4. Type an answer…

 ↑↓ move   1-9 pick   t type   n deny   Esc close   Enter pick   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Inbox · 2 need you · 1 expired ────────────────────╮ ╭─ digest · Waiting for your answer ──────────────────╮
   H ●│ │ Permission needed 1                                 │ │ Which channel?                                      │
  [D]●│ │   ● Ship the release?                        2m ago │ │   1. email                                          │
   N ◑│ │     hello                                           │ │   2. chat                                           │
   A  │ │ Waiting for you 1                                   │ │                                                     │
      │ │   ● Which channel?                           9m ago │ │ asked 9m ago · 21:05                                │
      │ │     digest                                          │ │ expires in 23h · 26 Nov 21:05                       │
      │ │                                                     │ │                                                     │
      │ │ Expired 1                                           │ │ Enter answers it.                                   │
      │ │     Delete the old runs?                     1d ago │ │                                                     │
      │ │     archive                                         │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │     Expired items stay listed and cannot be         │ │                                                     │
      │ │     answered.                                       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
      │  ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
      │  Question  digest · 9m ago
      │
      │  Which channel?
      │
      │    1. email
      │    2. chat
      │    3. Deny
      │    4. Type an answer…
      │
 ↑↓ move   1-9 pick   t type   n deny   Esc close   Enter pick   Ctrl+D exit
```

### Palette and help, filtered

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ Routines · 2 routines ────────────────────────────────────────────────────╮
 │   ✓ digest                                                        every 6h │
 │     tell · until the digest is sent                                        │
 │     next in 5d · 1 Dec 00:15                                               │
 │     enabled · last run completed                                           │
 │                                                                            │
 │   ✗ nightly-report                                             daily 02:00 │
 │     act · until the report is filed                                        │
 │     next in 5d · 1 Dec 02:00                                               │
 │     enabled · last run failed · 1 slot missed                              │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
  ────────────────────────────────────────────────────────────────────────────
  Commands                                                              1 of 2

  /able

    enable   bots enable -- digest
    disable  bots disable -- digest

 ↑↓ select  type to filter  Bksp delete  Enter select  Esc close  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Routines · 2 routines ─────────────────────────────╮ ╭─ digest · every 6h ─────────────────────────────────╮
   H ●│ │   ✓ digest                                 every 6h │ │ the morning digest                                  │
  [D]●│ │     tell · until the digest is sent                 │ │                                                     │
   N ✗│ │     next in 5d · 1 Dec 00:15                        │ │ last run completed in 4d · 30 Nov 18:15             │
   A  │ │     enabled · last run completed                    │ │ last fire 30 Nov 18:15 · on time                    │
      │ │                                                     │ │                                                     │
      │ │   ✗ nightly-report                      daily 02:00 │ │                                                     │
      │ │     act · until the report is filed                 │ │                                                     │
      │ │     next in 5d · 1 Dec 02:00                        │ │                                                     │
      │ │     enabled · last run failed · 1 slot missed       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
      │  ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
      │  Commands                                                                                               1 of 2
      │
      │  /able
      │
      │    enable   bots enable -- digest
      │    disable  bots disable -- digest
      │
 ↑↓ select   type to filter   Bksp delete   Enter select   Esc close   Ctrl+D exit
```

### Too-small screen, below 24 columns or 8 rows

**30x7**

```text
Too small · Ctrl+D exit






```

### Inbox, answered row

**80x24**

```text
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat              read 0s ago
 ╭─ Inbox · 1 needs you · 1 expired · 1 closed ───────────────────────────────╮
 │ Waiting for you 1                                                          │
 │   ● Which channel?                                                  9m ago │
 │     digest                                                                 │
 │                                                                            │
 │ Expired 1                                                                  │
 │     Delete the old runs?                                            1d ago │
 │     archive                                                                │
 │                                                                            │
 │ Closed 1                                                                   │
 │ ❯   Ship the release?                                             approved │
 │     hello                                                                  │
 │                                                                            │
 │     Expired items stay listed and cannot be answered.                      │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat                                                      read 0s ago
      │ ╭─ Inbox · 1 needs you · 1 expired · 1 closed ────────╮ ╭─ hello · approved ──────────────────────────────────╮
   D ●│ │ Waiting for you 1                                   │ │ Ship the release?                                   │
   N ◑│ │   ● Which channel?                           9m ago │ │                                                     │
  [H]●│ │     digest                                          │ │ asked 2m ago · 21:12                                │
   A  │ │                                                     │ │                                                     │
      │ │ Expired 1                                           │ │                                                     │
      │ │     Delete the old runs?                     1d ago │ │                                                     │
      │ │     archive                                         │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │ Closed 1                                            │ │                                                     │
      │ │ ❯   Ship the release?                      approved │ │                                                     │
      │ │     hello                                           │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │     Expired items stay listed and cannot be         │ │                                                     │
      │ │     answered.                                       │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ │                                                     │ │                                                     │
      │ ╰─────────────────────────────────────────────────────╯ ╰─────────────────────────────────────────────────────╯
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

---

## 4. WHAT THE FRAMES DO NOT SHOW

| Not shown | Why, and where it is settled |
|-----------|------------------------------|
| Colour | System is the default palette and Mono is the one the `ui` verb selects when `NO_COLOR` is set, by passing `--mono`. Meaning is always in the glyph and the label, so a Mono frame is the same frame with every colour reset. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:61-82] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:61-62] |
| Reverse video on the focused row | Drawn here as `❯` in the gutter and `[ ]` on the active tab, so the frame reads the same in a plain-text diff. The reverse video is added on top of the mark, never instead of it. |
| The cursor in free text | Drawn as `> ` before the typed text. The real cursor sits after the last character. |
| The 5-second refresh | No frame changes when a read returns the same rows. The read age at the tab strip's right end is the only cell that moves. |
| A 2,000-row list | The frame shows 15 list lines at 80x24 and 31 at 120x40. The list scrolls, and the selection stays visible. The frame is the window, not the list. |
| The too-small screen at 20 columns | The message is drawn truncated to the frame width, so at 20 columns it reads `Too small · Ctrl+D e`. It fits whole from 23 columns up. |
| The overlay over a scrolled list | The panel clears its own area, so the rows behind it are not drawn. The tab strip and the status bar stay visible, which is how the operator keeps their place. |
| A grant the item does not carry | The overlay and the detail column draw a grant's kind and rung only when the item carries them. Frame 17's item carries none, so no grant line is drawn. Frame 22's item carries one, so the line is. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-001] |
| The detail column's grant lines | Frame 2's item carries no grant, so the detail column draws none. When an item carries one, the detail column draws the same grant line frame 22 draws in the overlay. |

---

## 5. THE VISUAL REFERENCES

The frames above are drawn from the payload shapes and the reference sources, not traced from a picture. These are the pictures they were checked against, and each one is named so a reader can open it. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/research/ui-advisory.md:72] The pictures are gitignored and stay local. Rows I01 to I04 and section 4 of `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/research/context-manifest.md` give each one's source and sha256.

| Reference | What it shows | What the frames take from it |
|-----------|---------------|------------------------------|
| `context/screenshots/openmaus-approval-card.png` | A question card with lettered choices and a free-text field | The choice overlay's order: the question, then the numbered options |
| `context/screenshots/openmaus-moca-282-expired-card-ios.jpg` | A schedule proposal card after it expired: still visible, no longer answerable | The expired inbox row: the word `expired`, dimmed, its keys disabled |
| `context/screenshots/openmaus-tasks-routines.png` | The empty Tasks and routines page: a one-line definition of a routine, a calendar toolbar and one empty message with one action | The Routines empty frame (frame 13): say what a routine is in one line |
| `context/screenshots/rakazo-routines.png` | One routine's detail panel whose trigger reads as a schedule sentence | The trigger summary's order, schedules first |
| `context/screenshots/openhuman-demo/` | 28 captures of openhuman's own TUI, 8 at 80x24 and 20 at 120x40, each as a `.txt` and an `.ansi` | The frame grammar: the header, the tab bar, the rule, the body, the footer, and the minimum-size screen |

The openhuman captures are the only place a real terminal's output is compared with a frame here. They are read for shape, never copied: the `.ansi` files carry openhuman's own text and colour codes, and this document reproduces neither.

---

## 6. SOURCES

Every pointer below resolves in a checkout that has the gitignored `specs/system-skilled-bots/context/` folder. Section 2 of `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/research/context-manifest.md` names each repo's upstream and the commit, where one is recorded. The openhuman rows are design references only: the shape is followed, the code and the text are not copied.

| What the frame follows | Pointer |
|------------------------|---------|
| The minimum-size screen and its one message | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:26-35] |
| The footer key line | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:95-105] |
| The banner above the input | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:221-229] |
| The overlay panel: list, detail, prompt, status, buttons | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render/overlay.rs:2-142] |
| The numbered approval choices | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render/overlay.rs:96-109] |
| The six status markers and their labels | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/activity.rs:6-33] |
| The System and Mono palettes | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:61-82] |
| `NO_COLOR` starting in Mono | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:61-62] |
| The seven activity groups, in order | Upstream OpenBot, file `app/src/lib/bot-lifecycle/activity-groups.ts`, lines 17 to 41 |
| The routine row: what it does, when it starts, that it acts | [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/routines/routines-list.tsx:57-61] |
| The routine trigger summary, schedules first | [SOURCE: specs/system-skilled-bots/context/rakazo-main/apps/web/src/pages/routines/RoutineList.tsx:15-30] |
| The activity panel's rows and error state | [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/src/components/ActivityPanel.tsx:34-50] |
| The expired card, visible and unanswerable | [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/src/components/ApprovalCard.tsx:93-95] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/src/components/ApprovalCard.tsx:466-467] |
| The card that folds away when the item is no longer pending | [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/approvals/inline-approval.tsx:77-81] |
| The number key that takes the choice it stands at | Upstream OpenGhost, file `ask-card.js`, lines 264 to 268 |
| Deny placed first | Upstream OpenGhost, file `approval-card.js`, lines 129 to 130 |
| The keys that lock after the first press | Upstream OpenGhost, file `approval-card.js`, lines 136 to 140 and 182 to 190 |
| The `typing` guard that pauses the single-key shortcuts | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/app/overlays.rs:354-370] |
| The `y`/`n` prompt and the closed input that answers nothing | [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:431-447] |
| The default deny this screen does not copy | [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:476-487] |
| Control characters replaced with `?` before drawing | Upstream turnstone, file `turnstone/ui/colors.py`, lines 76 to 89, the nearest source, which keeps line feed and tab. The openhuman filter `safe_text` drops them and is not the model |
| The activity row shape the pane draws | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-002] |
| The routine row shape the pane draws | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-007] |
| The inbox item shape, and the grant the overlay shows | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-003] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-001] |
| The banner's key, corrected from `Ctrl+P` | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/spec.md:250] |
| The three glyphs this phase adds | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/spec.md:249] |
