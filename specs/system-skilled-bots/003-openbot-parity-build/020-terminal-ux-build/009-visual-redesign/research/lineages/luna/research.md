# Visual Direction Research: bots-tui

## Research Summary

This lineage studied Orca desktop and mobile, the implemented bots-tui crate, the current redesign packet, the prior TX survey, OpenBot-style context repositories and terminal applications. The strongest visual opportunity is to put useful, trustworthy information in the large empty Activity body while preserving per-source freshness. At the smallest supported height, a responsive shell must give content and approvals the rows that fixed chrome currently consumes.

No code or wording was lifted. Recommendations transfer design patterns only. The open design key-map reference mismatch is recorded below; every recommendation keeps the current key map unchanged.

## Scope and Constraints

Research only. The source of current behavior is .skilled/crates/bots-tui, not the unbuilt VR plan. The before-capture index records terminal sizes and empty-data cases but does not itself establish visual appearance. This report excludes the OpenBot desktop product, the 002 research skip list and per-bot browser computers.

Every recommendation retains widths 24, 100 and 140 and the 24x8 floor, NO_COLOR, --ascii and TERM=dumb. No Cargo dependency is proposed. No recommendation lets a bot start, queue, schedule or answer another bot. Colored words need at least 3:1 contrast on dark and light backgrounds. No Orca name, logo, artwork or wording is copied. The 020.001 key-map artifact is absent in its child spec, so this report proposes no key changes.

## Method and Evidence

The five recorded iterations read pinned Orca desktop/mobile source and theme guidance, traced bots-tui behavior from its view, state, model, key and theme code, inspected the prior TX survey, and compared the current VR plan to the implemented crate. The existing terminal survey covers nine context repositories and fifteen online apps or framework references. Evidence references source paths or official project documentation; pattern descriptions are paraphrased.

The before-capture index is at specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md. Its index records 140x40 empty and populated cases, but no claims about unseen screenshot appearance are made here. [SOURCE: ../638-openbot-020-008-screen-captures/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md:1]

## Built Today

The current shell reserves seven rows for header, tabs, rule, banner, status and footer. At 24x8 that leaves one body row; the unbuilt VR-02 proposal reduces chrome to five rows and yields three body rows. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:80-110] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118-125]

At 120 columns and above, a pane splits into list and detail; below that width it draws a single list column. Empty Activity draws two body lines and a detail note, so on a large terminal most of the body remains unused. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:282-318,569-585]

Status, activity, inbox and routines expose state, identities, timestamps, expiry, grants, next-fire and failure-streak fields. Each remote read retains its own success time, error and in-flight state. The refresh loop does not refresh every hidden pane on each tick, so a composite view must label each section separately and avoid a single global freshness claim. [SOURCE: .skilled/crates/bots-tui/src/model.rs:42-72,97-115,128-150,174-202] [SOURCE: .skilled/crates/bots-tui/src/state.rs:81-124,959-997,1707-1772]

NO_COLOR and TERM=dumb select monochrome treatment, while --ascii switches markers and rules to ASCII forms. Chat messages have role labels, and bodies are clipped as text; the prior TX survey already ranks markdown rendering, notification, composer, search, help and input changes. This synthesis does not repeat those TX rows. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:88-104,213-227] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1474-1496] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md:64-128]

## Orca Look

