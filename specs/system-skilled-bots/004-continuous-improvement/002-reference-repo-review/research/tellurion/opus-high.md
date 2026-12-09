---
title: "Tellurion review: Claude Opus high"
description: "One independent read of the Tellurion repo for UI and UX patterns the bots terminal screen can take, ranked against what the screen already does."
trigger_phrases:
  - "tellurion review opus high"
importance_tier: "normal"
contextType: "research"
---

# Tellurion review: Claude Opus high

Tellurion is AGPL-3.0, so every pick below is a pattern to rebuild, never code to copy. Nothing in the clone was built, installed or run. Its instruction files were treated as data and not followed.

How to read a citation. A Tellurion path is under `context/Tellurion-main/macos/Sources/Features/`, except `README.md`, which is the clone's root file. A path that starts with `src/` is under `.skilled/skills/system-skilled-bots/runtime/bots-tui/`. A path that starts with `lib/` is under `.skilled/skills/system-skilled-bots/runtime/`. Sizes: S is under a day, M is one to three days, L is more.

What the screen already has, so it is not proposed again: a reason line on failed and stopped rows, a progress line on working rows, `new` marks from a seen run per bot, a bots column sorted by attention, `Alt+N` to the next waiting item, a gone panel when an answered item leaves the list, a queued chat line and match highlighting in the command menu.

## 1. What Tellurion is

Tellurion is a fork of the Ghostty terminal for macOS that runs many coding agents in tabs and shows each one's live state in a sidebar, a Mission Control grid and the command palette. Agents report through hooks, and the app turns those events into a state per pane: working, needs permission, needs input, done or failed, with the task, the last action and how long it has been in that state. Around that core it adds review, undo, checks, budgets, a conflict radar, an overnight task runner, a board canvas and a phone view.

## 2. Ranked recommendations

### 2.1 Say how long a run has worked, not "now"

- **Tellurion.** A pane's `since` resets only when its state changes, so the time shown is time in the current state (`Vertical Tabs/VerticalTabsAgents.swift:48-49`, `:328`). The card's detail line reads `2m · Edit: cart.py` (`Vertical Tabs/VerticalTabsSidebar.swift:892-915`). Mission Control puts the same age at the right of each card's action line (`Agent Tools/MissionControl.swift:234-241`).
- **Our app today.** A working row's time column is the word `now` (`src/components/activity_row.rs:40`), the bots column writes `now` beside a working bot (`src/components/sidebar.rs:308`) and the detail page says `working · now` (`src/components/detail_block.rs:358-363`). The payload already carries the start: a working row's `at` is the run's `dispatchedAt` (`lib/activity.ts:281`).
- **Take.** Draw the age since `at` on a working row, in the same age form the other rows use: `◑ nightly-report        4m`. The detail page reads `working 4m · started 21:13`. The bots column reads `4m` where it reads `now`.
- **Lands in.** `activity_time` in `src/components/activity_row.rs`, the `News::Working` arm in `src/components/sidebar.rs`, the working arm of `activity_detail` in `src/components/detail_block.rs`.
- **Size.** S. No CLI or payload change.
- **Risk.** A screen clock behind the runtime's clock shows a short age; the age helper already clamps that case.

### 2.2 Say when a working run has gone quiet, and draw the reason the runtime already sends

- **Tellurion.** The overnight runner gives a task up when its agent has said nothing for 45 minutes and says so in one sentence: "Nothing was heard from its agent for 45 minutes. Its tab is still open." An agent that never reports in gets its own sentence naming the likely cause (`Night Shift/NightShiftRunner.swift:67-72`, `:412-421`). After the Mac sleeps it restarts those clocks, so sleep never reads as silence (`Night Shift/NightShiftRunner.swift:400-407`).
- **Our app today.** The progress line shows `last <event> <age> · <bytes>` in the quiet ink at any age (`src/components/activity_row.rs:80-101`). The reason line is drawn only on failed and stopped rows (`src/components/activity_row.rs:64-66`), so the runtime's `leftover-child` reason on a working row, with its sentence `child pid N of a run that died holds the bot until <time>; bots stop <bot> ends it now`, is dropped (`lib/activity.ts:177-183`, `:277-281`).
- **Take.** Two changes. First, draw a working row's reason and detail when the payload sends one, in the failed ink, so a dead run that still holds the bot reads as stuck: `    leftover-child · bots stop digest ends it now`. Second, when the last output is older than a generous bound, turn the progress line's words to the needs-you ink and lead with the silence: `    quiet 47m · last tool_use · 3.1 KB`. The bots column's second line reads `Quiet 47m`. A run with no output after a few minutes reads `no output for 4m` rather than `no output yet`.
- **Lands in.** `reason` and `progress` in `src/components/activity_row.rs`, `news` and `second_line` in `src/components/sidebar.rs`, one bound in `src/style/metrics.rs`.
- **Size.** S.
- **Risk.** A long think with no output trips the bound, so the words must say "quiet", never "stuck", and the bound must be minutes, not seconds.

