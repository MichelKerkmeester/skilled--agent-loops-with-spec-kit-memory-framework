# Deep Research: bots-ui in the look of Orca

## Summary

- The current redesign fixes the chrome and the framing. It does not fix the empty screen. Frame M01 at 140x40 still leaves about 16 blank rows and M08 about 31 (`design/mockups/frames.md`).
- Orca fills a screen by putting the question, the bot's own line and the bot's other work beside the row that needs a look. Our reads already hold all three. The question is in the Inbox read, the bot's other rows are in the Activity read and the two join on the run id in the fixture data.
- Three things make the terminal app look like Orca at once: a question-first card in Orca's words, empty states in Orca's words and Orca's own hue values. All three are small.
- Orca's phone theme holds a hue set that clears 3 to 1 on both our reference backgrounds with one value each: question `#ea580c`, working `#a16207` and red `#e40014`. The xterm yellow of the redesign measures 1.63 on the light reference, so this is also a legibility gain.
- The mascots can be drawn as half blocks from 8x4 cells. Faces read from 16x8 cells. That needs RGB colour and prebaked tables, so it is optional and last (OX-20). The initial in a tile is the useful form (OX-16).
- At 24x8 the redesigned approval panel has one content row. The approve and deny keys act whatever is scrolled off and only the numbered pick checks that its row is shown. OX-06 closes that gap.
- 20 rows follow. One (OX-13) needs a label approval from 020.001. No row adds a dependency, a binding or any way for a bot to start, queue, schedule or answer another bot.

## Question and Scope

Topic: how `bots-ui` (crate `.skilled/crates/bots-tui`) should look and behave, with Orca desktop and Orca mobile as the first source and other terminal apps as the second (`research/fanout-research-topic.txt`).

The operator's amendment of 2026-12-02 binds: Orca is open source, its parts may be lifted literally and Orca Bots is in scope. It replaces the topic's line that no Orca artwork or wording is copied. The Orca name and the Orca logo stay out.

Out of scope: the desktop app, the skip list of research 002, a browser computer per bot, any new `Cargo.toml` dependency and any key outside the approved map.

## Method

Four lineages ran on 2026-12-02 in expansive mode: luna (gpt-6-luna, 5 iterations), opus (claude-opus-5-5, 8), swe (swe-2-max, 6) and vibe (deepseek-flash, 9). This synthesis read every lineage report and opened the cited files for the claims it keeps. Worker notes widened the reading on the surfaces named under Evidence and Trust.

## Evidence and Trust

| Lineage | Status | How it is used here |
|---|---|---|
| luna | accepted | Kept where its cited lines say what it claims |
| opus | accepted | Kept where its cited lines say what it claims |
| swe | failed on quota, untrusted | Only a claim whose cited file and line this synthesis opened |
| vibe | failed on provider errors, untrusted | Only a claim whose cited file and line this synthesis opened |

- Six read-only DeepSeek Flash workers recorded surfaces that no trusted lineage covered: bots settings, the mobile session, the mobile home, the desktop shell, context chat and context inbox. One failed on a provider error and was retried once on cli-pi. Their notes are untrusted. Each line taken from them was opened before use.
- Every source citation under `orca-main` and `.skilled` in the tables below was opened for this synthesis, in this run. The context-repo lines in the survey were opened except where a row says lineage-reported.
- Every `https://` line is lineage-reported. This synthesis made no network call.
- Contrast figures use the WCAG formula on `#1e1e1e` and `#fafafa`, the two references of the redesign (visual-spec section 3). They were computed in this run.
- Licence check: Orca is MIT at pin `5c723d9c7a6fa450a5903b1e208f5f2cf89199fe` (`LICENSE`, Copyright (c) 2026 Lovecast Inc.). No separate licence file was found for `src/shared/bot-mascots`. That is absence of a notice, read by search.

## Ours Today

- Seven bands, so a body of `rows - 7` [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:81]. The redesign's VR-02 makes it `rows - 5`.
- A detail column from 120 columns only and it takes 48 columns whatever the list holds [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:39].
- The Inbox card lists id, bot, kind, state, times and options. It does not list the question [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:990].
- The Activity card shows one row and nothing about the bot [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:785].
- Captions count groups and rows [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:542].
- The palette is named 16-colour values, with yellow for needs you and cyan for working [SOURCE: .skilled/crates/bots-tui/src/theme.rs:27].
- The status read and the Inbox read run every poll on every tab. Activity and Routines are read only on their own tab [SOURCE: .skilled/crates/bots-tui/src/state.rs:961].
- Two footer lines hold every label that fits by priority [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:76].

## What the Redesign Already Takes

VR-02 to VR-06, VR-09 and VR-10 already take most of Orca's quiet chrome: one top bar, an underline on the active tab, bold text in place of reverse video, rounded cards, muted captions and docked panels. The Inbox count in the tab label is VR-03. Luna's OX-06, OX-07, OX-09 and OX-11 and swe's OX-03 repeat those rows, so they are not listed again. Themes are TX-17, detail at any width is TX-03, markdown is TX-04, the spinner is TX-07 and toasts are TX-08.

## Orca Look

