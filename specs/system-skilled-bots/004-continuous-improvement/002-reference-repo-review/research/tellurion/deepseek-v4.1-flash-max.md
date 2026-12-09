---
title: "Tellurion review: DeepSeek V4.1 Flash max"
description: "The raw report one model wrote on 2026-12-08 when asked what the bots terminal app can take from Tellurion. Its claims are checked in ../tellurion-review.md."
trigger_phrases:
  - "tellurion deepseek report"
importance_tier: "normal"
contextType: "research"
---
# Tellurion review: DeepSeek V4.1 Flash max

Dispatch: cli-pi, `--model llmgateway/deepseek-v4.1-flash-1017`, `--thinking max`, tools read, grep, find and ls. Same brief as the other two reports, read only. Saved as returned, except that the progress lines before the report are cut.

## 1. What Tellurion is

Tellurion is an AGPL-3.0 fork of Ghostty (macOS, Apple silicon, one maintainer) that keeps the terminal and adds a whole observation layer around CLI coding agents: a sidebar card per agent, a Mission Control grid, an orchestrator, a review inbox, a code map, budgets, health and a search across every session on the machine. It learns agent state from hooks that arrive as escape sequences carrying a per-launch secret (`macos/Sources/Features/Vertical Tabs/VerticalTabsAgents.swift:75-78`, `:153-157`), and it renders everything else from files the agents already write. Its design discipline is what is worth reading: one status vocabulary with per-state words, a rank order applied on every surface, and every derived mark carrying the reason it was derived.

---

## 2. Ranked recommendations

### 1. A working run that has gone quiet says so, with a rating and the reason

**Tellurion.** `macos/Sources/Features/Housekeeping/Housekeeping.swift:55-71` — four ratings (`active`, `idle`, `stale`, `close`) mapped from a 0–100 score at 30 / 60 / 80, each with a label. `:331-370` is the method worth taking: an idle-time → score ladder (15 min, 1 h, 6 h, 1 d, 3 d, 1 w), then **caps that overrule the clock** — "Working right now (N% CPU)" caps the score at 20, a live connection at 15, a login service at 55, and "an agent waiting in an open tab is still yours" at 45 (`:359-364`) — plus a `reasons` list built from the same signals. `:286-298` is where those signals come from, and `:8-16` states the principle: "last used comes from what shows use, not just from being alive."

**Ours.** `src/components/activity_row.rs:80-102` (`progress`) already draws `last <event> <age> · <bytes>` from `RunProgress.last_output_at`, or "no output yet" — and nothing compares that age to anything. The bots column says only `News::Working` → the word "Working" (`src/components/sidebar.rs:112-113`, second line at `:326-335`). So the *quantities* are on screen; the *verdict* is absent.

**Take.** Compute a score in the reducer, not the view, and map it to four words — `active` / `slow` / `silent` / `stalled`. Port the caps rather than inventing them: a bot that is working *and* has an open item is waiting on you, not stalled; a `scheduled` or `recurring` row never rates; a run with no output yet is silent only after its own bound. Draw the word where "Working" stands and put the reason on the existing `d` detail.

In a terminal grid this is one word in the second line of a bot's two-line tile and one sentence in the detail: `silent · last Edit 41m ago`.

**Lands.** `src/state/attention.rs` (beside `bot_working`, `:85-99`), `src/state/rows.rs`, `src/components/sidebar.rs:326-335`, `src/components/activity_row.rs:80-102`, `src/components/detail_block.rs`.

**Size** M. **Risk.** The thresholds are guesses; a legitimately long step (a build, a slow model) reads as stalled and trains the operator to ignore the mark — which is why the caps matter more than the ladder.

---

### 2. A held send is a list with reasons and a drop key, not one silent slot

**Tellurion.** `macos/Sources/Features/Agent Tools/AgentInbox.swift:6-13` — a message waits, and is "never typed over something the user started writing, into a permission prompt, or while the agent works"; waiting messages show on the card "where they can be sent now (once the box is ready) or dropped." `:17-33` gives each delivery a `State` of `waiting` / `blockedByTypedText` / `sent(Date)`; `:39-40` drops one after 30 minutes; `:49-57` (`Readiness`) names every distinct reason a message cannot go this instant.

