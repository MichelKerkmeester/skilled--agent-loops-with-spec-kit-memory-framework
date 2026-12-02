# bots-ui look and behaviour: the opus lineage report

Lineage `opus` of one fan-out run of `/deep:research`: eight iterations on `cli-claude-code` with `claude-opus-5-5`, frontier share F-1-004 and its four children. This report answers the redesign question for this lineage only. The merged report is the fan-out's to write.

## Summary

The redesign of 020.009 (VR-01 to VR-13) fixes the chrome: five bands instead of seven, one top bar with a glyph underline, a quiet palette, no reverse video and docked panels. It does not fill the space it frees. Its own M01 frame at 140x40 still leaves about half the rows blank, the M05 chat frame leaves 12 blank rows over a four-message transcript, and the M09 frame at 100 columns draws no detail at all [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:14].

The sources agree on what goes in that space when there is little data. Orca desktop and mobile, agent-deck, gh-dash, lazygit, yazi and television all give the selected thing a wider, richer card, put it under the list when the screen is narrow and tall, and keep healthy states quiet so the attention marks stand out. bots-ui already holds the data for most of this in memory: the inbox and status reads run on every tab, and the Activity read holds every recent run of every bot [SOURCE: .skilled/crates/bots-tui/src/state.rs:961] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:201].

The ranked list has 14 rows. The first four fill space with what the operator needs next: the whole question and its options in the Inbox card (OX-01), a card under the list on a narrow tall screen (OX-02), the selected bot's recent runs in the Activity card (OX-03), and a list that ends where its text ends so the card can use the rest (OX-04). None of the first nine adds a dependency, a key or a read. One row (OX-10) cuts footer labels and is named as a change for 020.001's key map.

## Research Question and Scope

How should the bots-ui terminal app look and behave, and which changes rank highest for the operator against their effort? Part one is Orca (stablyai/orca, MIT, pinned at commit 5c723d9c7a6fa450a5903b1e208f5f2cf89199fe in `specs/system-skilled-bots/context/orca-main`), desktop and mobile. Part two is other terminal apps, the nine context repos first, then online apps. Our side is the bots-tui crate as built, the redesign's visual spec, frames and VR rows, sibling children 001 to 007 and the TX survey of 016.006.

Fixed limits for every row: no new Cargo dependency, no key change outside 020.001's approved key map unless named as a change for that child, `NO_COLOR`, `--ascii` and `TERM=dumb` stay readable, widths 24, 100 and 140 and the 24x8 floor still draw, every coloured word measures 3:1 on dark and light, no Orca name, logo, artwork or wording copied, the desktop app, the 002 research skip list and a browser computer per bot stay out, and no row lets a bot start, queue, schedule or answer another bot.

## Method

Eight iterations, each recorded through the append gateway and reduced before the next.

| Iteration | Frontier node | What it read | New info ratio |
|---|---|---|---|
| 1 | F-1-004 | agent-deck, claude-squad, agent-of-empires, Codex CLI, gh-dash, opencode, bots-tui geometry | 0.85 |
| 2 | F-1-004 | agent-deck header and preview, lazygit, k9s, aerc, iamb, ccmanager, Codex approval | 0.70 |
| 3 | F-2-005 | bots-tui poll list and payloads, gh-dash defaults, lazygit command log, taskwarrior-tui, atuin | 0.55 |
| 4 | F-2-006 | Orca desktop styleguide, tokens and components | 0.70 |
| 5 | F-2-006 | Orca mobile theme, rows, badges, prompts and empty states | 0.50 |
| 6 | F-2-007 | OpenBot, openhuman-tui, turnstone, OpenGhost, OpenMausBot, buzz, rakazo, hermes-muse, tinychannels | 0.55 |
| 7 | F-2-008 | bots-tui state, panes, overlay, header, footer, fixtures, visual spec, sibling specs | 0.40 |
| 8 | F-2-005 | television, yazi, lazygit, ratatui, k9s, and the citation graph | 0.30 |

Orca was read from source and docs, never run. Online apps were read from raw source files on GitHub and sourcehut at their default branches with curl, no web page rendered. Every claim about our code cites a file and line under `.skilled`. A product name in the tables is a reference, not copied wording.

## What bots-ui Has Today

- Seven bands today, five after VR-02: top bar, rule, body, status, two footer rows. The body is `rows - 5` after the redesign [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:81].
- From 120 columns the list keeps `width - 48` and a detail column takes the rest; below 120 there is no detail [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283].
- Status and inbox are read on every poll, activity and routines only on their own tab, chat only for the chosen bot [SOURCE: .skilled/crates/bots-tui/src/state.rs:970] [SOURCE: .skilled/crates/bots-tui/src/state.rs:975].
- The Inbox card omits the question; the row clips it [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:980] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:961].
- The Activity caption counts groups and rows [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:546].
- The status row's working count comes from the last Activity read [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:99].
- Marker glyphs match openhuman-tui's set one for one (`·` `✓` `✗` `!` `–` `?`) [SOURCE: .skilled/crates/bots-tui/src/theme.rs:55] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/activity.rs:25].

