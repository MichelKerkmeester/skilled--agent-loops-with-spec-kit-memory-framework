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

The frame is three bands: the tab strip, the body and the status bar. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/frame.rs:59-77] The body is 22 rows at 80x24 and 38 rows at 120x40, and the pane's own rule above and below its text leaves 20 text rows at 80x24 and 36 at 120x40, which is what the screen's `body_rows()` gives. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs:481-487] The Chat tab only decides what the body holds.

| Body row | 80x24 | 120x40 | Content |
|----------|-------|--------|---------|
| Top rule | 1 | 1 | `── <bot> ───` filled to the column width, titled with the bot and its message count, then `· working` while a send is out, or `· stale <t>` after a failed read |
| Transcript window | 2 to 18 | 2 to 34 | The newest messages that fit, bottom aligned, so the newest line sits just above the composer's rule |
| Composer's top rule | 19 | 35 | `── <bot> ───` filled to the column width, titled with the conversation's bot id |
| Composer | 20 | 36 | `❯ ` and the draft, or `❯ Enter to type` while the pane is not in text entry, over the rows the draft wraps to |
| Composer's bottom rule | 21 | 37 | `──` filled to the column width |
| Bottom rule | 22 | 38 | `──` filled to the column width, the pane's own closer |

A pane whose text is under nine rows keeps the bare `❯` row, with no rules and no bot label.

The Chat body never splits: the transcript and the composer take the whole pane at every width, and only a list body draws a detail pane beside it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/pane.rs:120-127] The facts about the conversation and its newest bot message are a panel the `d` key docks under the transcript, because the transcript has no selected row.

The status bar keeps the frame's last row and counts nothing: it draws the bound keys at its left and one status line at its right. The waiting count is drawn on the Inbox tab's label and in the pane titles, because a parked chat message is an inbox item like any other.

Trailing blanks are trimmed, as in the screen's mockups. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:39] Each frame is exactly 24 or 40 lines and its longest line is exactly its width, because the rule row is drawn full width.

---

## 2. HOW ONE MESSAGE DRAWS

A message is a label line, then its text on lines indented four columns and wrapped at the column width. One blank line separates two messages. The text is the stored `text` split on each line feed, and each line is run through the screen's control character rule before it is drawn, so a reply keeps its paragraph breaks (D10 in `contracts/decisions.md`). [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/component-inventory.md:79] The message record and its nine keys are `contracts/records.md` section 10.

| Message | Label line | Glyph | How the pane knows |
|---------|------------|-------|--------------------|
| Human message with a later bot message | `  <by> → <botId> · <HH:MM>` | none, two blank gutter columns | `role` is `human` |
| Human message with no later bot message, no send in flight | `  <by> → <botId> · <HH:MM> · no reply yet` | none | `role` is `human` and no bot message follows it in file order, which is the unanswered rule of `contracts/cli-json.md` section 3.1 |
| Human message whose send is in flight | as the first row, then one line `· <botId> · working… <t>` under it | `·` on the working line | The pane sent it and its `ChatSent` result has not landed |
| Bot message, a reply | `✓ <botId> · <HH:MM>` | `✓` | `role` is `bot` and `text` starts with neither fixed form below |
| Bot message, a parked question | `! <botId> · <HH:MM>` | `!` | `text` starts with `needs you: `, the fixed form of `contracts/records.md` section 10 |
| Bot message, a failed run | `✗ <botId> · <HH:MM>` | `✗` | `text` starts with `failed: `, the same section's second fixed form |
| Bot message, a redacted reply | as a reply | `✓` | Nothing. The `[redacted: <name>]` token is drawn as stored, and the detail column names the secret |

The glyphs are the screen's own: `✓` done, `✗` failed, `!` needs you, `·` working, each with its ASCII fallback from the screen's glyph table. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/glyph-table.md:25-30] `<HH:MM>` is the message's `at` in UTC, read by the crate's existing `model::parse_utc`, because the crate adds no time crate (A6) and every other frame is drawn in UTC.