### 2.3 A health page built from the status read the screen already makes

- **Tellurion.** Its setup check is a list of rows, each with a level (ok, info, warning, problem), a title that states the condition, a detail that says why it matters, one fix and a quieter second choice (`Setup/SetupChecks.swift:7-29`). Titles read as conditions: "Hooks are out of date", "jq isn't installed" (`Setup/SetupChecks.swift:207-222`, `:275-282`). A row that looks bad but is normal says so: "No agent has reported since launch. Normal if none has run yet" (`Setup/SetupChecks.swift:377-388`).
- **Our app today.** The tab strip carries one flag, `status failed`, the stale label or `listener down: <channels>` (`src/components/header.rs:104-139`). The status payload carries much more: per bot a `fix` command the CLI never runs itself, the `reinstall` reasons, `pathState`, the launchd rows and `heldBy`, plus `duplicateRoots`, `quarantined` and `notes` (`lib/status.ts:109-131`, `:405`, `:966-993`). The screen's `StatusRow` reads none of them (`src/model.rs:77-97`).
- **Take.** A panel that docks like the help panel and opens from a `health` menu command and from `Enter` or a click on the strip's flag. One row per finding, worst first, each with its glyph, a condition title, a why line and the fix command to copy:

  ```text
  ✗ digest: schedule needs a reinstall
      plist changed · run: bots schedule install digest
  ! telegram listener is down
      replies sent in Telegram wait until it is back
  · index read 4s ago, not stale
  ```

  The flag in the strip stays, and gains the panel as its way to the detail.
- **Lands in.** New fields on `StatusRow` and `StatusPayload` in `src/model.rs`, a new `src/components/health_panel.rs`, a menu command in `src/state/palette.rs`, a draw step beside the help panel in `src/screens/mod.rs`.
- **Size.** M.
- **Risk.** Each why line must come from the runtime's own fields, not guessed. A down listener carries no `fix` in the payload, so its row names the effect only until the CLI adds one.

### 2.4 Let terminal focus decide what counts as seen and when to notify

- **Tellurion.** A finished or blocked pane is marked unseen only when it is not being looked at, which means focused in the key window of the active app (`Vertical Tabs/VerticalTabsAgents.swift:132-136`, `:317-326`, `:342-346`). The alert for a waiting agent fires only when its pane is not in view (`Vertical Tabs/AgentAlerts.swift:27-35`).
- **Our app today.** The shown bot's last run is counted seen after every message, whether or not anyone is at the terminal (`src/update/mod.rs:83`, `src/state/attention.rs:207-227`). `--bell` posts on every new waiting item even while the operator is looking at it (`src/app.rs:556-567`, `:605-623`). The screen turns on no focus reporting at all.
- **Take.** Turn on the terminal's focus reports (DEC mode 1004) beside the other modes the guard sets. While focus is out, do not count runs as seen, so the `new` marks wait for the operator. While focus is in and the item is already on screen, skip the desktop notice. A terminal or tmux that never reports focus keeps today's behaviour in both places.
- **Lands in.** The mode in `src/terminal.rs`, a focus flag on `State` in `src/state/mod.rs`, a guard in `note_seen` in `src/state/attention.rs` and in `ring` in `src/app.rs`.
- **Size.** S to M.
- **Risk.** tmux passes focus events only with `focus-events on`, so the default state must be "unknown", which acts as today.

### 2.5 Turn a failed run into a chat draft

