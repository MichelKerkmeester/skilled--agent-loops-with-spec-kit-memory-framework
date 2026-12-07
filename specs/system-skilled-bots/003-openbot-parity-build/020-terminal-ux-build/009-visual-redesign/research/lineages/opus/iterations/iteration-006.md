# Iteration 6: Answer surfaces in the context repos

## Focus
Frontier node F-2-008 (depth 2, scope .skilled/crates/bots-tui): Which of these patterns fit bots-ui with no new dependency and no key change, and which VR row does each change or collide with?

Executed F-2-007 although the rotation printed F-2-008 first, because F-2-007 is the oldest open node. Iterations 4 and 5 recorded F-1-004's question text by default; their work belongs to F-2-006.

## Actions Taken
- Read OpenBot decision card, inline approval, tool line, tool grouping, sidebar row and empty component
- Read openhuman-tui render, theme, activity and overlay
- Read turnstone cli approval and state table, OpenGhost approval card, OpenMausBot pending approval and inbox caption, buzz inbox list, rakazo approvals doc and inbox preview, hermes-muse page, tinychannels approval prompt
- Read each LICENSE heading

## Findings
1. OpenBot draws every answer card as rows, each with what picking it does under it, the first row picked to start, and one submit named after the picked row; digits pick and Enter sends on the newest waiting card only. Our overlay lists bare option words. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/decisions/decision-card.tsx:39] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/decisions/decision-card.tsx:44] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:208]
2. An answered card folds to one line with the answer where the choices were, so ten questions do not stay ten cards tall. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/decisions/decision-card.tsx:49] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:939]
3. The approval carries a plain sentence for each choice (allow once, allow for this conversation, always allow, deny) and a caption with the policy reason. The idea transfers as one muted line per option that our own words say; the wording itself must not be copied. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/approvals/inline-approval.tsx:29] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/approvals/inline-approval.tsx:147] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1004]
4. OpenBot folds adjacent tool calls into one line that opens to its steps, and never hides a question behind a disclosure; each tool line is one action with its detail muted and truncated, except a refusal or failure that wraps in full. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/channels/tool-activity.tsx:87] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/channels/tool-line.tsx:3] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1475]
5. OpenBot's sidebar row shows the word Working where the time goes, and the time is news only after the work ends; detailed view is two lines, compact is one, and an unread title turns semibold with a dot. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx:54] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx:9] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:740]
6. openhuman-tui (GPL-3.0, pattern only) has the same 24x8 floor and the same marker set as ours and draws one top bar, a rule, the body and one status line, a budget of four chrome rows. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:26] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/activity.rs:25] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:81]
7. openhuman-tui keeps a pending approval as a one-line button row directly above the composer, next to jump-to-latest, so the ask is where the eye types; our notice sits at the very bottom of the screen. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:222] [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:74]
8. openhuman-tui ships light and dark palettes whose light hues are darkened (warning 136,98,13 and accent 36,94,181) beside a System palette that leaves surfaces to the terminal. Its System palette still has yellow and cyan, which fail on light, as ours does. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:50] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:61] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21]
9. turnstone marks its tabs' states with six distinct glyphs (play, dotted ring, diamond, scales, dot, cross) and prints a one-line status of the non-idle background work before each prompt, naming every busy tab with its number. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:621] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:809] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:112]
10. turnstone prints the risk, the confidence and a one-line intent under an approval preview before asking, so the ask says what and how safe on two lines. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:398] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:195]
11. OpenGhost leads an approval with what the step is for in plain words, then the effect, the place and the command one step away, at most three places and 14 preview lines. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:4] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:7] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:208]
12. OpenMausBot says above an inbox line who it is from and which conversation it came from, with a way back there, and its card's own header carries it when the card is an ask. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/src/components/InboxLine.tsx:41] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:980]
13. buzz's inbox switches to one column below 600 px, two columns at 300 px minimum each with a 365 px default list, and gives each filter its own empty line; the row carries an unread dot, unread count and right-aligned time. [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/useResizableInboxListWidth.ts:3] [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/ui/InboxListPane.tsx:66] [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/ui/InboxListPane.tsx:434] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:939]
14. rakazo documents that an approval card never blocks the chat, and its phone inbox preview shows up to eight lines of the chat's last message without opening it. [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/approvals.md:38] [SOURCE: specs/system-skilled-bots/context/rakazo-main/apps/mobile/components/inbox/inbox-chat-preview.tsx:22] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1776]
15. hermes-muse puts a health card above its lists whose border colour says the worst level and whose summary opens a list, and its empty states are a title, what fills the list and an optional action. tinychannels has no screen; its approval prompt is four chat lines, tool, action, reply words. [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/ui/page.js:74] [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/ui/page.js:372] [SOURCE: specs/system-skilled-bots/context/tinychannels-main/src/approvals/mod.rs:22] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:590]