A window at rest that cannot hold every message drops whole messages from the top and draws `  ↑ <n> earlier messages · PgUp` in their place, followed by a blank line, so no message is ever drawn without its label. A window scrolled up instead fills every row it has: under the marker and its blank come the lines above the scroll position, cut by line rather than at the start of a message, so one notch of the wheel moves the text by one line, and then the blank and the `↓ <n> newer messages · Jump to bottom · End` marker that lead back down. The count names the messages wholly above the window, those whose label line stands above its first line, and the marker also names the newest operator line among them after a separator, in the muted facts ink and clipped to the row. Where nothing at all stands above the window its first row is a blank, because a count of zero would claim earlier messages and `PgUp` would have nowhere to go, and the conversation's lines stay on the rows they hold under the marker. Where only lines of the first message stand above it the marker names no count and no operator line, reading `  ↑ Earlier lines · PgUp`, which a narrow row shortens to `  ↑ Earlier lines` and then `  ↑ Earlier`.

The composer wraps the draft and draws the rows around the caret, so the character being typed is always on screen, and it grows to five rows before the draft scrolls inside it. `Ctrl+J` adds a line feed, and so does a backslash before `Enter`, while a bare `Enter` sends the line. A stored message can hold line feeds too, which a bot reply brings (D10 in `contracts/decisions.md`).

---

## 3. THE STATE INDEX

| # | State | Context | What the frame settles |
|---|-------|---------|------------------------|
| C1 | Chat, loading | `main` | The first transcript read, before any message exists. The composer is drawn at rest, so `Enter type` always types into a row on screen (Q125) |
| C2 | Chat, empty | `main` | A conversation file that does not exist or holds no line. The composer is ready |
| C3 | Chat, loaded | `main` | Four messages, two bots, the human label with its arrow and the reply glyph |
| C4 | Chat, composing | `chat`, typing | The draft in the composer and the typing footer |
| C5 | Chat, sending | `chat`, typing | The human message already appended, the `working… 3s` line, `sending… 3s` in the title and `Enter send` gone from the footer |
| C6 | Chat, reply arrived | `main` | The new reply under the human message, the count at 6, the detail column naming the run |
| C7 | Chat, parked with its item id | `main` | The `!` glyph, the item id inside the text and the detail column pointing to the inbox |
| C8 | Chat, failed with its reason | `main` | The `✗` glyph, the reason inside the text and the status row line |
| C9 | Chat, redacted reply | `main` | The token drawn as stored and the secret's name in the detail column |
| C10 | Chat, unanswered message | `main` | A human message with no reply and no send in flight, read back after a crash or from another process |
| C11 | Chat, stale with the rows kept | `main` | A failed read that keeps the last messages, `stale 2m` in the title and the stderr line in the status row |
| C12 | Chat, load error with no rows | `main` | A failed first read: the stderr line in the body and the composer at rest under it. A refusal no typed line can fix draws the composer held, with the reason in place of `Enter to type` (Q125) |
| C13 | Chat, bot picker | `chat`, picking | The bot list with the `❯` mark, the picker footer and no composer |

Every frame uses one data set, the screen's: clock `2026-11-25T21:14:04Z`, operator `ada`, bots `archive`, `digest`, `hello` and `nightly-report`, and the open item `20261125T211204Z-7c1e9a40` that the screen's inbox frame already lists for `hello`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:159-175] The conversation is `hello`, whose default bot is `hello`.

---

## 4. THE FRAMES

Each section names the state, then draws it at 80x24 and at 120x40.