**Ours.** `src/state/chat.rs:121-122` holds exactly one `Option<ChatQueued>`. `src/screens/chat.rs:433-453` draws it as `  queued · <text>` — no reason, no age. `src/update/chat.rs:708-720` makes a second `Enter` while one is queued do nothing at all. `src/state/context.rs:49-55` has to warn on exit that "the queued line is not sent."

**Take.** An ordered outbox drawn above the composer, one row per held line: the text, why it waits (`bot busy`, `bot paused`, `no conversation`), and its age; one key drops the line under the cursor. Keep the existing rule that a line belongs to its bot and conversation (`src/update/chat.rs:1219-1241`).

Terminal shape, above the composer:

```
  queued 3  "re-run the migration check"   bot paused    4m
  queued 2  "and update the changelog"     bot busy      6m
  queued 1  "ship it"                      sending       6m
```

**Lands.** `src/state/chat.rs` (a `Vec<ChatQueued>` plus a cursor), `src/update/chat.rs`, `src/screens/chat.rs:433-453`, `src/layout/chat.rs:257-264` (the head height), `src/keys/` (a drop row).

**Size** M. **Risk.** A queue is a promise: a line held while a bot is paused will go stale and then lie about what the operator wanted — the lifetime is what keeps it honest, so it has to be drawn, not merely enforced.

---

### 3. A routine's row carries the run it fired, not just its last outcome

**Tellurion.** `README.md:939-941` — a card handed to an agent "moves to In Progress and wears a small status: queued, working, needs you, checking…, check failed, done or failed, with the agent's name. Click it to jump to that tile." The mapping lives in `macos/Sources/Features/Board/BoardTasksState.swift` (named from the README; not read in depth).

**Ours.** `src/components/routine_row.rs:57-74` (`last_run_state`) reads only `routine.last_run.outcome`, and `:92` draws it. A routine whose fired run is working *right now* still shows that run's previous outcome, while the live row sits on another tab. Two of the reads the screen already polls every 5–10 s carry both halves (`bots-tui/README.md:19-21`).

**Take.** Join Routine→Activity on the run id that `last_run` already carries (`src/model.rs:103-105`) and prefer a live Activity row's state and age over the stored outcome. No new payload, no new verb.

**Lands.** `src/state/routines.rs` (the lookup), `src/components/routine_row.rs:57-74`, `:92`, `src/screens/routines.rs`.

**Size** S. **Risk.** Two reads land at different ages, so the live row must win outright and never blend with the stored outcome — otherwise the row flickers between two truths.

---

### 4. A cap reached is a state, not a failure

**Tellurion.** `README.md:378` — "A meter on the card: `$1.20 of $5` … with a note once it passes 80%." `README.md:379` — at the cap "the agent is paused, frozen mid-turn … **never killed**, or Tellurion just tells you", with Add $5 / +50% / Remove budget. `macos/Sources/Features/Budgets/BudgetMeter.swift:4-19` is the rule I would take first: `BudgetUsage` keeps an `unpriced` set and `spent` is `nil` whenever any part of the cost is unknown, so no percentage is ever invented. `README.md:380` — a model on this Mac costs nothing, so only a token cap counts there.

**Ours.** `src/state/attention.rs:105-111` counts `exit_class == "budget"` as a failure, so `src/components/sidebar.rs:326-335` draws it as `x Run failed <age>` — the test at `src/components/sidebar.rs:917` asserts exactly that. Being stopped by a cap and crashing are the same picture today.

**Take.** Give it its own `RunState`, its own glyph (through `status_mark.rs`, which `src/components/README.md:127` names as the one place a state becomes a character), its own Activity group, and a footer key that leads with the verb that lifts the cap. This costs no payload: the class is already in `StatusLastRun.exit_class`. The *meter* needs the cap and the spend, and must obey the `unpriced` rule — never `$1.20 of $5` when part of the cost is unknown.

**Lands.** `src/model.rs` (cap, spend, priced), `src/components/status_mark.rs`, `src/components/sidebar.rs`, `src/state/attention.rs:105-111`, `src/screens/activity.rs`.