## Questions Answered
- Which chat, approval and tool-call surfaces in OpenBot and the other context repos beat the terminal apps for answering an agent?

## Questions Remaining
- Fit with VR rows

## Ruled Out
- Copying OpenBot's choice descriptions: MIT text may be lifted, but the choices differ from our grant model, so the pattern is taken and the words stay ours

## Dead Ends
- rakazo, OpenGhost, hermes-muse and tinychannels hold no terminal UI
- OpenBot-main's terminal code is one readline setup script, so its app screens are the source

## Edge Cases
- None.

## Sources Consulted
- .skilled/crates/bots-tui/src/theme.rs:21
- .skilled/crates/bots-tui/src/view/banner.rs:74
- .skilled/crates/bots-tui/src/view/footer.rs:112
- .skilled/crates/bots-tui/src/view/mod.rs:81
- .skilled/crates/bots-tui/src/view/overlay.rs:195
- .skilled/crates/bots-tui/src/view/overlay.rs:208
- .skilled/crates/bots-tui/src/view/panes.rs:1004
- .skilled/crates/bots-tui/src/view/panes.rs:1475
- .skilled/crates/bots-tui/src/view/panes.rs:1776
- .skilled/crates/bots-tui/src/view/panes.rs:590
- .skilled/crates/bots-tui/src/view/panes.rs:740
- .skilled/crates/bots-tui/src/view/panes.rs:939
- .skilled/crates/bots-tui/src/view/panes.rs:980
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx:54
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx:9
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/approvals/inline-approval.tsx:147
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/approvals/inline-approval.tsx:29
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/channels/tool-activity.tsx:87
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/channels/tool-line.tsx:3
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/decisions/decision-card.tsx:39
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/decisions/decision-card.tsx:44
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/decisions/decision-card.tsx:49
- specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:4
- specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:7
- specs/system-skilled-bots/context/OpenMausBot-main/src/components/InboxLine.tsx:41
- specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/ui/InboxListPane.tsx:434
- specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/ui/InboxListPane.tsx:66
- specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/useResizableInboxListWidth.ts:3
- specs/system-skilled-bots/context/hermes-muse-main/ui/page.js:372
- specs/system-skilled-bots/context/hermes-muse-main/ui/page.js:74
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/activity.rs:25
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:222
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:26
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:50
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:61
- specs/system-skilled-bots/context/rakazo-main/apps/mobile/components/inbox/inbox-chat-preview.tsx:22
- specs/system-skilled-bots/context/rakazo-main/docs/approvals.md:38
- specs/system-skilled-bots/context/tinychannels-main/src/approvals/mod.rs:22
- specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:398
- specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:621
- specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:809

## Assessment
- New information ratio: 0.55
- 11 of 15 findings are new; the openhuman and turnstone rows partly repeat the earlier survey.

## Reflection
- Worked: decision card and tool line hold the reasons in comments.
- Failed: no terminal in five repos.
- Next: fit against VR rows.

## Recommended Next Focus
Check each candidate against VR-01 to VR-13, the crate and sibling rows.