| Trait | Desktop source | Mobile source | Terminal translation | Keeps without colour |
|---|---|---|---|---|
| Identity: monochrome and quiet, hue only for state | [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:5] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:49] | Default text and dim, hue on one glyph per row | Yes, words and shapes carry it |
| Dark tokens: ground `#0a0a0a`, panel `#171717`, raised `#262626`, muted `#acacac` | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:459] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:10] | Ground and panel steps are dropped, the terminal owns its ground. Muted is the dim style | Yes |
| Light tokens: ground `#ffffff`, muted text `#696969`, border `#e5e5e5` | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:155] | Same, the default foreground carries text | Yes |
| State hues: question orange, working yellow, red for failed | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:337] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:167] | OX-03, pinned values on glyphs | The glyph and the group heading name the state |
| Type: small steps, weight before size | [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:43] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:284] | Bold for names and questions, dim for the rest | Bold survives, dim may not |
| Spacing and density: compact rows, breathing room round the main block | [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md:28] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:243] | One-column margins, a blank row between blocks | Yes |
| Borders and radii: hairlines, one radius base | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:268] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:263] | Rounded box corners on cards only (VR-07, VR-09 and VR-10) | Yes, `+` in ASCII |
| Elevation: shadows on floating surfaces | [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:52] | None found | Docked card with a border, body muted behind it (VR-10) | Yes |
| Sidebar bot row: picture, name, time, then the newest line | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:21] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/bots/MobileHomeBotRow.tsx:24] | Name, age and one fact (OX-07, OX-10) | Yes |
| Healthy states stay unmarked | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:29] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotRowBadges.tsx:41] | Done draws muted (OX-03), index age only when stale (OX-18) | Yes |
| Section headers: name, count and fold arrow | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/SidebarSectionHeader.tsx:36] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotPanelHeader.tsx:31] | Bold name and muted count, no fold key | Yes |
| Tabs: a line marks the active tab | [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:56] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotPanelHeader.tsx:31] | `━` underline (VR-03) | Yes, `=` in ASCII |
| Agent state: shape first, hue second | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/agent/status/AgentStateDot.tsx:125] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/worktree/agent-lineage/agent-row-display.ts:41] | Ring glyphs (OX-11) and state words | Yes |
| Attention mark: a small dot, never a tinted row | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/AttentionDot.tsx:1] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemRow.tsx:106] | `!` on the row and no fill | Yes |
| Unread mark | [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-item-groups.ts:81] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemRow.tsx:106] | `•` after the name (OX-19) | Yes, `*` in ASCII |
| Empty states: one glyph, a bold title and a muted line, centred | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/items/BotItemsSection.tsx:93] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/tabs/MobileHomeTabEmpty.tsx:8] | OX-02 | Yes |
| Command palette: a selection wash plus an inset ring, key hints at the foot | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:2267] and [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/worktree-jump/worktree-jump-palette-surface.tsx:231] | None found | No wash. `❯` and bold (VR-10). The hint row is the footer we have | Yes |
| Notifications: transient toast, a direct action when data is missing | [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:79] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/app/notifications.tsx:8] | TX-01 and TX-08 own this. The mobile route opens the settings screen | Yes |
| Dialogs and approvals: one card for every question and approval, a title row and one group of reply rows | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx:61] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43] and [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatAsk.styles.ts:15] | OX-01 and VR-10 | Yes |
| A folded ask keeps one line above the composer | None found | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19] | OX-12 | Yes |
| Chat: the operator's turn sits in its own bubble | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14] | None opened | `│` stripe on operator rows (OX-14) | Yes |
| Tool calls: one sentence, output behind a disclosure | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/tools/lines/NativeChatToolLine.tsx:75] | None opened | Nothing to draw, our transcript has no tool block | Not applicable |
| Shortcut chips: small flat key caps | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/ui/ShortcutKeyCombo.tsx:5] | None found | Key text in default, verb muted (VR-05), fewer labels (OX-13) | Yes |
| Session header: one bar with the title, the items count and the tab count | None found | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionHeader.tsx:171] and [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/tabs/MobileSessionTabsButton.tsx:53] `{{count}} need you` | The count in the Inbox tab (VR-03) and the caption (OX-09) | Yes |
| Narrow screens: one pane and a second line only where it helps | [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md:30] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemRow.tsx:64] | OX-10 and the 24x8 rules | Yes |
| Short lists: three bot rows then three active rows, the rest on their own tab | None found | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeBots.tsx:11] and [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:17] | The row limits of OX-05 and OX-07 | Yes |

What an Orca-like look needs beyond the current redesign: the question on the card, the bot's line beside its row, Orca's hues, its ring glyphs, its copy and its tile. Layout and framing are already close.

What cannot translate: ground and raised surface steps, shadows, radii, blur, type sizes, hover states, icon fonts, drag and swipe. Motion is limited to TX-07's spinner.

## Orca Bots

| Bots surface | Desktop source | Mobile source | Ours today | Literal lift | Terminal form |
|---|---|---|---|---|---|
| List row | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:21] name, age, newest line and the words at [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-row-line.ts:200] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/bots/MobileHomeBotRow.tsx:24] | Name, word and time per row [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:762] | `{{count}} need you`, `{{count}} working` and `Paused` from bot-row-line.ts:207, 215 and 220 | OX-07 bot rows and OX-09 captions |
| Needs-you items | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedsYouSection.tsx:1] approvals first, five rows, approvals never fold | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsAllClear.tsx:20] and [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotNeedsYouAskRow.tsx:42] | Payload order, `!` on open rows [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:917] | Approvals-first order and the five-row fold [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/needs-you-fold.ts:4] | OX-17 grouping, OX-01 card |
| Activity | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/ActivitySection.tsx:36] muted count in the heading and [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/ActivityRowButton.tsx:16] title, meta, line two | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotActivityTab.tsx:109] | Groups with a plain heading [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:654] | `Couldn’t load activity` and `Loading activity…` from MobileBotActivityTab.tsx:109 and 113 | OX-05 and OX-10 |
| Automations | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotUpcomingSection.tsx:1] failed first, then running, soonest, paused last | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotAutomationsTab.tsx:123] | Four lines per routine, twelve fields in the card [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1129] | `Today at`, `Tomorrow at`, `Ran {{time}}` and the short next form [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/bot-upcoming-copy.ts:15] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/bot-upcoming-copy.ts:42] | OX-15 |
| Approval decision | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotHoverNeedsYou.tsx:48] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotNeedsYouAnswers.tsx:167] | Overlay with the options and a grant confirm [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:85] | `Wants your approval` (BotHoverNeedsYou.tsx:48), `Nothing needs you` and `It changed before your answer went. Check it again.` (MobileBotNeedsYouAnswers.tsx:167) | OX-01, OX-06 and the refused line of VR-10 |
| Access decision | [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-access-copy.ts:4] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotAccessDecision.tsx:72] title, who, warning, what they can do, remove any time | The one access decision we hold is a grant: approve and stop asking [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:94] | Order of rows only. Its words are about people we do not hold | The grant confirm lists what it covers, until when and how it ends |
| Bot page | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotPanelHeader.tsx:54] quiet line under the name and [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/settings-view/BotSettingsRoot.tsx:352] setting rows | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotPanel.tsx:295] and [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotAgentPage.tsx:112] | None. The Activity card has the row's fields [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:785] | `Idle` and the `Idle · next {{when}} · {{name}}` form (BotPanelHeader.tsx:54 to 85) | OX-05, inside the Activity card. The setting rows write settings, so they stay out |
| Empty states | [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/items/BotItemsSection.tsx:96] and [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:39] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsAllClear.tsx:20] | Two lines top left [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:94] | `No items yet`, `Nothing needs you` (BotItemsSection.tsx:96, BotItemsAllClear.tsx:15) and the body sentence at BotItemsSection.tsx:100 | OX-02 |
| Status vocabulary | [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-item-status-name.ts:6] and [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1] | [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemStatusIcon.tsx:1] | Seven words, eight markers [SOURCE: .skilled/crates/bots-tui/src/theme.rs:55] | Ring shapes for needs you, in progress, waiting, planned, done and cancelled | OX-11. Our group words stay, they come from OpenBot and are pinned by the runtime |
| Mascots | [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bot-avatar.ts:7] ids and [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-avatar-fallback.ts:5] emoji or initial. The 20 files are in `src/shared/bot-mascots` | `mobile/assets/bot-mascots`, 20 files | No picture | The art at `src/shared/bot-mascots/*.svg`, the fallback initial and the sky blue default [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-avatar-color.ts:6] | OX-16 for the initial, OX-20 for half blocks |

### How a mascot draws on a character grid

- Orca's mascots are vector files of 10 to 19 KB with gradients and blur filters on a 128x128 box. Our crate has no image decoder, so nothing may decode them at run time without a new dependency.
- What works with no dependency is a table baked into the source from a hand-run render: each cell draws `▀` with the top pixel as foreground and the bottom pixel as background. This run rendered three of the twenty (A1, E1 and M1) at four sizes.

| Size in cells | Cells | Bytes of one drawn face | Reads as a face |
|---|---|---|---|
| 8 by 4 | 32 | about 1.2 KB | No, colours only |
| 12 by 6 | 72 | about 2.6 KB | Partly |
| 16 by 8 | 128 | about 4.6 KB | Yes, A1 and E1 show eyes and outline in a grey-level check |
| 24 by 12 | 288 | about 10 KB | Yes |