**Size** S. **Risk.** A new state word that the CLI never emits is a lie, so the payload contract bumps — and an older payload has to keep reading `budget` as failed rather than as unknown.

---

### 5. One query grammar for every box that takes a query

**Tellurion.** `macos/Sources/Features/Search/SessionSearchQuery.swift:59-137` is the whole grammar in one type: words must all be on the same line, `"quoted words"` are one phrase, a leading `-` excludes, `file:name` keeps to lines about a path, `termLimit` / `termCount` bound the work — and `:127`, which costs no UI at all: `caseSensitive = terms.contains { $0.contains(where: \.isUppercase) }`, so an all-lowercase search ignores case and one capital makes it exact. `:139-192` shows the same query compiled once into a raw-byte prefilter before any JSON decoding. `macos/Sources/Features/Search/SessionSearchLines.swift:42-43` adds a default worth copying: tool output "is off to start with", because it is "large and noisy".

**Ours.** `src/layout/chat.rs:490-506` — the transcript search is one case-folded substring over `ChatLine::Text` lines. `src/state/chat.rs:319-336` — the history search is the same. `src/components/palette_panel.rs:87` — the command menu matches only the filter's first word.

**Take.** One parser in `src/text/` producing `{words, excluded, phrase-aware}`, the one-capital case rule, and all three boxes wired to it. In a 30-column query this is the difference between scrolling and finding: `-executor` leaves the bot's own words, `file:src/x.ts` shows what one conversation did to one file.

**Lands.** new `src/text/query.rs`; `src/layout/chat.rs:487-506`; `src/state/chat.rs:319-336`; `src/components/palette_panel.rs:176-195`; `src/state/palette.rs:177-189`.

**Size** M. **Risk.** Three call sites change at once, and a silent grammar makes a plain search feel broken — the search line has to keep saying what the query *means* (`search: -executor · 3 of 12`), which `src/layout/chat.rs:214-241` already does well.

---

### 6. The command menu matches abbreviations and ranks by field

**Tellurion.** `macos/Sources/Features/Command Palette/CommandPalette.swift:430-458` (`matchedIndices`): a substring match first, then the first letter of each word, so `sf` reaches "Show failed". `:462-472` with `:476-502` (`filteredAndSorted`, `CommandOptionMatch`): rank by which field matched — title 3, subtitle 2, description 1 — keeping the original order inside a rank. `:308-325`: the matched letters draw bold in the accent colour, so the operator sees *why* a row is in the list.

**Ours.** `src/components/palette_panel.rs:178-195` (`match_span`) finds one contiguous run, at a word start and else inside a word — no initials. `src/state/palette.rs:177-189` gives exactly two tiers, both on the command *name*; a detail word is never matched. The run it does find already draws in the menu's bold (`src/components/palette_panel.rs:153-166`).

**Take.** `match_span` becomes `match_runs` returning up to N runs (a contiguous hit first, then an initials walk that starts at word boundaries), and `palette_listed` gains a third rank for an initials hit plus matching against `MenuEntry.detail`. Every matched run draws bold, so an abbreviation explains itself.

**Lands.** `src/components/palette_panel.rs:136-195`, `src/state/palette.rs:126-190`.

**Size** S. **Risk.** An initials match that hits ten of fourteen entries teaches nothing, so a real substring hit must always outrank every abbreviation.

---

### 7. A self-report page: a verdict over samples, and the log of every child it ran

**Tellurion.** `macos/Sources/Features/Health/HealthJudge.swift:11-38` — four verdicts (`fine`, `climbing(by:over:)`, `high`, `critical`) with a severity 0–2 and a name. `:53-65` — the limits follow the machine ("a quarter of its memory is a lot for a terminal, half leaves too little for the agents it's running"). `:68-86` is the one algorithm I would port verbatim: `climbing` measures growth over **five equal parts of a window**, requires *every* part's mean to exceed the last, and refuses to judge until the samples cover ≥90% of the window — "a minute of growth after launch is loading." `macos/Sources/Features/Health/AppHealth.swift:34-35` and `:149-152` report a stall *while it is still going*, because the app may be force-quit; `:142-160` records a "breadcrumb" naming the app's own step, so a stall can be put down to it. The live-proof half comes from `SetupChecks`' `check` event ("proves the hooks reach the app, changes nothing", `VerticalTabsAgents.swift:169-173`).

