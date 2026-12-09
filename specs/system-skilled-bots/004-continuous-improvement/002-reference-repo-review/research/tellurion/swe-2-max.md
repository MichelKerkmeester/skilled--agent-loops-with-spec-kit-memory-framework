---
title: "Tellurion review: SWE 2 Max"
description: "The raw report one model wrote on 2026-12-08 when asked what the bots terminal app can take from Tellurion. Its claims are checked in ../tellurion-review.md."
trigger_phrases:
  - "tellurion swe report"
importance_tier: "normal"
contextType: "research"
---
# Tellurion review: SWE 2 Max

Dispatch: cli-devin, `--model swe-2-max`. Same brief as the other two reports, read only. Saved as returned, except that the progress lines before the report are cut.


## 1. What Tellurion is

Tellurion is an AGPL-3.0 fork of Ghostty (macOS-only) that turns the terminal into a "mission control" for many coding agents at once: it watches Claude Code/Codex panes through status events rather than screen scraping, so every pane carries a state (ready, working, needs permission, needs input, done, error — `Vertical Tabs/VerticalTabsAgents.swift:302-308`). Around that state it builds a review inbox (per-file accept, line-anchored comments fed back to the agent, per-turn git checkpoints), a plan-first orchestrator with per-turn cost, a command palette, project-grouped sidebar tabs, per-agent budgets, usage gauges, a file-conflict radar, and a dashboard of per-day/per-hour activity stats. A large share of it (boards, splits, editor/web panels, phone and glasses apps) is window-system UI with no terminal analogue.

## 2. Ranked recommendations

### 1. Waiting items as command-menu entries — S

- **Tellurion:** `macos/Sources/Features/Vertical Tabs/PaletteExtras.swift:10-28` builds an `Answer <name>: <question>` option per waiting agent; `macos/Sources/Features/Command Palette/TerminalCommandPalette.swift:76-85` puts them before every other option.
- **Ours today:** the menu lists only verbs, bot, filter, print and key entries — `src/state/palette.rs:128-190`; waiting items are reachable only by cycling Alt+N — `src/keys/shell.rs:534-541`, order at `src/state/attention.rs:58-82`.
- **Take:** for each item in `waiting_items`, an entry `answer — <bot>: <question>` above the verb block; Enter lands on the Inbox row. Filtering `ans chan` then jumps straight to one ask — Alt+N can only walk blind.
  ```
  / ans
  ▸ answer  advise — Which channel should the digest use?
    answer  hello  — Ship the release?
    run     bots run -- hello
  ```
- **Lands in:** `state/palette.rs` (`palette_listed`, new `Command::Answer(ItemId)`); reducer selects the Inbox tab + item.
- **Risk:** rows churn as polls land — keep the oldest-first order from `waiting_items` and rank items after commands once a needle is typed so `run` still leads.

### 2. One-key option answers on the row (inline Allow/Deny) — M

- **Tellurion:** a needs-permission card draws its Allow/Deny buttons on the card itself — `macos/Sources/Features/Agent Tools/MissionControl.swift:254-257`.
- **Ours today:** items carry `options` (e.g. `["email","chat"]` in `tests/fixtures/payloads/inbox.json`) and the detail page enumerates them — `src/components/detail_block.rs:533`; the answer path still goes through opening the item — `src/keys/lists.rs:76-91`.
- **Take:** on a selected open item (or an Activity needs-you row, which already finds its open item at `src/components/activity_row.rs:53-60`), draw the options and bind digits: `1 email · 2 chat`. One key sends the answer from anywhere in the app.
- **Lands in:** `keys/lists.rs` (digit rows under a `When::OpenItemWithOptions`), `components/inbox_row.rs`/`detail_block.rs` for the option line, `update/answers` for the send.
- **Risk:** a stray digit sends a decision — restrict to items that carry options and reuse the verbs' confirm line (`palette.rs:31-32`) for deny.

### 3. Bots-column summary + fields already on the wire — S

- **Tellurion:** group header `2 working · 1 waiting` — `macos/Sources/Features/Vertical Tabs/VerticalTabsProjects.swift:271-297`; a live `:port` chip in the same header — `:238-253`; Mission Control header counts — `Agent Tools/MissionControl.swift:116-131`.
- **Ours today:** the column title is only `Bots n` — `src/components/sidebar.rs:273-278`. The status payload already carries `listeners[] {port,state}`, `heldBy`, `flags` — `tests/fixtures/payloads/status.json`; no draw site found for them (grep of `src/` for `listener|port|heldBy` hits only chat-send error strings — inference, but across the whole crate).
- **Take:** title becomes `Bots 4 · 1 working · 1 waiting` (reusing `working_count`/`open_count`, `src/state/status.rs:145-175`); a live listener appends `:7700` to the bot's line; `heldBy` becomes a `News::Word` variant ("held by alice").
- **Lands in:** `components/sidebar.rs` (`title`, `news`), optionally `detail_block.rs` facts.
- **Risk:** none — every field already arrives in the status read.

