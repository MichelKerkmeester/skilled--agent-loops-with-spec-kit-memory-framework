# What the bots-ui screen draws now (crisp panes redesign)

These facts are measured from the crate at the current commit. Trust them over any older wording in a playbook scenario.

## The three bands

1. Row 0 is the tab strip, on a tinted chrome fill: ` bots`, then `1 Activity`, `2 Inbox`, `3 Routines`, `4 Chat`. The active tab stands on a solid accent chip (mono: bold label, no chip). The Inbox tab carries `(N)` while items wait, as `2 Inbox (1)`; a collapsed strip keeps the count beside the digit, as `2 (1)`. The strip's right end reads the age of the screen's read, as `read 4s ago`, or a flag: `status failed`, `stale <age>`, `listener down: <channels>`. A strip too narrow drops the brand and collapses inactive tabs to digits. There is NO rule row under the strip any more: no `━` underline, no `─` rule row, no `┬` tee.
2. The body: every pane stands on the page inside a thin rounded rule (`╭─ Title ───╮`, `│` sides, `╰───╯`), with one blank page column at the frame's left and right edges and one blank column between two panes. The pane's title sits on its top rule. A pane under 3 rows draws no rule.
3. The last row is the status bar, on the chrome fill: the keys that act now, each key in the accent and bold and its label quiet, separated by spaces (no `·` between pairs). Its right end holds, one at a time: the exit hint (`Second Ctrl+D quits`), a toast (`Copied 4 characters with pbcopy`), a failure line (`✗ <message>` with the re-run command while it fits), the strip's flag when the strip had no room, or `✓ pb-chat done` for five seconds after a run finishes. Otherwise its right end is blank. There is NO second footer line, NO needs-you notice (`● 1 needs you · Alt+2 → inbox` is gone from the status row), NO working count and NO `Activity read <age>` text on it.

So the old "five bands" (top bar, rule, body, status row, two footer rows) are now three bands (tab strip, body, status bar). Text rows inside a pane = terminal rows - 4 (strip, bar, two pane rules). 80x24 gives 20 text rows; 24x8 gives 4; 46x36 gives 32; 92x12 gives 8; 90x40 gives 36; 100x30 gives 26; 140x40 gives 36.

## Pane titles (on the top rule)

- Activity: `Activity · 2 need you · 1 working · 1 failed` (only the counts above zero; `Activity · 3 rows` when none are counted; `Activity · stale 2m` when a read failed and rows are kept). This replaces the old caption line `2 need you · 1 working` on the body's first row.
- Inbox: `Inbox · 2 need you · 1 expired`.
- Routines: `Routines · 2 routines`.
- Chat: `pb-chat · 2 messages` (the bot and its message count), `· stale <age>` appended after a failed read.
- Detail pane beside a list (from 100 columns) or a detail page after `d`: `<bot> · <what it does now>`, e.g. `pb-ask · 1 needs you`, `hello · Wants your approval`, `nightly-report · working`, `digest · every 6h`. The page's text starts with the item's own words (the question) on the first text row.
- Bots pane (from 132 columns): `Bots N`. Each bot: tile and name with its state mark after the name, then its second line. The bot the main pane shows stands on the selection band. There is NO `▌` mark and NO divider tee.

## Status bar contents measured at 80x24 (labels drop by priority on narrow widths)

- Activity, needs-you row selected: `Enter answer   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit` (60 cols: `Enter answer  Alt+1..4 tabs  ? help  Ctrl+D exit`; 40 cols: `Enter answer  ? help  Ctrl+D exit`; 24 cols: `? help  Ctrl+D exit`).
- Inbox: `Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit`.
- Detail page after `d`: `d/Esc close   Ctrl+D exit`.
- Answer panel (approval): `↑↓ move  1-9 pick  t type  n deny  y approve once  Esc close  Ctrl+D exit`.
- Command menu: `↑↓ select  type to filter  Bksp delete  Enter select  Esc close  Ctrl+D exit`.
- Help panel: `↑↓ scroll   Esc/? close   Ctrl+D exit`.
- Chat typing: `Enter send   Ctrl+J new line   Esc leave   Ctrl+D exit` (same under `--ascii`).
- Chat at rest: `Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit`. A held composer (for example after a read refused `bot-unknown`) offers no `Enter type`.
- Theme list (Alt+T): `↑↓ preview   Enter keep   Esc restore   Ctrl+D exit`.
- `[ ] cycle`, `jk select` and `PgUp/PgDn page` are no longer drawn on the bar (the keys still work).
- Under `--ascii` the pane corners draw `+`, the sides `|` and the rules `-`; there is no `=` underline any more.

## Chat

- The transcript is plain text on the page inside the chat pane's rule: `❯ <operator line>` then a muted facts line, `• <reply>` then a muted facts line, a blank row between exchanges. No band or raised sheet behind turns.
- The composer stands at the foot of the chat pane's text. From 9 text rows it sits between two rules, the top one ending with the bot id (`──── pb-chat ──`); with 8 text rows or fewer (92x12, 24x8) it is one bare row with no rules. At rest its row reads `❯ Enter to type`; while typing with an empty draft it reads `❯   Message pb-chat` (the screen opens on Chat already typing).
- A chat failure stands on its own row above the composer inside the pane on a tall pane, and moves to the status bar's right end on a short one.

## Fills

Only the tab strip and status bar (chrome), the active tab chip (accent), the selection band, a docked panel (raised) and an open ask block (filled inside the detail pane's rule) carry a fill. The composer, the chat turns, the detail pane and the welcome block stand on the page. State glyphs draw in their own colour with no chip behind them.

## Unchanged in Chat (keep these strings)

- The chat pane's title still reads `pb-chat · 0 messages · working` while a send is out and `pb-chat · 2 messages` after; it now stands on the pane's top rule instead of a caption row. Call it "the pane's title" or "the title on the pane's rule", not "the caption".
- The working line `⠋ pb-chat is working… 0s`, the earlier and newer markers (`↑ N earlier messages · PgUp`, `↓ M newer messages · Jump to bottom · End`), the turn marks `❯`, `•`, `✗`, the facts lines, the notice row above the composer on a tall pane, the picker, toasts like `Copied 80 characters with pbcopy` (now at the status bar's right end) are unchanged.
- "status row" in a scenario about the CLI (`bots status` output) is not the screen: leave it.