### Chat, loading

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello ────────────────────────────────────────────────────────────────────╮
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                            hello · 4 bots ready                            │
 │                         Loading the conversation.                          │
 │                                                                            │
 │                   type + Enter   send to hello                             │
 │                   Alt+1 2 3      Activity Inbox Routines                   │
 │                   ?              every key                                 │
 │                   Esc /          command menu                              │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ Enter to type                                                            │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │                                                                                                             │
 │ D ●│ │                                                                                                             │
 │ N ✗│ │                                                                                                             │
 │ A  │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                            hello · 4 bots ready                                             │
 │    │ │                                          Loading the conversation.                                          │
 │    │ │                                                                                                             │
 │    │ │                                   type + Enter   send to hello                                              │
 │    │ │                                   Alt+1 2 3      Activity Inbox Routines                                    │
 │    │ │                                   ?              every key                                                  │
 │    │ │                                   Esc /          command menu                                               │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ Enter to type                                                                                             │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, empty

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello · 0 messages ───────────────────────────────────────────────────────╮
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                            hello · 4 bots ready                            │
 │                          ✓ Last run ended 2m ago                           │
 │                                                                            │
 │                   type + Enter   send to hello                             │
 │                   Alt+1 2 3      Activity Inbox Routines                   │
 │                   ?              every key                                 │
 │                   Esc /          command menu                              │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ Enter to type                                                            │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello · 0 messages ────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │                                                                                                             │
 │ D ●│ │                                                                                                             │
 │ N ✗│ │                                                                                                             │
 │ A  │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                            hello · 4 bots ready                                             │
 │    │ │                                           ✓ Last run ended 2m ago                                           │
 │    │ │                                                                                                             │
 │    │ │                                   type + Enter   send to hello                                              │
 │    │ │                                   Alt+1 2 3      Activity Inbox Routines                                    │
 │    │ │                                   ?              every key                                                  │
 │    │ │                                   Esc /          command menu                                               │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ Enter to type                                                                                             │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, loaded

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello · 4 messages ───────────────────────────────────────────────────────╮
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │ ❯ what changed on main since yesterday?                                    │
 │   ada → hello · 11m ago                                                    │
 │                                                                            │
 │ • Three merges: the lint fix, the changelog and the CI cache bump.         │
 │   hello · 10m ago                                                          │
 │                                                                            │
 │ ❯ @digest summarize the open review threads                                │
 │   ada → digest · 9m ago                                                    │
 │                                                                            │
 │ • Two threads wait on you: the release notes and the cache key.            │
 │   digest · 9m ago                                                          │
 │                                                                            │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ Enter to type                                                            │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello · 4 messages ────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │ ❯ what changed on main since yesterday?                                                                     │
 │ D ●│ │   ada → hello · 11m ago                                                                                     │
 │ N ✗│ │                                                                                                             │
 │ A  │ │ • Three merges: the lint fix, the changelog and the CI cache bump.                                          │
 │    │ │   hello · 10m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ @digest summarize the open review threads                                                                 │
 │    │ │   ada → digest · 9m ago                                                                                     │
 │    │ │                                                                                                             │
 │    │ │ • Two threads wait on you: the release notes and the cache key.                                             │
 │    │ │   digest · 9m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ Enter to type                                                                                             │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, composing

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello · 4 messages ───────────────────────────────────────────────────────╮
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │ ❯ what changed on main since yesterday?                                    │
 │   ada → hello · 11m ago                                                    │
 │                                                                            │
 │ • Three merges: the lint fix, the changelog and the CI cache bump.         │
 │   hello · 10m ago                                                          │
 │                                                                            │
 │ ❯ @digest summarize the open review threads                                │
 │   ada → digest · 9m ago                                                    │
 │                                                                            │
 │ • Two threads wait on you: the release notes and the cache key.            │
 │   digest · 9m ago                                                          │
 │                                                                            │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ is the release ready?                                                    │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter send   Ctrl+J new line   Esc leave   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello · 4 messages ────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │ ❯ what changed on main since yesterday?                                                                     │
 │ D ●│ │   ada → hello · 11m ago                                                                                     │
 │ N ✗│ │                                                                                                             │
 │ A  │ │ • Three merges: the lint fix, the changelog and the CI cache bump.                                          │
 │    │ │   hello · 10m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ @digest summarize the open review threads                                                                 │
 │    │ │   ada → digest · 9m ago                                                                                     │
 │    │ │                                                                                                             │
 │    │ │ • Two threads wait on you: the release notes and the cache key.                                             │
 │    │ │   digest · 9m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ is the release ready?                                                                                     │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Enter send   Ctrl+J new line   Esc leave   Ctrl+D exit