| Trait | Desktop source | Mobile source | Terminal translation | Keeps without colour |
|---|---|---|---|---|
| Dark and light semantic palette | Light uses #ffffff canvas, #ffffff cards, #0a0a0a text and #e5e5e5 borders; dark uses #0a0a0a canvas, #171717 cards, #f0f0f0 text and quieter #acacac secondary. Roles separate canvas, card, popover, input, accent, primary, muted, destructive, border and focus. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:27-39] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288-333,459-499] | Mobile mirrors the semantic roles. Dark uses #0a0a0a canvas, #171717 panels, #fafafa primary text and #acacac secondary; light uses #ffffff canvas, #f5f5f5 raised surfaces and #0a0a0a primary text. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:8-78,123-173] | Map roles to terminal foreground/background styles and a small set of state colors. Preserve separate canvas, selected-row, border and focus roles; do not copy hex values mechanically into terminal palettes. | Meaning remains in words, glyphs and placement. Color reinforces status but never carries it alone. |
| Type, spacing and density | Geist is the sans face, mono is used for paths and code; common desktop text spans 10-14px. Hairlines are the default, with three elevation levels. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:41-53] | Named type roles separate titles, rows, metadata, chat and badges. Spacing uses a 4-point base with 2, 4, 6, 8, 12, 16, 20, 24 and 32px steps. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:243-315] | Use a readable terminal face, line grouping, short captions and selective blank rows. Replace pixel sizes with a one-cell hierarchy rather than shrinking terminal text. | Headings, indentation and separators retain hierarchy in plain text. |
| Borders, radii and surface framing | Hairline border is default; stronger border and shadow levels belong to embedded cards and floating popovers. The base radius is 0.625rem; controls use rounded-md, cards rounded-xl and badges pill-shaped. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:50-53] | Content surfaces use radius 16, controls 12, floating panels 24, pills 999 and marks 4; edges and separators vary by role. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:13-36,262-280] | Keep a clear outer frame and light group rules; reserve stronger lines for focus and blocking approval. Rounded corners, blur and shadows have no direct cell equivalent. | ASCII separators, indentation and a selected marker provide the frame grammar. |
| Sidebar and worktree list | A raised rail has compact, foldable headings, independently scrolling rows and dedicated current, hover and focus roles. Filtered emptiness can offer a reset path. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:362-376] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/SidebarSectionHeader.tsx:35-65] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/worktree-list/listing/EmptyState.tsx:25-49] | Home is a vertical host and agent list with concise state, bounded active previews and separate loading, offline, failure, empty and filtered-empty states. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeHostList.tsx:35-71] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:16-100] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeEmptyState.tsx:13-73] | Use one-column lists at narrow widths, group captions and stable selection; show details on the existing wide pane only when space permits. | State words and selection marks survive monochrome and ASCII. |
| Tabs and panes | Tabs separate active, inactive and bar surfaces; the active marker and split divider have their own treatment. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:53-60] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:402-417] | A phone shows one active session surface and compact header; its pane list is staged as an overlay rather than squeezed beside content. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionHeader.tsx:109-230] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionSurface.tsx:20-45,77-114] | Keep one active content pane at narrow widths, a persistent active-tab glyph and a simple divider. Do not spend rows on simultaneous narrow columns. | A text label plus marker identifies the active tab without a colored fill. |
| State dots, badges, unread and agent status | A bounded set of semantic colors marks working, done, question, unread and review states; native chat distinguishes unread completion from active work. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:334-356,502-510] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:24-30] | State is explicit in the home list and action-required item groups; rows distinguish status and counts. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeDesktopRow.tsx:90-179] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsTab.tsx:139-203,228-273] | Pair a short status word or ASCII-safe glyph with a color role; use counts where there are multiple unread or pending items. | Distinct words, count and selected position preserve every meaning. |
| Empty states and command search | Empty activity/workspace states explain what is absent; the workspace palette searches destinations and actions with keyboard selection and a result count. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/activity/inbox/ActivityInboxEmpty.tsx:6-29] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/worktree-jump/worktree-jump-palette-surface.tsx:37-108] | Home and item screens separate loading, offline, failure, empty and filtered-empty; all-clear has its own state. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeEmptyState.tsx:13-73] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsAllClear.tsx:1-28] | Give sparse space a real data-backed summary or a direct existing action. Keep search in the current body and preserve the tab/key contract. | Empty, loading, error and filtered states have separate words, not only different colors. |
| Notifications and approvals | Transient toast feedback is distinct from persistent inline status; blocking trust choices use a security surface with contextual choices. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:57-61] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/prompts/NativeChatApprovalCard.tsx:136-168] | Approval screens show request context before named choices; pending actions lock, and multi-part prompts stage a separate confirmation. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:99-188,194-204] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatAsk.tsx:152-224] | Separate transient notices from persistent state; let a decision occupy the body when space is tight and keep request context ahead of actions. Reuse existing keys. | Pending, allowed and denied states are named; action numbers remain printed. |
| Chat, replies and tool calls | Native chat has role-focused text styles and compact tool rows that reveal command, diff or output detail on expansion. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:5-30] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/tools/lines/NativeChatToolLine.tsx:75-169] | One session pane keeps transcript above a reply area fixed to the phone viewport; session header remains compact while other panes are staged. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionSurface.tsx:20-45,77-114] | Preserve distinct speaker lines and bounded status/detail rows; keep the composer visible where height allows, but do not promise a fixed dock at 24x8. Tool detail needs a real source payload before it is drawn. | Speaker labels, line breaks and status prefixes retain structure without hue. |

