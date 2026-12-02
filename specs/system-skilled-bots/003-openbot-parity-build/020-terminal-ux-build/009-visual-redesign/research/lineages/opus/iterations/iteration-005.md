# Iteration 5: Orca mobile in a narrow space

## Focus
Frontier node F-2-007 (depth 2, scope specs/system-skilled-bots/context): Which chat, approval and tool-call surfaces in OpenBot and the other context repos beat the terminal apps for answering an agent?

Mobile source for the 24 to 100 column question, then close the Orca node.

## Actions Taken
- Read mobile-theme.ts, MobileBotHomeRow, MobileBotRowBadges, MobileHomeActiveAgents, MobileAgentListRows, MobileHomeTabEmpty, MobileNativeChatPermission, MobileNativeChatPromptStrip, MobileNativeChatWorkerApproval and MobileHomeEmptyState

## Findings
1. The phone shares the desktop tokens by name and steps: agentWorking #eab308 dark and #a16207 light, question #f97316 and #ea580c, done #10b981, muted text #8f8f8f and #696969, each light step kept at 3 to 1 or better on white. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:69] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:167] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:26]
2. The home list shows a short Active section of three rows, those waiting first, with a count and a see-all aside, and reserves room for expected rows so content below never jumps. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:17] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:41] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:624]
3. An agent row on the phone is three lines, title, one preview line and a place line, with a subtle separator inset to the text column, not the screen edge. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:22] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/agents/MobileAgentListRows.tsx:103] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:740]
4. A bot row carries exactly one attention badge count and a muted up-next count, and draws no status mark for done or active, so quiet rows are quiet. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotRowBadges.tsx:41] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotRowBadges.tsx:58] [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:53]
5. Every approval on the phone uses one anatomy, the ask card: a title with a shield, the request in code style, and the answers as rows of one group, so a decision is one stacked list at any width. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:208]
6. A collapsed prompt becomes a one-line strip above the composer that expands again, and the oldest open approval shows first with the count waiting behind it; our overlay hides or shows nothing between. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatWorkerApproval.tsx:18] [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:53]
7. Empty tabs show a glyph, a title and one line, centred when the tab holds nothing else and a little below the bar in a list, with the actions pinned at the foot; our empty body is plain lines at the top left. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/tabs/MobileHomeTabEmpty.tsx:7] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeEmptyState.tsx:13] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:570]
8. Phone rows keep 16 point page edges, 8 to 12 gaps and tabular numerals for meta text; a grid has cells, so the equivalent is a one column margin and right-aligned ages in a fixed column. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:243] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:295] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:762]
9. Phone type has roles, page title down to badge, where weight and size say rank; a grid has one size, so rank becomes bold, normal and dim plus blank rows, and a size step does not translate. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:284] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:740]

## Questions Answered
- Which Orca desktop and mobile traits from source, tokens, row anatomy, agent states, attention order, composer and approval cards, survive translation to a character grid beside these terminal apps?

## Questions Remaining
- Context repo surfaces
- Fit with VR rows

## Ruled Out
- Swipe row actions, haptics and floating create buttons: no terminal equivalent and the create path is a command in our app

## Dead Ends
- None.

## Edge Cases
- None.

## Sources Consulted
- .skilled/crates/bots-tui/src/theme.rs:26
- .skilled/crates/bots-tui/src/view/banner.rs:53
- .skilled/crates/bots-tui/src/view/overlay.rs:208
- .skilled/crates/bots-tui/src/view/panes.rs:570
- .skilled/crates/bots-tui/src/view/panes.rs:624
- .skilled/crates/bots-tui/src/view/panes.rs:740
- .skilled/crates/bots-tui/src/view/panes.rs:762
- specs/system-skilled-bots/context/orca-main/mobile/src/agents/MobileAgentListRows.tsx:103
- specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotRowBadges.tsx:41
- specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotRowBadges.tsx:58
- specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:17
- specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:22
- specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:41
- specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeEmptyState.tsx:13
- specs/system-skilled-bots/context/orca-main/mobile/src/home/tabs/MobileHomeTabEmpty.tsx:7
- specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43
- specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19
- specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatWorkerApproval.tsx:18
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:167
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:243
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:284
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:295
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:69

## Assessment
- New information ratio: 0.5
- 6 of 9 findings add narrow-width behaviour; three restate desktop traits with their phone values.

## Reflection
- Worked: the phone answers a 24 column screen better than the desktop.
- Failed: nothing new on notifications beyond settings.
- Next: context repos.

## Recommended Next Focus
Chat, approval and tool-call surfaces in the other context repos.