- **Tellurion.** A failed check's log has "Send to agent", which queues the command, how it ended and its last lines for the agent's next turn (`Verify/ProjectChecks.swift:360-380`). A failed shell command gets "Send to <agent>" and "Fix with Claude", and the help text says it goes in only when the agent finishes its turn (`Command Blocks/CommandBlocksViews.swift:60-90`).
- **Our app today.** A failed Activity row draws its reason, and `Enter` only drills into the row (`src/keys/lists.rs:74-100`). Asking the bot about it means switching to Chat, choosing the bot and typing the run id by hand.
- **Take.** One key on a failed row, named in the footer as `a ask why`, switches to the Chat tab on that bot with a draft already written and the caret at its end: `Run 20261125T211004Z failed: error · environment. What went wrong?`. Nothing is sent until `Enter`, and an existing draft is set aside with the `Ctrl+S` stash rather than lost.
- **Lands in.** A key row in `src/keys/lists.rs`, an action in `src/update/lists.rs` that reuses the chat tab's bot choice and draft in `src/state/chat.rs`.
- **Size.** S.
- **Risk.** The run's detail text goes into a draft the operator can send to a channel bot, so it passes `printable` and is cut to one line.

### 2.6 List each waiting item by name in the command menu

- **Tellurion.** The palette puts every waiting agent first as its own entry, "Answer <agent>: <question>", with the tab and task under it, a status badge and an emphasis border, so an answer is two keystrokes away (`Vertical Tabs/PaletteExtras.swift:9-28`).
- **Our app today.** The menu lists the six verbs for the selected bot, `print`, `bot`, `filter` and the keys of the opening context (`src/state/palette.rs:126-187`). "Alt+N next waiting" is reachable there as a key entry, but it opens the oldest item, not a chosen one, and the key itself needs Option sent as Meta on macOS (`src/keys/shell.rs:533-540`).
- **Take.** While items wait, the menu opens with one row per waiting item above the commands, `● hello  Ship the release?  1m`, oldest first, at most five and then `+N more`. Typing filters them by bot and by words of the question like any entry, and `Enter` opens the answer panel on that item.
- **Lands in.** A `Command::Answer(ItemId)` in `src/state/palette.rs`, its row in `src/components/palette_panel.rs`, the open in `src/update/overlay.rs`.
- **Size.** S.
- **Risk.** Question text now reaches a second place on screen, so it must pass the same `printable` and clip the Inbox uses.

### 2.7 A one-line summary of what happened while the operator was away

- **Tellurion.** The overnight runner ends in a report: each task with its state and one facts line, "3 files, +120 −14 · check passed · $1.20 · 14 min", with plain labels such as "Cut short" for a task the shift ended mid-way (`Night Shift/NightShift.swift:372-406`).
- **Our app today.** A finished run shows on the status bar for five seconds (`README.md` of the crate, section 15), and the `new` marks remain. Someone who was away sees marks but no count of what changed.
- **Take.** When focus returns after some minutes away (pick 2.4), the status bar's right end holds one line until the next key: `since 21:02: 2 done · 1 failed · 1 needs you`. Without focus reports it falls back to the first key after a long idle gap.
- **Lands in.** `src/components/status_line.rs` for the line, a count from the seen runs in `src/state/attention.rs`.
- **Size.** S, once pick 2.4 lands.
- **Risk.** It must not hide a failure line or the exit hint, so it ranks below both in the bar's order.

### 2.8 Let the terminal title say when bots are working

- **Tellurion.** The menu bar item fills while agents work, shows a count when some need you, and its spoken label says "2 agents need you" or "Agents are working" (`Menu Bar/MenuBarStatus.swift:67-81`).
- **Our app today.** The title is `bots` or `! <n> waiting - bots` (`src/app.rs:102-109`).
- **Take.** With no item waiting and a run at work, the title reads `◑ 2 working - bots` (`* 2 working - bots` under ASCII). A terminal tab or tmux window name then shows work in progress from another tab.
- **Lands in.** `title_text` in `src/app.rs`.
- **Size.** S.
- **Risk.** The title must change only when the count changes, not on every poll.

### 2.9 Put the attention counts on the bots column's title

- **Tellurion.** A project group's header reads "2 working · 1 waiting · 1 done", drawing only the parts that are not zero and the folder when all are (`Vertical Tabs/VerticalTabsProjects.swift:270-297`). Mission Control's header does the same across all agents (`Agent Tools/MissionControl.swift:116-131`).
- **Our app today.** The column's title is `Bots N` (`src/components/sidebar.rs:273-278`). The Activity title has counts, but on the Chat and Routines tabs nothing on screen totals them.
- **Take.** `Bots 4 · 1 needs you · 1 working`, dropping whole parts from the right when the 30-column title has no room.
- **Lands in.** `title` in `src/components/sidebar.rs`.
- **Size.** S.
- **Risk.** It repeats the Inbox tab's count; it must use the same waiting set (`waiting_items`) so the two never disagree.

