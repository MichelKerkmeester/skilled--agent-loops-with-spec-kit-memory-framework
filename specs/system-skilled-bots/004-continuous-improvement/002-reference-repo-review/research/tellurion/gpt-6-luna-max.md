---
title: "Tellurion review: GPT-6 Luna max"
description: "The raw report one model wrote on 2026-12-08 when asked what the bots terminal app can take from Tellurion. Its claims are checked in ../tellurion-review.md."
trigger_phrases:
  - "tellurion luna report"
importance_tier: "normal"
contextType: "research"
---
# Tellurion review: GPT-6 Luna max

Dispatch: cli-codex, `--model gpt-6-luna`, effort `max`, `fast` tier, read-only sandbox. Same brief as the other two reports, read only. Saved as returned, except that the progress lines before the report are cut.

## 1. What Tellurion is

Tellurion is an AGPL-3.0 macOS 13+ Ghostty fork for watching coding agents across projects, so this review treats its implementation as pattern-only [README.md:49-55,72]. It combines live agent status with a review inbox, cross-session search, and activity and budget views [README.md:76-94,372-401]. It also adds orchestration, a canvas board, and private Tailscale phone access [README.md:224-235,799-829; PhoneViews.swift:97-107].

## 2. Ranked recommendations

1. **Search across conversations (L).** Tellurion searches sessions by project, agent, date, and message type, with filters such as quoted phrases and `file:` [macos/Sources/Features/Search/SessionSearchWindow.swift:104-118,174-186; SessionSearchQuery.swift:61-64,84-127]. Today, bots-ui searches the open transcript and lets you pick a bot or conversation [bots-tui/README.md:168,196-198]. Add a search command with results like `bot · conversation · date` and marked snippets; Enter opens the conversation at the match. Put the results in `src/screens/chat.rs` and `src/components/picker_row.rs`, backed by a CLI search result contract. **Risk:** the CLI needs to return stable message anchors, since bots-ui reads state through the CLI [bots-tui/README.md:17-21].

2. **Show current run context in the bots column (M).** Tellurion shows elapsed time, last action, and task context on an agent card [macos/Sources/Features/Vertical Tabs/VerticalTabsSidebar.swift:892-902,964-971]. Today, bots-ui shows `now` and `Working` in the sidebar, while Activity rows already have the latest output event and its age [src/components/sidebar.rs:306-345; src/components/activity_row.rs:80-101]. Use the existing fields to show `Ada ◑ 3m` and `Working · Edit 18s ago`. Put this in `src/components/sidebar.rs`, using `StatusLastRun.dispatched_at` and `RunProgress` [src/model.rs:99-110,174-189]. **Risk:** the event is a type label, not a precise task or file name.

3. **Adjust the list/detail width with keys (M).** Tellurion’s split divider supports adjustable sizing [macos/Sources/Features/Splits/SplitView.Divider.swift:83-97]. bots-ui currently gives a wide list/detail view a fixed half split and docks detail in narrower panes [src/layout/pane.rs:112-145,149-176]. Offer three keyboard-selected widths, such as list-focused, balanced, and detail-focused, while keeping the narrow layout. Put this in `src/layout/pane.rs` and the key/help tables. **Risk:** clamp widths so both panes remain readable, and choose keys that work across terminals.

4. **Add a live usage meter (L).** Tellurion pairs a session meter with a near-cap warning and tracks tokens separately from costs it cannot price [macos/Sources/Features/Budgets/BudgetViews.swift:85-120; BudgetMeter.swift:4-18]. Usage and budget fields are absent from bots-ui’s current activity model, which carries run state and output progress [src/model.rs:150-189]. Add a compact line such as `42k/60k tokens ▓▓▓░ 70%` to the selected bot’s detail or Chat status, with dollars only when the CLI reports a known price. This lands in `src/model.rs`, `src/components/sidebar.rs` or `src/components/chat_status.rs`, and the CLI payload. **Risk:** API-price estimates may differ from actual subscription charges, so label them and make token counts primary.

5. **Add a short activity recap (L).** Tellurion summarizes active time, prompts, changed files, commands, tokens, and API value across time ranges [macos/Sources/Features/Activity/ActivityDashboard.swift:22-54,455-474,505-515]. Today, bots-ui’s Activity pane draws grouped run rows, and its model has per-run fields rather than historical rollups [src/screens/README.md:84; src/model.rs:130-189]. Add a one-line recap such as `7d 8 runs · 1h42 · 12 files · 310k tokens`, with a small text sparkline if space allows. Put it in `src/screens/activity.rs` and `src/components/pane_title.rs`, backed by a CLI summary field. **Risk:** the CLI must own the aggregation; the screen should not scan transcript files itself.

## 3. What looks good in Tellurion but does not fit our app

- The draggable, zoomable board hosts full terminals and web tiles, which need graphical and embedded views rather than a ratatui grid [README.md:811-829,919-925; BoardTasksViews.swift:60-62].
- Orchestrator plan editing and turn timelines require agent coordination and run continuity beyond the current status, activity, inbox, routines, answer, and chat CLI contract [OrchestratorPlanView.swift:4-6,58-67; OrchestratorTimelineView.swift:4-5; bots-tui/README.md:17-21].
- Diff comments and turn rollback depend on parsed repository changes, file operations, and snapshots that bots-ui does not currently own [ReviewViews.swift:351-376; TurnCheckpoints.swift:5-11; bots-tui/README.md:17-20].
- Phone access needs a Tailscale-backed server and device pairing, which is a separate remote-access feature rather than a terminal layout [PhoneViews.swift:97-107,144-172].
- Tellurion’s custom window design and animated controls, along with its macOS process health reports, rely on native windows and process metrics [DesignTemplates.swift:4-6,49-53; TellurionStyle.swift:328-405; HealthJudge.swift:4-19,134-152].

## 4. Files read

Read-only review: I used file reads and searches only. No files were changed, and no app, build, test, or install commands were run. CLI work for search, usage, and activity rollups is inferred from bots-ui’s current data model. Nothing is waiting on you.

FILES READ: Tellurion root `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-skilled-bots/context/Tellurion-main`: `README.md`, `macos/Sources/Features/Activity/ActivityDashboard.swift`, `ActivityStats.swift`, `Budgets/BudgetMeter.swift`, `Budgets/BudgetViews.swift`, `Search/SessionSearchWindow.swift`, `Search/SessionSearchQuery.swift`, `Splits/SplitView.Divider.swift`, `Vertical Tabs/VerticalTabsSidebar.swift`, `Command Palette/CommandPalette.swift`, `Command Palette/TerminalCommandPalette.swift`, `Sessions/NewSession.swift`, `Review/ReviewViews.swift`, `Review/TurnCheckpoints.swift`, `Review/ReviewInbox.swift`, `Health/HealthJudge.swift`, `Board/BoardTasksViews.swift`, `Orchestrator/OrchestratorPlanView.swift`, `Orchestrator/OrchestratorTimelineView.swift`, `Phone/PhoneViews.swift`, `Design/DesignTemplates.swift`, `Tellurion Style/TellurionStyle.swift`; worktree root `/Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign`: `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md`, `src/screens/README.md`, `src/components/README.md`, `src/components/sidebar.rs`, `src/components/activity_row.rs`, `src/components/picker_row.rs`, `src/components/palette_panel.rs`, `src/layout/pane.rs`, `src/model.rs`, `src/state/palette.rs`, `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/research.md`, `.skilled/repo-rules/communication.md`, `.skilled/repo-rules/communication-handoff.md`.