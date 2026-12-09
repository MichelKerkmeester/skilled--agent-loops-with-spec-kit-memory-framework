---
title: "Design: Chat pane mockups"
description: "One ASCII frame per chat pane state at 80x24 and 120x40, drawn in the terminal screen's frame grammar, with the rule for how each message role draws in the transcript."
trigger_phrases:
  - "chat pane mockups"
  - "bots ui chat frames"
  - "chat tab 80x24 120x40"
importance_tier: "important"
contextType: "implementation"
version: 1.0.0.0
---

# Chat pane mockups

Every frame below is a state the Chat tab can be in, drawn at the two sizes the terminal screen fixes. The frames replace the one placeholder frame the screen draws today. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:311-386] A frame is a contract in the same sense the screen's frames are: the build draws cells and decides no layout.

The frames are ours. openhuman's composer is a design reference for the draft line and its history, and its client is GPL-3.0-only, so no frame reproduces its text or code. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/composer.rs:45-53] [SOURCE: specs/system-skilled-bots/context/openhuman-main/LICENSE:1-2]

---

## 1. THE FRAME GRAMMAR

The frame is three bands: the tab strip, the body and the status bar. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/frame.rs:59-77] The body is 22 rows at 80x24 and 38 rows at 120x40. The two rows a ruled pane spends on its own edges leave 20 text rows at 80x24 and 36 at 120x40, which is what the screen's `body_rows()` gives. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs:515-521] The Chat pane draws no box: its caption stands on the row a top edge would take and the row a bottom edge would take stays blank. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/body.rs:60-66] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs:317-329] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:605-609] The Chat tab only decides what the body holds.

| Body row | 80x24 | 120x40 | Content |
|----------|-------|--------|---------|
| Caption | 1 | 1 | Plain text, no rule: the bot's shown name, then the conversation's title when the last list read gave one, then its message count, `hello · 4 messages` or `hello · hello there · 4 messages`, then `· working` while a send is out, or `· stale <t>` after a failed read |
| Transcript window | 2 to 16 | 2 to 32 | The newest turns that fit, bottom aligned, with the working line and the notice row under them when they draw |
| Blank | 17 | 33 | Sets the transcript off from the composer |
| Composer's top edge | 18 | 34 | `╭─ <name> ───╮`, rounded and filled to the column width, titled with the bot's shown name, its alias or else its id. Under `--nerd-font` the bot icon stands before the name, `╭─ <icon> <name> ───╮`, and the plain and ASCII looks draw no icon |
| Composer | 19 | 35 | `│ ❯ ` and the draft, or `│ ❯ Enter to type` while the pane is not in text entry, over the rows the draft wraps to, closed by `│` |
| Composer's bottom edge | 20 | 36 | `╰───╯`, rounded and filled to the column width |
| Status line | 21 | 37 | The message count at its left and `● <n> waiting on you` at its right, with the context's keys between them where the width allows |
| Blank | 22 | 38 | The row a bottom edge would take |

Each draft row past the first takes one row from the transcript window, up to six draft rows (`COMPOSER_MAX_ROWS`), and only while the window keeps three rows. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:352-365] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs:102] A body under nine rows (`COMPOSER_FRAMED_ROWS`) keeps the bare `❯` row, with no frame and no bot name. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:107-115]

At 120x40 the compact bots column, drawn from 107 columns (`COMPACT_COLUMN_FROM`), stands left of the pane behind a `│` divider, one row per bot with its initial and its state mark, and the pane keeps the same rows beside it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs:36-40]

The Chat body never splits: the transcript and the composer take the whole pane at every width, and only a list body draws a detail pane beside it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/pane.rs:120-127] The facts about the conversation and its newest bot message are a panel the `d` key docks under the transcript, because the transcript has no selected row.

The status bar keeps the frame's last row and counts nothing: it draws the bound keys at its left and one status line at its right. The waiting count is drawn on the Inbox tab's label and on the Chat pane's status line under the composer, because a parked chat message is an inbox item like any other.