- The table costs 6 bytes a cell, so a 16x8 face is 768 bytes and twenty faces are about 15 KB of source data. The drawn bytes go out only when the cells change.
- It needs `Color::Rgb`, which no file in the crate uses today. It needs a truecolor terminal, so the check is `COLORTERM`. Under `NO_COLOR`, Mono, `TERM=dumb` and `--ascii` the face is not drawn and the initial is. Half blocks have no ASCII stand-in, the last-pass sweep would turn each into `?` [SOURCE: .skilled/crates/bots-tui/src/theme.rs:295].
- Small glyph form: the initial as a three-cell tile, ` H ` in bold. With RGB the tile is Orca's `#b3dbf4` ground with a black letter. In Mono and ASCII it reads `[H]`.
- Conclusion: the initial tile earns its place. Half-block art is decoration. It fits only where the screen is empty by design, so the first-run card and the wide empty states.

### Orca Bots surfaces rejected by name

Orca has surfaces where one bot hands work to another or talks in a group. They are out, by the hard limit.

- `components/bots/hand-to-bot/` (`HandToBotFlow.tsx`, `WorktreeHandToBotMenuItem.tsx`, `hand-to-bot-open.ts`, `hand-to-bot-workspace.ts`).
- `src/shared/bots/bot-activity-handed-agents.ts`, `hand-over-workspace.ts`, `bot-group-peer-line.ts`, `bot-group-room-mail.ts` and `bot-item-mail-sender.ts`.
- `BotGroupChat`, `BotGroupPeerRequestLine` and `BotGroupApprovalDock`, with the mobile `MobileBotGroupPeerRequestLine.tsx`.
- `Run now`, pause and resume and the new automation button. They start or schedule work from a screen.

## Terminal App Survey

Context-repo rows were opened for this run. Rows with an `https://` link are lineage-reported. Where luna and opus named one app, the row is one.

| Source | Terminal UI | Better than ours | Licence | Evidence |
|---|---|---|---|---|
| OpenBot-main (context) | None in scope, app screens studied | Answers are rows, the first picked, one submit named for it. An answered card folds to one line. Adjacent tool calls fold into one row | MIT | [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/decisions/decision-card.tsx:39] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/channels/tool-activity.tsx:87] |
| openhuman-main (context) | Ratatui agent screen | Same 24x8 floor as ours with one pending-approval row right above the composer. Own light palette with darkened hues | GPL-3.0, pattern only | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:26] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:221] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:50] |
| turnstone-main (context) | Line CLI with workstreams | Six state glyphs, one line that rolls up busy background workstreams and an approval prompt that takes an optional message | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:621] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:809] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:433] |
| OpenGhost-main (context) | None, Electron | An approval leads with what the step is for, keeps the command one step away and names at most three places | MIT | [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:4] |
| OpenMausBot-main (context) | None in scope | An inbox line says who it is from, through which bot and the conversation it came from | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/src/components/InboxLine.tsx:41] |
| buzz-main (context) | None in scope | The inbox list has a bounded width and one column under 600 px. Unread dot, count and time sit together | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/useResizableInboxListWidth.ts:3] [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/ui/InboxListPane.tsx:428] |
| rakazo-main (context) | None in scope | Approval cards never block the chat. The preview shows the last message | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/approvals.md:38] [SOURCE: specs/system-skilled-bots/context/rakazo-main/apps/mobile/components/inbox/inbox-chat-preview.tsx:22] |
| hermes-muse-main (context) | None, a web page | Empty state gives a title, what fills the list and an action | MIT | [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/ui/page.js:372] |
| tinychannels-main (context) | None, a library | An approval as four lines: tool, action, reply words | GPL-3.0, pattern only | [SOURCE: specs/system-skilled-bots/context/tinychannels-main/src/approvals/mod.rs:24] |
| agent-deck | Go, Bubble Tea | Layout modes by width, empty states tiered by size, preview in titled sections | MIT | https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home.go#L191-L202 https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_preview.go#L665-L745 |
| claude-squad | Go, Bubble Tea | A preview of the selected session fills the rest | AGPL-3.0, pattern only | https://github.com/smtg-ai/claude-squad/blob/main/ui/preview.go#L53-L75 |
| agent-of-empires | Rust, ratatui | Unread dot cleared after a 2 s dwell, age column at the right edge | MIT | https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/icons.rs#L4-L7 |
| Claude Code | Agent terminal UI | Waiting feedback and a searchable transcript. Its ideas already have TX rows | Proprietary, patterns only | https://code.claude.com/docs/en/interactive-mode |
| Codex CLI | Rust, ratatui | One footer row holds instruction or context, never both. No yellow unless the ground is known dark | Apache-2.0 | https://github.com/openai/codex/blob/main/codex-rs/tui/src/bottom_pane/footer.rs#L15-L24 https://github.com/openai/codex/blob/main/codex-rs/tui/src/style.rs#L33-L80 |
| OpenCode | TypeScript TUI | Empty home centres the composer. The permission box has a left stripe | MIT | https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/home.tsx#L84-L111 https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/session/permission.tsx#L505-L515 |
| Crush | Go agent TUI | Session-scoped approval view and theme preview | FSL-1.1-MIT, patterns only | https://raw.githubusercontent.com/charmbracelet/crush/main/internal/ui/dialog/permissions.go |
| Gemini CLI | TypeScript, Ink | Footer drops columns by a width budget | Apache-2.0 | https://github.com/google-gemini/gemini-cli/blob/main/packages/cli/src/ui/components/Tips.tsx#L16-L39 |
| aider | Python REPL | Waiting notification and reverse history search, both TX rows | Apache-2.0 | https://aider.chat/docs/usage/notifications.html |
| gh-dash | Go, Bubble Tea | Preview at 45 percent width or under the list when narrow | MIT | https://github.com/dlvhdr/gh-dash/blob/main/internal/tui/components/sidebar/sidebar.go#L79-L89 |
| lazygit | Go, gocui | Portrait mode when narrow and tall | MIT | https://github.com/jesseduffield/lazygit/blob/master/pkg/gui/controllers/helpers/window_arrangement_helper.go#L152-L164 |
| gitui | Rust, ratatui | Context-sensitive help, light and dark handling | MIT | https://raw.githubusercontent.com/gitui-org/gitui/master/README.md |
| k9s | Go, tview | Crumbs and one flash line, summary tiles | Apache-2.0 | https://github.com/derailed/k9s/blob/master/internal/view/app.go#L166-L180 |
| btop | C++ | Dense panels that still read as groups. Its graphs need a time series we do not hold | Apache-2.0 | https://github.com/aristocratos/btop |
| aerc | Go | Read mark only after a set dwell, unread counts in the tab | MIT | https://git.sr.ht/~rjarry/aerc/blob/master/doc/aerc-config.5.scd#L371-L380 |
| iamb | Rust, ratatui | Unread graded by kind | Apache-2.0 | https://github.com/ulyssa/iamb/blob/main/src/windows/mod.rs#L51-L64 |
| ccmanager | TypeScript, Ink | Filled, half and hollow circles for busy, waiting and idle, the same idea as Orca's rings | MIT | https://github.com/kbwo/ccmanager/blob/main/src/constants/statusIcons.ts#L3-L14 |
| taskwarrior-tui | Rust, ratatui | Report and detail split by height | MIT | https://github.com/kdheepak/taskwarrior-tui/blob/main/src/app.rs#L697-L711 |
| atuin | Rust, ratatui | Preview as tall as its text up to a maximum | MIT | https://github.com/atuinsh/atuin/blob/main/crates/atuin/src/command/client/search/interactive.rs#L873-L935 |
| television | Rust, ratatui | Results and preview by percentage, landscape or portrait | MIT | https://github.com/alexpasmantier/television/blob/main/television/screen/layout.rs#L268-L299 |
| yazi | Rust, ratatui | Column ratio gives the preview three eighths of the width | MIT | https://github.com/sxyazi/yazi/blob/main/yazi-config/preset/yazi-default.toml#L7 |
| helix | Rust editor | Prefix help explains the next keys | MPL-2.0, patterns only | https://raw.githubusercontent.com/helix-editor/helix/master/book/src/keymap.md |
| zellij | Rust workspace | Mode-specific hints in one compact bar | MIT | https://zellij.dev/documentation/ |

