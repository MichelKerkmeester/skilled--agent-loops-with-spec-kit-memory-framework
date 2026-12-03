# Iteration 4: openhuman-tui state/viewport/actions/cockpit vs bots-tui state.rs + overlay.rs

## Focus
Frontier node F-2-005 (depth 2, scope specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/state.rs viewport.rs actions.rs cockpit): What do openhuman-tui's state, viewport, actions and cockpit modules add beyond render.rs (entry expansion, hit-test routing, overlays, command palette) that bots-tui's state.rs and overlay.rs lack?

## Findings
1. cockpit.rs is ONE generic overlay shell — `Overlay { kind, title, rows: Vec<OverlayRow{id,label,detail,payload}>, selected, filter, status, input }` — driven by a 22-variant `OverlayKind`: Help, Threads, Rename, ConfirmDelete, Model, Permissions, Status, Usage, Agents, Skills, Mcp, Artifacts, Approvals, PlanReview, Diff, HistorySearch, Files, Themes, Login, Tools, Subagents, ToolDetail. Every list surface in the app reuses one row-list widget with selection, filter and optional input. bots-tui instead has three bespoke view structs: `Overlay` (inbox answer flow only: item_id/options/item/phase/buffer/caret/rerun), `Palette` (command menu), `Help` (scroll offset). [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs:8-77] [SOURCE: .skilled/crates/bots-tui/src/state.rs:148-215]
2. cockpit carries control-plane structs `PendingApproval` and `PendingPlanReview` — approvals and plan review are first-class overlay CONTENT (kind=Approvals/PlanReview), not a different widget family. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs:84-96]
3. actions.rs (38 lines) shares one `Action` enum — Command(&'static str), View(AppTab), Send, Queue, Stop, Latest, Entry(usize), OverlayRow(usize), OverlayKey(KeyCode), ConfigRow(usize), SettingsRow(usize), Composer, Complete(&'static str) — plus `Hit{area, action}` and `hit_at()` which scans hits in reverse so the topmost drawn target wins. The same action vocabulary serves keyboard and mouse. bots-tui has NO mouse hit-testing — no Hit type, no MouseEvent handling found in state.rs/keys.rs/overlay.rs. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/actions.rs:1-38]
4. state.rs Entry carries `expanded: bool` and `revision: u64` beside kind/text/activity: tool-call and long entries collapse/expand in place, and per-entry revisions drive incremental re-render. EntryKind spans User, Assistant, Thinking (rendered dimmed), Tool, Error, System — a six-kind grammar vs bots-tui chat lines. TranscriptState also owns begin_user_turn, push_system, apply_event (stream deltas accumulate into text), export_markdown. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/state.rs:28-245]
5. viewport.rs is a real virtual-scroll cache: `ViewportCache { blocks: Vec<CachedBlock{revision,height,rows}>, heights: HeightIndex, resident: BTreeSet<usize> }` where HeightIndex is a dynamic Fenwick tree giving O(log n) prefix-height/row lookup across thousands of wrapped lines; `wrap_cells` wraps to display cells; `resolved_offset` + anchor keep the view pinned to the bottom unless the user scrolled. bots-tui windows rows by selected index (window_start in panes.rs) but recomputes wrapping per frame with no persistent block cache. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/viewport.rs:8-50]
6. What bots-tui already has parity on: a `Palette` command menu with filter/selected/scroll/confirm (≈ cockpit's overlay-with-filter), Phase state machine for the answer flow (Idle/Typing/Sending/Refused/Gone), and per-pane Remote<T>/PaneState. Missing vs openhuman: generic overlay reuse, mouse hit targets, per-entry expand/collapse, thinking-kind dimming, virtualized transcript cache, transcript export. [INFERENCE: state.rs:179-230, panes.rs:939-972 vs cockpit.rs/actions.rs/state.rs/viewport.rs]

## Ruled Out
- Full mouse support as a redesign requirement: hit-testing is valuable (Entry/OverlayRow/Composer targets) but optional; record as stretch, not core — the terminal must stay keyboard-first per the approved key map.
- Adopting openhuman's 22-kind overlay catalog wholesale: bots-ui's surface set is smaller (answer overlay, palette, help, settings); the lesson is one shell, not the kind list.

## Edge Cases
- Huge transcripts: Fenwick height index keeps scroll math cheap at any history length — bots-tui's per-frame re-wrap is fine today but is the first thing that breaks at 10k-line chats.
- Approval during scroll: cockpit keeps PendingApproval outside the overlay stack so it can badge independently of which overlay is open.

## Sources Consulted
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs (133 lines, whole file)
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/actions.rs (38 lines, whole file)
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/state.rs:28-245
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/viewport.rs:8-50
- .skilled/crates/bots-tui/src/state.rs:148-230 | view/overlay.rs:1-53

## Assessment
- New information ratio: 0.83
- Questions addressed: F-2-005 (all four modules inventoried; explicit lack/parity lists produced)
- Questions answered: What do openhuman-tui's state, viewport, actions and cockpit modules add beyond render.rs (entry expansion, hit-test routing, overlays, command palette) that bots-tui's state.rs and overlay.rs lack?

## Reflection
- What worked: reading the smallest files whole (actions.rs 38, cockpit.rs 133) — module doc comments state the design intent ("shared hit targets and actions for keyboard and pointer navigation").
- What did not work: bots-tui state.rs is 6400 lines; targeted greps for enum/struct names answered "does it have X" faster than a full read would.
- Recommended next focus: F-2-006 (OpenGhost stream/split/side-panels/composer) — second-richest remaining child.
