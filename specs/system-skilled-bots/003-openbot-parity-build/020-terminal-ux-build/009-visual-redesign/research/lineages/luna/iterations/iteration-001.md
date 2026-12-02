# Iteration 1: Orca desktop visual language

## Focus
Frontier node F-1-001 (depth 1, scope specs/system-skilled-bots/context/orca-main/docs, specs/system-skilled-bots/context/orca-main/src/renderer): What makes the Orca desktop app look the way it does: its dark and light colour tokens, type, spacing, density, borders, radii, sidebar and worktree list, tabs and panes, status dots, badges, agent states, empty states, command palette, dialogs and chat rendering, and how does each trait translate to a ratatui character grid with and without colour?

## Actions Taken
- Read the Orca style guide, theme-token reference, native-chat guidance, renderer CSS and the relevant sidebar, tab-strip, empty-state, palette, approval and tool-line components.
- Confirmed the source checkout's declared licence is MIT and recorded the concrete source patterns below.
- Read lineage config, state and strategy before focus selection; `steer.md` was absent. The frontier block allowed up to three child proposals.

## Findings
1. Orca's palette is role based: canvas, cards, popovers, inputs, accents, borders, focus rings, sidebar surfaces, tabs and chat each have separate semantic tokens. The style guide pairs each surface with its foreground and reserves accent for hover/active rows; this maps cleanly to named Ratatui styles instead of scattered colour literals. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:23-39] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:7-59]
2. Light mode uses a white canvas and cards, near-black text, #f5f5f5 quiet fills, #696969 muted text and #e5e5e5 hairlines; dark mode uses #0a0a0a canvas, #1e1e1e editor, #171717 panels, #f0f0f0 foreground, #acacac muted text and #404040 accent. A terminal can preserve the stepped surface hierarchy with a small light/dark palette and border weight, while NO_COLOR falls back to labels and box hierarchy. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288-333] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:459-499] [INFERENCE: based on the role-separated tokens and the terminal's character-cell rendering model]
3. Typography uses Geist for prose and a mono face for paths, code and literal values. The shared scale is 14px default, 13px for sidebar/dense rows, 12px supporting text and 11px metadata; native chat has 13px prose, 12px code, 11px captions and 10px badges, on a 4px spacing step. The app header and tab row are 36px and 32px, and the base radius is 0.625rem. For a terminal, preserve the relative hierarchy and compact row cadence rather than trying to emulate pixel sizes. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:41-47] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:5-20] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:257-268]
4. Borders and depth are deliberately restrained: hairline borders are default, embedded cards may use a subtle shadow, and only floating surfaces use the strongest elevation; buttons/inputs, cards and badges use medium, large and pill radii respectively. Split dividers are explicitly tuned to at least 3:1 in both schemes. Ratatui cannot reproduce blur, shadows or rounded corners, so use spacing, one-line frames, focus brackets and clear pane separators; keep contrast requirements on text even when coloured fills are absent. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:50-53] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:402-405] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:559-563] [INFERENCE: CSS radius/elevation effects have no direct character-grid equivalent]
5. The left workspace sidebar is a distinct, slightly lifted surface with its own border, selection and focus tokens. Section headings are compact 32px rows with fold/reorder affordances; the worktree area scrolls independently, and an empty filtered list offers a direct Clear Filters action. A sparse terminal view should retain a stable rail and section structure, but avoid filling it with decorative blank cards. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:362-376] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/SidebarSectionHeader.tsx:35-65] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/SidebarContentViewport.tsx:4-17] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/worktree-list/listing/EmptyState.tsx:25-49]
6. Tabs use their own bar, active/inactive backgrounds, foreground and indicator tokens; split panes get a separately contrast-checked divider. The implementation preserves a pinned home slot while windowing and horizontally scrolling the remaining tabs. In a character grid, use a persistent active marker plus a clear divider and keep the tab strip's height and content budget predictable. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:53-60] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:402-417] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/tab-bar/strip/tab-bar-surface.tsx:74-80] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/tab-bar/strip/tab-bar-surface.tsx:119-175]
7. Agent state hues are semantic and limited: orange marks a question, yellow means working, blue marks unread finished work, and amber marks the unread bell; workspace done/review/progress also have stable roles. Because hue alone collapses under NO_COLOR and TERM=dumb, the terminal equivalent should pair a distinct ASCII-safe glyph or word with the state, and never rely on a coloured dot as the only cue. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:334-356] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:502-510] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:24-30] [INFERENCE: preserve state distinctions when the palette is unavailable]
8. Empty states say what is absent and offer the nearest useful action: the worktree list distinguishes discovery, hidden projects and active filters; the inbox says when the user is caught up and can reveal read activity. The command palette searches bots, chats, terminals, workspaces, tasks, settings and actions, with keyboard selection and a result count. These patterns suggest useful sparse-screen content should come from real app state and expose an immediate next step, not decorative filler. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/worktree-list/listing/EmptyState.tsx:25-49] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/activity/inbox/ActivityInboxEmpty.tsx:6-29] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/worktree-jump/worktree-jump-palette-surface.tsx:37-75] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/worktree-jump/worktree-jump-palette-surface.tsx:79-108]
9. The UI distinguishes transient toasts from persistent inline status, reserves blocking dialogs for decisions, and puts trust/approval content inside a security surface. Approval cards keep their title and choices visible in short chat panes; tool calls are compact, focusable rows whose command, diff or output expands on demand. A terminal can keep the transcript readable by collapsing verbose tool detail while making approval state and the primary decision persistently visible. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:57-61] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx:136-168] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/tools/lines/NativeChatToolLine.tsx:75-122] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/tools/lines/NativeChatToolLine.tsx:150-169]