Dropped from the survey: tapin, thurbox, tenere and agent-inbox (vibe only, not opened) and Ratatui and Textual (luna, libraries and not apps).

## Recommendations

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
|---|---|---|---|---|---|---|
| OX-01 | Source: Orca desktop. Ours: the Inbox card lists seven fields and leaves the question out, while the list row clips it. Target: the card opens with the line `Wants your approval` for an item with no options or `Question` for one with options, then the whole question wrapped in bold, then numbered option rows, then kind, asked, expires and grant, then what Enter does. Read only, the overlay still answers. | content | High | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:980] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:966] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotHoverNeedsYou.tsx:48] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/items/BotItemRow.tsx:322] | Redesign: VR-07. Key map: unchanged. Licence: MIT. Files: `src/view/panes.rs`, `tests/panes/inbox.rs`, `design/mockups.md` with its packet copy and `THIRD_PARTY_NOTICES.md`. First check: at 140x40 the card of a 180-character question draws every word of it above the options. |
| OX-02 | Source: Orca desktop. Ours: an empty pane draws two lines at the top left, so a 140x40 body holds two rows of text. Target: from 20 body rows, one muted glyph, a bold title and a muted sentence sit centred, starting a third of the way down, with the command on its own line. `Nothing needs you` titles an empty Inbox and `No items yet` an empty Activity. Under 20 rows today's place stays. First run, filter miss and failed read keep their own words. | content | High | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:570] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:100] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/items/BotItemsSection.tsx:93] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/items/BotItemsAllClear.tsx:15] | Redesign: VR-08. Key map: unchanged. Licence: MIT. Files: `src/view/panes.rs`, `tests/panes/states.rs`, `design/mockups.md` with its packet copy and `THIRD_PARTY_NOTICES.md`. First check: at 140x40 an empty Inbox draws `Nothing needs you` centred within one column and at 80x24 the pane stays top left. |
| OX-03 | Source: Orca mobile. Ours: needs you is named yellow and working is cyan, so on a light ground yellow measures 1.63 and cyan 1.90 on the renderer's default colours. Target: in the system palette draw needs you in `#ea580c`, working in `#a16207` and failed in `#e40014` when `COLORTERM` says truecolor or 24bit, else in the indexed neighbours 166, 130 and 160. Each clears 3 to 1 on both references. Done becomes muted, since neither Orca green clears both. Hue stays on glyphs. | colour | High | S | [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:240] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:167] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:169] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:173] | Redesign: VR-01. Key map: unchanged. Licence: MIT. Files: `src/theme.rs`, `src/lib.rs`, `README.md` and `THIRD_PARTY_NOTICES.md`. First check: a unit test computes each pinned value against `#1e1e1e` and `#fafafa` and fails under 3.0 and Mono still returns no hue. |
| OX-04 | Source: buzz-main. Ours: from 120 columns the list keeps `width - 48` columns whatever it holds, so wide rows end far from the card. Target: the list ends two columns after its widest drawn line, at least 56 and at most today's width and the card takes the rest up to the right margin. | layout | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:39] [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/useResizableInboxListWidth.ts:3] | Redesign: VR-07. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/wide.rs` and `design/mockups.md` with its packet copy. First check: at 140x40 the gap between the widest list line and the card is two columns and at 119 columns the frame is unchanged. |
| OX-05 | Source: Orca desktop. Ours: the Activity card shows one row of six fields. Target: the card opens with the bot name and its line: `N need you`, else `N working`, else `Idle · next 00:15 · every 6h` from the bot's own scheduled row. Then the row's fields, then `Recent` with up to five other rows of the same bot newest first, then for a needs-you row the question found by run id. | content | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:780] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:204] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotPanelHeader.tsx:54] [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-row-line.ts:214] | Redesign: VR-07. Key map: unchanged. Licence: MIT. Files: `src/view/panes.rs`, `tests/panes/activity.rs`, `design/mockups.md` with its packet copy and `THIRD_PARTY_NOTICES.md`. First check: on the activity fixture the card of `digest` lists its scheduled and recurring rows under `Recent` and names the open question. |
| OX-06 | Source: Orca mobile. Ours: the approve and deny keys act whatever the panel shows and only a numbered pick checks its row is shown. At 24x8 VR-02 gives the panel three rows, its border takes two and the status line wants one (read from those sizes, not from a built frame). Target: under 6 body rows the panel drops its border and draws kind, question and key hint, scrolled from the top and `approve` does nothing until the last line of the question has been drawn, with the status line saying so. Deny stays open. The keys stay the same, with the guard the numbered pick has. | interaction | High | M | [SOURCE: .skilled/crates/bots-tui/src/state.rs:3004] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:164] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotNeedsYouAnswers.tsx:239] | Redesign: VR-10. Key map: unchanged. Licence: none. Files: `src/view/overlay.rs`, `src/state.rs`, `tests/answer_flow.rs` and `design/mockups.md` with its packet copy. First check: at 24x8 the approve key on a five-line question sends nothing before the last line was drawn and sends after it. |
| OX-07 | Source: Orca desktop. Ours: an empty Activity on a large screen draws two sentences. Target: below the empty title, when the status read holds bots, a `Bots` list of up to three rows (tile, bot and state word) then `N more`, plus a `Needs you` line for up to three open Inbox items. Each section carries its own `read 4s ago`. Only the status and Inbox reads, which run on every tab, are used. | content | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:570] [SOURCE: .skilled/crates/bots-tui/src/state.rs:961] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:21] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeBots.tsx:11] | Redesign: VR-08. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/states.rs` and `design/mockups.md` with its packet copy. First check: a fresh status fixture with four bots and an empty activity payload draws three rows and `1 more` and a failed Inbox read draws its own age and never the other's. |
| OX-08 | Source: lazygit. Ours: under 120 columns no detail draws at any height, so 100x30 shows rows over blank space until TX-03's panel. Target: under 120 columns and from 24 body rows, when the list and the card both fit, the card draws at full width one blank row under the last list line. Otherwise nothing changes and TX-03 still opens it. | layout | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283] https://github.com/jesseduffield/lazygit/blob/master/pkg/gui/controllers/helpers/window_arrangement_helper.go#L152-L164 | Redesign: VR-07. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/wide.rs` and `design/mockups.md` with its packet copy. First check: at 100x30 with three Activity groups the card draws under them and at 80x24 no card draws. |
| OX-09 | Source: Orca desktop. Ours: the Activity caption counts groups and rows. Target: it counts what needs a look in Orca's words, `2 need you · 1 working · 1 failed`, drops zero counts and falls back to `N rows` when it does not fit. | content | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:542] [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-row-line.ts:215] | Redesign: VR-06. Key map: unchanged. Licence: MIT. Files: `src/view/panes.rs`, `tests/panes/activity.rs`, `design/mockups.md` with its packet copy and `THIRD_PARTY_NOTICES.md`. First check: on the activity fixture the caption reads `2 need you · 1 working · 1 failed` and at 24 columns it reads `10 rows`. |
| OX-10 | Source: Orca mobile. Ours: every Activity row is one line of name, word and time and only the card tells what a needs-you row asks. Target: a needs-you row draws a second muted line with its question, found by run id, clipped to the list width. Every other row stays one line. When the second lines would push rows out of the window, all rows go back to one line. | layout | Medium | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:740] [SOURCE: .skilled/crates/bots-tui/src/model.rs:100] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemRow.tsx:64] | Redesign: VR-06. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/activity.rs` and `design/mockups.md` with its packet copy. First check: at 140x40 `hello` has `Ship the release?` under it and `nightly-report` has no second line and at 80x24 every row is one line. |
| OX-11 | Source: Orca desktop. Ours: working is a middle dot, scheduled a hollow circle and stopped an en dash. Target: working `◐`, scheduled `◌`, stopped `⊘` and done `✓`, with needs you kept as `!` since it reads without colour. ASCII stays `*`, `o`, `-` and `+` through explicit rows, as the sweep draws an unknown glyph as `?`. TX-07's frames replace `◐` while a run moves. | colour | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/theme.rs:55] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:295] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1] | Redesign: VR-01. Key map: unchanged. Licence: MIT. Files: `src/theme.rs`, `tests/panes.rs`, `README.md` and `THIRD_PARTY_NOTICES.md`. First check: an ASCII frame of the activity fixture holds no `?` and a Mono frame tells working from stopped by glyph. |
| OX-12 | Source: Orca mobile. Ours: on Chat the chosen bot's open question shows only as the global count and as a reply that scrolls away. Target: while the chosen bot has an open Inbox item, one row above the composer reads `! hello asks: Ship the release? · Alt+2 → inbox`, clipped to the composer, from the read every tab makes. | interaction | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1724] [SOURCE: .skilled/crates/bots-tui/src/state.rs:961] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:221] | Redesign: VR-09. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/chat.rs` and `design/chat-mockups.md` with its packet copy. First check: with an open item for `hello` the row draws on the Chat tab and with the item answered it is gone. |
| OX-13 | Source: Codex CLI. Ours: two footer lines hold eight to ten labels on every screen. Target: line 1 drops `[ ] cycle` and `PgUp/PgDn page`, line 2 drops `Ctrl+C exit`. The help panel keeps all three. This changes footer labels the approved map fixes and no binding, so 020.001 proposes it and the operator approves before any build. | footer | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:76] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:186] https://github.com/openai/codex/blob/main/codex-rs/tui/src/bottom_pane/footer.rs#L15-L24 [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:64] | Redesign: VR-05. Key map: changes. Licence: none. Files: `src/keys.rs` once approved, `tests/render_keys.rs` and `design/mockups.md` with its packet copy. First check: at 80x24 line 1 reads `Alt+1..4 tabs · ↑↓ jk select`. |
| OX-14 | Source: Orca desktop. Ours: an operator turn and a reply differ by the arrow in the label. Target: each operator label and body row carries a muted `│` at column 1, replies carry none, so turns read apart in Mono and ASCII. | colour | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1429] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1475] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14] | Redesign: VR-09. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/chat.rs` and `design/chat-mockups.md` with its packet copy. First check: in a Mono frame of the chat fixture every operator row starts with the stripe and no reply row does. |
| OX-15 | Source: Orca desktop. Ours: the Routines card lists twelve fields of one routine under camelCase labels. Target: times read `Today at 00:15` and `Ran yesterday`, a short form such as `in 12m` ends the row, routines order failed first, then soonest, then switched off and the card adds `Next up` with up to five routines by next fire. | content | Medium | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1129] [SOURCE: .skilled/crates/bots-tui/src/model.rs:177] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/bot-upcoming-copy.ts:15] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/bot-upcoming-copy.ts:42] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotUpcomingSection.tsx:1] | Redesign: VR-07. Key map: unchanged. Licence: MIT. Files: `src/view/panes.rs`, `tests/panes/routines.rs`, `design/mockups.md` with its packet copy and `THIRD_PARTY_NOTICES.md`. First check: on the routines fixture `nightly-report`, whose last run failed, sorts first and `Next up` starts with `digest`. |
| OX-16 | Source: Orca desktop. Ours: a bot is a name only. Target: the card title and the bots list show the bot's first letter as a tile: ` H ` on `#b3dbf4` with a black letter in truecolor, `[H]` in Mono and ASCII and at 16 colours. | content | Low | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:785] [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-avatar-fallback.ts:11] [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-avatar-color.ts:6] | Redesign: VR-07. Key map: unchanged. Licence: MIT. Files: `src/theme.rs`, `src/view/panes.rs`, `tests/panes.rs` and `THIRD_PARTY_NOTICES.md`. First check: a bot named `hello` draws `[H]` in a Mono frame and an empty name draws `[?]`. |
| OX-17 | Source: Orca desktop. Ours: the Inbox keeps payload order, though each item carries its options, state and expiry. Target: open items with no options come first as `Permission`, then open questions, then expired. The soonest expiry leads each group. Group headings carry a count. The selection follows the item id, so no row jumps under the cursor. | content | Low | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:917] [SOURCE: .skilled/crates/bots-tui/src/model.rs:131] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedsYouSection.tsx:1] [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/needs-you-fold.ts:17] | Redesign: VR-06. Key map: unchanged. Licence: MIT. Files: `src/view/panes.rs`, `src/state.rs`, `tests/panes/inbox.rs` and `THIRD_PARTY_NOTICES.md`. First check: on the inbox fixture `Ship the release?` leads `Which channel?` and the expired item is last. |
| OX-18 | Source: Orca desktop. Ours: the header shows `index 6d ago` on every screen. Target: the top bar ends `4 bots` and adds the index age only when the status read is stale, which already draws the flag. | header | Low | S | [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:64] [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:88] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:29] | Redesign: VR-03. Key map: unchanged. Licence: none. Files: `src/view/header.rs` and `design/mockups.md` with its packet copy. First check: a fresh status fixture ends `4 bots` and a stale one ends with the flag. |
| OX-19 | Source: Orca desktop. Ours: nothing says which Activity rows changed since the operator last looked. Target: a row whose state or time changed since the tab was last shown draws `•` after its name (`*` in ASCII), held in memory, cleared when the tab is left. | interaction | Low | M | [SOURCE: .skilled/crates/bots-tui/src/state.rs:961] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:55] [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bots/bot-item-groups.ts:81] | Redesign: new. Key map: unchanged. Licence: none. Files: `src/state.rs`, `src/view/panes.rs` and `tests/panes/activity.rs`. First check: a second payload with one changed row marks only that row and leaving and returning clears it. |
| OX-20 | Source: Orca desktop. Ours: first run and empty states carry no art. Target: one mascot, A1, as a 16x8 half-block table baked into the source from Orca's art, drawn on the first-run card and on a wide empty Activity when `COLORTERM` says truecolor and the OX-16 tile everywhere else. | content | Low | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:590] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:295] [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/bot-avatar.ts:7] | Redesign: new. Key map: unchanged. Licence: MIT. Files: a new table in `src/view/`, `src/view/panes.rs`, `tests/panes/first_run.rs` and `THIRD_PARTY_NOTICES.md`. First check: at 140x40 with truecolor the first-run card draws 8 rows of art and with `--ascii`, `NO_COLOR` or `TERM=dumb` it draws none and the frame holds no `?`. |