### 4. Filter/search grammar: AND words, "quoted", `-exclude`, smart-case — S

- **Tellurion:** `macos/Sources/Features/Search/SessionSearchQuery.swift:84-137` — space-separated terms AND'd, `"quoted phrase"`, `-exclude`, `file:path`, smart-case (any uppercase ⇒ exact); a `memmem` byte prefilter skips transcript files before JSON decoding.
- **Ours today:** tab filter is a substring on bot id — `src/state/rows.rs:75-94`; transcript search is lowercase `contains` — `src/layout/chat.rs:497-502`.
- **Take:** one shared query parser (a `text/query.rs`): terms AND'd, `-term` excludes, `"…"` phrases, smart-case; rows keep matching on bot id unless the grammar opts into `bot:`, `-bot:`. The byte prefilter maps to matching raw transcript/payload bytes before decode when searches get big.
- **Lands in:** `state/rows.rs filtered_view`, `layout/chat.rs transcript_matches`.
- **Risk:** `-` and spaces change meaning for existing filter strings — apply operators only at word starts and fall back to plain substring otherwise.

### 5. Budget: measured-vs-declared on the row, warn before the stop — M

- **Tellurion:** `macos/Sources/Features/Budgets/BudgetModel.swift:52-66` — `warningAt` 0.8, `update()` fires warning/reached once per crossing and re-arms when the cap is raised; pause-vs-notify action; usage bars color-shift at 70/90% — `Vertical Tabs/UsageMonitor.swift:267-296`.
- **Ours today:** the runtime declares `budget {maxDurationMinutes, timeoutSeconds, maxIterations}` (`runtime/lib/runner.ts:1203,1390-1392`) and measures `elapsedMinutes` + `costUsd` (`runtime/lib/run-record.ts:176,396-401`, `run-history.ts:65-66`); the TUI sees only `exitClass: "budget"` as a failure — `src/state/attention.rs:105-111`. Measured values are on no payload — absent (fixture `status.json`/`activity.json` carry none).
- **Take:** wire `budget.measured` into `status` lastRun/activity rows (or a `bots budget --json` read); draw `12m of 30m` on the working row's second line and detail; ≥80% takes the warn ink so a bot about to stop says so before it does.
- **Lands in:** `components/activity_row.rs` progress line, `detail_block.rs` facts; needs a contract addition first — that, not the draw, is the work.
- **Risk:** blocked on the new field; until then the honest display is after-the-fact, which the exitClass already gives.

### 6. Turn checkpoints → "restore to before this run" — L

- **Tellurion:** `macos/Sources/Features/Review/TurnCheckpoints.swift` — a snapshot (git `write-tree` via a copied index, never the real one) at each turn start; restore deletes added files and `git restore --source=<tree>` in 200-file chunks; restores are themselves undoable (`isRestorePoint`); 30 cap; partial failures reported.
- **Ours today:** `lastRun` already carries `branch` + `worktreePath` — `tests/fixtures/payloads/status.json`; absent: no snapshot/restore verb (`bots` verbs are run/stop/pause/resume/enable/disable — `src/state/palette.rs:132-144`).
- **Take:** the runtime writes a pre-dispatch tree; the TUI adds one palette entry `restore — before run <id>` on done/failed rows with a confirm naming file counts.
- **Lands in:** mostly the runtime verb; TUI adds `Verb::Restore` + confirm detail in `state/palette.rs`, `state/messages.rs`.
- **Risk:** destructive — copy the mitigations (undoable restores, chunking, partial-failure report); define semantics when the worktree is already gone.

### 7. Elapsed-in-state instead of a bare "now" on working rows — S

- **Tellurion:** the card line is `<last action> · 3m` where the clock is `agent.since`, state-entry time — `macos/Sources/Features/Agent Tools/MissionControl.swift:234-241,311-322`.
- **Ours today:** a working row's time column is a literal `now` — `src/components/activity_row.rs:38-46`; the second line ages `progress.last_output_at` — `:82-102`. State-entry time is already `row.at`.
- **Take:** `activity_time` returns `age(now, row.at)` for Working too — a run grinding for 43 minutes currently reads identically to one that started a second ago. `43m` beside `last edit 3s ago · 2.0 KB` reads richer than `now`.
- **Lands in:** `components/activity_row.rs activity_time`; sidebar `News::Working` → an aged variant.
- **Risk:** `now` may be deliberate (the progress line carries the staleness); a one-branch change either way.

### 8. "Cut short" + resume, not just "stopped" — M

