---
title: "Tellurion review: what the bots terminal app can take"
description: "Four reviews of Tellurion, a Ghostty fork for watching coding agents, read against the bots terminal app: SWE 2 Max, GPT-6 Luna max, DeepSeek V4.1 Flash max and Claude Opus high. This page merges them, checks the lines each pick rests on and ranks what fits a ratatui screen that reads state through the bots CLI."
trigger_phrases:
  - "tellurion review"
  - "tellurion terminal ui ux"
  - "what to take from tellurion"
importance_tier: "normal"
contextType: "research"
---
# Tellurion review: what the bots terminal app can take

On 2026-12-08 four models read Tellurion and said what our terminal app can take from it. Each wrote one report, saved in `tellurion/`. This page is the final merge. Every pick the ranking rests on was read on both sides by the last run, and each report was treated as a set of claims, not as fact.

How to read a citation. A Tellurion path is under `context/Tellurion-main/macos/Sources/Features/`. A path that starts with `src/` is under `.skilled/skills/system-skilled-bots/runtime/bots-tui/`. A path that starts with `lib/` is under `.skilled/skills/system-skilled-bots/runtime/`. Size: S is under a day, M is one to three days, L is more or needs a CLI or payload change first.

## 1. The repo

Tellurion is `steventsvik/Tellurion`, AGPL-3.0, cloned at `1f6e8c3d32db6559041369b3701869f3732f6048` from its default branch `custom` into `specs/system-skilled-bots/context/Tellurion-main/`. It is a macOS fork of Ghostty that runs many coding agents in tabs. Hooks report each agent's state, and the app draws it in a sidebar, a Mission Control grid and the command palette: working, needs permission, needs input, done or failed, with the task, the last action and the time in that state. Around that it adds a review inbox, undo, checks, budgets, a conflict radar, an overnight task runner, a board canvas and a phone view.

AGPL-3.0 means we take patterns only, never code. Its `AGENTS.md` holds text aimed at AI readers, and every run treated it as data. Nothing in the clone was built or run, and `git status` in the clone was clean after the four runs.

Our app already holds much of what an agent dashboard sells. It draws a reason line on failed and stopped rows, a progress line on working rows, `new` marks from a seen run per bot, a bots column sorted by attention, `Alt+N` to the next waiting item, a gone panel when an answered item leaves the list, a queued chat line and match highlighting in the command menu. So the picks below are narrower than Tellurion's feature list.

## 2. The four runs

| Model | Route | Result |
|---|---|---|
| SWE 2 Max | cli-devin, `--model swe-2-max` | Eight picks, 27 Tellurion and bots files cited. Two claims about listeners were wrong |
| GPT-6 Luna max | cli-codex, effort `max`, `fast` tier, read-only sandbox | Five picks, the shortest report. Three of the five need a new CLI read |
| DeepSeek V4.1 Flash max | cli-pi through llmgateway, `--thinking max` | Eight picks and the longest misfit list. One join it proposed cannot work as written |
| Claude Opus high, a Claude Code subagent | read and search tools, read-only on the clone, wrote only this page and its own report | Ten picks from 44 files. Four picks no other run found: focus-aware seen marks and notices, a health page from the status read, a failed run turned into a chat draft, and the working-row reason the screen drops |

## 3. The final ranking

Ranked by value for the operator against size, then by how many runs found the pick. "Checked" means the last run read the cited lines on both sides and they say what the pick claims.