## Questions Answered
- What defines Orca's desktop colour roles, typography, compact density, border/radius hierarchy, sidebar, tab strip, state cues, empty states, command palette, approvals and chat/tool-call presentation.
- What desktop visual properties translate to a terminal through semantic styles, compact row rhythm, persistent active markers, explicit text labels and framed pane boundaries.

## Questions Remaining
- Orca's mobile list, session, reply and approval flows in narrow space; the mobile theme shares desktop token values but the screens need their own component-level pass.
- Which sparse-screen content and terminal-app patterns fit the data already exposed by bots-tui.

## Ruled Out
- Copying Orca's name, logo, artwork, wording or pixel-specific glass/shadow treatment: these are outside the requested design transfer and the terminal has no direct equivalent.
- Treating hue-only dots as sufficient status labels under NO_COLOR, --ascii or TERM=dumb.

## Dead Ends
- None. The source docs and renderer components supplied direct evidence for the desktop visual system.

## Edge Cases
- Ambiguous input: none within the desktop focus; mobile is a separate required dimension and is proposed as a child frontier.
- Contradictory evidence: none found.
- Missing dependencies: none.
- Partial success: the full research topic remains open for mobile, current bots-tui behavior, prior TX research and other terminal applications.
- Workflow conflict recorded: the general workflow's pre-init spec write-back would mutate files outside the authorized lineage. It was skipped under the dispatcher's lineage-only write boundary. The fan-out executor-dispatch step was already satisfied by this process; no nested executor was launched.

## Sources Consulted
- specs/system-skilled-bots/context/orca-main/LICENSE:1-5
- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:21-79
- specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:7-68
- specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:5-30
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:257-570
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/SidebarSectionHeader.tsx:35-117
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/SidebarContentViewport.tsx:4-17
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/worktree-list/listing/EmptyState.tsx:25-49
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/activity/inbox/ActivityInboxEmpty.tsx:6-29
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/worktree-jump/worktree-jump-palette-surface.tsx:37-108
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/tab-bar/strip/tab-bar-surface.tsx:74-175
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx:136-168
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/tools/lines/NativeChatToolLine.tsx:75-169
- specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionHeader.tsx:34-50
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:4-31
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/lineages/luna/deep-research-config.json
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/lineages/luna/deep-research-state.jsonl
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/lineages/luna/deep-research-strategy.md

## Assessment
- New information ratio: 1.0 (9 fully new findings; no earlier iteration findings existed in this lineage).
- Questions addressed: Orca desktop visual language and its terminal-grid translation.
- Questions answered: Orca desktop visual language and its terminal-grid translation.

## Reflection
- What worked and why: reading the design rules alongside the renderer components connected abstract token roles to actual rows, states and interactions.
- What did not work and why: none of the desktop source material addresses the required mobile list/session/reply/approval layouts; that dimension needs a dedicated pass.
- What I would do differently: inspect the mobile theme and screen components together, then map only their responsive behaviors that survive narrow terminal widths.

## Recommended Next Focus
Continue to the next unworked root frontier node F-1-005 on sparse large-terminal layouts; retain a proposed mobile child under F-1-001 for the required narrow-screen flow analysis.