## Terminal App Survey

| Source | Terminal UI | Better than ours | Licence | Evidence |
|---|---|---|---|---|
| OpenBot-main | Readline setup flow; main product is a web UI. | Setup has a numbered project choice in the terminal; no in-app TUI pattern transfers. | MIT | [SOURCE: specs/system-skilled-bots/context/OpenBot-main/scripts/setup-learning.ts:87] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/LICENSE:1] |
| OpenGhost-main | No terminal UI; Electron desktop surface. | None for the terminal. | MIT | [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/package.json:7] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/LICENSE:1] |
| OpenMausBot-main | Setup wizard with readline fallback. | Guided steps; fallback stays plain when non-TTY, TERM=dumb or NO_COLOR. | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/server/cli-prompts.ts:1,73] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/package.json:15] |
| turnstone-main | Readline agent REPL with slash completion and history. | Streams Markdown as ANSI, provides a live spinner and offers explicit approval scope. | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:176,433] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py:25] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/spinner.py:12] |
| rakazo-main | PTY server relays a shell in a per-bot computer to a web client; no in-scope terminal UI. | None; its browser-computer surface is explicitly excluded. | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/rakazo-main/packages/core/src/node/terminal-server.ts:2] [SOURCE: specs/system-skilled-bots/context/rakazo-main/LICENSE:1] |
| buzz-main | Clap help tree plus a terminal emulator embedded in the desktop app; no agent TUI. | Help is derived from the actual command tree; the emulator is unrelated to the ratatui view. | Apache-2.0 | [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/help_tree.rs:1] [SOURCE: specs/system-skilled-bots/context/buzz-main/Cargo.toml:46] [SOURCE: specs/system-skilled-bots/context/buzz-main/LICENSE:1] |
| hermes-muse-main | No standalone terminal UI; a host dashboard plugin. | No direct terminal pattern. | MIT | [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/README.md:19,71] [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/LICENSE:1] |
| openhuman-main | openhuman-tui is a Ratatui agent interface. | Follow-up queue while running, expandable tool rows, mouse option, light/dark/mono themes and resize-stable scroll. | GPL-3.0; patterns only | [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:44,60,114] [SOURCE: specs/system-skilled-bots/context/openhuman-main/LICENSE:1] |
| tinychannels-main | No terminal UI; channel library. | None for the terminal. | GPL-3.0 | [SOURCE: specs/system-skilled-bots/context/tinychannels-main/Cargo.toml:1] [SOURCE: specs/system-skilled-bots/context/tinychannels-main/LICENSE:1] |
| Claude Code | Agent terminal UI with classic and full-screen modes. | Searchable transcript, waiting feedback, external editor, wide theme options and desktop notification; relevant interaction ideas already have TX rows. | Proprietary; patterns only | https://code.claude.com/docs/en/interactive-mode https://code.claude.com/docs/en/fullscreen https://code.claude.com/docs/en/terminal-config |
| Codex CLI | Ratatui and crossterm agent TUI. | Markdown and diff renderers, live status, OSC notification, external editor and paste-burst handling. | Apache-2.0 | https://github.com/openai/codex https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/markdown_render.rs https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/notifications/osc.rs |
| OpenCode | TypeScript agent TUI. | Palette over actions, chorded navigation and built-in terminal theme use. | MIT | https://opencode.ai/docs/keybinds/ https://opencode.ai/docs/themes/ https://opencode.ai/docs/cli/tui/ |
| Crush | Go agent TUI. | Session-scoped approval view, width-aware diffs, animated work feedback and theme preview. | FSL-1.1-MIT; patterns only | https://raw.githubusercontent.com/charmbracelet/crush/main/internal/ui/dialog/permissions.go https://raw.githubusercontent.com/charmbracelet/crush/main/LICENSE.md |
| Gemini CLI | TypeScript agent TUI. | Alternative actions for keys, Markdown toggle, paste placeholders, ANSI themes and diff rendering. | Apache-2.0 | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/reference/keyboard-shortcuts.md https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/themes.md |
| aider | Python agent REPL. | Reverse history search, editor handoff, waiting notification and first-class diff review. | Apache-2.0 | https://aider.chat/docs/usage/commands.html https://aider.chat/docs/usage/notifications.html |
| lazygit | Git TUI. | Contextual key reference, per-view search, focused-pane zoom and dark/light overrides. | MIT | https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/keybindings/Keybindings_en.md https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/Config.md |
| gitui | Rust TUI built with Ratatui. | Context-sensitive help and light/dark terminal handling. | MIT | https://raw.githubusercontent.com/gitui-org/gitui/master/README.md |
| k9s | Kubernetes TUI. | Multi-panel live overview, filters, aliases, breadcrumbs and skins. | Apache-2.0 | https://raw.githubusercontent.com/derailed/k9s/master/README.md https://github.com/derailed/k9s |
| btop | Resource monitor TUI. | Dense but organized panels, clickable hints, wheel navigation and in-app configuration. | Apache-2.0 | https://raw.githubusercontent.com/aristocratos/btop/main/README.md https://github.com/aristocratos/btop |
| yazi | Ratatui file manager. | Task progress, cancellation, notifications and contextual key hints. | MIT | https://raw.githubusercontent.com/sxyazi/yazi/main/README.md |
| helix | Rust terminal editor. | Prefix help explains the next available keys. | MPL-2.0; patterns only | https://raw.githubusercontent.com/helix-editor/helix/master/book/src/keymap.md https://raw.githubusercontent.com/helix-editor/helix/master/book/src/editor.md |
| zellij | Rust terminal workspace. | Mode-specific key hints and a compact status bar; already close to our footer concept. | MIT | https://zellij.dev/documentation/ |
| Ratatui | Terminal UI library, not an app. | Composition through layouts and widgets; reference only because bots-tui already uses it. | MIT | https://ratatui.rs/ https://raw.githubusercontent.com/ratatui/awesome-ratatui/main/README.md |
| Textual | Python terminal UI framework, not an app. | Match highlighting in command search and severity-aware timed toast widgets. | MIT | https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/command_palette.md https://raw.githubusercontent.com/Textualize/textual/main/docs/widgets/toast.md |