Trailing blanks are trimmed, as in the screen's mockups. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:39] Each frame is exactly 24 or 40 lines and no line is wider than its width, which is what the frame loader checks. Since the pane draws no full-width rule, a frame's longest line can fall short of its width.

---

## 2. HOW ONE MESSAGE DRAWS

A message is a turn: its text, then one muted facts line two columns in, and one blank line separates two turns. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:444-448] The text is the stored `text` split on each line feed, made printable and wrapped to a text column that leaves two cells for the turn's mark and grows to 100 columns at most, so a reply keeps its paragraph breaks (D10 in `contracts/decisions.md`). [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:371-379] A reply's markdown renders as structure, and its lines after the first hang two columns in under its text. The message record and its nine keys are `contracts/records.md` section 10.

| Message | Text lines | Facts line | How the pane knows |
|---------|------------|------------|--------------------|
| Human message with a later bot message | `▎ <text>`, the accent bar in front of every line | `  <by> → <bot> · <age>` | `role` is `human` |
| Human message with no later bot message, no send in flight | as above | `  <by> → <bot> · <age> · no reply yet` | `role` is `human` and no bot message follows it in file order, which is the unanswered rule of `contracts/cli-json.md` section 3.1 |
| Human message whose send is in flight | as above, then the working line `<spinner> <bot> · working… <t> · Esc to stop` under the transcript | as above | The pane sent it and its `ChatSent` result has not landed |
| Human message the CLI refused | as above | `  ✗ <reason>`, then `back in the input · Enter sends it again` at the right while it fits | The refusal is kept as a failed turn of this conversation |
| Bot message, a reply | `● <text>` | `  <bot> · <age>` | `role` is `bot` and `text` starts with neither fixed form below |
| Bot message, a parked question | `● needs you: <text>`, the mark in the needs-you ink | `  <bot> · <age>` | `text` starts with `needs you: `, the fixed form of `contracts/records.md` section 10 |
| Bot message, a failed run | `✗ failed: <reason>`, the mark on the failed chip where the look draws one | `  <bot> · <age>` | `text` starts with `failed: `, the same section's second fixed form |
| Bot message, a run the operator stopped | `⊘ stopped by you`, in the muted ink | `  <bot> · <age>` | `text` is `failed: stopped-by-operator` |
| Bot message, an empty reply | `● (empty reply)`, the mark in the reply's own ink and the words muted | `  <bot> · <age>` | `text` is blank |
| Bot message, a redacted reply | as a reply | `  <bot> · <age>` | Nothing. The `[redacted: <name>]` token is drawn as stored |
| A role this build does not know | `? <text>` | `  <role> · <bot> · <age>` | `role` is neither `human` nor `bot` |

The marks are the crate's glyph sheet: `▎` the operator's bar, `●` a reply, `●` needs you in its own ink, `✗` failed, `⊘` stopped and `?` unknown, each with its ASCII stand-in (`|`, `+`, `!`, `x`, `-` and `?`). [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs:110-133] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:228-250] `<bot>` is the bot's shown name, its alias or else its id. `<age>` reads `now` for a turn under a minute old and otherwise `4m ago`, `3h ago` or `7d ago`, never a clock time or a date, and a facts line too wide for the pane drops its age first. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:47-102]

A window at rest that cannot hold every turn drops whole turns from the top and draws `  ↑ <n> lines above · PgUp` in their place, followed by a blank line, so no turn is ever drawn without its mark. A window scrolled up instead fills every row it has: under the marker and its blank come the lines above the scroll position, cut by line rather than at the start of a turn, so one notch of the wheel moves the text by one line, and then the blank and the `↓ <n> newer messages · Jump to bottom · End` marker that lead back down, which reads `↓ Jump to bottom · End` when no whole message is below. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:684-698] The upper marker counts display lines, because one notch of the scroll moves the window by one line, and after a separator it names the newest operator line among the turns wholly above the window, in the muted facts ink and clipped to the row. Where only lines of the first message stand above the window the marker names no operator line, reading `  ↑ <n> lines above · PgUp`, which a narrow row shortens to `  ↑ <n> lines above` and then `  ↑ <n>`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs:53-112] Under a turn too tall for the window the last row reads `  ↓ <n> more lines · Ctrl+O read all`.

