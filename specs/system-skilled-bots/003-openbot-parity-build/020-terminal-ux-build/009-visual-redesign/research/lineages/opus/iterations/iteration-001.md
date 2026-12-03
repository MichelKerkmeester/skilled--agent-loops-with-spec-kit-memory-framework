# Iteration 1: Agent session managers and coding-agent terminal apps against bots-ui as built

## Focus
Frontier node F-1-004 (depth 1, scope online terminal apps: coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, dashboard terminal apps): Which terminal apps online run, watch, answer or chat with agents or bots, or are praised for their look, what do their layouts, headers, footers, colour, density and empty states do better than ours, and under which licence?

First pass on the dealt node: read our crate and the redesign, then agent supervisors and coding-agent TUIs from their own source.

## Actions Taken
- Read theme.rs, header.rs, tabs.rs, footer.rs, banner.rs, panes.rs geometry and paint, and the frame document
- Read visual-spec.md, frames.md and the VR rows
- Read TX rows of the earlier survey
- Fetched source of claude-squad, agent-deck, agent-of-empires, gh-dash, Codex CLI and opencode

## Findings
1. bots-ui gives a 140-column screen a fixed 48-column detail band from 120 columns and leaves every column and row past the rows blank, because geometry() derives only list width from WIDE and never from content or height. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283]
2. The body lists rows only; the redesign keeps that and its M01 frame at 140x40 leaves about half the rows blank, so the layout complaint is answered by removing rule lines and not by putting content there. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:324] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:13]
3. agent-deck (MIT) has three layout modes by width: list only below 50 columns, list above preview from 50 to 79, side by side from 80; our only breakpoint is 120. [SOURCE: https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home.go#L191-L202] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36]
4. agent-deck tiers its empty states by width and height (full, compact, minimal) with icon, title, subtitle and hints, and tests every width from -2 to 60; our empty states are fixed text lines at any size. [SOURCE: https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home.go#L213-L225] [SOURCE: https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/empty_state_narrow_test.go] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:94]
5. claude-squad (AGPL-3.0, pattern only) fills the rest of the screen with the live preview of the selected session and, with no session, a centred fallback naming the key that starts one. [SOURCE: https://github.com/smtg-ai/claude-squad/blob/main/ui/preview.go#L53-L75] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:112]
6. claude-squad draws the selected row as a whole-width filled band on both its title and description lines; our reverse video stops where the text stops. [SOURCE: https://github.com/smtg-ai/claude-squad/blob/main/ui/list.go#L38-L46] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:740]
7. agent-of-empires (MIT, ratatui, our stack) has an unread marker distinct in shape from state, a filled dot, which clears only after the row stays selected for two seconds; we keep no unread mark at all. [SOURCE: https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/icons.rs#L4-L7] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:55]
8. agent-of-empires computes the WCAG ratio of a status colour on the selection background and swaps to text when it falls under the threshold, and gives dormant a different shape so it reads without colour. [SOURCE: https://github.com/njbrake/agent-of-empires/blob/main/src/tui/styles/contrast.rs#L35-L47] [SOURCE: https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/icons.rs#L15-L16] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:240]
9. agent-of-empires has one PreviewLayout function that yields the info header, banner and output rectangles so scroll, clamp and drawing agree, and drops the header when the viewport is compact. [SOURCE: https://github.com/njbrake/agent-of-empires/blob/main/src/tui/components/preview.rs#L104-L150] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283]
10. Codex CLI (Apache-2.0) has one footer row that is either an instruction (quit reminder, shortcut overlay, queue hint) or ambient context, never both; ours always spends two key rows plus a status row. [SOURCE: https://github.com/openai/codex/blob/main/codex-rs/tui/src/bottom_pane/footer.rs#L15-L24] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:186]
11. Codex CLI refuses yellow for attention unless the terminal background is known to be dark, and marks unread by filled against hollow circle; our needs_you is yellow on every background. [SOURCE: https://github.com/openai/codex/blob/main/codex-rs/tui/src/style.rs#L33-L80] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:27]
12. gh-dash (MIT) puts the view switcher, repository and user on a single left-to-right bar and a short help indicator at the right end, with full help on demand; the sidebar shows a centred line when nothing is selected. [SOURCE: https://github.com/dlvhdr/gh-dash/blob/main/internal/tui/components/footer/footer.go#L60-L100] [SOURCE: https://github.com/dlvhdr/gh-dash/blob/main/internal/tui/components/sidebar/sidebar.go#L79-L89] [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:64]
13. opencode (MIT) on an empty home centres a 75-column composer between flexible spacers so a large terminal reads as a page, not as an empty list, and its session sidebar is a raised-background column of slots with its own footer. [SOURCE: https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/home.tsx#L84-L111] [SOURCE: https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/session/sidebar.tsx#L20-L77] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:590]

## Questions Answered
- None in full.

## Questions Remaining
- What chat, inbox and dashboard terminal apps do with a large terminal
- Which Orca traits carry to a grid and how the OX rows change the VR rows

## Ruled Out
- Live pane capture as the preview source: bots-ui reads JSON verbs only and captures no terminal
- A per-project theme file loader as in agent-of-empires: no requirement, and 005 owns themes

## Dead Ends
- crush is FSL-1.1-MIT, not MIT, so its text and code are not liftable
- toad is AGPL-3.0, pattern only

## SCOPE VIOLATIONS
- One throwaway curl output file was written to /tmp and removed at once; outside the lineage, no repository path touched. Later fetches stream to stdout only.

## Edge Cases
- Missing dependency: the before index of 020.008 is not in this worktree; it was read in worktree 638 and no line of it is cited. The approved key map file of 020.001 is not in this worktree either, so keys were checked against keys.rs and the 16-row list in that child's spec.md.

## Sources Consulted
- .skilled/crates/bots-tui/src/theme.rs:240
- .skilled/crates/bots-tui/src/theme.rs:27
- .skilled/crates/bots-tui/src/theme.rs:55
- .skilled/crates/bots-tui/src/view/footer.rs:186
- .skilled/crates/bots-tui/src/view/header.rs:64
- .skilled/crates/bots-tui/src/view/panes.rs:112
- .skilled/crates/bots-tui/src/view/panes.rs:283
- .skilled/crates/bots-tui/src/view/panes.rs:324
- .skilled/crates/bots-tui/src/view/panes.rs:36
- .skilled/crates/bots-tui/src/view/panes.rs:590
- .skilled/crates/bots-tui/src/view/panes.rs:740
- .skilled/crates/bots-tui/src/view/panes.rs:94
- https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/empty_state_narrow_test.go
- https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home.go#L191-L202
- https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home.go#L213-L225
- https://github.com/dlvhdr/gh-dash/blob/main/internal/tui/components/footer/footer.go#L60-L100
- https://github.com/dlvhdr/gh-dash/blob/main/internal/tui/components/sidebar/sidebar.go#L79-L89
- https://github.com/njbrake/agent-of-empires/blob/main/src/tui/components/preview.rs#L104-L150
- https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/icons.rs#L15-L16
- https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/icons.rs#L4-L7
- https://github.com/njbrake/agent-of-empires/blob/main/src/tui/styles/contrast.rs#L35-L47
- https://github.com/openai/codex/blob/main/codex-rs/tui/src/bottom_pane/footer.rs#L15-L24
- https://github.com/openai/codex/blob/main/codex-rs/tui/src/style.rs#L33-L80
- https://github.com/smtg-ai/claude-squad/blob/main/ui/list.go#L38-L46
- https://github.com/smtg-ai/claude-squad/blob/main/ui/preview.go#L53-L75
- https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/home.tsx#L84-L111
- https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/session/sidebar.tsx#L20-L77
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:13

## Assessment
- New information ratio: 0.85
- 11 of 13 findings are new against the TX survey; two restate our own code.

## Reflection
- Worked: reading app source by raw URL gave breakpoints and constants a README lacks.
- Failed: search summaries returned generic design guides only.
- Next: go straight to named repositories.

## Recommended Next Focus
Chat, inbox and dashboard terminal apps: what they put on a large screen with little data.