## Orca Look

Prefix for Orca paths below: `specs/system-skilled-bots/context/orca-main/`, shown in full in each citation. `src/shared` is not in the pinned copy, so no claim rests on it.

| Trait | Desktop source | Mobile source | Terminal translation | Keeps without colour |
|---|---|---|---|---|
| Identity: monochrome and quiet, colour kept for state | Neutral greys carry the chrome and hue marks state only [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:5] | The phone shares the desktop's token names [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:69] | Default foreground, the dim modifier and one hue per state glyph, which is DV-19 already | Yes: shape and weight carry every state |
| Dark colour tokens | Background #0a0a0a, card #171717, accent #404040, border white at 7 percent, muted text #acacac [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:459] | Base, subtle border and four text levels [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:9] | Does not translate as fills: the default palette cannot name a one-step lightness change. Text, bold and dim map to the three text levels | Yes, nothing rests on the fills |
| Light colour tokens | Background #fff, accent #f5f5f5, border #e5e5e5, muted text #696969 [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288] | Status colours stepped down to 3:1 or better on white [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:167] | A pinned light theme is 020.005's (TX-17). For the system palette, hue only on glyphs, as DV-19 states | Yes |
| State colours | Agent working yellow-500, question orange-600, destructive #e40014, success #147638 [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:337] | Working #eab308 dark and #a16207 light, done #10b981 [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:70] | Attention yellow on `!`, failure red on `✗`, working on the working glyph, done and the rest muted (OX-11) | Yes: the glyph is the meaning |
| Type scale and rank | 14, 13, 12 and 11 px roles [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:45] | Page title down to badge roles with tabular numerals for meta [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:284] | One cell size: rank is bold, text and dim plus blank rows. Size steps do not translate | Bold and dim survive `NO_COLOR` on most terminals, and blank rows survive everything |
| Spacing and density | Rubric judges density by grouping and alignment before adding controls [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md:28] | Steps 2 to 32 points, 16 point page edge [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:243] | One column margins (DV-16), one blank row between groups, fixed right-aligned meta columns | Yes |
| Borders and radii | Radius 0.625rem and three elevations [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:268] | Control 12, surface 16, floating 24 [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:263] | ratatui's rounded border for cards, `+` corners in ASCII, no shadows; no card inside a card [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md:29] | Yes: the border is drawn in glyphs |
| Sidebar and bot rows | Two lines: picture, name and time, then the newest line; healthy states stay unmarked; working shows once at the row end [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:21] | Title, one preview line and a place line, separator inset to the text column [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:22] | A second muted line under the name when the list fits (OX-09), ages right-aligned in a fixed column | Yes |
| Tabs | A line marks the active tab (`tab-active-indicator`) [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:56] | Bottom tab bar, not read in detail | `━` under the active label, which VR-03 already draws | Yes: a glyph row |
| Status dots and agent states | Shape per state: spinner ring working, check done, question glyph for blocked and waiting, dashed ring for no evidence, red dot failed [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/agent/status/AgentStateDot.tsx:143] | Done and active draw nothing on the row picture [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotRowBadges.tsx:41] | Our marker set already has a shape per state; TX-07's spinner gives working motion | Yes |
| Badges and attention | A small dot, never a tinted row [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/AttentionDot.tsx:1] | One needs-you badge with a count wherever it is counted [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotRowBadges.tsx:58] | `!` glyph and the Inbox `(N)` on its tab, rows stay in text colour | Yes |
| Section headings | Quiet semibold title with a muted count, chevron first [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotPanelSection.tsx:8] | Heading, count and a see-all aside; three rows shown [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:17] | Bold heading and dim count, which VR-06 draws; the fold does not translate without a key (Rejected) | Yes |
| Attention order | Approvals first, then other asks, five rows then a fold [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedsYouSection.tsx:1] | Waiting first, room reserved so nothing jumps [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:41] | Needs you is our first group already; the caption counts it (OX-06) | Yes |
| Empty states | Card with one action and a skip; chat empty is a centred icon, title and line [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:14] | Glyph, title and a line, centred when the tab holds nothing else [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/tabs/MobileHomeTabEmpty.tsx:7] | Centred from 20 body rows, today's top-left lines below that (OX-05) | Yes |
| Command palette | Selected row is a full-width fill mixed from the foreground with an inset ring [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:2268] | Not present | `❯` and a bold name in the docked menu (VR-10); a fill does not translate on an unknown palette | Yes: the mark |
| Notifications and unread | Status bar attention pill [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/status-bar/attention/StatusBarAttentionPill.tsx:26] | Notification settings screen [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/app/notifications.tsx:8] | The status row notice (VR-04) and TX-01's OSC 9 note; an unread dot with a dwell (OX-13) | Yes |
| Dialogs and approvals | Security surface for trust and approval; the first option is primary; a tool prompt reads as a quiet transcript row [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:60] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx:61] | One ask card for every approval, answers as rows of one group [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43] | The docked card of VR-10 with numbered rows; the Inbox card shows the same anatomy read only (OX-01) | Yes |
| Focus against choice | Focus is an outline outside, picked a ring inside [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatQuestionOption.tsx:37] | Not read | `❯` is focus; our overlay picks on Enter, so there is no separate picked state to show | Yes |
| Chat messages | Own message a bordered bubble at most 80 percent wide, reply bare prose with a 46rem measure [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14] | Chat type roles [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:9] | A muted `│` down the operator's rows, replies plain (OX-08) | Yes: a glyph column |
| Tool calls | A tool sentence with its output behind a disclosure [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/tools/lines/NativeChatToolLine.tsx:75] | Not read | Does not apply: our transcript holds messages only (Rejected) | n/a |
| Composer and prompt strip | Shortcut chips as key caps [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/ui/ShortcutKeyCombo.tsx:5] | A collapsed prompt becomes one line above the composer; the oldest open prompt shows with the count behind it [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19] | One ask row above the composer for the chosen bot (OX-07); key text in the default colour, verbs dim (VR-05) | Yes |
| Copy and in-flight feedback | Copy must not overclaim; feedback by duration, nothing under 100 ms, a spinner to 3 s, stage labels after [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:72] | Not read | Ages next to counts that may be old; TX-07's spinner and the elapsed send label | Yes |
| Mobile list in a narrow space | n/a | Three active rows, a count and see-all; one badge per row [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:69] | At 24 columns: name and marker only, the caption drops counts (VR-06, M10) | Yes |
| Mobile reply and approval in a narrow space | n/a | Answers stacked as rows, the request in code style [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43] | The docked overlay wraps options to the body width already [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:208] | Yes |