The composer wraps the draft and draws the rows around the caret, so the character being typed is always on screen, and it grows to six rows (`COMPOSER_MAX_ROWS`) before the draft scrolls inside it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs:102] `Ctrl+J` adds a line feed, and so does a backslash before `Enter`, while a bare `Enter` sends the line, or queues it while a send is out. A stored message can hold line feeds too, which a bot reply brings (D10 in `contracts/decisions.md`).

---

## 3. THE STATE INDEX

| # | State | Context | What the frame settles |
|---|-------|---------|------------------------|
| C1 | Chat, loading | `main` | The first transcript read, before any message exists. The composer is drawn at rest, so `Enter type` always types into a row on screen (Q125) |
| C2 | Chat, empty | `main` | A conversation file that does not exist or holds no line. The composer is ready |
| C3 | Chat, loaded | `main` | Four messages, two bots, the operator's turns behind the `▎` bar, the replies on the `●` mark and each turn's facts line with its arrow |
| C4 | Chat, composing | `chat`, typing | The draft in the composer and the typing footer |
| C5 | Chat, sending | `chat`, typing | The human message already appended, the `working… 3s · Esc to stop` line under it, `· working` in the caption and `Enter queue` in place of `Enter send` in the footer |
| C6 | Chat, reply arrived | `main` | The new reply under the human message, the count at 6 and its facts line reading `now` |
| C7 | Chat, parked with its item id | `main` | The reply opening on the needs-you `●` with `needs you: `, and the item id inside the text |
| C8 | Chat, failed with its reason | `main` | The `✗` mark, the reason inside the text and the stderr line on the notice row above the composer |
| C9 | Chat, redacted reply | `main` | The token drawn as stored on an ordinary reply |
| C10 | Chat, unanswered message | `main` | A human message with no reply and no send in flight, read back after a crash or from another process, its facts line ending `· no reply yet` |
| C11 | Chat, stale with the rows kept | `main` | A failed read that keeps the last messages, `stale 2m` in the caption, the note under the messages and the stderr line with `r retry` on the notice row above the composer |
| C12 | Chat, load error with no rows | `main` | A failed first read: the body says the last read failed, the stderr line stands on the notice row and the composer is at rest under it. A refusal no typed line can fix draws the composer held, with the reason in place of `Enter to type` (Q125) |
| C13 | Chat, bot picker | `chat`, picking | The bot list with the `❯` mark, the picker footer and no composer |

Every frame uses one data set, the screen's: clock `2026-11-25T21:14:04Z`, operator `ada`, bots `archive`, `digest`, `hello` and `nightly-report`, and the open item `20261125T211204Z-7c1e9a40` that the screen's inbox frame already lists for `hello`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:159-175] The conversation is `hello`, whose default bot is `hello`.

---

## 4. THE FRAMES

Each section names the state, then draws it at 80x24 and at 120x40.