### Literal part per row

Paths are under `orca-main`. Every row marked MIT keeps the notice: the first commit that lifts adds an Orca section to `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` with the source path, the copyright line and the full `LICENSE` text, the way that file treats a first source. Later rows point back to it.

- OX-01: `Wants your approval`, `src/renderer/src/components/bots/BotHoverNeedsYou.tsx:48`. The card order follows `items/BotItemRow.tsx:322-360`.
- OX-02: `Nothing needs you` at `src/renderer/src/components/bots/items/BotItemsAllClear.tsx:15` and `No items yet` with its body at `items/BotItemsSection.tsx:96-102`.
- OX-03: colour values at `mobile/src/theme/mobile-theme.ts:167`, `169` and `173`.
- OX-04: none.
- OX-05: the line words at `src/shared/bots/bot-row-line.ts:214-220` and the `Idle · next` form at `src/renderer/src/components/bots/BotPanelHeader.tsx:54-85`.
- OX-06: none.
- OX-07: none, the row anatomy is a pattern.
- OX-08: none.
- OX-09: `{{count}} need you` and `{{count}} working`, `src/shared/bots/bot-row-line.ts:215` and `220`.
- OX-10: none, the rule at `mobile/src/bots/items/MobileBotItemRow.tsx:64-70` is a pattern.
- OX-11: ring shapes at `src/renderer/src/components/bots/items/BotItemStatusIcon.tsx:1-4`, as glyphs.
- OX-12: none.
- OX-13: none.
- OX-14: none.
- OX-15: words at `src/renderer/src/components/bots/bot-upcoming-copy.ts:15-25`, `42-67` and `106-121`.
- OX-16: initial rule at `src/shared/bots/bot-avatar-fallback.ts:11-13` and `#b3dbf4` at `src/shared/bots/bot-avatar-color.ts:6`.
- OX-17: the heading word `Permission` at `src/renderer/src/components/bots/BotNeedsYouSection.tsx:119`, order at `src/renderer/src/components/bots/BotNeedsYouSection.tsx:1-3` and the fold at `src/shared/bots/needs-you-fold.ts:4-41`.
- OX-18: none.
- OX-19: none, the unseen rule is a pattern from `src/shared/bots/bot-item-groups.ts:81-88`.
- OX-20: art from `src/shared/bot-mascots/A1.svg` with its rendered twin `A1.webp`.