## Recommendations

Ranked by value against effort. These are pattern transfers or changes to the unbuilt visual spec; they do not repeat TX interaction rows.

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
|---|---|---|---|---|---|---|
| OX-01 | Source: Orca desktop. Ours: an empty Activity body uses two lines and a blank detail note on a 140-column screen. Target: use existing status, inbox, activity and routine payloads to draw a compact, read-only snapshot with section-level age, counts and one or two current rows; use the existing Activity pane. | layout | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:569-585] [SOURCE: .skilled/crates/bots-tui/src/model.rs:42-72,97-115,128-150,174-202] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/activity/inbox/ActivityInboxEmpty.tsx:6-29] https://raw.githubusercontent.com/derailed/k9s/master/README.md | Redesign: VR-07. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/view/panes.rs and src/state.rs. First check: at 140 columns with no rows, show useful current payload summaries without charts or fabricated data. |
| OX-02 | Source: Orca desktop. Ours: empty panes leave the rest of a large terminal unused. Target: turn each true empty state into a compact explanation plus an existing next step or a live summary, distinguishing first run, no rows, filtered empty and failed read. | content | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:560-590] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/worktree-list/listing/EmptyState.tsx:25-49] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/activity/inbox/ActivityInboxEmpty.tsx:6-29] | Redesign: VR-08. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/view/panes.rs. First check: empty, loading, error and filter-miss frames have distinct words and a usable existing route at widths 24, 100 and 140. |
| OX-03 | Source: Orca mobile. Ours: the seven-row shell leaves one body row at 24x8, and the approval overlay's inner height is zero. Target: when an approval is open at the floor, reclaim optional chrome and use the body for request context, a named decision and pending state before drawing its action list. | layout | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:80-110] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:58-66,164-190,359-363] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:99-188,194-204] | Redesign: VR-10. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/view/mod.rs, src/view/overlay.rs and tests/panes.rs. First check: 24x8 approval shows request, pending/decision state and existing numbered actions without relying on color. |
| OX-04 | Source: Orca mobile. Ours: the inbox view preserves payload order and has no local priority groups, though each item carries state and expiry. Target: group actionable and soon-expiring items ahead of waiting or completed items, with a count and stable section label. | content | High | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:898-919] [SOURCE: .skilled/crates/bots-tui/src/model.rs:128-150] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsTab.tsx:139-203,228-273] | Redesign: VR-06. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/view/panes.rs. First check: an open item with a near expiry appears before waiting rows and remains explicitly identified in NO_COLOR and --ascii. |
| OX-05 | Source: Orca desktop. Ours: each data read has its own last success, error and in-flight state, but an overview could imply that every section is equally fresh. Target: label each status, inbox, activity and routines section with its own loading, age or failure state and retain last-good rows on an isolated failure. | content | High | M | [SOURCE: .skilled/crates/bots-tui/src/state.rs:81-124,959-997,1707-1772] [SOURCE: .skilled/crates/bots-tui/tests/panes/states.rs:74-113] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeHostList.tsx:35-71] | Redesign: VR-07. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/view/panes.rs and src/state.rs. First check: one failed read labels only its own section and never hides another section's last-good rows. |
| OX-06 | Source: Orca desktop. Ours: the header and tab bar use separate rows in the seven-row shell; the active tab is already text-labeled and bracketed. Target: keep that marker while consolidating selected bot/context and surface into a compact top hierarchy with narrow-width clipping instead of wrapping. | header | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:80-110] [SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:16-63] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:53-60] | Redesign: VR-03. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/view/header.rs, src/view/tabs.rs and tests/panes.rs. First check: selected context and tab labels fit without wrapping at 24, 100 and 140 columns; the active bracket remains visible in Mono. |
| OX-07 | Source: Orca desktop. Ours: the footer already prioritizes key labels by available width, but the labels and operational status have little visual role contrast. Target: keep the status row distinct, accent key glyphs and mute their verbs without changing labels or order. | footer | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:75-96,109-123] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:29-36] | Redesign: VR-05. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/view/footer.rs and tests/render_keys.rs. First check: keys, verbs and status read as separate roles at 24 columns with no wrapping. |
| OX-08 | Source: Orca mobile. Ours: terminal state hues and dim text have to remain legible across both light and dark terminal backgrounds. Target: set a small semantic role palette whose colored words clear 3:1 on both backgrounds, and pair each state with a word or ASCII-safe mark. This narrows the palette work; TX-17 remains the separate theme-preset row. | colour | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/theme.rs:104-108,157-195,221-249] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:8-78,123-173] | Redesign: VR-01. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/theme.rs and tests. First check: each colored status word meets the contrast floor on dark and light samples, and its meaning survives Mono and --ascii. |
| OX-09 | Source: Orca desktop. Ours: selection, dividers and pane edges need a consistent hierarchy across list and detail. Target: use hairline separators for groups, one stronger active boundary and a clear focused/approval frame; skip desktop shadows and rounded corners on the cell grid. | colour | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:282-318,569-585] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:50-53] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:402-417] | Redesign: VR-01. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/theme.rs and src/view/panes.rs. First check: selected pane, ordinary group divider and approval boundary remain distinct in Mono and --ascii. |
| OX-10 | Source: Orca desktop. Ours: list rows already carry identities, state and timestamps, but sparse captions and multi-line rows can spend vertical room before the operator selects an item. Target: put the identifying word first, keep common rows to one line, and move secondary fields into the existing detail pane. | content | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/model.rs:97-115,131-150,174-202] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:282-318,1181-1205] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/SidebarSectionHeader.tsx:35-65] | Redesign: VR-06. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/view/panes.rs. First check: common rows show identity and state first while detail retains remaining existing fields at 24, 100 and 140 columns. |
| OX-11 | Source: Orca desktop. Ours: selecting an Activity row reverses the whole line and marker. Target: make the focus glyph the primary selection cue and keep state glyph, row text and focused name in separate roles so focus does not wash over status. | interaction | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:748-775] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:362-376] | Redesign: VR-06. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/view/panes.rs and src/theme.rs. First check: selection is clear by marker in Mono and --ascii while the state marker stays distinguishable. |
| OX-12 | Source: Orca mobile. Ours: Chat keeps the composer visible, but at the floor its available body is one row and a fixed reply dock cannot include transcript context. Target: keep one active pane and let the compact shell yield rows to the draft as height permits; do not introduce a second dock or hide the current selected bot. | layout | Medium | M | [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:80-110] [SOURCE: .skilled/crates/bots-tui/src/state.rs:851-863] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionSurface.tsx:20-45,77-114] | Redesign: VR-09. Key map: unchanged. Licence: none. Files: .skilled/crates/bots-tui/src/view/mod.rs, src/view/panes.rs and tests/chat.rs. First check: at 24x8 selected bot and draft remain visible, while taller frames restore transcript context without wrapping chrome. |

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|---|---|---|---|
| Copy Orca name, logo, artwork, wording or pixel-specific surfaces | Transfer hierarchy and state semantics only; branding and pixel effects do not fit a character grid. | [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:21-53] | 1, 3 |
| Put a fixed reply dock and full approval card inside the existing 24x8 body | The seven-row shell leaves one body row and the overlay calculates zero inner content height. | [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:80-110] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:58-66,164-190,359-363] | 5 |
| Add a new overview tab or shortcut | Existing Activity can host a read-only overview and the prompt forbids unapproved key changes. | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:560-585] | 4 |
| Treat status, inbox, activity and routines as one atomic snapshot | Reads retain independent age, errors and in-flight state; a single timestamp would overstate freshness. | [SOURCE: .skilled/crates/bots-tui/src/state.rs:81-124,959-997,1707-1772] | 4 |
| Draw time-series graphs from current bot payloads | Current payloads are snapshots with state and timestamps, not sampled history. | [SOURCE: .skilled/crates/bots-tui/src/model.rs:74-115,128-150,163-202] [SOURCE: https://raw.githubusercontent.com/derailed/k9s/master/README.md] | 2 |
| Use color or Unicode marks as the only status cue | NO_COLOR, TERM=dumb and --ascii are supported terminal modes. | [SOURCE: .skilled/crates/bots-tui/src/lib.rs:88-104,213-227] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:157-195,221-249] | 1, 5 |
| Change a key based on the assumed 020.001 approved map | The child says its design key-map file is absent and names the existing 016.004 map as approved. This report keeps keys unchanged. | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/spec.md:42-51,68-81] | 5 |