### Chat, loading

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello




                              hello · 4 bots ready
                           Loading the conversation.

                     type + Enter   send to hello
                     Alt+1 2 3      Activity Inbox Routines
                     ?              every key
                     Esc /          command menu





   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ Enter to type                                                        │
   ╰────────────────────────────────────────────────────────────────────────╯
     0 messages                                            ● 2 waiting on you

 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │                                              hello · 4 bots ready
      │                                            Loading the conversation.
      │
      │                                     type + Enter   send to hello
      │                                     Alt+1 2 3      Activity Inbox Routines
      │                                     ?              every key
      │                                     Esc /          command menu
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     0 messages  ·  Enter type  / commands                                                  ● 2 waiting on you
      │
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, empty

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello · 0 messages




                              hello · 4 bots ready
                            ✓ Last run ended 2m ago

                     type + Enter   send to hello
                     Alt+1 2 3      Activity Inbox Routines
                     ?              every key
                     Esc /          command menu





   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ Enter to type                                                        │
   ╰────────────────────────────────────────────────────────────────────────╯
     0 messages                                            ● 2 waiting on you

 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello · 0 messages
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │                                              hello · 4 bots ready
      │                                             ✓ Last run ended 2m ago
      │
      │                                     type + Enter   send to hello
      │                                     Alt+1 2 3      Activity Inbox Routines
      │                                     ?              every key
      │                                     Esc /          command menu
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     0 messages  ·  Enter type  / commands                                                  ● 2 waiting on you
      │
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, loaded

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello · 4 messages




   ▎ what changed on main since yesterday?
     ada → hello · 11m ago

   ● Three merges: the lint fix, the changelog and the CI cache bump.
     hello · 10m ago

   ▎ @digest summarize the open review threads
     ada → digest · 9m ago

   ● Two threads wait on you: the release notes and the cache key.
     digest · 9m ago

   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ Enter to type                                                        │
   ╰────────────────────────────────────────────────────────────────────────╯
     4 messages                                            ● 2 waiting on you

 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello · 4 messages
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ▎ what changed on main since yesterday?
      │     ada → hello · 11m ago
      │
      │   ● Three merges: the lint fix, the changelog and the CI cache bump.
      │     hello · 10m ago
      │
      │   ▎ @digest summarize the open review threads
      │     ada → digest · 9m ago
      │
      │   ● Two threads wait on you: the release notes and the cache key.
      │     digest · 9m ago
      │
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     4 messages  ·  Enter type  / commands                                                  ● 2 waiting on you
      │
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, composing

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello · 4 messages




   ▎ what changed on main since yesterday?
     ada → hello · 11m ago

   ● Three merges: the lint fix, the changelog and the CI cache bump.
     hello · 10m ago

   ▎ @digest summarize the open review threads
     ada → digest · 9m ago

   ● Two threads wait on you: the release notes and the cache key.
     digest · 9m ago

   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ is the release ready?                                                │
   ╰────────────────────────────────────────────────────────────────────────╯
     4 messages                                            ● 2 waiting on you

 Enter send   Ctrl+J new line   Esc leave   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello · 4 messages
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ▎ what changed on main since yesterday?
      │     ada → hello · 11m ago
      │
      │   ● Three merges: the lint fix, the changelog and the CI cache bump.
      │     hello · 10m ago
      │
      │   ▎ @digest summarize the open review threads
      │     ada → digest · 9m ago
      │
      │   ● Two threads wait on you: the release notes and the cache key.
      │     digest · 9m ago
      │
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ is the release ready?                                                                                 │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     4 messages  ·  Enter send  Ctrl+J new line  Esc leave                                  ● 2 waiting on you
      │
 Enter send   Ctrl+J new line   Esc leave   Ctrl+D exit
```

### Chat, sending

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello · 5 messages · working
     ↑ 3 lines above · PgUp · what changed on main since yesterday?

   ● Three merges: the lint fix, the changelog and the CI cache bump.
     hello · 10m ago

   ▎ @digest summarize the open review threads
     ada → digest · 9m ago

   ● Two threads wait on you: the release notes and the cache key.
     digest · 9m ago

   ▎ is the release ready?
     ada → hello · 2m ago

   ⠦ hello · working… 3s · Esc to stop

   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯                                                                      │
   ╰────────────────────────────────────────────────────────────────────────╯
     5 messages                                            ● 2 waiting on you

 Enter queue   Ctrl+J new line   Esc stop   ? every key   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello · 5 messages · working
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ▎ what changed on main since yesterday?
      │     ada → hello · 11m ago
      │
      │   ● Three merges: the lint fix, the changelog and the CI cache bump.
      │     hello · 10m ago
      │
      │   ▎ @digest summarize the open review threads
      │     ada → digest · 9m ago
      │
      │   ● Two threads wait on you: the release notes and the cache key.
      │     digest · 9m ago
      │
      │   ▎ is the release ready?
      │     ada → hello · 2m ago
      │
      │   ⠦ hello · working… 3s · Esc to stop
      │
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯                                                                                                       │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     5 messages  ·  Enter queue  Ctrl+J new line  Esc stop                                  ● 2 waiting on you
      │
 Enter queue   Ctrl+J new line   Esc stop   ? every key   Ctrl+D exit
```

