# Iteration 1: Orca mobile narrow-space patterns (frontier node F-1-002)

## Focus

Frontier node F-1-002 (depth 1, scope `specs/system-skilled-bots/context/orca-main/mobile`): how the Orca mobile app shows agents, sessions, replies, approvals, unread marks and notifications in a narrow space, and which of those patterns fit a 24 to 100 column terminal.

The node is narrow by construction, so the iteration read the mobile theme layer first (the token, spacing, radius and type scales every mobile screen inherits), then the three surfaces the operator's complaints touch: the agent list row, the session header and sidebar row, and the ask/approval card. Desktop `main.css` was read only as the parent of the mobile token values, because `mobile-theme.ts` states it derives from it.

## Actions Taken

1. Read `docs/STYLEGUIDE.md` and `docs/styleguide/color.md` for the role rules the mobile theme mirrors.
2. Read `mobile/src/theme/mobile-theme.ts` end to end: colour ladder, `spacing`, `layout`, `radii`, `concentricRadius`, `type`, `feedback`.
3. Read `mobile/src/agents/agent-list-row-text.ts` and `mobile/src/agents/MobileAgentListRows.tsx` for the two-line row and the idle fold.
4. Read `mobile/src/worktree/agent-lineage/agent-row-display.ts` for the state vocabulary and its words.
5. Read `mobile/src/session/MobileSessionHeader.tsx`, `mobile/src/session/tabs/MobileSessionSidebarRow.tsx` and `mobile/src/session/native-chat/input/prompts/MobileNativeChatAsk.styles.ts` for the header bar, the sidebar row and the ask card.
6. Read `docs/styleguide/native-chat.md` and `docs/styleguide/ux-rules.md` for the chat type scale and the feedback rules.
7. Read the `:root` and `.dark` token blocks of `src/renderer/src/assets/main.css` as the parent of the mobile values.

## Findings

1. Orca's stated identity is monochrome and quiet: neutral grays carry the chrome and colour is reserved for state (selection ring, destructive, git decorations), because Orca mostly hosts other tools and its own UI should recede and frame. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:5]

2. The mobile theme derives every colour from desktop's `main.css` tokens per scheme rather than inventing inline colours, and its dark surface ladder is three steps: `bgBase #0a0a0a`, `bgPanel #171717`, `bgRaised #262626`, with row hairlines at `rgba(255,255,255,0.07)`. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:9]

3. The mobile spacing scale is `xxs 2, xs 4, xsm 6, sm 8, md 12, lg 16, lgx 20, xl 24, xxl 32`, and `layout` fixes one `screenInset` of 16 and one `groupInset` of 16 so pages and grouped lists share one left edge. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:243]

4. Mobile radii are three shape types, not a scale: `control 12` for everything you tap, `pill 999` for badges, chips, status pills, dots and avatars, `surface 16` for everything that holds content, `floating 24` for layers over content, plus `tile 10` and `mark 4`; `concentricRadius(parent, inset)` returns `max(4, parent - inset)` so a nested shape keeps its curve parallel to its parent. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:258]

5. Mobile type is one size, leading and weight per role with colour left to the call site: `pageTitle 24/30/700`, `detailTitle 18/24/600`, `navTitle 16/20/600`, `sectionHeader 13/18/500`, `rowTitle 15/20`, `rowSubtitle 13/18`, `meta 12/16` with `tabular-nums`, `badge 11/13/600`, `tabLabel 11/13/500`, `emptyTitle 17/22/600`, `emptyBody 15/20`. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:277]

6. An agent row is exactly two lines: the title resolves `conversationName` then `displayName` then `taskTitle` then the prompt then the agent-type label, and the preview is the tool line or the last assistant message collapsed to one line, with the tool preferred while the row is `needs-you` or `working` and the message preferred otherwise. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/agents/agent-list-row-text.ts:11]

7. The agent state vocabulary is eleven words, not a colour: Working, Monitoring background tasks, Blocked, Waiting for input, Interrupted, Failed, Couldn't confirm, Done, Idle, No recent update, Needs attention. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/worktree/agent-lineage/agent-row-display.ts:47]

8. A sidebar row is `minHeight 44` for one line and 58 with an ask under it, `borderRadius` = `radii.control`, `gap 12`, `paddingLeft 12`; the title is bold while unread, and the ask line puts the state word in the needs-you colour first and then what the agent wants, on one line. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/tabs/MobileSessionSidebarRow.tsx:120]

9. Every question and every approval share one card: a title row, one inset group of rows, and a footer of Not now plus Send; the card floats where the composer was, at the composer's inset, with `radii.floating` and a hairline `floatingCardBorder`. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatAsk.styles.ts:14]

10. The session header is one 52 pt bar carrying back, the open tab with the workspace under it, a `⋯` that becomes a bot's Items, and the tab count that opens the sidebar. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionHeader.tsx:44]

11. Idle rows fold behind a single disclosure row labelled `{{count}} idle` with a chevron, so a long list keeps its live rows above the fold instead of scrolling past them. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/agents/MobileAgentListRows.tsx:130]