## Terminal App Survey

| Source | Terminal UI | Better than ours | Licence | Evidence |
|---|---|---|---|---|
| OpenBot-main (context) | None; app screens studied | Answer cards are rows with a line saying what each does, the first picked, one submit named for it; an answered card folds to one line; tool calls fold into one line that never hides a question | MIT | [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/decisions/decision-card.tsx:39] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/channels/tool-activity.tsx:87] |
| openhuman-main (context) | ratatui app openhuman-tui | Same 24x8 floor and markers as ours with four chrome rows; a pending approval sits as one row right above the composer; light palette with darkened hues | GPL-3.0, pattern only | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:26] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:222] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:50] |
| turnstone-main (context) | Line CLI with tabs | Six distinct state glyphs per tab; a one-line roll of busy background tabs before each prompt; risk and intent under an approval preview | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:621] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:809] |
| OpenGhost-main (context) | None, Electron | An approval leads with the step's purpose in plain words, then effect, place and the command one step away, at most three places | MIT | [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:4] |
| OpenMausBot-main (context) | None | An inbox line says who it is from and which conversation, with the way back | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/src/components/InboxLine.tsx:41] |
| buzz-main (context) | None | Inbox goes one column under 600 px; each filter has its own empty line; unread dot, count and right-aligned time | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/useResizableInboxListWidth.ts:3] [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/ui/InboxListPane.tsx:434] |
| rakazo-main (context) | None | Approval cards never block the chat; inbox preview shows up to eight lines of the last message | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/approvals.md:38] [SOURCE: specs/system-skilled-bots/context/rakazo-main/apps/mobile/components/inbox/inbox-chat-preview.tsx:22] |
| hermes-muse-main (context) | None, web page | A health card above the lists, border by worst level; empty states give title, what fills the list and an action | MIT | [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/ui/page.js:74] [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/ui/page.js:372] |
| tinychannels-main (context) | None | An approval as four chat lines: tool, action, reply words | GPL-3.0, pattern only | [SOURCE: specs/system-skilled-bots/context/tinychannels-main/src/approvals/mod.rs:22] |
| agent-deck | Go, Bubble Tea | Layout modes at 50 and 80 columns; header state counts that collapse; empty states tiered by width and height; preview in titled sections with an info card | MIT | https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home.go#L191-L202 and https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_preview.go#L665-L745 |
| claude-squad | Go, Bubble Tea | Live preview of the selected session fills the rest; full-width selection band | AGPL-3.0, pattern only | https://github.com/smtg-ai/claude-squad/blob/main/ui/preview.go#L53-L75 |
| agent-of-empires | Rust, ratatui | Unread dot cleared after a 2 s dwell; contrast check of status colour on the selection; right-edge age column; the last prompt above the status bar | MIT | https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/icons.rs#L4-L7 and https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/render.rs#L786-L813 |
| Codex CLI | Rust, ratatui | One footer row that is instruction or context, never both; no yellow unless the background is known dark; approval as a list with sentence options | Apache-2.0 | https://github.com/openai/codex/blob/main/codex-rs/tui/src/bottom_pane/footer.rs#L15-L24 and https://github.com/openai/codex/blob/main/codex-rs/tui/src/style.rs#L33-L80 |
| opencode | TypeScript TUI | Empty home centres a 75-column composer; permission and composer framed by a left stripe | MIT | https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/home.tsx#L84-L111 and https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/session/permission.tsx#L505-L515 |
| gh-dash | Go, Bubble Tea | Preview at 45 percent width, or under the list at 40 percent height when narrow; a centred line when nothing is selected | MIT | https://github.com/dlvhdr/gh-dash/blob/main/internal/tui/components/sidebar/sidebar.go#L79-L89 |
| lazygit | Go, gocui | Portrait mode on its own when narrow and tall; a command log with a tip under the main view | MIT | https://github.com/jesseduffield/lazygit/blob/master/pkg/gui/controllers/helpers/window_arrangement_helper.go#L152-L164 |
| k9s | Go, tview | Header in three columns, crumbs and one flash line at the bottom; a pulse view of summary tiles | Apache-2.0 | https://github.com/derailed/k9s/blob/master/internal/view/app.go#L166-L180 and https://github.com/derailed/k9s/blob/master/internal/view/pulse.go#L83 |
| aerc | Go | Read mark only after a set dwell in the split; unread counts in the tab title; a split pane with its own empty line | MIT | https://git.sr.ht/~rjarry/aerc/blob/master/doc/aerc-config.5.scd#L371-L380 |
| iamb | Rust, ratatui | Unread graded by kind and sortable into its own section | Apache-2.0 | https://github.com/ulyssa/iamb/blob/main/src/windows/mod.rs#L51-L64 |
| ccmanager | TypeScript, Ink | Filled, half and hollow circles for busy, waiting and idle | MIT | https://github.com/kbwo/ccmanager/blob/main/src/constants/statusIcons.ts#L3-L14 |
| taskwarrior-tui | Rust, ratatui | Report and detail split 50 to 50 by height | MIT | https://github.com/kdheepak/taskwarrior-tui/blob/main/src/app.rs#L697-L711 |
| atuin | Rust, ratatui | Preview as tall as its text up to a maximum; compact layouts by size | MIT | https://github.com/atuinsh/atuin/blob/main/crates/atuin/src/command/client/search/interactive.rs#L873-L935 |
| gemini-cli | TypeScript, Ink | Footer drops columns by a width budget; numbered tips on an empty start | Apache-2.0 | https://github.com/google-gemini/gemini-cli/blob/main/packages/cli/src/ui/components/Tips.tsx#L16-L39 |
| television | Rust, ratatui | Results and preview split by a set percentage, landscape or portrait | MIT | https://github.com/alexpasmantier/television/blob/main/television/screen/layout.rs#L268-L299 |
| yazi | Rust, ratatui | Column ratio 1 to 4 to 3, so the preview gets three eighths of the width | MIT | https://github.com/sxyazi/yazi/blob/main/yazi-config/preset/yazi-default.toml#L7 |

