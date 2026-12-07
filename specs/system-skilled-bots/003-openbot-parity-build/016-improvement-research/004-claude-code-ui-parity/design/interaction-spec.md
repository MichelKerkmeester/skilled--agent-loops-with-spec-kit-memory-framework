---
title: "Design: Claude Code parity interaction spec"
description: "The six interaction areas of the terminal screen after Claude Code parity, each drawn at 80x24 and at 24x8, and one exact rule for each of the 32 UI rows of the research."
trigger_phrases:
  - "claude code parity interaction spec"
  - "bots ui approval prompt list"
  - "bots ui parity frames"
importance_tier: "important"
contextType: "implementation"
version: 1.0.0.0
---

# Claude Code parity interaction spec

This file is the target the screen children of phase 018 build to: 001 for the prompt's list, wrap and scroll, 003 for the screen fixes, 009 for the commands and 013 for the standing grant. It turns the 32 rows of `research/research.md` into six drawn areas and one rule per row. The keys it names are in `design/key-map.md`, and no rule here binds before that file's last line reads `| **Approved** | Met |`.

It mirrors interaction patterns only. Every label, hint and line of text in the frames is written for this screen. The build goal's D1 to D6 stand as they are. Every action in this file follows a key the operator presses. No key and no rule lets a bot start, queue, schedule or answer a run of any bot.

**The bands.** A frame is seven bands, and the body takes the rows the other six leave. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:69]

| Band | 80x24 | 24x8 | Holds |
|------|-------|------|-------|
| Header | row 1 | row 1 | The bot count and the index age |
| Tab bar | row 2 | row 2 | The four tabs, the active one in `[ ]` |
| Rule | row 3 | row 3 | A rule, or the title of a panel in a short frame |
| Body | rows 4 to 20 | row 4 | The pane, or a panel |
| Banner | row 21 | row 5 | The count of open items |
| Status row | row 22 | row 6 | The status line of section 6 |
| Footer | rows 23 to 24 | rows 7 to 8 | Two key lines |

**The short frame.** The body is the terminal's rows less seven, so it is 17 rows at 80x24 and one row at 24x8. [SOURCE: .skilled/crates/bots-tui/src/state.rs:606] A frame is short when its body has fewer than 10 rows, which is a terminal of 8 to 16 rows. Today a short frame hides most of a panel: at 24x8 the prompt's rectangle is one row high and has no inner row to draw in. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:186] This file gives every panel a second form for the short frame. The composer has a rule of its own in section 2.

- **Bordered form**, body of 10 rows or more. The panel is a bordered box in the body, sized and centred as the prompt's rectangle is today. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:40] The command menu takes the whole body height.
- **Compact form**, body under 10 rows. The panel has no border. The rule row becomes its title, `─ <title> ───`, and its lines fill the body, the banner row and the status row. The header, the tab bar and the two footer lines stay. Blank separator lines are left out.
- **Hidden lines.** A panel counts the lines above and below its view as `↑n` and `↓n`. The bordered form draws `↑n` at the right end of the top border and `↓n` at the right end of the bottom border. The compact form draws both at the right end of its title rule.
- **The switch.** A bordered prompt shows its body less three rows, which are its two borders and its status line, up to 14 lines. A compact prompt shows its body plus two. So a bordered prompt never shows fewer than 7 lines and a compact one shows 3 to 11. The count still drops at the switch, from 11 lines on a 16-row terminal to 7 on a 17-row one, because the bordered form spends five rows the compact form does not: two borders, its status line, the banner and the status row. No switch point removes the drop, so it is accepted. Every hidden line is counted and the panel's own keys reach it. The menu and the help panel have no status line, so they lose one line less.

**How to read a frame.** Trailing blanks are trimmed. Each frame is exactly 24 or 8 lines and no line is wider than the frame. `█` marks the cell the terminal cursor sits on and is not a drawn character. `❯` is the prompt's cursor and `›` is the focus mark the lists and the menu use today, each drawn with reverse video on its row. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:181] Under `--ascii` each mark this file adds has a fallback: `❯` draws as `>`, `↑` as `^`, `↓` as `v`, `←→` as `<>` and each new rule as `-`. The fallbacks of today's marks belong to finding F114 in child 003.

A band this file does not change is drawn as the crate draws it today. That is why the header and the tab bar are cut at 24 columns, and why the active tab is out of view on the Routines and Chat tabs at 24x8: the bar is one line of 45 columns drawn into the width. [SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:41] Closing that gap belongs to finding F113 in child 003.

---

## 1. Approval prompt

**Today.** The prompt is a single-key panel with two shapes. A decision item offers `t`, `n` and `y`, and a choice item offers `n` and a digit. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:298] No row of its context moves a cursor, and `Enter` is bound in text mode only. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:356] The prompt's context is the only live one while it is open. [SOURCE: .skilled/crates/bots-tui/src/state.rs:852] Text mode opens only when the item has no options. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1723] Nine options at most are drawn, and a tenth is answered from the command line. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:146] Each line is cut to the panel width and lines past the panel height are dropped. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:193] The title reads `Approval` for both shapes. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:181] A grant is one read-only line. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:97] An answer carries one of two scopes, once or deny. [SOURCE: .skilled/crates/bots-tui/src/state.rs:487] `Esc` and `Ctrl+C` close and write nothing. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1696]

**After parity.** Both shapes draw one numbered list, and every way to answer is a row of it.

| Shape | Title | Rows, top to bottom |
|-------|-------|---------------------|
| Decision, an item with no options | `Approval` | `Approve once`. The standing-grant row, when UI-30 allows it. `Deny`. `Type an answer…` |
| Choice, an item with options | `Question` | One row per option, in payload order. `Deny`. `Type an answer…` |

- **Cursor.** `Up` and `Down` move a `❯` cursor. It starts on no row, because `Enter` is the key that opened the item from the inbox and a second `Enter` must answer nothing. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:289] From no row, `Down` goes to the first row and `Up` to the last. At either end the cursor stops.
- **Pick.** `Enter` picks the row under the cursor and does nothing while the cursor is on no row. `1` to `9` pick the row at that position in both shapes. `y`, `n` and `t` stay as shortcuts for `Approve once`, `Deny` and `Type an answer…`. Every answer row sends at once with the scope it sends today: once for an approval, an option or a typed line, deny for `Deny`. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1710]
- **What a digit sends.** On a decision item `1` sends approve once. In both shapes the digit of the `Deny` row sends deny, as `Enter` on that row does. Today a digit does nothing on a decision item, and on a choice item a digit past the last option does nothing. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1714] So this list replaces two rules of today's approved key map: with no options `1` is unbound, and only `n` denies. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:84] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:96] The operator set the numbered list on 2026-11-29, and `design/key-map.md` names both changes for the approval.
- **Type.** `Type an answer…` opens the text mode the decision shape has today, on a choice item too. In it every printable key is text, `Enter` sends the line and `Esc` closes the prompt.
- **Standing grant.** The grant row sends nothing when picked. It opens a `confirm` line that names the kind, the bot and the expiry. `Enter` confirms and `Esc` goes back to the list, with the cursor on the grant row. No letter key picks it.
- **Confirm line in view.** Opening the confirm line moves the view so that the chosen row and the whole confirm line are in view. Where both do not fit, the confirm line is in view from its first line. In the compact form the confirm line takes the whole view and drops its `confirm` label, and the title rule counts the lines above it.
- **Wrap and scroll.** Text wraps at word breaks with the rule the transcript uses, and nothing is cut or dropped. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1928] A row's later lines start under its text. The view starts at the top. After `Up` or `Down` it moves only as far as shows the whole row under the cursor. A row taller than the view puts its first line at the top of the view, and its lines below the view are counted in `↓n`. Rows past the ninth have no digit and are reached with the cursor.
- **Paging.** `PgUp` and `PgDn` move the view by its own height and stop at the first and the last line. A row with a line still in view keeps the cursor. When no line of the cursor's row is left in view, the cursor goes back to no row, so it never rests on a row that is out of view.
- **Shown before sent.** A row or a confirm line is shown when all of it is in view. One that is taller than the view is shown when its last line is on the last line of the view. `Enter` picks a row, and confirms a confirm line, only while it is shown. Otherwise the press moves the view toward the place where it is shown, by the view's height at most, and sends nothing. A digit follows the same rule for its row: on a row that is not shown the press puts the cursor on that row, brings it into view and sends nothing. While the first line of the cursor's row is above the view, `❯` is drawn on the first line of that row in view. `y`, `n` and `t` are not held back, because the footer names what each one does.
- **Status.** The bordered form keeps its last inner row for the status line, as today. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:191] The compact form gives its last row to the status line only while an answer is out, refused or no longer possible.
- **Cancel.** `Esc` and `Ctrl+C` close the prompt and write nothing, as today. The item stays open in the inbox.