```

### Chat, sending

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello · 5 messages · working ─────────────────────────────────────────────╮
 │ ❯ what changed on main since yesterday?                                    │
 │   ada → hello · 11m ago                                                    │
 │                                                                            │
 │ • Three merges: the lint fix, the changelog and the CI cache bump.         │
 │   hello · 10m ago                                                          │
 │                                                                            │
 │ ❯ @digest summarize the open review threads                                │
 │   ada → digest · 9m ago                                                    │
 │                                                                            │
 │ • Two threads wait on you: the release notes and the cache key.            │
 │   digest · 9m ago                                                          │
 │                                                                            │
 │ ❯ is the release ready?                                                    │
 │   ada → hello · 2m ago                                                     │
 │                                                                            │
 │ ⠦ hello is working… 3s                                                     │
 │                                                                            │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯                                                                          │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter queue   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello · 5 messages · working ──────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │ ❯ what changed on main since yesterday?                                                                     │
 │ D ●│ │   ada → hello · 11m ago                                                                                     │
 │ N ✗│ │                                                                                                             │
 │ A  │ │ • Three merges: the lint fix, the changelog and the CI cache bump.                                          │
 │    │ │   hello · 10m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ @digest summarize the open review threads                                                                 │
 │    │ │   ada → digest · 9m ago                                                                                     │
 │    │ │                                                                                                             │
 │    │ │ • Two threads wait on you: the release notes and the cache key.                                             │
 │    │ │   digest · 9m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ is the release ready?                                                                                     │
 │    │ │   ada → hello · 2m ago                                                                                      │
 │    │ │                                                                                                             │
 │    │ │ ⠦ hello is working… 3s                                                                                      │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯                                                                                                           │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Enter queue   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit
```