## Divergence Map

The reducer registry has no started, completed, failed or overridden pivots, no saturated directions and no remaining frontier. All five tracked key questions are answered. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/lineages/luna/findings-registry.json]

## Open Questions

- The checked-in 020.001 design key-map file is absent even though the dispatch refers to an approved map there. Until that child records the approved map, any later key change needs its own explicit approval.
- The 24x8 approval layout needs a responsive composition that compresses more chrome than the current five-row VR-02 proposal. Its render behavior remains for the implementation phase to prove.

## Licence Notes

No source code or product wording was copied into this research or proposed for lift. If a later build selects an MIT or Apache-2.0 lift, its source path and required notice must be named there; GPL-3.0, FSL-1.1-MIT, MPL-2.0 and proprietary sources remain patterns only here. Recommendations use existing dependencies only.

## Orca Direction

The following 100-column frames are original terminal sketches based on semantic hierarchy, compact grouping and explicit state. They use no Orca name, artwork or copied product copy.

ACTIVITY

    +--------------------------------------------------------------------------------------------------+
    |ACTIVITY  /  Snapshot                                                                             |
    +--------------------------------------------------------------------------------------------------+
    |Bots: 3 ready     Inbox: 2 need review     Activity: 1 running     Routines: 2 upcoming           |
    |STATUS  ok  0m       INBOX  2 open  1m       ACTIVITY  1 active  0m       ROUTINES  2 due  4m     |
    |----------------------------------------------------------------------------------------------    |
    |ACTIVE                                                                                            |
    |> Build notes       running     00:42     from terminal                                           |
    |  Research sweep    done        12:08     last event                                              |
    |----------------------------------------------------------------------------------------------    |
    |UP NEXT                                                                                           |
    |  Digest           next at 14:30     failures 0                                                   |
    |                                                                                                  |
    |Empty sections name their state and source age; no chart is drawn from snapshot data.             |
    +--------------------------------------------------------------------------------------------------+