Frame: Approval prompt, decision item with a grant row, cursor on row 1 at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity  [2 Inbox]  3 Routines   4 Chat
────────────────────────────────────────────────────────────────────────────────
 ┌ Approval ──────────────────────────────────────────────────────────────────┐
 │ hello · open · 2m ago                                                      │
 │                                                                            │
 │ Post the 4.2.0 release notes to the #releases channel?                     │
 │                                                                            │
 │ ❯ 1. Approve once                                                          │
 │   2. Approve and stop asking for send from hello until 22:12 UTC           │
 │   3. Deny                                                                  │
 │   4. Type an answer…                                                       │
 │                                                                            │
 │ grant    kind send · rung kind                                             │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │ status   ready                                                             │
 └────────────────────────────────────────────────────────────────────────────┘

1 working · read 21s ago
↑↓ move · 1-9 pick · t type · n deny · y approve once · Esc close
Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit
```

Frame: Approval prompt, confirm line of the standing grant at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity  [2 Inbox]  3 Routines   4 Chat
────────────────────────────────────────────────────────────────────────────────
 ┌ Approval ──────────────────────────────────────────────────────────────────┐
 │ hello · open · 2m ago                                                      │
 │                                                                            │
 │ Post the 4.2.0 release notes to the #releases channel?                     │
 │                                                                            │
 │   1. Approve once                                                          │
 │ ❯ 2. Approve and stop asking for send from hello until 22:12 UTC           │
 │   3. Deny                                                                  │
 │   4. Type an answer…                                                       │
 │                                                                            │
 │ grant    kind send · rung kind                                             │
 │                                                                            │
 │ confirm  Approve this and stop asking for send from hello until 22:12 UTC? │
 │                                                                            │
 │                                                                            │
 │ status   waiting for Enter · nothing is written yet                        │
 └────────────────────────────────────────────────────────────────────────────┘

1 working · read 21s ago
Enter confirm · Esc back
PgUp/PgDn page · Ctrl+C close · Ctrl+D exit
```

The question below is 414 characters and wraps to six lines. With the cursor on the last of the twelve options, eight lines are above the view and two rows are below it.

Frame: Question prompt, long question and twelve options, cursor on row 12 at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity  [2 Inbox]  3 Routines   4 Chat
────────────────────────────────────────────────────────────────────────────────
 ┌ Question ────────────────────────────────────────────────────────────── ↑8 ┐
 │                                                                            │
 │    1. email to the whole team                                              │
 │    2. chat, in #platform                                                   │
 │    3. chat, in #platform-leads                                             │
 │    4. chat, as a thread under Monday's planning post                       │
 │    5. both email and chat, with the chat post holding only the first       │
 │       paragraph and a link to the full text                                │
 │    6. the wiki page for weekly notes                                       │
 │    7. a draft for ada to review first                                      │
 │    8. the release notes folder                                             │
 │    9. hold it until Monday 09:00                                           │
 │   10. split it into one post per section                                   │
 │   11. skip this week                                                       │
 │ ❯ 12. ask me again in one hour                                             │
 │ status   ready                                                             │
 └──────────────────────────────────────────────────────────────────────── ↓2 ┘

1 working · read 21s ago
↑↓ move · 1-9 pick · t type · n deny · Esc close
Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit
```

Frame: Approval prompt, compact form, cursor on row 1 at 24x8

```text
bots · 4 bots · index 12
  1 Activity  [2 Inbox]
─ Approval ──────── ↓8 ─
hello · open · 2m ago
Ship the release?
❯ 1. Approve once
↑↓ move · Esc close
Enter pick · Ctrl+D exit
```

In the compact frame the prompt holds 11 lines and the view shows three, so the title rule counts eight below.

The grant row is four lines at 24 columns and the view is three. When `Down` reaches it, its first line takes the top of the view. Three lines are above the view and five are below, the row's last line among them.

Frame: Approval prompt, compact form, cursor on the grant row at 24x8

```text
bots · 4 bots · index 12
  1 Activity  [2 Inbox]
─ Approval ───── ↑3 ↓5 ─
❯ 2. Approve and stop
     asking for send
     from hello until
↑↓ move · Esc close
Enter pick · Ctrl+D exit
```

The row above is not shown yet, so the first `Enter` moves the view down one line and sends nothing. The second `Enter` opens the confirm line, which takes the whole view. The 11 lines of the prompt are counted above it.

Frame: Approval prompt, compact form, confirm line of the standing grant at 24x8

```text
bots · 4 bots · index 12
  1 Activity  [2 Inbox]
─ Approval ─────── ↑11 ─
Approve this and stop
asking for send from
hello until 22:12 UTC?
Enter confirm · Esc back
Ctrl+D exit
```

---

## 2. Prompt box

**Today.** The composer is one unbordered row, `[<bot>] > ` and the draft, under a blank row. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1235] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1412] A draft wider than the row shows only its tail. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1239] The composer has no caret, because the screen hides the terminal cursor and only the prompt places it. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:43] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:222] Typing is a mode entered with `Enter`. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:432] The draft is edited at its end only, one push per key and one pop per `Backspace`. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1342] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1348] The key mapper turns `Left`, `Right`, `Home` and `End` into a key no row binds. [SOURCE: .skilled/crates/bots-tui/src/event.rs:174] A draft is one line: `Enter` sends it and a paste turns each line break into a space. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:456] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1893] No key clears a draft, and `Esc` and `Ctrl+C` leave and keep it. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1403] The history lives in memory and the first `Up` replaces the whole draft. [SOURCE: .skilled/crates/bots-tui/src/state.rs:192] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1367] Control and bidirectional characters are masked when drawn. Zero-width and tag characters are not, and all of them stay in the draft. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:260] The list rows start on the body's third row and the composer is the last of them, so a body under 5 rows does not draw it. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:271] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1364]

**After parity.** Typing stays a mode entered with `Enter`, and one send is out at a time, as today. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:457]

- **Frame.** In a body of 6 rows or more the composer sits between two full-width rules. The top rule carries the bot id as its title, `── <bot> ───`, and replaces today's blank row. The first draft row starts with `> ` and later rows with two spaces. The rules draw in the accent colour while typing and dim otherwise. Under `--mono` they draw in the reset colour, and under `--ascii` with `-`.
- **Bare row.** In a body under 6 rows the composer is today's bare row, `[<bot>] > `. While typing it takes the last body row at every height, so it is drawn at 24x8. The composer switches at 6 body rows and not at the panels' 10, because its two rules cost two rows where a panel's border, status line and covered rows cost five.
- **Rows.** The draft wraps at the composer width and breaks at each line feed. It draws at most 5 rows. Each row past the first is taken from the transcript window, and only while the window keeps 3 rows. A longer draft draws the rows around the caret and counts the hidden ones on the rules: `↑n` at the right end of the top rule and `↓n` at the right end of the bottom rule. The bare row draws the caret's row. When the draft has more than one row it keeps its last four columns for `+n`, the count of rows not drawn.
- **Caret.** While typing, the terminal cursor sits on the caret cell. `Left` and `Right` move it one character. `Home` and `End` move it to the start and the end of its line, where a line ends at a line feed. Typing inserts at the caret and `Backspace` deletes the character before it.
- **Lines.** `Ctrl+J` inserts a line feed at the caret. A paste keeps its line feeds, with a carriage return and line feed pair or a lone carriage return read as one line feed. `Enter` still sends.
- **Up and Down.** In a draft of more than one row `Up` and `Down` move the caret one row and keep its column. `Up` on the first row and `Down` on the last row recall history, as they do today on a one-row draft.
- **History.** The first good transcript read after a bot is chosen fills the history with that conversation's human messages. `Ctrl+U` clears the draft and keeps it as the newest history line.
- **Hint.** An empty draft draws the dim hint `Enter sends` while `Enter` is bound. Outside typing the composer draws `(Enter to type)`, as today. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1241]
- **Send.** `Enter` removes hidden characters from the draft before it sends, and the status row names the count.

Frame: Composer, a two-row draft with the caret at its end at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity   2 Inbox   3 Routines  [4 Chat]
────────────────────────────────────────────────────────────────────────────────
Chat · hello · 4 messages

  ada → hello · 21:02
    what changed on main since yesterday?

✓ hello · 21:03
    Three merges: the lint fix, the changelog and the CI cache bump.

  ada → digest · 21:04
    @digest summarize the open review threads

✓ digest · 21:04
    Two threads wait on you: the release notes and the cache key.
── hello ───────────────────────────────────────────────────────────────────────
> is the release ready to ship today, or should it wait until the cache key
  thread is closed and the notes are signed off?█
────────────────────────────────────────────────────────────────────────────────
! 2 pending approvals · Alt+2 → inbox
1 working · read 38s ago
type message · Enter send · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear
Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit
```