| # | Pick | Found by | Tellurion evidence | Our app today | Size | Checked |
|---|---|---|---|---|---|---|
| 1 | The age of a working run, not "now" | All four | `Agent Tools/MissionControl.swift:234-241`, `Vertical Tabs/VerticalTabsAgents.swift:328`, `Vertical Tabs/VerticalTabsSidebar.swift:892-915` | `src/components/activity_row.rs:40`, `src/components/sidebar.rs:308` and `src/components/detail_block.rs:358-363` draw `now`. The start is already sent as the row's `at` (`lib/activity.ts:281`) | S | Checked |
| 2 | A working run that went quiet or died says so | DeepSeek, Opus, Luna in part | `Night Shift/NightShiftRunner.swift:67-72`, `:412-421`, `Housekeeping/Housekeeping.swift:331-370` | `src/components/activity_row.rs:64-66` draws a reason only on failed and stopped rows, so the runtime's `leftover-child` reason on a working row (`lib/activity.ts:177-183`, `:277-281`) is dropped. The progress line has no bound (`src/components/activity_row.rs:80-101`) | S for the reason and a bound, M for a scored rating | Checked |
| 3 | Waiting items by name in the command menu, with initials matching | SWE, DeepSeek, Opus | `Vertical Tabs/PaletteExtras.swift:9-28`, `Command Palette/TerminalCommandPalette.swift:76-80`, `Command Palette/CommandPalette.swift:430-458` | `src/state/palette.rs:126-187` lists the selected bot's verbs, `print`, `bot`, `filter` and keys. `src/components/palette_panel.rs:176-194` matches one contiguous run | S | Checked |
| 4 | Terminal focus decides what is seen and when to notify | Opus | `Vertical Tabs/VerticalTabsAgents.swift:132-136`, `:326`, `:342-346`, `Vertical Tabs/AgentAlerts.swift:27-35` | `src/update/mod.rs:83` and `src/state/attention.rs:207-227` count the shown bot's run as seen with nobody at the terminal. `src/app.rs:605-623` rings whether or not the item is on screen | S to M | Checked |
| 5 | A health page built from the status read | Opus, with SWE (`heldBy`) and DeepSeek (a self-report page) | `Setup/SetupChecks.swift:7-29`, `:207-222`, `:377-388` | `src/components/header.rs:104-139` draws one flag. `src/model.rs:77-97` drops the `fix`, `reinstall`, `pathState`, launchd rows and `heldBy` that `lib/status.ts:109-131` and `:405` send | M | Checked |
| 6 | A failed run becomes a chat draft | Opus | `Verify/ProjectChecks.swift:360-380`, `Command Blocks/CommandBlocksViews.swift:60-90` | A failed row's `Enter` only drills (`src/keys/lists.rs:74-100`). Asking the bot means switching tabs and typing the run id | S | Checked |
| 7 | A routine row shows the run it fired | DeepSeek | `Board/BoardTasksState.swift:35-65`, `:100-129` | `src/components/routine_row.rs:57-74` reads the stored outcome only, and the runtime stores a run there only once it has finished (`lib/routine-state.ts:61-66`) | S | Checked |
| 8 | One query grammar for every search box | SWE, Luna, DeepSeek | `Search/SessionSearchQuery.swift:84-127` | `src/layout/chat.rs:490-506` is one lowercase substring. `src/state/rows.rs:73-94` filters by a bot id substring | M | Checked |
| 9 | A budget stop reads as a cap, not a crash | SWE, Luna, DeepSeek | `Night Shift/NightShift.swift:381`, `Budgets/BudgetMeter.swift:4-19` | Activity already draws `maxDurationReached · class budget` (`lib/activity.ts:160-165`, `src/components/activity_row.rs:216-221`). The bots column says `Run failed` (`src/components/sidebar.rs:331`), from `src/state/attention.rs:105-111` | S for the words. The meter waits on a payload | Checked |
| 10 | The bots column title sums up, and a held bot names its holder | SWE, Opus | `Vertical Tabs/VerticalTabsProjects.swift:270-297`, `Agent Tools/MissionControl.swift:116-131` | `src/components/sidebar.rs:273-278` draws `Bots N`. `heldBy` is not parsed (`src/model.rs:77-97`) | S | Checked |
| 11 | The terminal title shows work in progress | Opus | `Menu Bar/MenuBarStatus.swift:67-81` | `src/app.rs:102-109` writes `bots` or `! <n> waiting - bots` | S | Checked |
| 12 | Held sends become a small outbox with a reason, an age and a drop key | DeepSeek | `Agent Tools/AgentInbox.swift:17-40` | `src/state/chat.rs:121-122` holds one line, and `src/update/chat.rs:704-720` ignores a second `Enter` | M | Checked |
| 13 | One summary line when the operator comes back | Opus | `Night Shift/NightShift.swift:372-406` | A finished run shows on the status bar for five seconds (crate `README.md`, section 15) | S, after pick 4 | Tellurion checked. Our side read from the README, not from `status_line.rs` |