### Lineage behind each row

| OX | Lineage | Note |
|---|---|---|
| OX-01 | opus OX-01 | Orca needs-you words added in synthesis |
| OX-02 | opus OX-05, luna OX-02, vibe OX-07 | The vibe claim was checked in our source |
| OX-03 | opus OX-11, luna OX-08 | Values measured in synthesis |
| OX-04 | opus OX-04 | buzz opened in synthesis |
| OX-05 | opus OX-03 | Bot line from source, synthesis |
| OX-06 | luna OX-03, vibe OX-03 | Approve guard found in synthesis at `state.rs:3004` |
| OX-07 | luna OX-01 and OX-05, vibe OX-01 | Limited to two reads that stay fresh |
| OX-08 | opus OX-02, vibe OX-05 | vibe's 100-column variant not taken |
| OX-09 | opus OX-06, vibe OX-06 | Words from Orca, synthesis |
| OX-10 | opus OX-09, luna OX-10 | Settled from MobileBotItemRow.tsx:64 |
| OX-11 | vibe F-2-007, synthesis | Shapes opened in source |
| OX-12 | opus OX-07 | |
| OX-13 | opus OX-10 | |
| OX-14 | opus OX-08 | |
| OX-15 | opus OX-12 | Copy from source, synthesis |
| OX-16 | synthesis | From the Orca Bots reading |
| OX-17 | luna OX-04, vibe OX-02 | Kinds from source, synthesis |
| OX-18 | opus OX-14 | |
| OX-19 | opus OX-13, swe OX-04 | Clears on leaving, as Orca does on opening the tab |
| OX-20 | synthesis | Cost measured in this run |

## Answers to the Operator's Complaints

- Layout and empty space: OX-02, OX-04, OX-05, OX-07, OX-08 and OX-10. Good apps put the selected row's content there (claude-squad, gh-dash, lazygit) or the things that wait next (Orca's upcoming and needs-you rows). Both come from reads we already make.
- Header and tab bar: VR-03 already does Orca's line under the active tab. OX-18 drops the index age and OX-09 moves the useful count into the caption.
- Footer and key hints: VR-05 already mutes verbs. OX-13 asks for fewer labels and needs approval from 020.001.
- Colour, borders and framing: OX-03 and OX-11 bring Orca's hues and shapes. OX-14 separates turns. Borders stay on cards only, which VR-07 and VR-10 already do.

## Constraint Check

| Constraint | Result |
|---|---|
| No new dependency | No row adds one. OX-20 bakes its table by hand |
| Key map | Only OX-13 changes labels and it waits for 020.001. OX-06 keeps its keys and adds a guard |
| `NO_COLOR`, `--ascii`, `TERM=dumb` | Every new glyph has a stand-in or is not drawn. OX-11 adds explicit ASCII rows |
| Widths 24, 100 and 140 and 24x8 | OX-04 and OX-08 act from 120 columns and from 24 body rows, OX-06 serves 24x8 |
| Contrast 3 to 1 | `#ea580c` 4.68 and 3.41, `#a16207` 3.39 and 4.72, `#e40014` 3.42 and 4.67, on `#1e1e1e` and `#fafafa`. Indexed 166 is 4.39 and 3.64, 130 is 3.54 and 4.51, 160 is 3.09 and 5.17 |
| Bots start, queue, schedule or answer bots | No row does |

Hues on words: no row colours a word. OX-16's black letter on `#b3dbf4` is a tile and not a word.

## Fit with VR and TX Rows

- VR-01 takes OX-03 and OX-11, VR-03 OX-18, VR-05 OX-13, VR-06 OX-09, OX-10 and OX-17, VR-07 OX-01, OX-04, OX-05, OX-08, OX-15 and OX-16, VR-08 OX-02 and OX-07, VR-09 OX-12 and OX-14, VR-10 OX-06. New rows: OX-19 and OX-20.
- TX-17 owns the dark, light and mono themes. OX-03 touches the `system` palette only. TX-07 owns the moving marker and TX-03 the detail at any width.

## Risks