In the frame below the cursor sits on the first cell of the hint.

Frame: Composer, an empty draft and its hint at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity   2 Inbox   3 Routines  [4 Chat]
────────────────────────────────────────────────────────────────────────────────
Chat · hello · 4 messages


  ada → hello · 21:02
    what changed on main since yesterday?

✓ hello · 21:03
    Three merges: the lint fix, the changelog and the CI cache bump.

  ada → digest · 21:04
    @digest summarize the open review threads

✓ digest · 21:04
    Two threads wait on you: the release notes and the cache key.
── hello ───────────────────────────────────────────────────────────────────────
> Enter sends
────────────────────────────────────────────────────────────────────────────────
! 2 pending approvals · Alt+2 → inbox
1 working · read 38s ago
type message · Enter send · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear
Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit
```

The draft below holds four line feeds and wraps to six rows. Five are drawn, the top rule counts the one above and the transcript window gives up four rows.

Frame: Composer, a six-row draft with five rows drawn at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity   2 Inbox   3 Routines  [4 Chat]
────────────────────────────────────────────────────────────────────────────────
Chat · hello · 4 messages


  ↑ 2 earlier messages · PgUp

  ada → digest · 21:04
    @digest summarize the open review threads

✓ digest · 21:04
    Two threads wait on you: the release notes and the cache key.
── hello ────────────────────────────────────────────────────────────────── ↑1 ─
  1. The cache key thread is closed and the key ends in the lockfile hash on
  every runner, the nightly one too.
  2. The release notes name the lint fix, the changelog and the CI cache bump.
  3. Nobody reverted the changelog merge since 21:03.
  If all three hold, say so in one line.█
────────────────────────────────────────────────────────────────────────────────
! 2 pending approvals · Alt+2 → inbox
1 working · read 38s ago
type message · Enter send · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear
Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit
```

Frame: Composer, bare row with the caret's row and the hidden-row count at 24x8

```text
bots · 4 bots · index 12
  1 Activity   2 Inbox
────────────────────────
[hello] > today?█     +4
! 2 pending approvals ·
1 working · read 9s ago
type message · Esc leave
Ctrl+D exit
```

At 24 columns the bare row leaves 10 columns for the draft once four are kept for the count, so the draft `is the release ready to ship today?` wraps to five rows. The frame draws the fifth and counts four.

---

## 3. Slash menu

**Today.** `/` is bound in no context: no row of the key table matches it. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:751] `Ctrl+P` and `?` open one palette. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:69] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:77] Its entries are the distinct footer labels of the main, inbox and list contexts, so it holds no operator verb, and the chat rows are not in the list it is built from. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:795] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:808] `Enter` on an entry that is not bound where the palette was opened closes it and says nothing. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1202] The filter is a case-blind substring match in table order, and every typed character arms the first row again. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:818] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1178] A filter that matches nothing draws nothing under the filter line. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:184] The panel is 8 rows high at most and shows 4 entries with no count. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:105] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:556]

**After parity.** `/` and `Ctrl+P` open the command menu from the `main` and `inbox` contexts. `?` no longer opens it. The five verbs are the ones child 009 plans to send through the write worker, each behind a confirm line. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:460]

| Command | What it does | Listed when | Confirm line |
|---------|--------------|-------------|--------------|
| `run` | Sends `run -- <bot>` through the write worker | The opening tab names a bot | Yes |
| `pause` | Sends `pause -- <bot>` | The opening tab names a bot | Yes |
| `resume` | Sends `resume -- <bot>` | The opening tab names a bot | Yes |
| `enable` | Sends `enable -- <bot>` | The opening tab names a bot | Yes |
| `disable` | Sends `disable -- <bot>` | The opening tab names a bot | Yes |
| `open` | Opens the selected item's prompt, as `Enter` does in the inbox list. It is the open item of 009's approved delta (Q040) | The opening tab is Inbox and an item is selected | No |
| `bot` | Sets the named bot as the chosen bot, as `Enter` in the Chat tab's picker does, and only then selects the Chat tab, so the tab opens on that bot and not on the picker. On the Chat tab it re-reads the conversation the tab already shows. It is the go to bot of 009's approved delta (Q040) | The opening tab names a bot that is in the picker's list | No |
| `filter` | Keeps the rows of the opening list whose bot id contains the argument. With no argument it clears the filter | The opening tab is Activity, Inbox or Routines | No |

- **The bot.** A tab names a bot through its selected row on Activity, Inbox and Routines and through the chosen bot on Chat. The entry line shows the exact command, so the operator reads the bot id before picking.
- **The filter line.** The first line draws `/` and what was typed. The text up to the first space filters the entries. The text after it is the argument of the command that runs.
- **Confirm line.** `Enter` on a write verb sends nothing. It draws a `confirm` line that names the exact command. A second `Enter` sends it, and so does `y`, kept from 009's approved delta (Q040). `Esc` goes back to the list. Opening the confirm line brings all of it into view. In the compact form it takes the whole view and drops its `confirm` label, and the title rule counts the lines above it. `Enter` or `y` sends only while the confirm line is shown, as section 1 defines it. A refusal draws its first stderr line in the status row, as every failed call does today. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:75]
- **Ranking.** An entry whose name, or a word of whose label, starts with the filter ranks first. An entry that holds the filter only inside a word follows. The top row is armed when the filter is empty or at least one entry matches at a word start. Otherwise no row is armed and `Enter` does nothing, until `Up` or `Down` arms the first row.
- **Size and count.** The bordered menu is as tall as the body, so it draws 13 entries at 80x24. The top border carries the position as `<armed> of <matches>`. While no row is armed it reads `<n> matches`.
- **No match.** A filter that matches nothing draws `Nothing matches <filter>.`
- **Who runs a command.** A command runs only when the operator presses `Enter` on it. No payload, timer or bot run opens the menu or picks an entry.