### Chat, reply arrived

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello · 6 messages


     ↑ 6 lines above · PgUp · what changed on main since yesterday?

   ▎ @digest summarize the open review threads
     ada → digest · 9m ago

   ● Two threads wait on you: the release notes and the cache key.
     digest · 9m ago

   ▎ is the release ready?
     ada → hello · 2m ago

   ● Yes. CI is green and the changelog is merged.
     hello · now

   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ Enter to type                                                        │
   ╰────────────────────────────────────────────────────────────────────────╯
     6 messages                                            ● 2 waiting on you

 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello · 6 messages
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ▎ what changed on main since yesterday?
      │     ada → hello · 11m ago
      │
      │   ● Three merges: the lint fix, the changelog and the CI cache bump.
      │     hello · 10m ago
      │
      │   ▎ @digest summarize the open review threads
      │     ada → digest · 9m ago
      │
      │   ● Two threads wait on you: the release notes and the cache key.
      │     digest · 9m ago
      │
      │   ▎ is the release ready?
      │     ada → hello · 2m ago
      │
      │   ● Yes. CI is green and the changelog is merged.
      │     hello · now
      │
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     6 messages  ·  Enter type  / commands                                                  ● 2 waiting on you
      │
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, parked with its item id

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello · 6 messages


     ↑ 6 lines above · PgUp · what changed on main since yesterday?

   ▎ @digest summarize the open review threads
     ada → digest · 9m ago

   ● Two threads wait on you: the release notes and the cache key.
     digest · 9m ago

   ▎ is the release ready?
     ada → hello · 2m ago

   ● needs you: Ship the release? (item 20261125T211204Z-7c1e9a40)
     hello · 1m ago

   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ Enter to type                                                        │
   ╰────────────────────────────────────────────────────────────────────────╯
     6 messages                                            ● 2 waiting on you

 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello · 6 messages
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ▎ what changed on main since yesterday?
      │     ada → hello · 11m ago
      │
      │   ● Three merges: the lint fix, the changelog and the CI cache bump.
      │     hello · 10m ago
      │
      │   ▎ @digest summarize the open review threads
      │     ada → digest · 9m ago
      │
      │   ● Two threads wait on you: the release notes and the cache key.
      │     digest · 9m ago
      │
      │   ▎ is the release ready?
      │     ada → hello · 2m ago
      │
      │   ● needs you: Ship the release? (item 20261125T211204Z-7c1e9a40)
      │     hello · 1m ago
      │
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     6 messages  ·  Enter type  / commands                                                  ● 2 waiting on you
      │
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, failed with its reason

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello · 6 messages

     ↑ 6 lines above · PgUp · what changed on main since yesterday?

   ▎ @digest summarize the open review threads
     ada → digest · 9m ago

   ● Two threads wait on you: the release notes and the cache key.
     digest · 9m ago

   ▎ is the release ready?
     ada → hello · 2m ago

   ✗ failed: executor exited 1
     hello · 1m ago

   ✗ bots: chat --message exited 1: executor exited 1 · Enter type
   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ Enter to type                                                        │
   ╰────────────────────────────────────────────────────────────────────────╯
     6 messages                                            ● 2 waiting on you

 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello · 6 messages
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ▎ what changed on main since yesterday?
      │     ada → hello · 11m ago
      │
      │   ● Three merges: the lint fix, the changelog and the CI cache bump.
      │     hello · 10m ago
      │
      │   ▎ @digest summarize the open review threads
      │     ada → digest · 9m ago
      │
      │   ● Two threads wait on you: the release notes and the cache key.
      │     digest · 9m ago
      │
      │   ▎ is the release ready?
      │     ada → hello · 2m ago
      │
      │   ✗ failed: executor exited 1
      │     hello · 1m ago
      │
      │   ✗ bots: chat --message exited 1: executor exited 1 · Enter type
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     6 messages  ·  Enter type  / commands                                                  ● 2 waiting on you
      │
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, redacted reply

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello · 6 messages


     ↑ 6 lines above · PgUp · what changed on main since yesterday?

   ▎ @digest summarize the open review threads
     ada → digest · 9m ago

   ● Two threads wait on you: the release notes and the cache key.
     digest · 9m ago

   ▎ where is the release token kept?
     ada → hello · 1m ago

   ● It is [redacted: release-token], kept in the vault.
     hello · now

   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ Enter to type                                                        │
   ╰────────────────────────────────────────────────────────────────────────╯
     6 messages                                            ● 2 waiting on you

 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello · 6 messages
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ▎ what changed on main since yesterday?
      │     ada → hello · 11m ago
      │
      │   ● Three merges: the lint fix, the changelog and the CI cache bump.
      │     hello · 10m ago
      │
      │   ▎ @digest summarize the open review threads
      │     ada → digest · 9m ago
      │
      │   ● Two threads wait on you: the release notes and the cache key.
      │     digest · 9m ago
      │
      │   ▎ where is the release token kept?
      │     ada → hello · 1m ago
      │
      │   ● It is [redacted: release-token], kept in the vault.
      │     hello · now
      │
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     6 messages  ·  Enter type  / commands                                                  ● 2 waiting on you
      │
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, unanswered message

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello · 5 messages

   ▎ what changed on main since yesterday?
     ada → hello · 11m ago

   ● Three merges: the lint fix, the changelog and the CI cache bump.
     hello · 10m ago

   ▎ @digest summarize the open review threads
     ada → digest · 9m ago

   ● Two threads wait on you: the release notes and the cache key.
     digest · 9m ago

   ▎ is the release ready?
     ada → hello · 2m ago · no reply yet

   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ Enter to type                                                        │
   ╰────────────────────────────────────────────────────────────────────────╯
     5 messages                                            ● 2 waiting on you

 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello · 5 messages
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ▎ what changed on main since yesterday?
      │     ada → hello · 11m ago
      │
      │   ● Three merges: the lint fix, the changelog and the CI cache bump.
      │     hello · 10m ago
      │
      │   ▎ @digest summarize the open review threads
      │     ada → digest · 9m ago
      │
      │   ● Two threads wait on you: the release notes and the cache key.
      │     digest · 9m ago
      │
      │   ▎ is the release ready?
      │     ada → hello · 2m ago · no reply yet
      │
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     5 messages  ·  Enter type  / commands                                                  ● 2 waiting on you
      │
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, stale with the rows kept

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello · 4 messages · stale 2m

   ▎ what changed on main since yesterday?
     ada → hello · 11m ago

   ● Three merges: the lint fix, the changelog and the CI cache bump.
     hello · 10m ago

   ▎ @digest summarize the open review threads
     ada → digest · 9m ago

   ● Two threads wait on you: the release notes and the cache key.
     digest · 9m ago

     Messages from the last successful read stay on screen.

   ✗ bots: chat --transcript --json exited 1: conversation file u… · r retry
   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ Enter to type                                                        │
   ╰────────────────────────────────────────────────────────────────────────╯
     4 messages                                            ● 2 waiting on you

 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello · 4 messages · stale 2m
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ▎ what changed on main since yesterday?
      │     ada → hello · 11m ago
      │
      │   ● Three merges: the lint fix, the changelog and the CI cache bump.
      │     hello · 10m ago
      │
      │   ▎ @digest summarize the open review threads
      │     ada → digest · 9m ago
      │
      │   ● Two threads wait on you: the release notes and the cache key.
      │     digest · 9m ago
      │
      │     Messages from the last successful read stay on screen.
      │
      │   ✗ bots: chat --transcript --json exited 1: conversation file unreadable · r retry
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     4 messages  ·  Enter type  / commands                                                  ● 2 waiting on you
      │
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, load error with no rows

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   hello





                     No messages yet. The last read failed.

                     Alt+1 2 3      Activity Inbox Routines
                     ?              every key
                     Esc /          command menu





   ✗ bots: chat --transcript --json exited 1: conversation file u… · r retry
   ╭─ hello ────────────────────────────────────────────────────────────────╮
   │ ❯ Enter to type                                                        │
   ╰────────────────────────────────────────────────────────────────────────╯
     0 messages                                            ● 2 waiting on you

 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   hello
  [H]●│
   D ●│
   N ✗│
   A  │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │                                     No messages yet. The last read failed.
      │
      │                                     Alt+1 2 3      Activity Inbox Routines
      │                                     ?              every key
      │                                     Esc /          command menu
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │   ✗ bots: chat --transcript --json exited 1: conversation file unreadable · r retry
      │   ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     0 messages  ·  Enter type  / commands                                                  ● 2 waiting on you
      │
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, bot picker

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
   choose a bot
     archive
     digest
   ❯ hello
     nightly-report

     The bot you pick is the default bot of its own conversation.















 ↑↓ select   Enter choose   Esc close   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
      │   choose a bot
  [H]●│     archive
   D ●│     digest
   N ✗│   ❯ hello
   A  │     nightly-report
      │
      │     The bot you pick is the default bot of its own conversation.
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
      │
 ↑↓ select   Enter choose   Esc close   Ctrl+D exit