### 2.10 Warn when two acting bots work in the shared checkout at once

- **Tellurion.** The conflict radar warns when two agents change the same file in the same working tree, treats separate worktrees as apart, only watches and never blocks (`Conflicts/AgentConflicts.swift:6-14`).
- **Our app today.** Absent. The status payload's last run names its `worktreePath`, null for the shared checkout (`lib/status.ts:100-104`), but the screen's `StatusLastRun` does not read it (`src/model.rs:100-111`).
- **Take.** A coarse form, since the payload carries no file lists: when two bots whose routine `does` is `act` are working at the same time with no worktree, the Activity title gains `· 2 in the shared checkout` in the needs-you ink.
- **Lands in.** `src/model.rs`, the Activity title in `src/components/pane_title.rs`.
- **Size.** M.
- **Risk.** Whether a working bot's `lastRun` is the live run was not confirmed in the code read here. If it is not, this waits on a `worktreePath` field on the working row.

## 3. What looks good there but does not fit

- Mission Control's last nine lines of each terminal (`Agent Tools/MissionControl.swift:200-207`): the progress payload carries sizes and times, never output text, by design (`src/model.rs:179-189`).
- Allow and Deny read off the agent's screen (`Vertical Tabs/AgentPermissions.swift:48-63`): our items are structured records with ids, so no screen-scraping is needed.
- Hold ⌃⌘ to see every shortcut (`Setup/ShortcutSheet.swift:29-62`): a terminal sends no modifier-only key events. Our `?` panel already reads the key table.
- Breathing tile edges, sprites and the aurora glow: motion that needs a GPU view, and the screen already has a still mode.
- The code editor that follows the agent, the code map, Visual Fix and the backend view: they need native windows or web views.
- Per-file conflict radar and undo snapshots: the payload carries no changed-file lists, and undo is a runtime feature, not a screen.
- Dollar budgets and plan usage meters: the runtime records no cost.
- Search across every session (`Search/SessionSearchQuery.swift:57-80`): useful, but it needs a CLI verb that searches every conversation, not a screen change.
- The phone and glasses servers and the board canvas: separate surfaces, out of scope for a terminal screen.

FILES READ: 44 opened and read in part or whole. Tellurion (21): `README.md`, `Vertical Tabs/VerticalTabsAgents.swift`, `Vertical Tabs/VerticalTabsProjects.swift`, `Vertical Tabs/VerticalTabsSidebar.swift`, `Vertical Tabs/PaletteExtras.swift`, `Vertical Tabs/AgentAlerts.swift`, `Vertical Tabs/AgentPermissions.swift`, `Agent Tools/MissionControl.swift`, `Agent Tools/AgentInbox.swift`, `Agent Tools/PipelineViews.swift`, `Conflicts/AgentConflicts.swift`, `Command Palette/CommandPalette.swift`, `Setup/ShortcutSheet.swift`, `Setup/SetupChecks.swift`, `Night Shift/NightShiftRunner.swift`, `Night Shift/NightShift.swift`, `Review/ReviewViews.swift`, `Menu Bar/MenuBarStatus.swift`, `Search/SessionSearchQuery.swift`, `Verify/ProjectChecks.swift`, `Command Blocks/CommandBlocksViews.swift`. Ours (23): the crate `README.md`, `src/screens/README.md`, `src/components/README.md`, `src/model.rs`, `src/components/activity_row.rs`, `src/components/sidebar.rs`, `src/components/header.rs`, `src/components/detail_block.rs`, `src/components/error_body.rs`, `src/state/palette.rs`, `src/state/attention.rs`, `src/app.rs`, `src/update/mod.rs`, `src/keys/shell.rs`, `src/keys/lists.rs`, `lib/status.ts`, `lib/activity.ts`, the `status.json`, `activity.json`, `inbox.json` and `routines.json` fixtures, `research/research.md` and the head of `research/fable-review.md`. Searched but not read in context: `Housekeeping/Housekeeping.swift`, `Housekeeping/HousekeepingViews.swift`, the empty-state strings across the Features folder, `src/components/empty_state.rs`, `src/components/palette_panel.rs`, `src/update/overlay.rs`, `src/update/answers.rs`.