The key-label entries of today's palette move to the help panel of section 4 when child 009 lands. Until then child 003 applies the listing rule, the no-match line, the height and the count to those entries. A later child adds a command by adding an entry, which changes no key.

Frame: Command menu, opened on Routines with digest selected at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity   2 Inbox  [3 Routines]  4 Chat
────────────────────────────────────────────────────────────────────────────────
 ┌ Commands ────────────────────────────────────────────────────────── 1 of 7 ┐
 │ /                                                                          │
 │                                                                            │
 │ › run      bots run -- digest                                              │
 │   pause    bots pause -- digest                                            │
 │   resume   bots resume -- digest                                           │
 │   enable   bots enable -- digest                                           │
 │   disable  bots disable -- digest                                          │
 │   bot      go to digest on the Chat tab                                    │
 │   filter   rows whose bot id contains <text>                               │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 │                                                                            │
 └────────────────────────────────────────────────────────────────────────────┘

1 working · read 1m ago
↑↓ select · type to filter · Bksp delete · Enter select · Esc close
Ctrl+C close · Ctrl+D exit
```

Frame: Command menu, confirm line for pause at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity   2 Inbox  [3 Routines]  4 Chat
────────────────────────────────────────────────────────────────────────────────
 ┌ Commands ────────────────────────────────────────────────────────── 1 of 1 ┐
 │ /pau                                                                       │
 │                                                                            │
 │ › pause    bots pause -- digest                                            │
 │                                                                            │
 │ confirm  Send bots pause -- digest? Nothing is sent before Enter or y.     │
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
 └────────────────────────────────────────────────────────────────────────────┘

1 working · read 1m ago
Enter confirm · Esc back
Ctrl+C close · Ctrl+D exit
```

The filter `able` sits inside `enable` and `disable` and starts neither, so both are listed and neither is armed.

Frame: Command menu, a filter matched only inside a word at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity   2 Inbox  [3 Routines]  4 Chat
────────────────────────────────────────────────────────────────────────────────
 ┌ Commands ─────────────────────────────────────────────────────── 2 matches ┐
 │ /able                                                                      │
 │                                                                            │
 │   enable   bots enable -- digest                                           │
 │   disable  bots disable -- digest                                          │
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
 └────────────────────────────────────────────────────────────────────────────┘

1 working · read 1m ago
↑↓ select · type to filter · Bksp delete · Enter select · Esc close
Ctrl+C close · Ctrl+D exit
```

Frame: Command menu, compact form with a command and its argument at 24x8

```text
bots · 4 bots · index 12
 [1 Activity]  2 Inbox
─ Commands ──── 1 of 1 ─
/filter pb-
› filter   rows whose b…

↑↓ select · Esc close
Ctrl+D exit
```

Frame: Command menu, compact form with no match at 24x8

```text
bots · 4 bots · index 12
 [1 Activity]  2 Inbox
─ Commands ─ 0 matches ─
/zzz
Nothing matches zzz.

↑↓ select · Esc close
Ctrl+D exit
```

On a write verb the compact menu gives the confirm line the whole view. The filter line and the entry are counted above it.

Frame: Command menu, compact form, confirm line for pause at 24x8

```text
bots · 4 bots · index 12
  1 Activity   2 Inbox
─ Commands ─ 1 of 1 ↑2 ─
Send bots pause --
digest? Nothing is sent
before Enter or y.
Enter confirm · Esc back
Ctrl+D exit
```

---

## 4. Shortcuts help

**Today.** `?` opens the same palette as `Ctrl+P`. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:77] That palette leaves out the Chat tab's keys and lists entries that do nothing where it was opened. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:808] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:835] The footer is generated from the key table. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:33] A line that does not fit drops whole labels and stops at the first that does not fit. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:64] The two exit labels are the last rows of the main context, so they go first. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:83]

**After parity.** `?` in the `main` and `inbox` contexts opens a help panel, and the help panel is the complete record of the keys.

- **Content.** One entry per distinct label. A group lists the labels of footer line 1, then those of footer line 2, each in the line's own order as `design/key-map.md` section 5 gives it, then the help-only labels in the order of the key map's table. A group with more than one mode takes its modes in turn and lists a label once. The first group is the context the panel was opened from, and its name is in the title. Then comes one headed group for each context or mode that is entered from there and cannot open help: the typed message and the bot picker on the Chat tab, the prompt on the Inbox tab and the command menu on every tab. `Ctrl+D`, `Ctrl+L` and `Ctrl+Z` are listed once, in the first group.
- **Layout.** Entries are indented two columns and laid out left to right in cells of 24 columns, as many across as the panel holds: three at 80 columns and one at 24.
- **It runs nothing.** `Enter` is unbound. `?`, `Esc` and `Ctrl+C` close the panel. `Up`, `Down`, `PgUp` and `PgDn` scroll it, and the hidden rows are counted as in every panel.
- **Every key has a label.** A key with no footer label still has a label and is listed here: `Ctrl+P`, `Ctrl+L`, `Ctrl+Z`, `r`, `Enter` on Activity and Routines and `y` on a menu confirm line. A key is drawn in its footer or listed in help, and most are both.
- **The footer stays.** Its two lines are still generated from the key table. A narrow line now keeps its labels by priority.

| Priority | Labels |
|----------|--------|
| 1 | `Ctrl+D exit` |
| 2 | `? help` |
| 3 | The other ways out: `Ctrl+C exit`, `Ctrl+C close`, `Ctrl+C leave`, `Esc close`, `Esc leave`, `Esc back`, `Esc/? close` |
| 4 | Every other label |

A footer line takes its labels in priority order, and in the line's own order inside one priority, which is the order `design/key-map.md` section 5 gives. It keeps each whole label that still fits and passes over one that does not. It then draws the kept labels in the line's own order. The footers of the 24x8 frames in this file follow that rule. Until child 009 lands UI-02 there is no `? help` label, and priority 2 belongs to today's `Ctrl+P/? commands`. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:72]

Frame: Help panel, opened on the Chat tab at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity   2 Inbox   3 Routines  [4 Chat]
────────────────────────────────────────────────────────────────────────────────
 ┌ Keys · Chat tab ───────────────────────────────────────────────────────────┐
 │   Alt+1..4 tabs           [ ] cycle               ↑↓ scroll                │
 │   PgUp/PgDn page          Enter type              / commands               │
 │   ? help                  b bot                   Ctrl+C exit              │
 │   Ctrl+D exit             Ctrl+P commands         r refresh                │
 │   Ctrl+L redraw           Ctrl+Z suspend                                   │
 │ Typing a message                                                           │
 │   type message            Enter send              ↑↓ history               │
 │   Bksp delete             Esc leave               Ctrl+U clear             │
 │   Ctrl+J new line         ←→ Home End move        Ctrl+C leave             │
 │ Choosing a bot                                                             │
 │   ↑↓ select               Enter choose            Esc close                │
 │   Ctrl+C close                                                             │
 │ Command menu                                                               │
 │   ↑↓ select               type to filter          Bksp delete              │
 │   Enter select            Esc close               Ctrl+C close             │
 └──────────────────────────────────────────────────────────────────────── ↓1 ┘

1 working · read 38s ago
↑↓ scroll · PgUp/PgDn page · Esc/? close
Ctrl+C close · Ctrl+D exit
```

The panel above holds 16 rows and shows 15. The row out of view lists `Enter confirm`, `Esc back` and `y run`.

Frame: Help panel, compact form opened on the Chat tab at 24x8

```text
bots · 4 bots · index 12
  1 Activity   2 Inbox
─ Keys · Chat tab  ↓36 ─
  Alt+1..4 tabs
  [ ] cycle
  ↑↓ scroll
↑↓ scroll · Esc/? close
Ctrl+D exit
```

---

## 5. Esc and Ctrl+C