## Recommendations

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
|---|---|---|---|---|---|---|
| OX-01 | Source: Orca desktop, also OpenBot-main and Orca mobile. Ours: the Inbox card lists id, bot, kind, state, times and options and leaves the question out, while the row clips it, so a long question reads whole only after Enter opens the overlay. Target: the card leads with the whole question wrapped in bold text, then the options as numbered rows, then grant, asked and expires with human labels, then the line that says what Enter does; read only, the overlay still answers. | content | High | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:980] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:961] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx:61] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/decisions/decision-card.tsx:39] | Redesign: VR-07. Key map: unchanged. Licence: none. Files: `.skilled/crates/bots-tui/src/view/panes.rs`, `tests/panes/inbox.rs`, `design/mockups.md` with its packet copy. First check: at 140x40 on the inbox fixture the card of `digest` holds `Which channel?` and the rows `1. email` and `2. chat`. |
| OX-02 | Source: lazygit, also gh-dash, television and Orca mobile. Ours: below 120 columns no detail draws at any height, so the 100x30 frame M09 shows rows over blank space and the detail waits on 020.004's `d` panel (TX-03). Target: below 120 columns, when the body has 24 rows or more and the list lines plus the card fit, the card draws under the list at full width inside the margins, top-aligned one blank row below the last list line; otherwise nothing changes and TX-03's panel still opens on `d`. | layout | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283] https://github.com/jesseduffield/lazygit/blob/master/pkg/gui/controllers/helpers/window_arrangement_helper.go#L152-L164 https://github.com/alexpasmantier/television/blob/main/television/screen/layout.rs#L268-L299 | Redesign: VR-07. Key map: unchanged, and while the stacked card shows `d` draws nothing new, the rule PD-6 already sets from 120 columns. Licence: none. Files: `src/view/panes.rs`, `tests/panes/wide.rs`, `design/mockups.md` with its packet copy. First check: at 100x30 with three Activity rows the card's top border is on the second row under the last list line, and at 100x20 no card draws. |
| OX-03 | Source: Orca desktop, also agent-deck. Ours: the Activity card shows one row's state, time, actor, identity and run, while the same bot's other rows sit in other groups. Target: under the fields a bold `Recent` heading and up to five rows of the same bot from every group, newest first, each its marker, state word, age and short run id; for a needs-you row an `asks` line with the bot's open question from the inbox read. | content | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:780] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:201] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:21] https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_preview.go#L665-L745 | Redesign: VR-07. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/activity.rs`, `design/mockups.md` with its packet copy. First check: on the activity fixture the card of `nightly-report` lists its working, scheduled, failed and recurring rows under `Recent`, newest first. |
| OX-04 | Source: yazi, also gh-dash and Orca desktop. Ours: from 120 columns the list keeps `width - 48` whatever it holds, so at 140 the rows end near column 35 and about 55 blank columns lie between them and the card. Target: the list ends two columns after its widest drawn line, never narrower than 56 columns and never wider than today, and the card takes the rest to the right margin, so rows and card read as one block and the card has room for OX-01 and OX-03. | layout | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:39] https://github.com/sxyazi/yazi/blob/main/yazi-config/preset/yazi-default.toml#L7 [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/store/slices/ui/ui-slice-agent-actions.ts:62] | Redesign: VR-07. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/wide.rs`, `design/mockups.md` with its packet copy. First check: at 140x40 on the activity fixture the card's left border is at column 57 and its right border at column 138. |
| OX-05 | Source: Orca mobile, also agent-deck and openhuman-main. Ours: an empty pane draws its lines at the top left, so on 140x40 two rows of 35 hold text. Target: from 20 body rows the state's first line in bold text and its other lines muted sit centred across the body starting a third of the way down, the command on its own line; under 20 rows today's lines stay; the chat pane with no messages does the same above the composer. | content | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:570] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1222] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/tabs/MobileHomeTabEmpty.tsx:7] https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_frame.go#L1208-L1256 | Redesign: VR-08. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/states.rs`, `design/mockups.md` with its packet copy. First check: at 140x40 the empty Inbox's first line is on body row 12 and centred within one column, and at 80x24 it stays on body row 3. |
| OX-06 | Source: agent-deck, also Orca mobile. Ours: the Activity caption counts groups and rows, `7 groups · 10 rows`, which says nothing about what waits. Target: the caption counts what needs a look, `2 need you · 1 working · 1 failed`, drops zero counts and falls back to `N rows` when the counts do not fit; group headings keep their own counts. | content | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:546] https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_frame.go#L728-L790 [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:69] | Redesign: VR-06. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/activity.rs`, `design/mockups.md` with its packet copy. First check: on the activity fixture the caption reads `Activity  2 need you · 1 working · 1 failed` at 140 columns and `Activity` alone at 24. |
| OX-07 | Source: openhuman-main, also Orca mobile. Ours: on Chat the chosen bot's open ask shows only as the global count in the status row and as a `needs you:` reply that scrolls away. Target: while the chosen bot has an open inbox item, one row above the composer reads `! hello asks: Ship the release? · Alt+2 → inbox`, `!` in bold attention and the words in text, clipped to the composer width, from the inbox read every tab already makes. | interaction | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1724] [SOURCE: .skilled/crates/bots-tui/src/state.rs:970] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:222] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx:19] | Redesign: VR-09. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/chat.rs`, `design/chat-mockups.md` with its packet copy. First check: with the inbox fixture and `hello` chosen at 100x30 the row above the composer's top border holds `hello asks: Ship the release?`, and with no open item that row belongs to the transcript. |
| OX-08 | Source: Orca desktop, also opencode. Ours: the operator's turn and the bot's reply differ only by `→` in the label and a marker, and both bodies start at column 5. Target: the operator's label and body rows carry a muted `│` at column 1, drawn as the vertical-bar stand-in under ASCII, replies keep their marker header and plain body, so turns read apart in Mono and in ASCII. | colour | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1420] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1475] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx:14] https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/session/permission.tsx#L505-L515 | Redesign: VR-09. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/chat.rs`, `design/chat-mockups.md` with its packet copy. First check: in a Mono frame of the chat fixture every operator row starts with the stripe glyph and no reply row does. |
| OX-09 | Source: Orca desktop, also OpenBot-main. Ours: one line per Activity row with name and age, while each row also holds its actor, run id and schedule. Target: when every row fits twice over in the window, each row draws a muted second line `by ada · run 7c1e9a40` or its schedule under the name, and the list returns to one line per row as soon as two would push rows out of the window. | layout | Medium | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:740] [SOURCE: .skilled/crates/bots-tui/src/model.rs:100] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:21] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx:9] | Redesign: VR-06. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/activity.rs`, `design/mockups.md` with its packet copy. First check: at 140x40 on the activity fixture each row has its second line, and at 80x24 every row is one line. |
| OX-10 | Source: Codex CLI, also Orca desktop. Ours: two footer rows of eight to ten labels each sit under the status row on every screen. Target: line 1 drops `[ ] cycle` and `PgUp/PgDn page`, line 2 drops `Ctrl+C exit`, and the help panel keeps all three; this cuts labels the approved key map fixes, so 020.001 proposes it and the operator approves it before any build. | footer | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:76] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:186] https://github.com/openai/codex/blob/main/codex-rs/tui/src/bottom_pane/footer.rs#L15-L24 [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:64] | Redesign: VR-05. Key map: changes the footer labels only, no binding, for the key-map child 001 of 020 to propose. Licence: none. Files: `src/keys.rs` once approved, `tests/render_keys.rs`, `design/mockups.md` with its packet copy. First check: at 80x24 line 1 reads `Alt+1..4 tabs · ↑↓ jk select` and the help panel still lists `[ ]`, `PgUp/PgDn` and `Ctrl+C`. |
| OX-11 | Source: Orca desktop, also Orca mobile. Ours: the redesign draws the done `✓` in green, a hue on a healthy state. Target: done draws in the muted style like the other quiet states, so hue stays on needs you, working and failed; the check's shape still tells done from stopped. | colour | Low | S | [SOURCE: .skilled/crates/bots-tui/src/theme.rs:240] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:29] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotRowBadges.tsx:41] | Redesign: VR-01. Key map: unchanged. Licence: none. Files: `src/theme.rs`, `design/mockups.md` with its packet copy. First check: `Theme::state_style` for done carries no foreground colour and the dim modifier. |
| OX-12 | Source: Orca desktop. Ours: the Routines card lists twelve fields of one routine under camelCase labels and nothing of the others, though every routine's next fire is in the read. Target: under the selected routine's fields the card adds `Next up`, every routine sorted by next fire with `in 2h` ages, a failed last outcome marked `✗`, at most five rows. | content | Low | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1095] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1104] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotUpcomingSection.tsx:1] | Redesign: VR-07. Key map: unchanged. Licence: none. Files: `src/view/panes.rs`, `tests/panes/routines.rs`, `design/mockups.md` with its packet copy. First check: on the routines fixture the card lists `digest` before `nightly-report` and marks `nightly-report` with `✗`. |
| OX-13 | Source: agent-of-empires, also aerc and buzz-main. Ours: nothing says which Activity rows changed since the operator last looked. Target: a row whose state or time changed since the Activity tab was last shown draws `•` after its name (ASCII `*`), cleared once the row stays selected for two seconds or the tab is left; held in memory only, never written. | interaction | Low | M | [SOURCE: .skilled/crates/bots-tui/src/state.rs:961] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:55] https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/icons.rs#L4-L7 https://git.sr.ht/~rjarry/aerc/blob/master/doc/aerc-config.5.scd#L371-L380 | Redesign: new. Key map: unchanged. Licence: none. Files: `src/state.rs`, `src/view/panes.rs`, `tests/panes/activity.rs`. First check: a second activity payload with one changed row marks only that row, and two seconds of selection clear it. |
| OX-14 | Source: Orca desktop, also Orca mobile. Ours: the top bar's right side shows `4 bots · index 6d ago` on every screen, an age that says nothing while the index is fresh. Target: the right side shows `4 bots` and adds the index age only when the stale flag is up, which already replaces it with the flag; healthy states stay unmarked. | header | Low | S | [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:64] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx:29] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotRowBadges.tsx:41] | Redesign: VR-03. Key map: unchanged. Licence: none. Files: `src/view/header.rs`, `tests/panes.rs`, `design/mockups.md` with its packet copy. First check: with a fresh status fixture the top bar ends `4 bots`, and with `stale: true` it ends with the stale flag. |

## Answers to the Operator's Complaints

- **Layout and empty space.** The redesign frees two rows and drops the full-height rule, but a large terminal with little data still shows half a screen of nothing. OX-04 moves the card next to the rows, OX-01, OX-03 and OX-12 give the card content the reads already hold, OX-02 brings a card to 100 columns, OX-05 centres the empty states and OX-09 lets a short list use two lines per row.
- **Header and tab bar.** VR-03's single bar and `━` underline match Orca's tab indicator and need no more. OX-14 removes the one piece of noise left; header state counts across tabs are rejected because only status and inbox are fresh off their tab.
- **Footer and key hints.** VR-05's key and verb styling is the most a footer can change without the key map. OX-10 is the cut, named as 020.001's to propose.
- **Colour, borders and framing.** VR-01's palette and DV-19 already follow Orca's monochrome rule. OX-11 completes it, OX-08 frames operator turns with a stripe instead of a box, and the Rejected table keeps fills and nested cards out.

## Fit With the VR Rows and Siblings

- VR-07 is the row most of this list lands in (OX-01, OX-02, OX-03, OX-04, OX-12). Its test `vr_07_detail_card_is_as_tall_as_its_fields` stays true for the field block; the sections under it add height that tests must state.
- VR-06 takes OX-06 and OX-09, VR-08 takes OX-05, VR-09 takes OX-07 and OX-08, VR-01 OX-11, VR-03 OX-14, VR-05 OX-10.
- TX-03 (020.004) and OX-02 meet at the same widths: `d` keeps its binding and the PD-6 no-op rule widens to the stacked case. TX-07 (020.002) owns the working glyph's motion; OX-11 only quiets done. TX-17 (020.005) owns pinned themes and the light-terminal hues.
- No row adds a read. OX-03's `asks` line and OX-07 use the inbox read, which runs on every tab; OX-03's runs come from the Activity read on its own tab; OX-12 from the Routines read on its own tab.

## Risks

- OX-04 moves the card with the data: a long Inbox question widens the list up to today's width. The cap keeps the worst case as today.
- OX-09 changes how many rows fit, so the window and selection math must count display lines, as the Routines pane already does with four lines per routine.
- OX-13 adds state that can mislead after a restart; holding it only in memory keeps it honest by forgetting.
- OX-10 cannot build until 020.001's approval line reads Met for it.

## Eliminated Alternatives

| Alternative | Why eliminated |
|---|---|
| A fixed 50 to 50 split of list and detail (taskwarrior-tui) | Halves the list on a long payload; OX-04's content-driven measure gives the card the space only when the list does not need it |
| A conversation rail on Chat at 120 columns and wider | The Chat detail card already names the conversation and the picker lists the bots; a rail would duplicate the picker without a key |
| A header strip of state counts on every tab (agent-deck) | Activity is read only on its tab, so the counts would be old on three tabs of four |
| Stats or system load under an empty pane (agent-deck) | Our reads hold no machine stats, and the operator's question is about bots |
| An "answer next" card on the Activity tab when nothing is selected | Selection always holds a row when rows exist, and the needs-you group is already first |
| Right-aligned ages at the far list edge at 140 columns | With a wide list it opens a gap between name and age; OX-04 narrows the list instead |

## Divergence Map

| Question | One side | Other side | This report |
|---|---|---|---|
| Colour on a terminal of unknown background | Codex refuses yellow unless the background is known dark | openhuman-tui and our system palette keep yellow on glyphs | Hue on glyphs only (DV-19); pinned themes are TX-17's |
| Where the detail goes when narrow | agent-deck under the list from 50 to 79 columns | lazygit and television by aspect, gh-dash by width | By height and fit: OX-02 stacks from 24 body rows when it fits |
| Preview share of the width | yazi three eighths, gh-dash 45 percent, taskwarrior-tui half | Orca a fixed 280 px sidebar | Content-driven list measure, card takes the rest (OX-04) |
| Unread clearing | agent-of-empires after 2 s selected | aerc after a configured delay; buzz on open | 2 s dwell or leaving the tab (OX-13) |
| Empty state placement | Orca mobile, gh-dash and agent-deck centre it | openhuman-tui and VR-08 put it top left, indented | Centred from 20 body rows, top left below that (OX-05) |
| Healthy states | Orca draws nothing for done and active | agent-deck and Codex give each state a hue | Done muted (OX-11); working keeps its hue for motion |

## Open Questions

- Should OX-02's height threshold be 24 body rows or follow the list's own length only? The first check states 24; the operator may prefer a lower bar.
- Does the operator want OX-10's label cut at all widths, or only at 100 columns and wider? This changes what 020.001 proposes.
- Should the Activity card's `asks` line (OX-03) show the whole question or one clipped line, given OX-01 shows it whole on Inbox?

## Convergence Report

- Stop reason: converged, `all_questions_answered`, at iteration 8 of 10, with the frontier share drained (F-1-004, F-2-005, F-2-006, F-2-007 and F-2-008 answered).
- New info ratios: 0.85, 0.70, 0.55, 0.70, 0.50, 0.55, 0.40, 0.30.
- Iteration 7's stop candidate was blocked by the source-diversity guard: iterations 1 to 7 had declared FINDING nodes in their graph events, which stops the graph upsert from deriving SOURCE nodes and CITES edges. Iteration 8 recorded those links with the derivation's own ids, added second sources for the layout answers, and the guard passed.
- Iterations 4 and 5 recorded F-1-004's question text as their key question by a tool default while working F-2-006; iteration 5 answered F-2-006 by its exact text.
- Scope: iteration 1 wrote and removed one curl output file under `/tmp`, outside the lineage, recorded there under SCOPE VIOLATIONS. Every other file this lineage wrote is inside its directory.
- Skipped by the dispatch contract, because they write outside the lineage: the spec.md write-back, validate.sh, the memory save and git staging.

## Orca Direction

Three screens at 100x30 in the proposed look, on a smaller data set than M01: three Activity groups instead of seven. The Activity frame shows OX-02 (card under the list below 120 columns), OX-03, OX-06, OX-09 and OX-14; the Inbox frame shows OX-01 with the notice hidden on its own tab as VR-04 sets; the Chat frame shows OX-07 and OX-08. Labels and key lines are the approved key map's, unchanged.

### Activity

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                       4 bots 
────────━━━━━━━━━━──────────────────────────────────────────────────────────────────────────────────
 Activity  2 need you · 1 working · 1 failed                                                        
                                                                                                    
 Needs you  2                                                                                       
 ❯ ! hello                 6d ago                                                                   
     by ada · run 7c1e9a40                                                                          
   ! digest                6d ago                                                                   
     by ada · run 3f9d2b11                                                                          
 Working  1                                                                                         
   · nightly-report        now                                                                      
     by ada · run a4b8c2d0                                                                          
 Failed  1                                                                                          
   ✗ nightly-report        6d ago                                                                   
     by ada · run 9e1f0a77                                                                          
                                                                                                    
 ╭─ hello · needs you ────────────────────────────────────────────────────────────────────────────╮ 
 │ asks      Ship the release?                                                                    │ 
 │ when      6d ago, by ada                                                                       │ 
 │ run       20261125T211204Z-7c1e9a40                                                            │ 
 │                                                                                                │ 
 │ Recent                                                                                         │ 
 │ ! needs you    6d ago   run 7c1e9a40                                                           │ 
 │ ✓ done         7d ago   run 1c0d9e2f                                                           │ 
 │                                                                                                │ 
 │ Enter opens its question on Inbox.                                                             │ 
 ╰────────────────────────────────────────────────────────────────────────────────────────────────╯ 
 1 working · read 0s ago                                      ! 2 pending approvals · Alt+2 → inbox 
 Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page                                          
 / commands · ? help · Ctrl+C exit · Ctrl+D exit                                                    
```