- **Tellurion:** a run with no `ending` "was cut short" and resumes with a note saying where each agent stands — `macos/Sources/Features/Orchestrator/OrchestratorRun.swift:119-129,392-404`; its journal is append-only JSONL so a crash loses at most the line being written — `:196-201`.
- **Ours today:** `launchd` presence/state plus `lastRun.exitReason/exitClass` arrive per bot — `tests/fixtures/payloads/status.json`; a run that was `working` one read and gone the next loses its row silently — `finished_run` only matches working→done/failed (`src/state/status.rs:182-212`). Resume plumbing exists runtime-side (`resumeItem`, `runtime/lib/runner.ts:1700`).
- **Take:** a run that leaves the activity groups with no exit reason draws `cut short` rather than vanishing, and that row's palette leads with `resume`/`run` — the same freshness gate `bot_working` uses (`attention.rs:86-99`) bounds false positives.
- **Lands in:** `state/status.rs` transition matching, `components/activity_row.rs` word, `state/palette.rs` ordering.
- **Risk:** the wire may not distinguish "died" from "reaped between reads" cleanly — a run that moved groups between polls must not read as cut short.

## 3. Looks good there, doesn't fit here

- **Review inbox per-file accept + line-anchored comments** (`Review/ReviewInbox.swift`) — needs per-run changed-file lists and a diff surface; only its `unseen` flag maps, which we already have (ranked item).
- **File-conflict radar / "Both changed X"** (`Conflicts/AgentConflicts.swift:6-15`, `Vertical Tabs/VerticalTabsProjects.swift:299-313`) — needs the same per-file data; bots already isolate in worktrees (`status.json` `worktreePath`).
- **Orchestrator timeline with per-turn $/tokens** (`Orchestrator/OrchestratorRun.swift:54-77,406-436`) — no orchestrator in the bots model; the budget part is rec 5.
- **Subscription usage rings** (`Vertical Tabs/UsageMonitor.swift:76-177`) — reads the agent CLIs' own usage files; headless bots have no equivalent on our wire.
- **Mission Control window** (`Agent Tools/MissionControl.swift:180-207`) — its preview is 9 lines of a live terminal; our bots have no terminal to preview. Its card *contents* are recs 3 and 7.
- **Activity dashboard graphs** (`Activity/ActivityStats.swift:39-41,66-67`) — needs per-day/per-hour aggregates from transcript mining that no payload carries; the TUI shouldn't be the miner.
- **App health reports + stall judge** (`Health/AppHealth.swift`, `HealthJudge.swift`) — app-watching-app; our analog is stale-read surfacing, already in pane titles.
- **Board canvas, splits, Hermes/editor web panels, phone+glasses** — window/GPU/web surfaces.
- **Night Shift queue + flight rules** (README:639-653,383-392) — runtime features, not TUI; our routines already surface streak/missed/lateness (`routine_row.rs:175-204`).
- **Hand-off between agents** (`Agent Tools/MissionControl.swift:284-304`) — moves a live session between tools; our bots are dispatch records, not portable sessions.
- **Pinned/colored tab strips** — a pin would fight the attention ordering that is the column's whole point (`attention.rs:230-248`); deliberate difference, not a gap.
- **Command blocks / "Fix with agent" chips / localhost VisualFixPanel / TermLink** — all need an embedded terminal or web view.

## 4. Files read

`FILES READ:` Tellurion (`…/context/Tellurion-main/`): README.md; AGENTS.md; macos/AGENTS.md; macos/Sources/Features/Agent Tools/MissionControl.swift; Command Palette/TerminalCommandPalette.swift; Vertical Tabs/VerticalTabsSidebar.swift; Vertical Tabs/PaletteExtras.swift; Vertical Tabs/VerticalTabsAgents.swift; Vertical Tabs/UsageMonitor.swift; Vertical Tabs/VerticalTabsProjects.swift; Budgets/BudgetModel.swift; Review/ReviewInbox.swift; Review/TurnCheckpoints.swift; Search/SessionSearchQuery.swift; Activity/ActivityStats.swift; Orchestrator/OrchestratorRun.swift; Health/AppHealth.swift; Health/HealthJudge.swift; Conflicts/AgentConflicts.swift — bots-tui (`.skilled/skills/system-skilled-bots/runtime/bots-tui/`): README.md; src/screens/README.md; src/components/README.md; src/cli/README.md; src/style/README.md; src/input/filter.rs; src/model.rs; src/data.rs; src/state/rows.rs; src/state/palette.rs; src/state/attention.rs; src/state/status.rs; src/components/activity_row.rs; src/components/inbox_row.rs; src/components/sidebar.rs; src/components/detail_block.rs; src/components/routine_row.rs; src/components/working_line.rs; src/keys/shell.rs; src/keys/lists.rs; src/layout/chat.rs; src/update/chat.rs; src/update/mod.rs; tests/fixtures/payloads/activity.json; inbox.json; status.json; routines.json — runtime lib (`runtime/lib/`): runner.ts; run-record.ts; run-history.ts; status-index.ts; run-context.ts; skills.ts; skill-proposal.ts; secret-matcher.ts; first-run-setup.ts — `runtime/tests/fixtures/bots/over-budget/BOT.md` — `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/research.md`