**Today.** `Ctrl+C` quits from the main and inbox contexts on one press. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:85] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:165] `Ctrl+D` quits from every context on one press, the chat context included. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:93] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:544] The quit carries code 0 and asks nothing, so an unsent draft goes with it. [SOURCE: .skilled/crates/bots-tui/src/state.rs:890] A send in flight still finishes after a quit. [SOURCE: .skilled/crates/bots-tui/src/app.rs:342] `Ctrl+C` already takes two presses from a typed message, the prompt and the palette, because the first press leaves or closes. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:496] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:380] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:229] `Esc` closes the prompt and the palette and leaves a typed message. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:372] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:221] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:488] In the main context `Esc` resolves to no row and does nothing. [SOURCE: .skilled/crates/bots-tui/src/state.rs:843] No row binds `Ctrl+L` or `Ctrl+Z`, though the key mapper passes a control letter through. [SOURCE: .skilled/crates/bots-tui/src/event.rs:163] The signal handler covers terminate, hang-up and interrupt only. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:204]

**After parity.** `Esc` goes back one step and never answers. Leaving the screen takes two presses.

| Key | Where | Today | After parity |
|-----|-------|-------|--------------|
| `Esc` | Main and inbox | Nothing | Nothing |
| `Esc` | A typed message | Leaves typing and keeps the draft | The same |
| `Esc` | The bot picker | Closes and keeps the bot | The same |
| `Esc` | The prompt's list and typed line | Closes and writes nothing | The same |
| `Esc` | A confirm line, in the prompt or the menu | Not drawn today | Goes back to the list and writes nothing |
| `Esc` | The command menu | Closes | The same |
| `Esc` | The help panel | Not drawn today | Closes |
| `Ctrl+C` | Main and inbox | Quits at once | Draws the exit hint. A second press quits |
| `Ctrl+C` | A typed message, the bot picker | Leaves or closes | The same |
| `Ctrl+C` | The prompt and the menu, every mode | Closes and writes nothing | The same |
| `Ctrl+C` | The help panel | Not drawn today | Closes |
| `Ctrl+D` | Every context except too-small | Quits at once | Draws the exit hint. A second press quits |
| `Ctrl+D` | The too-small screen | Quits at once | The same |
| `Ctrl+L` | Every context except too-small | Unbound | Clears the terminal and redraws the frame |
| `Ctrl+Z` | Every context except too-small | Unbound | Suspends to the shell on Unix. Unbound elsewhere |

- **The exit hint.** The first exit key draws the hint on the status row and quits nothing. A second press of a key that exits in the current context, while the hint is drawn, quits with code 0. Any other key clears the hint and does what it always does.
- **The window.** The reducer's only clock is the one-second tick. [SOURCE: .skilled/crates/bots-tui/src/state.rs:218] [SOURCE: .skilled/crates/bots-tui/src/event.rs:27] The hint clears on the second tick after the press, so the window is between one and two seconds.
- **The draft.** The hint names an unsent draft when the chat draft is not blank, on whichever tab the key was pressed.
- **Short frames.** While a compact panel covers the status row, the hint takes the panel's last row.
- **Redraw and suspend.** `Ctrl+L` and `Ctrl+Z` change no state. Neither has a footer label, and both are listed in help.

| Case | Hint |
|------|------|
| No unsent draft | `Second Ctrl+D quits` |
| An unsent draft to `hello` | `Second Ctrl+D quits and drops the unsent draft to hello` |
| An unsent draft, and the line above does not fit | `Ctrl+D again drops draft` |

The hint names the key that was pressed, `Ctrl+C` or `Ctrl+D`. The short form is 24 columns wide.

Frame: Exit hint over an unsent draft, after one Ctrl+D at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity   2 Inbox   3 Routines  [4 Chat]
────────────────────────────────────────────────────────────────────────────────
Chat · hello · 4 messages

  ada → hello · 21:02
    what changed on main since yesterday?

✓ hello · 21:03
    Three merges: the lint fix, the changelog and the CI cache bump.

  ada → digest · 21:04
    @digest summarize the open review threads

✓ digest · 21:04
    Two threads wait on you: the release notes and the cache key.
── hello ───────────────────────────────────────────────────────────────────────
> is the release ready to ship today, or should it wait until the cache key
  thread is closed and the notes are signed off?█
────────────────────────────────────────────────────────────────────────────────
! 2 pending approvals · Alt+2 → inbox
Second Ctrl+D quits and drops the unsent draft to hello
type message · Enter send · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear
Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit
```

Frame: Exit hint with no draft, after one Ctrl+C on the Activity tab at 80x24

```text
bots · 4 bots · index 12s ago
 [1 Activity]  2 Inbox   3 Routines   4 Chat
────────────────────────────────────────────────────────────────────────────────
Activity · 7 groups · 10 rows

Needs you
› ! hello            needs_you   2m ago
  ! digest           needs_you   9m ago
Working
  · nightly-report   working     now
Scheduled
  ○ digest           scheduled   in 3h
  ○ nightly-report   scheduled   in 5h
Done
  ✓ hello            done        12m ago
Stopped
  – archive          stopped     1h ago
Failed
  ✗ nightly-report   failed      4m ago
Recurring
! 2 pending approvals · Alt+2 → inbox
Second Ctrl+C quits
Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page
/ commands · ? help · Ctrl+C exit · Ctrl+D exit
```

Frame: Exit hint over an unsent draft, short form at 24x8

```text
bots · 4 bots · index 12
  1 Activity   2 Inbox
────────────────────────
[hello] > today?█     +4
! 2 pending approvals ·
Ctrl+D again drops draft
type message · Esc leave
Ctrl+D exit
```

Frame: Exit hint with no draft at 24x8

```text
bots · 4 bots · index 12
 [1 Activity]  2 Inbox
────────────────────────
Activity · 7 groups · 1…
! 2 pending approvals ·
Second Ctrl+C quits
Alt+1..4 tabs
? help · Ctrl+D exit
```

---

## 6. Status line

**Today.** The job is split over three fixed rows: the header, the banner and the status row. [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:83] [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:53] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:59] The status row draws the first line of the last failure, in the error colour, and is blank otherwise. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:75] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:111] A send in flight adds one static word to the chat title and one working line, and the send state holds its text and no start time. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1089] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1220] [SOURCE: .skilled/crates/bots-tui/src/state.rs:198] A marker counts the messages above the transcript window and no line kind marks the ones below. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1194] [SOURCE: .skilled/crates/bots-tui/src/state.rs:502] A read that lands while the window is scrolled keeps the window where it was. [SOURCE: .skilled/crates/bots-tui/src/state.rs:728] The terminal guard sets four modes and no title. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:35] A new open item raises the banner count and rings nothing. [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:67] The binary reads no environment variable, and the `ui` verb turns `NO_COLOR` into `--mono`. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:97] [SOURCE: .skilled/crates/bots-tui/README.md:93] The Activity payload is read on the Activity tab only. [SOURCE: .skilled/crates/bots-tui/src/state.rs:684] The Activity detail column holds six fields and exists at 120 columns or wider. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:610] [SOURCE: .skilled/crates/bots-tui/src/state.rs:616]

**After parity.** The status row always says something true, and nothing on the screen moves by itself.

The status row draws the first of these that applies.

| Order | Line | Colour |
|-------|------|--------|
| 1 | The exit hint of section 5 | Text |
| 2 | The newest status line: a failure, or the count of hidden characters a send removed | Error for a failure, text for the count |
| 3 | `<n> working · read <age> ago` | Text |

- **At rest.** `<n>` is the number of rows in state working in the last good Activity read, and `<age>` is the age of that read, in the header's age format. [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:39] The count is only as fresh as the read, which is why the line names the age. Before the first good Activity read the row is blank.
- **Stepping aside.** In a short frame an open panel covers the status row. In a taller frame the panel sits in the body, and the status row stays and draws the line the order above gives it. The bordered frames of sections 1, 3 and 4 show it at rest.
- **Elapsed time.** While a send is out the chat title reads `sending… <t>` and the working line `working… <t>`, where `<t>` is the time since the send started: `<n>s` under a minute, then `<m>m <ss>s`. It is counted on the one-second tick and is plain text under every flag. Nothing is animated.
- **Messages below.** While the transcript window is scrolled up, its last row draws `  ↓ <n> newer messages · PgDn` under a blank row. A frame too narrow for it draws `  ↓ <n> newer · PgDn` and, narrower still, `  ↓ <n>`.
- **Removed characters.** A send that removed hidden characters draws `Removed <n> hidden characters before sending.` in the status row, or `Removed 1 hidden character before sending.` for one.
- **Outside the frame.** The terminal title carries the count of open items, and an opt-in flag rings the bell when that count rises. Neither draws a cell.
- **Colour.** The binary itself draws mono when the environment asks for no colour.
- **Steps.** The Activity detail column lists the recorded steps of the selected run once the payload carries them. It exists only at 120 columns or wider, so no frame in this file shows it.

Frame: Status row at rest on the Activity tab at 80x24

```text
bots · 4 bots · index 12s ago
 [1 Activity]  2 Inbox   3 Routines   4 Chat