Ranked lower:
- Answer an option with one digit from the row (SWE). `Agent Tools/MissionControl.swift:254-257` is checked, but the answer panel already takes `1` to `9`, so it saves one key at the cost of a stray digit sending a decision.
- A run that vanished reads "cut short" (SWE). `Orchestrator/OrchestratorRun.swift:119-129` is checked. Drawing the runtime's own `leftover-child` reason (pick 2) covers the case that matters without guessing from a missing row.
- Search across a bot's conversations (Luna, DeepSeek). L: it needs a CLI search verb or one transcript read per conversation under a deadline.
- Two acting bots in the shared checkout at once (Opus). M, and it waits on a worktree field on the working row.
- Three list and detail width presets (Luna). Not checked.
- A usage meter and a seven-day recap (Luna). L: no payload carries tokens, cost or rollups.
- A self-report page over the screen's own samples (DeepSeek). `Health/HealthJudge.swift` was not read by the last run.
- Restore the files to before a run (SWE). L: a runtime snapshot verb, and destructive.

### How the top five look in the terminal

**1. The age of a working run.** A working row reads `◑ nightly-report        4m` where it reads `now` today, and the detail page reads `working 4m · started 21:13`. The bots column writes `4m` beside a working bot. A run grinding for 43 minutes then looks different from one that started a second ago. The progress line under it is unchanged.

**2. A quiet or dead run says so.** A working row whose run died while its child still holds the bot draws the runtime's own sentence in the failed ink: `    leftover-child · bots stop digest ends it now`. A row whose last output is older than a generous bound turns its progress words to the needs-you ink and leads with the silence: `    quiet 47m · last tool_use · 3.1 KB`. The bots column's second line reads `Quiet 47m`. The word is "quiet", never "stuck", because a long think is not a fault.

**3. Waiting items in the command menu.** `Ctrl+P` or `/` opens the menu with the waiting items first, oldest first, at most five and then `+N more`: `● hello  Ship the release?  1m`. Typing `ship` or the bot's name narrows to one, and `Enter` opens the answer panel on it. This works in every terminal, unlike `Alt+N`, which needs Option sent as Meta on macOS. Initials matching lets `sf` reach "show failed".

**4. Focus decides seen and notices.** The screen turns on the terminal's focus reports. While focus is out, the shown bot's runs are not counted as seen, so the `new` marks wait for the operator. While focus is in and the item is already on screen, the desktop notice is skipped. A terminal or tmux that never reports focus keeps today's behaviour in both places.

**5. A health page.** The strip's flag stays, and `Enter` or a click on it, or a `health` menu command, opens a docked panel like the help panel. One row per finding, worst first, each with a glyph, a condition, a why line and the fix to copy:

```text
✗ digest: schedule needs a reinstall
    plist changed · run: bots schedule install digest
! telegram listener is down
    replies sent in Telegram wait until it is back
· index read 4s ago, not stale
```

## 4. Disagreements and corrections