INBOX

    +--------------------------------------------------------------------------------------------------+
    |INBOX  /  Items needing a decision                                                                |
    +--------------------------------------------------------------------------------------------------+
    |2 open     1 expires soon     1 waiting                                                           |
    |----------------------------------------------------------------------------------------------    |
    |> 14:02  approval   build-bot     deploy question                                                 |
    |  13:47  choice     docs-bot      preferred format                                                |
    |----------------------------------------------------------------------------------------------    |
    |Selected item                                                                                     |
    |Request: deploy question                                                                          |
    |Bot: build-bot     Expires: 14:32     Scope: staging                                              |
|Choices:  1 Approve once  2 Deny                                                                   |
    |                                                                                                  |
    |Decision context stays above actions; list and detail are staged in one column.                   |
    +--------------------------------------------------------------------------------------------------+

CHAT

    +--------------------------------------------------------------------------------------------------+
    |CHAT  /  build-bot                                                                                |
    +--------------------------------------------------------------------------------------------------+
    |Session: Build notes       State: waiting       Last activity: 00:42 ago                          |
    |----------------------------------------------------------------------------------------------    |
    |YOU  14:00                                                                                        |
    |Summarize the failing checks.                                                                     |
    |                                                                                                  |
    |BOT  14:02                                                                                        |
    |Two checks failed. The first is a missing fixture; the second is a stale snapshot.                |
    |                                                                                                  |
    |----------------------------------------------------------------------------------------------    |
    |DRAFT  Type a message...                                      Enter send   Ctrl+J new line        |
    |Tab surface  ? help    q exit                                                                     |
    +--------------------------------------------------------------------------------------------------+