────────────────────────────────────────────────────────────────────────────────
Activity · 7 groups · 10 rows

Needs you
› ! hello            needs_you   2m ago
  ! digest           needs_you   9m ago
Working
  · nightly-report   working     now
Scheduled
  ○ digest           scheduled   in 3h
  ○ nightly-report   scheduled   in 5h
Done
  ✓ hello            done        12m ago
Stopped
  – archive          stopped     1h ago
Failed
  ✗ nightly-report   failed      4m ago
Recurring
! 2 pending approvals · Alt+2 → inbox
1 working · read 3s ago
Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page
/ commands · ? help · Ctrl+C exit · Ctrl+D exit
```

Frame: Chat, a send in flight with its elapsed time at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity   2 Inbox   3 Routines  [4 Chat]
────────────────────────────────────────────────────────────────────────────────
Chat · hello · 5 messages · sending… 3s

  ↑ 2 earlier messages · PgUp

  ada → digest · 21:04
    @digest summarize the open review threads

✓ digest · 21:04
    Two threads wait on you: the release notes and the cache key.

  ada → hello · 21:12
    is the release ready?

· hello · working… 3s
── hello ───────────────────────────────────────────────────────────────────────
> █
────────────────────────────────────────────────────────────────────────────────
! 2 pending approvals · Alt+2 → inbox
1 working · read 41s ago
type message · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear
Ctrl+J new line · ←→ Home End move · Ctrl+C leave · Ctrl+D exit
```

The conversation below holds ten messages and the window is paged up once. Three messages are above it and four are below.

Frame: Chat, window paged up with the newer-messages marker at 80x24

```text
bots · 4 bots · index 12s ago
  1 Activity   2 Inbox   3 Routines  [4 Chat]
────────────────────────────────────────────────────────────────────────────────
Chat · hello · 10 messages

  ↑ 3 earlier messages · PgUp

✓ hello · 20:51
    Yes. The key now ends in the lockfile hash, so old caches miss once.

  ada → digest · 21:04
    @digest summarize the open review threads

✓ digest · 21:04
    Two threads wait on you: the release notes and the cache key.

  ↓ 4 newer messages · PgDn
── hello ───────────────────────────────────────────────────────────────────────
> (Enter to type)
────────────────────────────────────────────────────────────────────────────────
! 2 pending approvals · Alt+2 → inbox
1 working · read 2m ago
Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type
/ commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit
```

Frame: Status row at rest on the Activity tab at 24x8

```text
bots · 4 bots · index 12
 [1 Activity]  2 Inbox
────────────────────────
Activity · 7 groups · 1…
! 2 pending approvals ·
1 working · read 3s ago
Alt+1..4 tabs
? help · Ctrl+D exit
```

---

## 7. Rules

One row per UI row of `research/research.md`. The Key map column names the rows of `design/key-map.md` the rule adds or changes. The 018 child column names the child that builds the rule. It names no wave, because the waves belong to the 018 plan. Where the research seeded a row as a new crate task with no child, the cell says so, and section 8 gives the reason and the order. UI-31 has no child yet.