- **Listeners are drawn.** SWE said listeners are never drawn. They are: `src/components/header.rs:122-139` draws `listener down: <channels>` on the tab strip.
- **Listeners carry no port.** SWE proposed appending a listener's `:7700` port to a bot's line. No port exists: a listener row holds identity, channel, state and since (`src/model.rs:116-127`, `lib/status.ts:150-156`, the `status.json` fixture).
- **Waiting items come after updates.** SWE said Tellurion puts waiting items before every other palette option. Update options come first (`Command Palette/TerminalCommandPalette.swift:76-80`). The pick still holds.
- **The routine join cannot use the stored run id.** DeepSeek proposed joining a routine to its live Activity row on the run id the routine's `lastRun` carries. That id names the newest run whose terminal record was written (`lib/routine-state.ts:61-62`), so a live run is never in it. The code supports joining on the bot id, and keeping Tellurion's rule that a status from before the dispatch does not count (`Board/BoardTasksState.swift:116-117`).
- **A budget stop is a failure in our runtime.** All three earlier runs said a cap should be its own state. Partly. Tellurion pauses an agent at its cap and never kills it (`README.md:379`). Our runtime ends the run at its time bound and names `budget` as one of its failure classes (`lib/dispatch.ts:1051-1054`, `lib/run-record.ts:87-88`). The Activity row already draws the reason. So the pick shrinks to the bots column and the notice saying "hit its time cap" in the failed ink. A new run state would contradict the runtime unless the payload contract adds one.
- **"now" is not deliberate.** SWE wondered whether a working row's `now` is on purpose. No comment in `activity_time` or in the detail page gives a reason, and all four runs found the gap, so the code supports the change.
- **"Cut short" is better done by the runtime.** SWE proposed inferring "cut short" when a working row vanishes between reads. The runtime already reports the case that matters, a run that died while its child holds the bot, as a working row with a `leftover-child` reason. The screen drops that reason today. Drawing it is the smaller and safer fix.
- **Earlier evidence now read in code.** The previous version of this page marked the Tellurion side of the routine pick, the column summary, the digit answer and the cut-short pick as not read. The last run read `Board/BoardTasksState.swift:35-129`, `Vertical Tabs/VerticalTabsProjects.swift:270-297`, `Agent Tools/MissionControl.swift:254-257` and `Orchestrator/OrchestratorRun.swift:115-129`, and each says what the pick claims.
- **Query grammar without `file:`.** All three earlier runs cited the `file:` term. Our transcripts and rows carry no file paths, so only the AND words, quoted phrases, `-` exclusion and the one-capital case rule fit.

## 5. What does not fit

All four runs agree on these:
- The board canvas, web tiles, sketches and kanban, which need free placement and web views.
- Mission Control's live terminal tail. Our bots have no terminal, and the progress payload carries sizes and times, never output text, by design (`src/model.rs:179-189`).
- Answering a permission prompt by reading the agent's screen and typing into it (`Vertical Tabs/AgentPermissions.swift:48-63`). Our items are records with ids, answered through `bots answer`.
- The review inbox with per-file undo, line comments and turn snapshots, which need diffs and snapshots the screen does not own.
- The orchestrator, night shift, review loops and agent races, which would be a second scheduler beside the runtime.
- The phone and glasses apps. The screen already runs over SSH.
- The per-file conflict radar, dollar budgets and plan usage rings. No payload carries changed files, prices or tokens.
- Holding ⌃⌘ to see every shortcut (`Setup/ShortcutSheet.swift:29-62`). A terminal sends no modifier-only key events, and our `?` panel already reads the key table.
- Breathing tile edges, sprites and the aurora glow. They need a GPU view, and the screen already has a still mode.
- The code editor that follows the agent, the code map and Visual Fix, which need native windows or web views.

## 6. The recommendation

Build first, in this order: picks 1, 2, 3 and 6. Each is S, reads only fields the screen already polls and changes one or two components. Together they answer the operator's three most common questions without a new read: how long has it been at it, is it still alive, and what do I do about the one that failed or waits. Pick 2's dropped `leftover-child` reason is the most urgent of these, because today a dead run that holds its bot reads as healthy work.

Next: pick 4, focus-aware seen marks and notices, since pick 13 builds on it. Then pick 5, the health page, which is M but needs no CLI change for its first version, because the status payload already carries the fix commands and reasons. Then picks 7, 9, 10 and 11, each S. Picks 8 and 12 change behaviour the operator already relies on, so they come after the rest.

These wait on a CLI or payload change first:
- A fix command for a down listener on the health page. The status payload gives one only for a stale schedule (`lib/status.ts:405`).
- A budget meter, which needs the cap and the spend on a payload, and a separate run state for a cap, which needs a contract bump.
- Search across conversations, which needs a CLI search verb or a bounded batch of transcript reads.
- The shared-checkout hint, which needs a worktree field on the working row.
- A usage meter, an activity recap and restore-before-run, which need rollups and a snapshot verb the runtime does not have.

Which picks go to a build packet is the operator's choice.