- Ambiguous-width glyphs: `◐` and `◌` are drawn one column by our width crate. `◐` is ambiguous in the width data, as `·`, `○` and `–` already are, so a terminal set to wide East Asian cells draws it wide.
- OX-03 gives up the user's own yellow for a fixed hue. That is the point for light terminals. It is judgment that operators prefer it and the after shots settle it.
- OX-05, OX-07 and OX-10 join by run id. It is inferred from the activity builder and the fixtures that needs-you rows carry the Inbox item's own id. Confirming it needs a live read.

## Eliminated Alternatives

| Alternative | Why eliminated |
|---|---|
| A fixed 50 to 50 split of list and detail (taskwarrior-tui) | It halves the list on a long payload. OX-04 gives the card the space only when the list does not need it |
| A new overview tab | It changes the approved key map. OX-07 uses the empty Activity body |
| Time-series graphs (btop) and charts in a pulse view (k9s) | Our reads hold no series |
| A header strip of state counts on every tab (agent-deck) | Activity is read only on its tab, so counts would be old on three tabs of four |
| A rotating tip line | The footer already names help and the content has no link to state |
| Ground steps, shadows, radii and selection washes | A cell has no fill that holds on an unknown palette and no curve |
| A conversation rail on Chat | The card and the picker already name the conversations |
| Control-character handling as a new row (vibe OX-04) | False, `printable()` already replaces every control character |
| A copied mobile dock for replies | Three rows at 24x8 cannot hold its reading order |
| A vertical icon rail | It costs a column for no gain at 80 to 100 columns |

## Divergence Map

Breadth, not convergence. The run broadened the frontier and its 0.69 score is a merge of four lineages of unequal trust.

- Frontier at merge: the registry lists 21 nodes. Its stats count the 11 of the two trusted lineages: 10 answered and 1 pruned as a duplicate (`luna:F-3-009`). The partition guard failed: `F-1-002`, `F-1-003` and `F-1-006` had no trusted owner. They were given to vibe, swe and vibe.
- Saturated directions: Orca desktop tokens and chrome (luna), large-screen filler (luna), online terminal apps (opus), Orca traits on a grid (opus), context-repo answer surfaces (opus), VR fit (opus).
- Pivots taken by luna: from desktop look to mobile narrow flows, from filler to read freshness, then to 24x8 approval. Pivots taken by opus: from the app survey to filler content, to Orca traits, to context repos, to VR collisions.
- Pivot failures: swe stopped on quota, vibe on provider errors after nine iterations. No Council artifact exists in this run.
- Remaining frontier: the mobile onboarding screens and the `openhuman-full` tree, which no lineage opened.

| Question | One side | Other side | Settled from source |
|---|---|---|---|
| openhuman licence | swe said MIT | opus, luna and vibe said GPL-3.0 | GPL-3.0, read in `openhuman-main/LICENSE` line 1 |
| Healthy state colour | opus mutes done | VR-01 and Orca's item check use green | Muted. `#147638` is 2.92 on dark and `#10b981` is 2.43 on light, so no Orca green holds on both |
| Row height | luna one line | opus second line when there is room | Second line only for needs you, Orca mobile's own rule at MobileBotItemRow.tsx:64 |
| Empty state place | Orca centres (BotItemsSection.tsx:93) | openhuman and VR-08 top left | Centred from 20 body rows, top left under that |
| Clearing the unseen mark | 2 s dwell (agent-of-empires, aerc) | Orca on opening the tab | On leaving the tab |
| Counts in the header | opus rejects | swe and vibe want them | Counts in the caption of the tab that was read. The Inbox count is VR-03's |
| `src/shared` in the pinned copy | opus says absent | vibe reads it | Present and opened. The opus claim is wrong for this pin |
| Needs you order | vibe says missing | opus and luna treat it as present | Already first in our payload order. Only Failed after Done is a gap and the order is OpenBot's lifted order, so no row |

## Open Questions

- `F-1-002` (Orca mobile) had no trusted lineage. This synthesis opened the mobile theme, item row, item icon, all-clear line, access decision, needs-you answers, automations, bot panel and home rows. Opened after worker notes: the session header and tabs button, the ask and permission cards, the prompt strip, the home feed order and limits, the needs-you group and the item tab empty states. Not opened: onboarding, notification settings and the tab swipe code, read by a worker only.
- `F-1-003` (context repos) had no trusted lineage. Opened: the lines cited in the survey, each `LICENSE` and the worker-noted lines of OpenBot's board and decision card, openhuman's overlay, OpenGhost's ask card and turnstone's prompts. Not opened: OpenGhost's stream view and turnstone's console.
- `F-1-006` (mapping to VR rows) had no trusted lineage. It is answered here from `spec.md` and the crate source. The visual spec's own approval is still Pending.
- Does the operator accept fixed Orca hues over the terminal's own yellow and cyan (OX-03)?
- Should the height for OX-08 be 24 body rows or follow the list's own length?
- 020.001's `design/key-map.md` does not exist in this tree. OX-13 waits for it.
- Is a separate licence held for the mascots outside the repository? The repository names none. The operator should know before OX-20 ships.

## References

- Resource map: `research/resource-map.md` (318 lines, 193 references, 47 marked missing on disk because they carry line suffixes or lineage-local names).
- Lineage reports: `research/lineages/luna`, `opus`, `swe` and `vibe`.
- Registry: `research/findings-registry.json` (344 findings before dedupe, 101 ruled-out directions).
- Orca source: `specs/system-skilled-bots/context/orca-main`, MIT, pin `5c723d9c7a6fa450a5903b1e208f5f2cf89199fe`.
- Redesign: `design/visual-spec.md`, `design/mockups/frames.md` and `spec.md` of 020.009.
- Before shots: `020.008/captures/before/index.md` in the sibling worktree of 020.008. Earlier survey: 016.006 `research/research.md`, TX-01 to TX-28.

## Convergence Report

- Stop reason: converged (the last terminal row of each lineage the runner accepted, luna and opus). swe ended on its quota and vibe on provider 502s after three attempts
- Total iterations: 28 (luna 5, opus 8, swe 6, vibe 9)
- Questions answered: 3 / 6 by a trusted lineage (F-1-001, F-1-004 and F-1-005)
- Remaining questions: 3 (F-1-002, F-1-003 and F-1-006), worked only by lineages the merge does not trust. Open Questions says what this synthesis verified for each
- Last 3 iteration summaries: vibe run 7: online terminal apps (0.91), vibe run 8: ranked rows (0.75), vibe run 9: Orca Look and frames (0.72)
- Convergence threshold: 0.05
- Divergence summary: no divergent pivots recorded
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.

## Orca Direction

Frames of 100 columns by 30 rows in the proposed look, on a smaller data set than the fixtures. Colour is not shown. The `!` and `◐` carry the hues of OX-03. Footer labels follow OX-13, which is not approved, so the approved labels stay until 020.001 says otherwise. Literal Orca parts: `need you` and `working` in the caption, `Wants your approval`, the `Permission` heading, `◐` and the `[H]` tile. `Permission` is Orca's own word for an approval (`BotNeedsYouSection.tsx:117-121`).