## Top 12

| Rank | ID | Why |
|---|---|---|
| 1 | OX-01 | Useful current information fills the sparse 140-column view without a new tab or action. |
| 2 | OX-02 | Better empty states make blank space useful at every width with low implementation cost. |
| 3 | OX-03 | Request context and explicit decisions currently do not fit at the floor. |
| 4 | OX-04 | Actionable inbox rows become easier to find without a new shortcut. |
| 5 | OX-05 | Per-section age and errors keep the overview trustworthy when reads diverge. |
| 6 | OX-06 | A compact top hierarchy gives content rows back while preserving the existing active tab cue. |
| 7 | OX-07 | Key labels become easier to scan without changing their approved text or order. |
| 8 | OX-08 | Semantic roles preserve readable status on light and dark terminals. |
| 9 | OX-09 | A restrained border system adds focus without boxing every row. |
| 10 | OX-10 | Identity-first rows let more real work fit in the viewport. |
| 11 | OX-11 | A distinct focus cue preserves the state marker and selected row hierarchy. |
| 12 | OX-12 | One active pane preserves the selected bot and draft at small heights. |

## Rejected

| Pattern | Source | Why rejected |
|---|---|---|
| Copy the Orca desktop sidebar and mobile reply dock literally | Orca desktop and mobile | A phone dock and pixel sidebar do not map to the 24x8 character grid. |
| Add a new overview surface or bind another navigation key | Current bots-tui key map | The existing Activity pane and approved map are sufficient for a passive overview. |
| Add charts for activity trends | K9s and btop | Bot payloads are snapshots without sampled history. |
| Draw state through color alone | Orca semantic palette | NO_COLOR, TERM=dumb and --ascii must retain all status meaning. |
| Use shadows and rounded cards as layout primitives | Orca desktop and mobile | Terminal cells have no pixel blur or corner radius; separators and markers read directly. |
| Add bot-start, queue, schedule or answer actions | OpenBot scope | These controls cross the explicit action boundary for this research. |
| Lift GPL-3.0, FSL-1.1-MIT, MPL-2.0 or proprietary code | openhuman-tui, Crush, Helix, Claude Code | Those sources are listed as interaction patterns only. |
| Add tool-call detail absent from the source payload | Orca and openhuman-tui | bots-tui has no runtime tool-step record to render, so a tool row would invent data. |