**Ours.** `src/components/header.rs:104-117` (`flag`) answers one question with one word — `status failed`, a stale age, or `listener down: x` — and the precedence chain in `:153-173` is already good. Nothing measures the screen, and nothing records the children it ran: `src/data.rs` starts every read and write on its worker, keeps the outcome only long enough to mark a surface, and forgets it.

**Take.** One page, a key rather than a tab, with three blocks:
(a) a verdict of severity 0–2 over the screen's own samples — poll latency per surface, payload bytes, drawn rows, tick frame cost — with `climbing` ported as-is, because it is the only part that catches a leak before it is a hang;
(b) the last N children, one line each: verb, argv, exit code, duration, bytes read, which surface it marked;
(c) the re-run command for each, which the failure line already knows how to hold.

The header flag then reads the verdict's severity instead of three separate booleans.

**Lands.** new `src/state/self_report.rs`; a ring buffer written by the worker in `src/data.rs`; a full-body screen drawn like `src/components/theme_list.rs`; one key row; `src/components/header.rs:104-117`.

**Size** M. **Risk.** A self-diagnostic on a terminal screen cries wolf — the signals must be the screen's own (never the host's memory) and the page quiet until severity 1.

---

### 8. Find which conversation said it

**Tellurion.** `macos/Sources/Features/Search/SessionSearchLines.swift:5-44` — a line's kind is `prompt` / `agent` / `command` / `edit` / `output`, labelled on the snippet as `You` / `Agent` / `Ran` / `Edited` / `Output`; `:46-71` turns one line into several searchable segments and then filters by the kinds the operator asked for. `README.md:398-401` — results "grouped by session, newest first", narrowed by agent, project, range and what to search, then Resume / reveal / copy.

**Ours.** `src/state/chat.rs:182-192` (`TranscriptSearch`) searches only the conversation on screen, and `src/layout/chat.rs:214-241` names one query and its place. The picker lists conversation titles (`src/components/picker_row.rs`), so the screen knows titles — nothing joins a query to one.

**Take.** `Ctrl+F` scoped to the bot: one worker job reads each conversation through `bots chat --transcript --json --conversation <name>` (the call the screen already makes, `bots-tui/README.md:249`), matches with the grammar from #5, and the Chat pane draws one result list grouped by conversation title newest first, each hit labelled `you` / `bot` / `tool` and carrying its conversation; `Enter` opens that conversation at the match. The rows are `picker_row`'s, so nothing new is drawn.

**Lands.** `src/cli/` (a job with its own deadline), `src/data.rs` (`Job::SearchConversations`), `src/state/chat.rs`, `src/screens/chat.rs`, `src/components/picker_row.rs`, `src/keys/`.

**Size** L. **Risk.** N children inside a 5-second poll budget: unless it is one job with a deadline and a visible count, the screen reads as hung — so cap it (the newest ~20 conversations, stopping at the deadline) and say what it did not read.

---

## 3. What looks good in Tellurion but does not fit us