### Chat, reply arrived

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello · 6 messages ───────────────────────────────────────────────────────╮
 │   ↑ 1 earlier message · PgUp · what changed on main since yesterday?       │
 │                                                                            │
 │ • Three merges: the lint fix, the changelog and the CI cache bump.         │
 │   hello · 10m ago                                                          │
 │                                                                            │
 │ ❯ @digest summarize the open review threads                                │
 │   ada → digest · 9m ago                                                    │
 │                                                                            │
 │ • Two threads wait on you: the release notes and the cache key.            │
 │   digest · 9m ago                                                          │
 │                                                                            │
 │ ❯ is the release ready?                                                    │
 │   ada → hello · 2m ago                                                     │
 │                                                                            │
 │ • Yes. CI is green and the changelog is merged.                            │
 │   hello · now                                                              │
 │                                                                            │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ Enter to type                                                            │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello · 6 messages ────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │ ❯ what changed on main since yesterday?                                                                     │
 │ D ●│ │   ada → hello · 11m ago                                                                                     │
 │ N ✗│ │                                                                                                             │
 │ A  │ │ • Three merges: the lint fix, the changelog and the CI cache bump.                                          │
 │    │ │   hello · 10m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ @digest summarize the open review threads                                                                 │
 │    │ │   ada → digest · 9m ago                                                                                     │
 │    │ │                                                                                                             │
 │    │ │ • Two threads wait on you: the release notes and the cache key.                                             │
 │    │ │   digest · 9m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ is the release ready?                                                                                     │
 │    │ │   ada → hello · 2m ago                                                                                      │
 │    │ │                                                                                                             │
 │    │ │ • Yes. CI is green and the changelog is merged.                                                             │
 │    │ │   hello · now                                                                                               │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ Enter to type                                                                                             │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, parked with its item id

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello · 6 messages ───────────────────────────────────────────────────────╮
 │   ↑ 1 earlier message · PgUp · what changed on main since yesterday?       │
 │                                                                            │
 │ • Three merges: the lint fix, the changelog and the CI cache bump.         │
 │   hello · 10m ago                                                          │
 │                                                                            │
 │ ❯ @digest summarize the open review threads                                │
 │   ada → digest · 9m ago                                                    │
 │                                                                            │
 │ • Two threads wait on you: the release notes and the cache key.            │
 │   digest · 9m ago                                                          │
 │                                                                            │
 │ ❯ is the release ready?                                                    │
 │   ada → hello · 2m ago                                                     │
 │                                                                            │
 │ ● needs you: Ship the release? (item 20261125T211204Z-7c1e9a40)            │
 │   hello · 1m ago                                                           │
 │                                                                            │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ Enter to type                                                            │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello · 6 messages ────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │ ❯ what changed on main since yesterday?                                                                     │
 │ D ●│ │   ada → hello · 11m ago                                                                                     │
 │ N ✗│ │                                                                                                             │
 │ A  │ │ • Three merges: the lint fix, the changelog and the CI cache bump.                                          │
 │    │ │   hello · 10m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ @digest summarize the open review threads                                                                 │
 │    │ │   ada → digest · 9m ago                                                                                     │
 │    │ │                                                                                                             │
 │    │ │ • Two threads wait on you: the release notes and the cache key.                                             │
 │    │ │   digest · 9m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ is the release ready?                                                                                     │
 │    │ │   ada → hello · 2m ago                                                                                      │
 │    │ │                                                                                                             │
 │    │ │ ● needs you: Ship the release? (item 20261125T211204Z-7c1e9a40)                                             │
 │    │ │   hello · 1m ago                                                                                            │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ Enter to type                                                                                             │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, failed with its reason

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello · 6 messages ───────────────────────────────────────────────────────╮
 │                                                                            │
 │                                                                            │
 │   ↑ 2 earlier messages · PgUp · what changed on main since yesterday?      │
 │                                                                            │
 │ ❯ @digest summarize the open review threads                                │
 │   ada → digest · 9m ago                                                    │
 │                                                                            │
 │ • Two threads wait on you: the release notes and the cache key.            │
 │   digest · 9m ago                                                          │
 │                                                                            │
 │ ❯ is the release ready?                                                    │
 │   ada → hello · 2m ago                                                     │
 │                                                                            │
 │ ✗ failed: executor exited 1                                                │
 │   hello · 1m ago                                                           │
 │                                                                            │
 │ ✗ bots: chat --message exited 1: executor exited 1 · Enter type            │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ Enter to type                                                            │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello · 6 messages ────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │ ❯ what changed on main since yesterday?                                                                     │
 │ D ●│ │   ada → hello · 11m ago                                                                                     │
 │ N ✗│ │                                                                                                             │
 │ A  │ │ • Three merges: the lint fix, the changelog and the CI cache bump.                                          │
 │    │ │   hello · 10m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ @digest summarize the open review threads                                                                 │
 │    │ │   ada → digest · 9m ago                                                                                     │
 │    │ │                                                                                                             │
 │    │ │ • Two threads wait on you: the release notes and the cache key.                                             │
 │    │ │   digest · 9m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ is the release ready?                                                                                     │
 │    │ │   ada → hello · 2m ago                                                                                      │
 │    │ │                                                                                                             │
 │    │ │ ✗ failed: executor exited 1                                                                                 │
 │    │ │   hello · 1m ago                                                                                            │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ✗ bots: chat --message exited 1: executor exited 1 · Enter type                                             │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ Enter to type                                                                                             │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, redacted reply

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello · 6 messages ───────────────────────────────────────────────────────╮
 │   ↑ 1 earlier message · PgUp · what changed on main since yesterday?       │
 │                                                                            │
 │ • Three merges: the lint fix, the changelog and the CI cache bump.         │
 │   hello · 10m ago                                                          │
 │                                                                            │
 │ ❯ @digest summarize the open review threads                                │
 │   ada → digest · 9m ago                                                    │
 │                                                                            │
 │ • Two threads wait on you: the release notes and the cache key.            │
 │   digest · 9m ago                                                          │
 │                                                                            │
 │ ❯ where is the release token kept?                                         │
 │   ada → hello · 1m ago                                                     │
 │                                                                            │
 │ • It is [redacted: release-token], kept in the vault.                      │
 │   hello · now                                                              │
 │                                                                            │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ Enter to type                                                            │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello · 6 messages ────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │ ❯ what changed on main since yesterday?                                                                     │
 │ D ●│ │   ada → hello · 11m ago                                                                                     │
 │ N ✗│ │                                                                                                             │
 │ A  │ │ • Three merges: the lint fix, the changelog and the CI cache bump.                                          │
 │    │ │   hello · 10m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ @digest summarize the open review threads                                                                 │
 │    │ │   ada → digest · 9m ago                                                                                     │
 │    │ │                                                                                                             │
 │    │ │ • Two threads wait on you: the release notes and the cache key.                                             │
 │    │ │   digest · 9m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ where is the release token kept?                                                                          │
 │    │ │   ada → hello · 1m ago                                                                                      │
 │    │ │                                                                                                             │
 │    │ │ • It is [redacted: release-token], kept in the vault.                                                       │
 │    │ │   hello · now                                                                                               │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ Enter to type                                                                                             │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, unanswered message

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello · 5 messages ───────────────────────────────────────────────────────╮
 │                                                                            │
 │                                                                            │
 │ ❯ what changed on main since yesterday?                                    │
 │   ada → hello · 11m ago                                                    │
 │                                                                            │
 │ • Three merges: the lint fix, the changelog and the CI cache bump.         │
 │   hello · 10m ago                                                          │
 │                                                                            │
 │ ❯ @digest summarize the open review threads                                │
 │   ada → digest · 9m ago                                                    │
 │                                                                            │
 │ • Two threads wait on you: the release notes and the cache key.            │
 │   digest · 9m ago                                                          │
 │                                                                            │
 │ ❯ is the release ready?                                                    │
 │   ada → hello · 2m ago · no reply yet                                      │
 │                                                                            │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ Enter to type                                                            │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello · 5 messages ────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │ ❯ what changed on main since yesterday?                                                                     │
 │ D ●│ │   ada → hello · 11m ago                                                                                     │
 │ N ✗│ │                                                                                                             │
 │ A  │ │ • Three merges: the lint fix, the changelog and the CI cache bump.                                          │
 │    │ │   hello · 10m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ @digest summarize the open review threads                                                                 │
 │    │ │   ada → digest · 9m ago                                                                                     │
 │    │ │                                                                                                             │
 │    │ │ • Two threads wait on you: the release notes and the cache key.                                             │
 │    │ │   digest · 9m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ is the release ready?                                                                                     │
 │    │ │   ada → hello · 2m ago · no reply yet                                                                       │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ Enter to type                                                                                             │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, stale with the rows kept

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello · 4 messages · stale 2m ────────────────────────────────────────────╮
 │                                                                            │
 │                                                                            │
 │ ❯ what changed on main since yesterday?                                    │
 │   ada → hello · 11m ago                                                    │
 │                                                                            │
 │ • Three merges: the lint fix, the changelog and the CI cache bump.         │
 │   hello · 10m ago                                                          │
 │                                                                            │
 │ ❯ @digest summarize the open review threads                                │
 │   ada → digest · 9m ago                                                    │
 │                                                                            │
 │ • Two threads wait on you: the release notes and the cache key.            │
 │   digest · 9m ago                                                          │
 │                                                                            │
 │   Messages from the last successful read stay on screen.                   │
 │                                                                            │
 │ ✗ bots: chat --transcript --json exited 1: conversation file u… · r retry  │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ Enter to type                                                            │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello · 4 messages · stale 2m ─────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │ ❯ what changed on main since yesterday?                                                                     │
 │ D ●│ │   ada → hello · 11m ago                                                                                     │
 │ N ✗│ │                                                                                                             │
 │ A  │ │ • Three merges: the lint fix, the changelog and the CI cache bump.                                          │
 │    │ │   hello · 10m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │ ❯ @digest summarize the open review threads                                                                 │
 │    │ │   ada → digest · 9m ago                                                                                     │
 │    │ │                                                                                                             │
 │    │ │ • Two threads wait on you: the release notes and the cache key.                                             │
 │    │ │   digest · 9m ago                                                                                           │
 │    │ │                                                                                                             │
 │    │ │   Messages from the last successful read stay on screen.                                                    │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ✗ bots: chat --transcript --json exited 1: conversation file unreadable · r retry                           │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ Enter to type                                                                                             │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, load error with no rows

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ hello ────────────────────────────────────────────────────────────────────╮
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                   No messages yet. The last read failed.                   │
 │                                                                            │
 │                   Alt+1 2 3      Activity Inbox Routines                   │
 │                   ?              every key                                 │
 │                   Esc /          command menu                              │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │ ✗ bots: chat --transcript --json exited 1: conversation file u… · r retry  │
 │ ───────────────────────────────────────────────────────────────── hello ── │
 │ ❯ Enter to type                                                            │
 │ ────────────────────────────────────────────────────────────────────────── │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ hello ─────────────────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │                                                                                                             │
 │ D ●│ │                                                                                                             │
 │ N ✗│ │                                                                                                             │
 │ A  │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                   No messages yet. The last read failed.                                    │
 │    │ │                                                                                                             │
 │    │ │                                   Alt+1 2 3      Activity Inbox Routines                                    │
 │    │ │                                   ?              every key                                                  │
 │    │ │                                   Esc /          command menu                                               │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │ ✗ bots: chat --transcript --json exited 1: conversation file unreadable · r retry                           │
 │    │ │ ────────────────────────────────────────────────────────────────────────────────────────────────── hello ── │
 │    │ │ ❯ Enter to type                                                                                             │
 │    │ │ ─────────────────────────────────────────────────────────────────────────────────────────────────────────── │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