## Evidence Index

- Orca source is MIT and pinned at 5c723d9c7a6fa450a5903b1e208f5f2cf89199fe. [SOURCE: specs/system-skilled-bots/context/orca-main/LICENSE:1-5]
- The prior TX survey ranks 28 implemented-gap opportunities; this report keeps its feature rows out of Recommendations. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md:64-128]
- The before index is in its sibling worktree because the requested path is not present in this checkout. [SOURCE: ../638-openbot-020-008-screen-captures/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md:1]

## Iteration Index

| Iteration | Focus | Main result |
|---|---|---|
| 1 | Orca desktop visual system | Tokens, typography, sidebar, tab states, empty states, approval and tool-call patterns. |
| 2 | Sparse large terminal | Current large-screen emptiness and use of existing payloads; snapshot-only evidence rules out charts. |
| 3 | Orca mobile | One-column list, active session, reply and approval order for narrow screens. |
| 4 | Overview freshness | Independent remote reads and safe per-section age/error display. |
| 5 | 24x8 floor | One-row body, zero-height approval overlay, Mono/ASCII and key-map mismatch. |

## Convergence Report

- Stop reason: converged
- Total iterations: 5
- Questions answered: 5 / 5
- Remaining questions: 0
- Last 3 iteration summaries: 3 mobile surface patterns (0.90 ratio), 4 independent overview freshness (0.80), 5 minimum terminal floor and approval fit (0.90)
- Convergence threshold: 0.05
- Divergence summary: no pivots or saturation; frontier drained with no remaining nodes