### Activity

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                       4 bots 
────────━━━━━━━━━━──────────────────────────────────────────────────────────────────────────────────
 Activity  2 need you · 1 working · 1 failed                                                        
                                                                                                    
 Needs you  2                                                                                       
 ❯ ! hello                 6d ago                                                                   
     Ship the release?                                                                              
   ! digest                6d ago                                                                   
     Which channel?                                                                                 
 Working  1                                                                                         
   ◐ nightly-report        now                                                                      
 Failed  1                                                                                          
   ✗ nightly-report        6d ago                                                                   
                                                                                                    
 ╭─ [H] hello · needs you ────────────────────────────────────────────────────────────────────────╮ 
 │ 1 needs you                                                                                    │ 
 │                                                                                                │ 
 │ Ship the release?                                                                              │ 
 │                                                                                                │ 
 │ when     6d ago, by ada                                                                        │ 
 │ run      20261125T211204Z-7c1e9a40                                                             │ 
 │                                                                                                │ 
 │ Recent                                                                                         │ 
 │ ✓ done      6d ago   run 0b6e5f72                                                              │ 
 │                                                                                                │ 
 │ Enter on Inbox answers it.                                                                     │ 
 ╰────────────────────────────────────────────────────────────────────────────────────────────────╯ 
 1 working · read 0s ago                                      ! 2 pending approvals · Alt+2 → inbox 
 Alt+1..4 tabs · ↑↓ jk select                                                                       
 / commands · ? help · Ctrl+D exit                                                                  
```

### Inbox

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                       4 bots 
─────────────────────━━━━━━━━━━━────────────────────────────────────────────────────────────────────
 Inbox  2 open · 1 expired                                                                          
                                                                                                    
 Permission  1                                                                                      
 ❯ ! hello            6d ago   Ship the release?                                                    
 Questions  1                                                                                       
   ! digest           6d ago   Which channel?                                                       
 Expired  1                                                                                         
     archive          6d ago   Delete the old runs? · expired                                       
                                                                                                    
 Expired items stay listed and cannot be answered.                                                  
                                                                                                    
 ╭─ [H] hello · Permission ───────────────────────────────────────────────────────────────────────╮ 
 │ Wants your approval                                                                            │ 
 │                                                                                                │ 
 │ Ship the release?                                                                              │ 
 │                                                                                                │ 
 │ kind      decision                                                                             │ 
 │ asked     6d ago                                                                               │ 
 │ expires   in 18h                                                                               │ 
 │                                                                                                │ 
 │ Enter answers it.                                                                              │ 
 ╰────────────────────────────────────────────────────────────────────────────────────────────────╯ 
                                                                                                    
                                                                                                    
                                                                                                    
 1 working · read 0s ago                                                                            
 Alt+1..4 tabs · ↑↓ jk select                                                                       
 / commands · ? help · Ctrl+D exit                                                                  
```

### Chat

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                       4 bots 
────────────────────────────────────────────────━━━━━━──────────────────────────────────────────────
 Chat  hello · 4 messages                                                                           
                                                                                                    
 │ ada → hello  21:02                                                                               
 │   what changed on main since yesterday?                                                          
                                                                                                    
 ✓ hello  21:03                                                                                     
     Three merges: the lint fix, the changelog and the CI cache bump.                               
                                                                                                    
 │ ada → hello  21:10                                                                               
 │   then ship it                                                                                   
                                                                                                    
 ! hello  21:12                                                                                     
     needs you: Ship the release?                                                                   
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
 ! hello asks: Ship the release? · Alt+2 → inbox                                                    
 ╭─ hello ────────────────────────────────────────────────────────────────────────────────────────╮ 
 │ ❯ Enter to type                                                                                │ 
 ╰────────────────────────────────────────────────────────────────────────────────────────────────╯ 
                                                                                                    
                                                                                                    
 1 working · read 0s ago                                      ! 2 pending approvals · Alt+2 → inbox 
 Alt+1..4 tabs · ↑↓ scroll · Enter type                                                             
 / commands · ? help · b bot · Ctrl+D exit                                                          
```

At 24x8 nothing of this draws. The floor keeps VR-02's one list row and the borderless approval of OX-06. At 140 columns the card moves beside the list by OX-04 and OX-20 may draw the mascot on the empty Activity.

## Top 12

| Rank | ID | Why |
|---|---|---|
| 1 | OX-01 | Every approval is read before it is answered, at card cost. Orca wording, MIT |
| 2 | OX-02 | Fills the empty screens with the state said once, in the source words |
| 3 | OX-03 | Orca hue values that stay legible on dark and light grounds |
| 4 | OX-04 | Closes the widest hole on a 140 column screen |
| 5 | OX-05 | Puts the bot beside its row, the core of the Orca sidebar |
| 6 | OX-06 | Stops an approval being sent unread at the floor |
| 7 | OX-07 | Uses the two reads that are always fresh to fill an empty Activity |
| 8 | OX-08 | Uses height when width is missing, the operator at 100 columns sees it daily |
| 9 | OX-09 | Says what waits in the caption at one line of code |
| 10 | OX-10 | The question reads in the list, only where Orca shows it |
| 11 | OX-11 | Orca shapes, readable in Mono |
| 12 | OX-12 | One row that brings the question to Chat |

## Rejected

| Pattern | Source | Why rejected |
|---|---|---|
| The Orca name | Orca desktop and mobile | The amendment keeps it out |
| The Orca logo | Orca desktop and mobile | The amendment keeps it out |
| Icons of Slack, GitHub, Linear, Google and other products | Orca connector icons | Third-party marks |
| Geist fonts | `docs/site/THIRD_PARTY_NOTICES.md` | OFL licence and no font on a grid |
| Vendored packages (ripgrep, scowl, shadcn, two-way audio and launch plugins) | Orca `resources/licenses`, `mobile/packages` and `resources/plugins` | Separate licences |
| Bot-to-bot hand-off and group rooms | `hand-to-bot/`, `bot-group-*`, `bot-item-mail-sender.ts`, `bot-activity-handed-agents.ts` | No bot may start, queue, schedule or answer another bot |
| `Run now`, pause, resume and new automation buttons | Orca automations | They start or schedule work from the screen |
| Worker dispatch from a bot page | Orca Bots | The same hard limit |
| Half-block mascots on every list row | Orca sidebar picture | RGB only, 8 rows each and the initial says the same |
| Emoji avatars | `bot-avatar-fallback.ts` | Width differs per terminal and no bot of ours has one |
| Ground steps, shadows, washes and hover states | Orca desktop tokens | No cell equivalent |
| Four-row access decision copy about people | `bot-access-copy.ts` | Our read holds no requester |
| Chat tool-call blocks | Orca `NativeChatToolLine.tsx` | Our transcript has no tool block |
| Orca green for done | `mobile-theme.ts:168` | 2.92 on the dark reference |
| Time-series graphs | btop, k9s | Our reads hold no series |
| A footer cut marker, glyph legend and fold of long messages | vibe, not opened at source | Unverified claim or TX-09 and TX-04 cover it |
| Overlay shell merge, wrap cache and inbox facets | swe | Unverified and no visible change |
| Card as a chat transcript entry | swe OX-12 | OX-12 of this report gives the strip and the transcript stays plain |
| Live preview row in help | swe OX-11 | TX-09 covers help rows |
| Crush and openhuman code | FSL-1.1-MIT and GPL-3.0 | Patterns only |
| A 2 s dwell to clear the unseen mark | agent-of-empires, aerc | OX-19 clears on leaving, which needs no timer |
| Detail card beside the list from 100 columns | vibe OX-05 | Two columns at 100 leave neither readable, OX-08 stacks |