### Inbox

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                       4 bots 
─────────────────────━━━━━━━────────────────────────────────────────────────────────────────────────
 Inbox  2 open · 1 expired                                                                          
                                                                                                    
   ! hello            6d ago   Ship the release?                                                    
 ❯ ! digest           6d ago   Which channel?                                                       
     archive          6d ago   Delete the old runs? · expired                                       
                                                                                                    
   Expired items stay listed and cannot be answered.                                                
                                                                                                    
 ╭─ digest asks · open ───────────────────────────────────────────────────────────────────────────╮ 
 │ Which channel?                                                                                 │ 
 │                                                                                                │ 
 │ 1. email                                                                                       │ 
 │ 2. chat                                                                                        │ 
 │                                                                                                │ 
 │ grant     kind other · rung bot                                                                │ 
 │ asked     6d ago                                                                               │ 
 │ expires   in 18h                                                                               │ 
 │                                                                                                │ 
 │ Enter answers it.                                                                              │ 
 ╰────────────────────────────────────────────────────────────────────────────────────────────────╯ 
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
 1 working · read 0s ago                                                                            
 Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page                                          
 / commands · ? help · Ctrl+C exit · Ctrl+D exit                                                    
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
 read 0s ago                                                  ! 2 pending approvals · Alt+2 → inbox 
 Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type                                
 / commands · ? help · b bot · Ctrl+C exit · Ctrl+D exit                                            