- **Mission Control's per-card terminal tail** (`MissionControl.swift:179-181, 200-207`) — we host no terminal, so there is no screen to copy; our Activity row is the equivalent and already carries the bot's newest line.
- **Answering a permission prompt from outside the pane** (`AgentPermissions.swift:5-11, 42-63`) — it sends synthetic Enter/Escape into an agent's TUI after parsing the prompt off the screen; our answers go through `bots answer`, so there is no prompt to detect and no key to send.
- **Review inbox with per-file undo and line comments** (`ReviewInbox.swift:68-111`) — needs a git tree snapshot per turn and a unified-diff parse; the screen shells out only to `bots` and opens no state file.
- **Undo an agent's turn** (`README.md:421-430`) — git objects written through a temporary index, i.e. a state store; out of scope for a screen that reads JSON.
- **Orchestrator, review loops, night shift, agent races** (`README.md:226-237`, `:348-354`, `:639-653`, `:629-637`) — each starts and steers agent sessions; our runtime already schedules and drains runs, so a planner inside the screen would be a second scheduler.
- **A dollar cap enforced by pausing mid-turn** (`README.md:379`) — that is a control plane; the screen can only draw the cap it is told about.
- **Budget dollar amounts generally** (`BudgetMeter.swift:21-29`, `README.md:380`) — priced per model from transcripts; our payload has no prices and no tokens.
- **The board canvas, sketches, kanban, web tiles, Agent Map** (`README.md:811-926`) — pan, zoom, free placement and a web view are window work; a cell grid cannot lay out freely and should not try.
- **Design's twenty templates and the 32×32 logo editor** (`README.md:760-775`) — content plus a pixel canvas; our sheet already resolves four themes and previews a theme on `Up`/`Down`, which is the pattern without the catalogue.
- **Layout: drag a panel where you want it** (`README.md:747-752`) — our frame is three fixed bands by design (`src/screens/README.md:25-32`); a drag grid over a cell buffer is strictly worse than a key.
- **Phone and glasses surfaces** (`README.md:239-268`) — a second transport over Tailscale; our screen already runs over SSH, so there is nothing to pair and nothing to serve.
- **Conflict radar, "two agents, one file"** (`README.md:364-371`) — needs a per-agent changed-file set; our Activity payload carries no file names.
- **Project memory, Skills, Environment, Ports, Localhost, Usage meters** (`README.md:303-329`, `:706-721`, `:683-704`, `:576-581`, `:553-570`, `UsageMonitor.swift:26-34`) — each is a window over a data source our CLI has no verb for; naming them as fleet-of-bots ambitions would be honest, but they are not UI work.

---

FILES READ: Tellurion (relative to `.../Tellurion-main`): `README.md`; `macos/Sources/Features/` (directory listing); `macos/Sources/Features/Vertical Tabs/VerticalTabsAgents.swift`; `.../Vertical Tabs/AgentAlerts.swift`; `.../Vertical Tabs/VerticalTabsProjects.swift`; `.../Vertical Tabs/PaletteExtras.swift`; `.../Vertical Tabs/UsageMonitor.swift`; `.../Vertical Tabs/AgentPermissions.swift`; `macos/Sources/Features/Agent Tools/MissionControl.swift`; `.../Agent Tools/AgentInbox.swift`; `macos/Sources/Features/Budgets/BudgetMeter.swift`; `macos/Sources/Features/Health/AppHealth.swift`; `.../Health/HealthJudge.swift`; `macos/Sources/Features/Housekeeping/Housekeeping.swift`; `macos/Sources/Features/Review/ReviewInbox.swift`; `macos/Sources/Features/Verify/ProjectChecks.swift`; `macos/Sources/Features/Search/SessionSearchQuery.swift`; `.../Search/SessionSearchLines.swift`; `macos/Sources/Features/Command Palette/CommandPalette.swift`; `macos/Sources/Features/Tellurion Style/TellurionMotion.swift`. bots-tui (relative to the crate): `README.md`; `src/screens/README.md`; `src/components/README.md`; `src/` (directory listing); `src/components/palette_panel.rs`; `src/components/sidebar.rs`; `src/components/footer_keys.rs`; `src/components/activity_row.rs`; `src/components/group_heading.rs`; `src/components/header.rs` (searched); `src/components/routine_row.rs`; `src/components/inbox_row.rs` (searched); `src/model.rs` (searched); `src/state/attention.rs` (searched); `src/state/palette.rs`; `src/state/chat.rs` (searched); `src/state/rows.rs`; `src/state/context.rs` (searched); `src/update/chat.rs` (searched); `src/update/mod.rs` (searched); `src/layout/chat.rs`; `src/screens/chat.rs` (searched); `src/keys/mod.rs` (searched); `src/data.rs` (searched); `src/app.rs` (searched); `src/terminal.rs` (searched); `src/paste_burst.rs` (searched); `src/cli/mod.rs` and `src/cli/write.rs` (searched). Spec: `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/research.md` (§8–§10).