```

### Chat, bot picker

**80x24**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              read 0s ago
 ╭─ choose a bot ─────────────────────────────────────────────────────────────╮
 │   archive                                                                  │
 │   digest                                                                   │
 │ ❯ hello                                                                    │
 │   nightly-report                                                           │
 │                                                                            │
 │   The bot you pick is the default bot of its own conversation.             │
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
 ↑↓ select   Enter choose   Esc close   Ctrl+D exit
```

**120x40**

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                      read 0s ago
 ╭────╮ ╭─ choose a bot ──────────────────────────────────────────────────────────────────────────────────────────────╮
 │[H]●│ │   archive                                                                                                   │
 │ D ●│ │   digest                                                                                                    │
 │ N ✗│ │ ❯ hello                                                                                                     │
 │ A  │ │   nightly-report                                                                                            │
 │    │ │                                                                                                             │
 │    │ │   The bot you pick is the default bot of its own conversation.                                              │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 │    │ │                                                                                                             │
 ╰────╯ ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 ↑↓ select   Enter choose   Esc close   Ctrl+D exit
```

## 5. WHAT THE FRAMES DO NOT SHOW

| Not shown | Why, and where it is settled |
|-----------|------------------------------|
| Colour | As in the screen: meaning is in the glyph and the label, so a Mono frame is the same frame with every colour reset. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:2002] |
| The cursor in the composer | Drawn as `> ` before the draft, as the screen draws free text. The real cursor sits after the last character. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:2004] |
| A scrolled transcript | `↑` and `↓` move the window one line and `PgUp` and `PgDn` one window less a line, so the first line the window drew stays in view, in the `main` context. Both count from the line the window at rest ends on, which under a turn too tall for the window is not the transcript's last line, and neither rests on the lines that marker hides. A new message moves the window back to the bottom only when it was already at the bottom, so reading an older message is never interrupted |
| The palette over the Chat tab | The screen's palette frame, unchanged, because the palette is reached from `main` only. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md:1830] |
| A send refused before anything was appended | It draws frame C4 with the refusal's first stderr line in the status row, the draft kept and no new message. `key-map-delta.md` section 4 has the rule |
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
| The message record the label reads | `contracts/records.md` section 10 |
| The parked and failed text forms | `contracts/records.md` section 10 and section 17 |
| The unanswered rule | `contracts/cli-json.md` section 3.1 |