12. The chat type scale is five steps and no others: 13px for anything the user reads, 12px labels and timestamps, 11px captions and uppercase category labels, 10px badges and mono pills, 12px code and tool output. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:9]

13. Terminal translation of the surface ladder: a character grid has no fill, so Orca's three-step `bgBase`/`bgPanel`/`bgRaised` ladder cannot be reproduced as background; the only colour-free carriers of the same hierarchy are a border, an indent and a bold run, which means the ladder must be re-expressed as frame weight rather than as fill. [INFERENCE: based on mobile-theme.ts:9 and the absence of a background attribute in a ratatui cell]

14. Terminal translation of the radii: `control 12`, `surface 16` and `floating 24` have no analogue on a character grid, and `concentricRadius` has no meaning there; the only surviving shape signal is the corner glyph, so a rounded box becomes a box-drawing corner and a pill becomes a bracketed run. [INFERENCE: based on mobile-theme.ts:258]

15. Terminal translation of the 44 pt row: at 24 columns a row can carry one line, so Orca's two-line title-plus-preview row must collapse to title only with the preview dropped or moved to a detail pane; at 100 columns and above the two-line row fits and should be kept. [INFERENCE: based on agent-list-row-text.ts:11 and the 24-column floor in the brief]

16. Terminal translation of the eleven state words: the longest, `Monitoring background tasks`, is 27 characters and cannot sit in a 24-column row beside a name, so the state must lead with a one-character glyph and fall back to a short word, with the full word reserved for a detail line. [INFERENCE: based on agent-row-display.ts:47 and the 24-column floor]

17. What survives with no colour: the state word itself (finding 7), the bold-while-unread title (finding 8), the ask line's word-then-content order (finding 8), the idle fold count (finding 11) and the five-step type scale's relative sizes (finding 12) all carry meaning in text and weight alone, so they are the parts of the mobile design that translate to `NO_COLOR` unchanged. [INFERENCE: based on findings 7, 8, 11 and 12]

## Ruled Out

- Reading the mobile notification delivery pipeline (`mobile/src/notifications/`) for visual patterns: it is push registration, delivery policy and dismissal, with no rendered surface, so it cannot inform a character grid. Deferred to a later iteration only if an unread-mark question needs it.
- Reading `mobile/src/home/` list styles: the agent row already carries the list's visual grammar, and the home screen adds no new row type.

## Dead Ends

- Orca's `radii` and `concentricRadius` as a source of terminal geometry: definitively eliminated, a character cell has no corner radius. Recorded so no later iteration re-opens it.
- Orca's three-step background ladder as a terminal fill: eliminated for the same reason, a cell has no background attribute in the colour-free path.

## Edge Cases

- Ambiguous input: the node asks about "notifications" as well as unread marks. Selected interpretation: unread marks and the needs-you ask line, because those are the rendered surfaces; push notification delivery is not a screen and is deferred. Deferred alternative recorded here.
- Contradictory evidence: none. The mobile theme states it derives from desktop `main.css`, and the values read agree.
- Missing dependencies: none. Every file named in the node's scope existed.
- Partial success: none. All seven planned reads succeeded.

## Sources Consulted

- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:5
- specs/system-skilled-bots/context/orca-main/docs/styleguide/color.md
- specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:9
- specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-rules.md
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:9
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:243
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:258
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:277
- specs/system-skilled-bots/context/orca-main/mobile/src/agents/agent-list-row-text.ts:11
- specs/system-skilled-bots/context/orca-main/mobile/src/agents/MobileAgentListRows.tsx:130
- specs/system-skilled-bots/context/orca-main/mobile/src/worktree/agent-lineage/agent-row-display.ts:47
- specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionHeader.tsx:44
- specs/system-skilled-bots/context/orca-main/mobile/src/session/tabs/MobileSessionSidebarRow.tsx:120
- specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatAsk.styles.ts:14
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:459

## Assessment

- New information ratio: 1.0
- Questions addressed: the F-1-002 mobile narrow-space question
- Questions answered: none fully; the node needs the crate side before it can be closed

## Reflection

- What worked and why: reading the theme layer before any screen meant every later screen read was a delta against a known scale, so the eleven state words and the two-line row could be compared to the 24-column floor immediately rather than after a survey.
- What did not work and why: the notification directory was a dead read for visual purposes; it holds delivery policy, not a surface. The node's word "notifications" pulled toward it and the evidence did not support it.
- What I would do differently: read `mobile/src/session/tabs/mobile-session-tab-rows.ts` before the sidebar row, because the row is a projection of the tab model and the model names which fields are live-only.

## Recommended Next Focus

Frontier node F-1-006: against the bots-tui crate as built, the current VR rows and the sibling children 001 to 007, which Orca and terminal-app traits can be adopted with no new dependency and no key change, which need a change to a VR row and which collide with a sibling row. The mobile traits above are only useful once the crate's current row, header and footer are known, because the operator's four complaints are all crate-side.