| Row | Rule | Key map | 018 child |
|-----|------|---------|-----------|
| UI-01 | While the Chat tab is in typing mode and no panel is open, the terminal cursor is shown on the composer, one cell after the last drawn draft character. With an empty draft it sits on the first cell after the prompt. Once UI-20 lands it sits on the caret cell. Leaving typing mode, opening a panel or changing tab hides it again. The prompt's typed line keeps the cursor it places today. | unchanged | 003 |
| UI-02 | `?` in `main` and `inbox` opens the help panel of section 4 and no longer the palette. The panel lists one entry per label of the context it was opened from, then one headed group for each context or mode entered from there that cannot open help. It runs nothing: `Enter` is unbound. `?`, `Esc` and `Ctrl+C` close it. `Up`, `Down`, `PgUp` and `PgDn` scroll it. | changes: `?` in `main` and `inbox`. New context `help` with `?`, `Esc`, `Ctrl+C`, `Up`, `Down`, `PgUp`, `PgDn` | 009 |
| UI-03 | Every prompt list ends with the row `Type an answer…`, on a choice item as on a decision item. Picking it, or pressing `t`, opens the text mode the decision shape has today. A typed line sends with scope once. Builds in child 001 after UI-05, whose list it ends. | changes: `t` in `overlay`, now bound in both shapes | 001. Seed: new crate task |
| UI-04 | Prompt text wraps at word breaks to the panel width, and no line is cut or dropped. The view starts at the top and, after `Up` or `Down`, moves only as far as shows the whole row under the cursor. A row taller than the view puts its first line at the top of the view. `PgUp` and `PgDn` move the view by its own height, and the cursor goes back to no row when no line of its row is left in view. Lines out of view are counted as `↑n` and `↓n`. A row past the ninth is reached with the cursor, so the last of twelve options can be picked. Builds in child 001 after UI-05, whose cursor the view follows. | changes: new `PgUp`, `PgDn` in `overlay` | 001 |
| UI-05 | Both shapes draw one numbered list: `Approve once`, the grant row of UI-30, `Deny` and `Type an answer…` for a decision, and each option, `Deny` and `Type an answer…` for a choice. `Up` and `Down` move a `❯` cursor that starts on no row. `Enter` picks the row under the cursor and does nothing while the cursor is on no row, so `Enter` pressed twice from the inbox sends no answer. `1` to `9` pick the row at that position in both shapes. `y`, `n` and `t` stay as shortcuts for their rows. `Enter` and a digit act only on a row that is shown, as section 1 defines it. On a row that is not shown the press brings it into view and sends nothing. A digit now sends approve once on row 1 of a decision item and deny on the `Deny` row, as `Enter` on that row does. That replaces two rules of today's key map: with no options `1` is unbound, at its line 84, and only `n` denies, at its line 96. Builds first in child 001, and UI-03, UI-04 and UI-30 build on it. | changes: new `Up`, `Down`, `Enter` in `overlay`, list mode. `1` to `9` now pick in both shapes | 001. Seed: new crate task |
| UI-06 | The draft wraps at the composer width and at each line feed and draws at most 5 rows. Each row past the first is taken from the transcript window, and only while the window keeps 3 rows. A longer draft draws the rows around the caret and counts the hidden rows as `↑n` on the top rule and `↓n` on the bottom rule. In a body under 6 rows the composer is one bare row that draws the caret's row and keeps its last four columns for `+n`, the count of rows not drawn. Until UI-19 and UI-20 land, a draft holds no line feed and the caret is its end, so the rows drawn are the last ones and only `↑n` is counted. Builds after UI-25, whose rules carry the counts. | unchanged | 003. Seed: new crate task |
| UI-07 | `/` and `Ctrl+P` in `main` and `inbox` open the command menu of section 3. Its entries are `filter`, the five verbs `run`, `pause`, `resume`, `enable` and `disable`, which act on the bot the opening tab names, and the read commands `open` and `bot` of 009's approved delta (Q040), which act at once. `Enter` on one of the five verbs sends nothing: it draws a confirm line that names the exact command, a second `Enter` or `y` sends it through the write worker and `Esc` goes back. The text after the first space is the command's argument. `filter <text>` keeps the rows of the opening list whose bot id contains the text, and `filter` alone clears it. A command runs only on the operator's own `Enter`, never from a bot run, a timer or a payload. Opening the confirm line brings all of it into view, and in the compact form it takes the whole view. The second `Enter` or `y` sends only while the confirm line is shown, as section 1 defines it. | changes: `/` in `main` and `inbox`, from 009's approved delta, opens the menu. `Ctrl+P` and `Enter` in `palette` change. New confirm mode in `palette` with `Enter`, `Esc` | 009 |
| UI-08 | The menu lists an entry only when it can run where the menu was opened. Until child 009 lands, that is a palette entry whose action resolves for the opening context and conditions, so the palette opened on Activity does not list `Enter open`. After it, a verb is listed only while the opening tab names a bot, `filter` only on Activity, Inbox and Routines, `open` only on Inbox with an item selected and `bot` only while the opening tab names a bot that is in the picker's list. A filter that matches nothing draws the one line `Nothing matches <filter>.` | unchanged | 003 |
| UI-09 | `Ctrl+C` in `main` and `inbox`, and `Ctrl+D` in every context except `too-small`, no longer quit on one press. The first press draws the exit hint of section 5 on the status row and quits nothing. A second press of a key that exits in the current context, while the hint is drawn, quits with code 0. The hint clears on any other key and on the second one-second tick after the press, so the window is between one and two seconds. The hint names an unsent chat draft when the draft is not blank. `too-small` keeps its single `Ctrl+D`. | changes: `Ctrl+C` in `main` and `inbox`, `Ctrl+D` in every context except `too-small` | 009 |
| UI-10 | The flag `--bell` is off by default. With it set, a good inbox read whose count of open items is higher than the count of the read before it writes one bell byte, 0x07. The first good read sets the count and rings nothing. A read with the same or a lower count rings nothing. The bell starts, queues, schedules and answers nothing. | unchanged | 003. Seed: new crate task |
| UI-11 | While the transcript window is scrolled up, its last row draws `  ↓ <n> newer messages · PgDn` and the row above it is blank. `<n>` counts the messages whose label line lies below the window. A line too wide for the frame shortens to `  ↓ <n> newer · PgDn` and then to `  ↓ <n>`. It never wraps. At the bottom of the transcript the marker is not drawn. | unchanged | 003. Seed: new crate task |
| UI-12 | The send in flight records the tick time it started at. While it is out the chat title reads `sending… <t>` and the working line `working… <t>`, where `<t>` is `<n>s` under 60 seconds and `<m>m <ss>s` from there. `<t>` moves on the one-second tick and is plain text, the same under `--mono`. Under `--ascii` every byte of the line is below 0x80. The Activity row keeps its `now`. | unchanged | 003. Seed: new crate task |
| UI-13 | `Enter` in chat typing removes hidden characters from the draft before the send: control characters other than a line feed, the bidirectional controls U+202A to U+202E and U+2066 to U+2069, the zero-width characters U+200B, U+200C, U+2060 and U+FEFF and the tag characters U+E0000 to U+E007F. U+200D stays, because emoji are joined with it. A removal draws `Removed <n> hidden characters before sending.` in the status row, with the chat send as its source, so the next send that removes nothing clears it. A draft blank after cleaning sends nothing. | unchanged | 003. Seed: new crate task |
| UI-14 | When the first good transcript read lands after a bot is chosen, the history is set to the text of each human message of that conversation in file order, with a line equal to the one before it stored once. Lines sent later are added as today. No file is written, and choosing another bot replaces the history at that bot's first read. | unchanged | 003. Seed: new crate task |
| UI-15 | `Ctrl+U` in chat typing empties the draft. A draft that is not blank is first stored as the newest history line, unless it equals that line, so `Up` brings it back. An empty draft is left as it is. The label `Ctrl+U clear` is drawn on footer line 1. | changes: new `Ctrl+U` in `chat`, typing | 009. Seed: new crate task |
| UI-16 | The terminal guard gains a title mode: on entry it saves the terminal's title with the terminal's own save sequence, and on exit it restores it. While the screen runs the title is `bots` with no open item and `! <n> waiting - bots` with `<n>` open items, rewritten only when the count changes. Every byte of the title is below 0x80. The title starts, queues, schedules and answers nothing. | unchanged | 003. Seed: new crate task |
| UI-17 | Matching is case-blind. An entry whose name, or a word of whose label, starts with the filter ranks first, in table order. An entry that holds the filter only inside a word follows, in table order. The top row is armed when the filter is empty or at least one entry matches at a word start. Otherwise no row is armed, the count reads `<n> matches`, `Enter` does nothing and `Up` or `Down` arms the first row. An entry that only nearly matches is not listed. | unchanged in keys. `Up` and `Down` in `palette` gain one clause: with no row armed they arm the first | 009 |
| UI-18 | In a draft of more than one row, `Up` moves the caret up one row and `Down` down one row, and the caret keeps its column where the row is long enough. `Up` on the first row recalls the previous sent line and `Down` on the last row the next one, as both do today on a one-row draft. The draft text does not change while the caret moves between rows. This rule builds after UI-06, UI-19 and UI-20. | changes: `Up`, `Down` in `chat`, typing. The research marks this row unchanged, but the action gains a condition, so the key map lists it | 009. Seed: new crate task |
| UI-19 | `Ctrl+J` in chat typing inserts one line feed at the caret. A paste keeps its line feeds, with a carriage return and line feed pair or a lone carriage return read as one line feed. The message is sent with its line feeds. A paste into the prompt's typed line keeps today's rule. If the pseudo-terminal test shows that `Ctrl+J` does not reach the screen as its own key, this rule waits and no other key takes its place without a new approval. | changes: new `Ctrl+J` in `chat`, typing | 009. Seed: new crate task |
| UI-20 | The draft and the prompt's typed line each hold a caret index. `Left` and `Right` move it one character. `Home` and `End` move it to the start and the end of its line, where a line ends at a line feed. A printable key inserts at the caret and `Backspace` deletes the character before it. The key mapper gains the four keys. | changes: new `Left`, `Right`, `Home`, `End` in `chat`, typing and in `overlay`, typing. Printable keys and `Backspace` now act at the caret | 009. Seed: new crate task |
| UI-21 | The panel title follows the shape: `Approval` for an item with no options and `Question` for an item with options. | unchanged | 003 |
| UI-22 | In typing mode, while the draft is empty and `Enter` is bound, the composer draws the dim hint `Enter sends` after its prompt. One typed character removes it. It is not drawn while a send is in flight, because `Enter` is unbound then. | unchanged | 003 |
| UI-23 | A bordered menu is as tall as the body, so at 80x24 it draws 13 entries where today's draws 4. The top border carries the position as `<armed> of <matches>`, as does the title rule in a short frame, and reads `<n> matches` while no row is armed. Until UI-17 lands, a row is armed whenever an entry matches, so the count reads `<armed> of <matches>`, and `0 matches` when the filter matches nothing. | unchanged | 003 |
| UI-24 | Each footer label has one of four priorities: 1 for `Ctrl+D exit`, 2 for `? help`, 3 for the other ways out and 4 for every other label. A footer line takes its labels in priority order, and in the line's own order inside one priority, keeps each whole label that still fits and passes over one that does not. It draws the kept labels in the line's own order. Until UI-02 lands the priority-2 label is `Ctrl+P/? commands`, and at 40 columns line 2 of the Chat tab reads `Ctrl+P/? commands · b bot · Ctrl+D exit`. From then on, at 30 columns it reads `? help · b bot · Ctrl+D exit`. | unchanged | 003 |
| UI-25 | In a body of 6 rows or more the composer sits between two full-width rules. The top rule carries the bot id as its title, `── <bot> ───`, and the draft rows start with `> `. The rules draw in the accent colour while typing and dim otherwise, in the reset colour under `--mono` and with `-` under `--ascii`, so every byte is below 0x80. In a body under 6 rows the composer is today's bare row and no rule is drawn. | unchanged | 003. Seed: new crate task |
| UI-26 | `j` moves the selection down one row and `k` up one row on the Activity, Inbox and Routines lists, as `Down` and `Up` do. The four keys share the label `↑↓ jk select`. In the command menu, a typed answer and a chat draft `j` and `k` are text. | changes: `j`, `k` in `list`, from 009's approved delta, take the label `↑↓ jk select` | 009 |
| UI-27 | `Ctrl+L` in every context except `too-small` clears the terminal and draws the whole frame again. It changes no state: the tab, the mode, the draft, the cursor, the filter and every scroll stay. It has no footer label and one entry in help. Builds after UI-02, which draws its help entry. | changes: new `Ctrl+L` | 009 |
| UI-28 | At start the binary draws mono in three cases: `--mono` is given, `NO_COLOR` is set to a value that is not empty or `TERM` is `dumb`. The environment can only add mono. It never undoes a flag given on argv, and `--ascii` stays a flag. | unchanged | 003 |
| UI-29 | With no exit hint and no failure or notice to show, the status row draws `<n> working · read <age> ago` in the text colour. `<n>` is the number of rows in state working in the last good Activity read and `<age>` is the age of that read. Before the first good Activity read the row is blank. A failure still takes the row, in the error colour. | unchanged | 003. Seed: new crate task |
| UI-30 | On a decision item that carries a grant, and only once child 013 has the operator's yes and its grant store exists, the list gains row 2: `Approve and stop asking for <kind> from <bot> until <time>`. `<time>` is `HH:MM UTC` when the expiry is within 24 hours and `YYYY-MM-DD HH:MM UTC` otherwise. Picking the row by cursor or digit sends nothing. It opens a confirm line that names the kind, the bot and the expiry, and the view moves so that the row and the whole confirm line are in view. In the compact form the confirm line takes the whole view. `Enter` then sends the approval with the standing scope 013 defines, only while the confirm line is shown, and `Esc` goes back to the list. The row is never drawn on a choice item or beside a typed answer, and no letter key picks it. On an operator no the row is never drawn. Builds after UI-05 and UI-04, whose list and view it uses. | changes: new confirm mode in `overlay` with `Enter`, `Esc`. No letter key | 013 |
| UI-31 | At 120 columns or wider the Activity detail column draws, under its six fields, one line per recorded step of the selected run, `<n>. <step>`, cut to the column. The list is read-only: no key opens, folds or acts on a step. It is drawn only once the Activity row of the payload carries a list of steps, an additive field outside this crate, whose owner is open. A row with no steps draws the six fields as today. Deferred: no owner of the steps field. The rule is built only once an 018 child owns the steps field of the Activity payload and has fixed its shape. Until then it is not built and not tested, and no other row waits on it. | unchanged | Deferred: no owner of the steps field. Seed: new crate task |
| UI-32 | `Ctrl+Z` in every context except `too-small`, on Unix: the guard restores the terminal modes and the process stops itself with the suspend signal. On the continue signal the guard turns the modes on again, the frame is drawn in full on the same tab and mode and a refresh is issued. No state changes, and a send or an answer in flight still lands. It has no footer label and one entry in help. Off Unix the key is unbound and help does not list it. Builds after UI-02, which draws its help entry. | changes: new `Ctrl+Z` | 009. Seed: new crate task |