```

## Top 12

| Rank | ID | Why |
|---|---|---|
| 1 | OX-01 | The question the operator must answer is missing from the card; one small change, no read |
| 2 | OX-02 | Brings a detail to the tested 100-column width with no key |
| 3 | OX-03 | Fills the card with the bot's history the Activity read already holds |
| 4 | OX-04 | Removes the blank band between rows and card on a wide screen |
| 5 | OX-05 | Turns a top-left note on a large empty screen into a readable page |
| 6 | OX-06 | Makes the caption say what waits instead of counting groups |
| 7 | OX-07 | Puts the chosen bot's ask where the operator types |
| 8 | OX-08 | Tells turns apart without colour, one glyph column |
| 9 | OX-09 | Uses empty rows on a short list for who and which run |
| 10 | OX-10 | The footer cut the operator asked for, gated on 020.001 |
| 11 | OX-11 | Finishes the quiet palette: hue only where action waits |
| 12 | OX-12 | Shows what fires next without visiting each routine |

## Rejected

| Pattern | Source | Why rejected |
|---|---|---|
| Full-width filled selection band | claude-squad, Orca desktop palette | DV-05 chose `❯` with no reverse video; a fill needs a lightness the default palette cannot name |
| Raised surface fills and cards in cards | Orca tokens, opencode sidebar | No reliable lightness step on an unknown palette; Orca's own rubric warns against nested cards |
| Five rows then a fold | Orca desktop Needs you, Orca mobile Active | Opening the fold needs a key, and hidden rows break `j` and `k` |
| Tool-call disclosure lines | OpenBot-main, Orca desktop, openhuman-main | Our transcript holds messages only; bots run headless and record no tool events in it |
| Header state counts on every tab | agent-deck | Activity is read only on its tab, so the counts would be old elsewhere |
| Digit keys that pick an answer row | OpenBot-main decision card, openhuman-main | A key change outside the approved map; the overlay already moves with `j`, `k` and `Enter` |
| Risk and confidence lines under an approval | turnstone-main | We have no risk model, so the line would claim what nothing measured |
| Logo art in the header | k9s | Costs rows, and no brand art is to be added or copied |
| Centred composer on an empty home | opencode | Chat needs a chosen bot first and the approved composer sits at the bottom |
| Live preview of an agent's terminal | claude-squad | Bots run headless; there is no pane output to show |
| An assistant answering for the operator | OpenMausBot-main | Would let a bot answer on someone's behalf, which the limits forbid for bots |
| Mouse buttons in the top bar | openhuman-main | Mouse input is TX-26's, behind its flag |
| Swipe actions, haptics, floating buttons | Orca mobile, rakazo-main | No terminal equivalent |
