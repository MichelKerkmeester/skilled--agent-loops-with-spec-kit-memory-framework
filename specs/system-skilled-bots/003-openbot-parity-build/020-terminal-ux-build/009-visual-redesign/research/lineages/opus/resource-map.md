---
title: "Resource Map — Research how the bots-ui terminal app (the bots-tui crate that the bots ui verb opens) should look and behave, and rank the changes, in two parts. Part one: the Orca app (stablyai/orca, MIT), both the desktop app and the mobile app, whose source is at specs/system-skilled-bots/context/orca-main (read-only, pinned at commit 5c723d9c7a6fa450a5903b1e208f5f2cf89199fe). The operator wants the terminal app to look more like Orca. Describe from the source what makes Orca look and feel the way it does: the colour tokens for dark and light, type, spacing, density, borders, radii, the sidebar and worktree list, tabs and panes, status dots and badges, agent state display, empty states, command palette, notifications and unread marks, dialogs and approvals, chat and tool-call rendering, and on mobile the list, session, reply and approval screens and how they work in a narrow space. Read docs/STYLEGUIDE.md, docs/styleguide, docs/reference/plugin-theme-tokens.md, the renderer styles under src/renderer and mobile/src/theme first. Then say how each trait translates to a character grid drawn by ratatui, which do not translate, and what stays readable with no colour. Part two: find further UI and UX improvements from other terminal apps, preferring OpenBot-style ones, meaning terminal apps that run, watch, answer or chat with agents or bots. Study the context repos under specs/system-skilled-bots/context (OpenBot-main above all, then OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main and tinychannels-main) for any terminal interface, chat surface or approval surface, then terminal apps online, such as coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, and dashboard terminal apps that are praised for their look. Name each by source and licence and say what it does better than ours. Our side: start from what is built today, not from what was planned. Read the crate at .skilled/crates/bots-tui (src/view, src/theme.rs, src/state.rs, src/keys.rs, tests, design and README.md), the before screenshots index at specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md, the current redesign at specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md with design/mockups/frames.md and the VR rows in its spec.md, and the sibling children 001 to 007 of 020-terminal-ux-build. The earlier survey at specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md already ranks the TX rows: build on it, cite a TX id when a finding repeats it and do not list that row again. Operator complaints that the result must answer: layout and empty space, header and tab bar, footer and key hints, and colour, borders and framing. On a large terminal with little data the current redesign leaves most of the screen empty, so look hard for what good apps put there. Hard limits for every recommendation: no new dependency in Cargo.toml, no key change outside the approved key map of 020.001 (a needed key change is named as one for that child), NO_COLOR and --ascii and TERM=dumb stay readable, widths 24, 100 and 140 and the 24x8 floor still draw, contrast at least 3 to 1 on dark and light for any coloured word, no Orca name, logo, artwork or wording is copied, code or text lifted from an MIT or Apache-2.0 source is named with its path, and the desktop app, the research skip list of 002 and a browser computer per bot stay out of scope. No recommendation may let a bot start, queue, schedule or answer another bot. The research is read only: write only in your lineage folder, use no sub-agents and no other CLI. In research.md give a section Orca Look with one table whose header row is exactly | Trait | Desktop source | Mobile source | Terminal translation | Keeps without colour |. Give a section Terminal App Survey with one table whose header row is exactly | Source | Terminal UI | Better than ours | Licence | Evidence |, one row per app studied. In Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |, with ids OX-01 upward in rank order of value to the operator against effort, Area one of layout, header, footer, colour, interaction, content, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Source: then Orca desktop, Orca mobile, the context repo or the online app and a full stop, then holds Ours: and Target: in that order. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled for our current behaviour, and for the source pattern either a SOURCE citation of a file and line under specs/system-skilled-bots/context or a URL that starts with https://. Every Plan seed cell starts with Redesign: followed by the VR id it changes or new and a full stop, then Key map: followed by unchanged or changes and a full stop, then Licence: followed by none, MIT or Apache-2.0 and a full stop, then Files: and the files the change touches, then its first acceptance check. End research.md with a section Orca Direction that sketches, in plain text frames of 100 columns, the Activity, Inbox and Chat screens in the proposed look, then a section Top 12 holding one table whose header row is exactly | Rank | ID | Why | with ranks 1 to 12, each naming one OX id, and then a section Rejected holding one table whose header row is exactly | Pattern | Source | Why rejected |."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 55
- **By category**: READMEs=0, Documents=10, Commands=0, Agents=0, Skills=0, Specs=43, Scripts=0, Tests=1, Config=1, Meta=0
- **Missing on disk**: 0
- **Scope**: research convergence output for 009-visual-redesign
- **Generated**: 2026-12-02T15:38:32.135Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/src/model.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/state.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/theme.rs | Cited | OK | Citations=6; Iterations=6 |
| .skilled/crates/bots-tui/src/view/banner.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/view/footer.rs | Cited | OK | Citations=5; Iterations=5 |
| .skilled/crates/bots-tui/src/view/header.rs | Cited | OK | Citations=3; Iterations=3 |
| .skilled/crates/bots-tui/src/view/mod.rs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/crates/bots-tui/src/view/overlay.rs | Cited | OK | Citations=5; Iterations=5 |
| .skilled/crates/bots-tui/src/view/panes.rs | Cited | OK | Citations=8; Iterations=8 |
| .skilled/crates/bots-tui/src/view/tabs.rs | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/ui/InboxListPane.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/buzz-main/desktop/src/features/home/useResizableInboxListWidth.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/hermes-muse-main/ui/page.js | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/components/approvals/inline-approval.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/components/channels/tool-activity.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/components/channels/tool-line.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/app/src/components/decisions/decision-card.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenGhost-main/approval-card.js | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/activity.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/src/components/InboxLine.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-review-rubric.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/docs/styleguide/ux-rules.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/mobile/src/agents/MobileAgentListRows.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/mobile/src/bots/MobileBotRowBadges.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeEmptyState.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/mobile/src/home/tabs/MobileHomeTabEmpty.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatWorkerApproval.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/components/agent/status/AgentStateDot.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/AttentionDot.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedRow.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotNeedsYouSection.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotPanelSection.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/BotSidebarRow.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/messages/rows/NativeChatUserBubble.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatQuestionOption.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/orca-main/src/renderer/src/store/slices/ui/ui-slice-agent-actions.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/rakazo-main/apps/mobile/components/inbox/inbox-chat-preview.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/rakazo-main/docs/approvals.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/src/approvals/mod.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py | Cited | OK | Citations=1; Iterations=1 |

---

## 8. Tests

> Test files, fixtures, and snapshots. Tests take precedence over `Scripts`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/tests/fixtures/payloads/status.json | Cited | OK | Citations=1; Iterations=1 |

---

## 9. Config

> Machine-readable configuration: `.json`, `.jsonc`, `.yaml`, `.yml`, `.toml`, `.env.example`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/Cargo.toml | Cited | OK | Citations=1; Iterations=1 |

---