**Where the rules differ from the 018 plan.** The plan was written before this file, so five of its lines change.

- Child 001's D6 says the prompt scrolls with keys its context already binds and that no key is added. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:175] The prompt's context binds no movement key today, so UI-04 adds `PgUp` and `PgDn`. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:298]
- Child 009's D1 lists `/`, `r`, `j`, `k`, `?` and `Enter` on Activity and Routines as new keys. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:459] `/`, `j`, `k` and `?` are in the key map. `r` and `Enter` on Activity and Routines are in it too, kept from 009's approved delta (Q040), though no UI row of this file draws them. `?` is a changed key and not a new one.
- Child 009's check for the row filter types `/pb-`. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:467] Under UI-07 it types `/filter pb-` and presses `Enter`.
- Child 013's D4 names an overlay key for the standing grant. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:599] Under UI-30 the grant is a list row with a confirm line and has no key of its own, as the operator set on 2026-11-29.
- Child 001's rows are IO-02, WF-01 and IO-01, and its one screen decision is the wrap and scroll of D6. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:164] Under section 8 it also builds the numbered list of UI-05 and the typed-answer row of UI-03, a decision taken on 2026-11-29 after the review in `design/review.md`. Its crate unit now adds keys. The 018 plan already holds children 001, 003, 009 and 013 until the key map is approved. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/spec.md:140]

Child 003's D1, no key is added, holds for every rule this table gives it. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:240]

---

## 8. Build order

Seven children of phase 018 write the crate, one at a time: 001, 003, 004, 007, 009, 013 and 019. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/spec.md:96] Four of them build the rules of section 7. A rule cannot land before a rule it builds on, and the research seeds 17 rows as a new crate task with no child. So 16 of the 17 get a child here, by three tests, and one is deferred.

- **A row of the prompt's list goes to child 001**, the first crate child. That is UI-05 with UI-03. Children 003, 009 and 013 then build on a list that exists.
- **A row that adds no key goes to child 003**, whose D1 adds none. That is UI-06, UI-10, UI-11, UI-12, UI-13, UI-14, UI-16, UI-25 and UI-29.
- **A row that adds or changes a key goes to child 009.** That is UI-15, UI-18, UI-19, UI-20 and UI-32.
- **UI-31 gets no child.** It reads a steps field of the Activity payload, and no 018 child owns that field.

| Step | Child | Rows, in the order they land | Needs first |
|------|-------|------------------------------|-------------|
| 1 | 001 | UI-05, UI-03, UI-04 | The approved key map, because all three add or change a key. UI-03 and UI-04 need UI-05 |
| 2 | 003 | UI-21, UI-25, UI-06, UI-22, UI-01, UI-29, UI-13, UI-12, UI-11, UI-14, UI-08, UI-23, UI-24, UI-28, UI-10, UI-16 | Step 1, for the crate order. UI-06 needs UI-25. No row here needs a later step: UI-01, UI-06, UI-08, UI-23 and UI-24 each say what they do until child 009 lands |
| 3 | 009 | UI-02, UI-07, UI-17, UI-09, UI-26, UI-27, UI-32, UI-20, UI-19, UI-15, UI-18 | The approved key map and steps 1 and 2. UI-27 and UI-32 need UI-02. UI-18 needs UI-06, UI-19 and UI-20 |
| 4 | 013 | UI-30 | Step 1, for UI-05 and UI-04, and the operator's answer that opens the grant. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/spec.md:74] |
| Not placed | Deferred: no owner of the steps field | UI-31 | An 018 child that owns the steps field of the Activity payload and has fixed its shape. Until then the row is not built and not tested |

This file names no wave. The waves belong to the 018 plan and can still move. Whatever they become, the plan's wave table must keep this child order for the crate rows: 001 before 003, 009 and 013. It must also keep 003 before 009, because UI-18 needs UI-06. Each row keeps the first check the research gives it, read against the rule's text for the step it lands in.
