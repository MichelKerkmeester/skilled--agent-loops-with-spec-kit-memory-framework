# Iteration 4: Orca desktop traits and the grid

## Focus
Frontier node F-2-006 (depth 2, scope specs/system-skilled-bots/context/orca-main): Which Orca desktop and mobile traits from source, tokens, row anatomy, agent states, attention order, composer and approval cards, survive translation to a character grid beside these terminal apps?

Desktop source first: roles, rows, states, attention order, approvals and chat.

## Actions Taken
- Read STYLEGUIDE.md, all five styleguide pages and plugin-theme-tokens.md
- Read main.css tokens, AgentStateDot, StatusIndicator, BotNeedRow, BotNeedsYouSection, BotSidebarRow, BotPanelSection, BotRowActivityLine, NativeChatApprovalCard, NativeChatQuestionOption and NativeChatUserBubble

## Findings
1. Orca's stated identity is monochrome and quiet: neutral greys carry chrome and colour is kept for state, so the terminal translation is default foreground, dim and one hue per state, which the redesign P3 already chose. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:5] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21]
2. Dark tokens are background #0a0a0a, card #171717, accent #404040, border white at 7 percent and muted text #acacac; light is #fff, #fff, #f5f5f5, #e5e5e5 and #696969. Surfaces differ by one step of lightness, which a terminal shows only as a background attribute that the default palette cannot name. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:459] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21]
3. Orca gives each state its own shape: spinner ring for working, check in a circle for done, a question glyph for blocked, waiting and permission, dashed ring for no evidence, filled red dot for failed, muted dot for a user stop, faint dot for idle. Blocked shares the needs-you glyph and red stays for failed. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/agent/status/AgentStateDot.tsx:143] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/agent/status/AgentStateDot.tsx:164] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:55]
4. A bot row in Orca is two lines: picture with an exception badge, name and age on line one, newest activity on line two; a healthy state stays unmarked and working shows once at the row end. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:21] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:29] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:740]
5. Needs you rows are one line with a kind glyph, shield for approval and question mark for question, in an orange token, approvals sorted first and five rows before a fold; hue and glyph mark the row and the title stays in body colour. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedsYouSection.tsx:1] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedRow.tsx:26] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:939]
6. Attention is a small dot and never a tinted row, and an ask carries no age, checkbox or status menu because answering happens where it was asked. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/AttentionDot.tsx:1] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedRow.tsx:1] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:961]
7. Section headings are 12px semibold muted, title then quiet count, height 28px, chevron before the title; the count reads as part of the heading. The terminal equivalent is bold title with a dim count on one row. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotPanelSection.tsx:8] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-rules.md:1] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:654]
8. Orca cards a tool-call approval as a quiet row under its title and keeps a full card for plans, sign-ins and prompts read off a terminal; the first option is primary and the security card cannot be themed. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx:61] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx:100] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:60] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:320]
9. Options carry a letter or number badge, a label and a description, the picked one a ring and a filled tile, focus a separate outline so focus and choice never read alike; our option list has one mark for both. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatQuestionOption.tsx:37] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:293]
10. The user message is a bounded bubble on the right, at most 80 percent wide, and the reply is bare prose with a 46rem measure; in a terminal the same difference is a left rule or an indent on the operator line and a reading width cap. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:306] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1420]
11. The sidebar is 280px wide by default and the styleguide says right-align ages and counts and left-align labels, and keeps one shared arrow column. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/store/slices/ui/ui-slice-agent-actions.ts:62] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md:21] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:763]
12. Orca's own review rubric asks that empty states show a direct action, that a reader judge density by grouping and alignment before adding controls, and that nested cards are avoided; the redesign's docked card inside a pane stays within it. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md:25] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md:29] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:94]
13. Keyboard selection in Orca's palette is a full-width fill of foreground mixed 13 percent into the background with an inset ring, because a flat accent is invisible on light surfaces; a terminal can draw a background fill only in a palette it knows, so the reverse or a full-width band stays the safe equivalent. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:2268] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:752]

## Questions Answered
- None in full.

## Questions Remaining
- Orca mobile
- Context repo surfaces
- Fit with VR rows

## Ruled Out
- Orca's raised surface fills: a terminal has no reliable lightness step on an unknown palette, so a border or a blank row replaces them

## Dead Ends
- src/shared is not in the pinned copy, so the row-order logic behind Needs you was read only from its renderer comments

## Edge Cases
- Missing dependency: orca-main/src/shared is absent; claims rest on renderer and mobile source and the docs.

## Sources Consulted
- .skilled/crates/bots-tui/src/theme.rs:21
- .skilled/crates/bots-tui/src/theme.rs:55
- .skilled/crates/bots-tui/src/view/overlay.rs:293
- .skilled/crates/bots-tui/src/view/overlay.rs:320
- .skilled/crates/bots-tui/src/view/panes.rs:1420
- .skilled/crates/bots-tui/src/view/panes.rs:654
- .skilled/crates/bots-tui/src/view/panes.rs:740
- .skilled/crates/bots-tui/src/view/panes.rs:752
- .skilled/crates/bots-tui/src/view/panes.rs:763
- .skilled/crates/bots-tui/src/view/panes.rs:939
- .skilled/crates/bots-tui/src/view/panes.rs:94
- .skilled/crates/bots-tui/src/view/panes.rs:961
- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:5
- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:60
- specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md:21
- specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md:25
- specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md:29
- specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-rules.md:1
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:2268
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:306
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:459
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/agent/status/AgentStateDot.tsx:143
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/agent/status/AgentStateDot.tsx:164
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/AttentionDot.tsx:1
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedRow.tsx:1
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedRow.tsx:26
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedsYouSection.tsx:1
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotPanelSection.tsx:8
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:21
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:29
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx:100
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx:61
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatQuestionOption.tsx:37
- specs/system-skilled-bots/context/orca-main/src/renderer/src/store/slices/ui/ui-slice-agent-actions.ts:62

## Assessment
- New information ratio: 0.7
- 9 of 13 findings are new traits for this lineage; the colour rule repeats the draft.

## Reflection
- Worked: the styleguide states the reasons, so translation needs no guessing.
- Failed: shared package missing.
- Next: the phone source for narrow widths.

## Recommended Next Focus
Orca mobile list, reply, approval and empty screens at narrow widths.