```

## 5. WHAT THE FRAMES DO NOT SHOW

| Not shown | Why, and where it is settled |
|-----------|------------------------------|
| Colour | As in the screen: meaning is in the glyph and the label, so a Mono frame is the same frame with every colour reset. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:2002] |
| The cursor in the composer | Drawn as `❯ ` before the draft, the composer's prompt glyph. The real cursor sits after the last character. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:2004] |
| A scrolled transcript | `↑` and `↓` move the window one line and `PgUp` and `PgDn` one window less a line, so the first line the window drew stays in view, in the `main` context. Both count from the line the window at rest ends on, which under a turn too tall for the window is not the transcript's last line, and neither rests on the lines that marker hides. A new message moves the window back to the bottom only when it was already at the bottom, so reading an older message is never interrupted |
| The palette over the Chat tab | The screen's palette frame, unchanged, because the palette is reached from `main` only. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:1830] |
| A send refused before anything was appended | The refused words stand as a failed turn behind the `▎` bar with the reason and `Enter sends it again` under them, and the text is back in the input. `key-map-delta.md` section 4 has the rule |
| Quitting while a send is out | The screen exits at once and draws nothing more. The run goes on and its reply lands in the file, as `pane-contract.md` section 5 says, and the next open draws C6, C7 or C8 |
| The too-small screen | The screen's own frame, unchanged |

---

## 6. SOURCES

| What the frame follows | Pointer |
|------------------------|---------|
| The three bands and the body's rows | [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/frame.rs:59-77] |
| The placeholder these frames replace | The Chat placeholder frame of the first screen design, which these frames replaced, so the screen design no longer holds it |
| The five pane states and the stale title | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/component-inventory.md:45-61] |
| A transcript and a composer in one split body | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:20-40] |
| A one-line draft with a history | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/composer.rs:45-53] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/composer.rs:157-196] |
| The message record a turn reads | `contracts/records.md` section 10 |
| The parked and failed text forms | `contracts/records.md` section 10 and section 17 |
| The unanswered rule | `contracts/cli-json.md` section 3.1 |
