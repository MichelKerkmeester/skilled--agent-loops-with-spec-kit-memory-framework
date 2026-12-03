# Iteration 3: OpenBot per-bot status grammar → bots-ui Inbox/Activity row mapping

## Focus
Frontier node F-2-004 (depth 2, scope specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar, needs-you, notifications): How do OpenBot's sidebar bots-panel, section-strip and needs-you rows compose per-bot status (orb, name, waiting dot, unread semibold) and which rows map to the bots-ui Inbox and Activity tabs?

## Findings
1. BotRow = orb(24px) + truncated name + a single primary-color dot whose aria-label carries the waiting summary in words + a separate square caret button (transparent until hover, rotates -90° collapsed). Two adjacent hit targets: name → bot page, caret → expand conversations. Expanded children indent under a border-l at ml-[21px], drawn as compact Channel rows, pinned first, paged in place with "Show more". Panel top: name search + New Bot header action; top three bots open by default; a failed read renders the error with Retry, never an empty list. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/bots-panel.tsx:121-181,184-285]
2. Channel-row status grammar (channel-item-content.tsx): unread → title font-semibold + dot at right; busy → the relative time swaps to an indigo accent color plus a typing indicator; pinned → pin glyph at right. Three independent signals, each one glyph or one weight change. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx:11-92]
3. BotsNavBadge = one count on the Bots icon's corner: waitingAcross(bots) in a 16px primary circle (tabular-nums, aria-label "N things need you"); falls back to a plain dot when only unread exist; renders NOTHING when quiet — "a quiet day costs the sidebar nothing". It is also the app's notification owner (always-on-screen reader emits browser pings). [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/bot-profile/attention.tsx:280-320]
4. section-strip = vertical icon rail: HomeOrb (product mark) goes home; each PanelItem opens/closes its panel without leaving the page (click open panel → hide panel); the Bots item carries the badge on its icon corner; live recording shows a RecordingDot. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/section-strip.tsx:45-90,226]
5. BoardRow is ONE row shape for every needs-you item kind (question, action, task, check-in): icon in a size-7 bordered square — tinted amber (border-warning/30 bg-warning/10) when the row waits on the person — title + one line of detail truncated until opened, a muted meta line of pieces joined by "·" (where + when), actions on the right. Narrow/wide decided by the ROW's own width via container query (@container/board-row, 40rem breakpoint): narrow stacks the meta full-width and puts actions on their own line indented past the icon. Secondary actions are measured on the drawn row and fold into a "More actions" menu only when they overflow — nothing is ever cut off. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/needs-you/board-row.tsx:24-175]
6. Mapping into bots-tui: BotRow → Activity tab's per-bot group header rows (bot id column already exists); waiting dot → the Inbox "!" gutter mark (already needs_you-colored); Channel unread semibold → NO analog in bots-tui (REVERSED is selection, not unread — a real gap); busy indigo time → activity row status accent; BoardRow → inbox_row_line (bot_id|word|time|question columns already = title·meta pattern); row actions → the answer/allow key overlay, not inline buttons; BotsNavBadge → tab-strip label could carry "2 Inbox·3" style count; section-strip ↔ the existing horizontal tab strip (1-4 keys). [INFERENCE: panes.rs inbox_row_line:939-972, activity_body:624+, tabs.rs:18-78]
7. bots-tui already matches OpenBot's failure contract: PaneState Loading/Error/Empty/Stale per pane, filter-miss body so a narrowed list never reads as empty payload, expired items collapse into a 2-line note, windowed rows so long inbox = short inbox cost. Parity, not gap — keep. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:541-566,863-935]

## Ruled Out
- Inline action buttons on terminal inbox rows: TUI rows are key-driven; the mapping keeps actions in the overlay, preserving BoardRow's "primary actions visible" intent through the footer key hints.
- A vertical icon rail: the terminal already has a horizontal tab strip; a rail would burn a column for no gain at 80-100 chars.

## Edge Cases
- Narrow width: BoardRow's row-width container query translates directly — bots-tui already clips rows to pane width; the lesson is actions/meta degrade to their own LINE, never vanish.
- Quiet state: BotsNavBadge renders nothing when zero — the terminal analog is no badge text on the tab label, not a "0".

## Sources Consulted
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/bots-panel.tsx
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/section-strip.tsx
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/bot-profile/attention.tsx:280-320
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/needs-you/board-row.tsx
- .skilled/crates/bots-tui/src/view/panes.rs:541-610,624,863-980 | view/tabs.rs:18-85

## Assessment
- New information ratio: 0.85
- Questions addressed: F-2-004 (composition anatomy + explicit mapping produced)
- Questions answered: How do OpenBot's sidebar bots-panel, section-strip and needs-you rows compose per-bot status (orb, name, waiting dot, unread semibold) and which rows map to the bots-ui Inbox and Activity tabs?

## Reflection
- What worked: the components document their own contracts in header comments ("a quiet day costs the sidebar nothing", "nothing is ever cut off") — quoting them preserves intent for the design translation.
- What did not work: the notifications surface is a single notify-prompt.tsx, thin — inbox semantics live in board-row/attention instead.
- Recommended next focus: F-2-005 (openhuman-tui state/viewport/actions) — the only real TUI comparator.
