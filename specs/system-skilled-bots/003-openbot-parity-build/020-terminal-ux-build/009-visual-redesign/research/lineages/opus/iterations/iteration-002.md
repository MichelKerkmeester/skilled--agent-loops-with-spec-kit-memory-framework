# Iteration 2: Dashboards, mail and chat clients, and approval surfaces online

## Focus
Frontier node F-1-004 (depth 1, scope online terminal apps: coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, dashboard terminal apps): Which terminal apps online run, watch, answer or chat with agents or bots, or are praised for their look, what do their layouts, headers, footers, colour, density and empty states do better than ours, and under which licence?

Second pass: dashboards, mail and chat clients and approval surfaces, to close the dealt node.

## Actions Taken
- Fetched agent-deck header, section divider, info card and empty-state tiers
- Fetched lazygit arrangement, k9s header, crumbs and flash, aerc config manual, iamb unread styling, ccmanager icons
- Fetched Codex approval and status modules and the opencode permission view
- Read LICENSE of each

## Findings
1. agent-deck's header is a row of counts by state, each with its own glyph and word (running, waiting, idle, stopped, error), hides zero counts and collapses to one total when it does not fit; our header shows only a bot count and index age. [SOURCE: https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_frame.go#L728-L790] [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:64]
2. agent-deck's preview fills the right side in titled sections split by a labelled rule, and its info card shows a short value list with a rule under the name; our detail is an unlabelled field dump under the word Detail. [SOURCE: https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_preview.go#L23-L45] [SOURCE: https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_preview.go#L665-L745] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:780]
3. agent-deck empty states have a tier function that picks full, compact or minimal from both width and height, cutting hints to two then one, so one builder covers every size. [SOURCE: https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_frame.go#L1208-L1256] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:570]
4. lazygit (MIT) switches side panels from beside the main view to above it when the terminal is narrow and tall, so a tall narrow terminal still shows detail; we drop detail below 120 whatever the height. [SOURCE: https://github.com/jesseduffield/lazygit/blob/master/pkg/gui/controllers/helpers/window_arrangement_helper.go#L152-L175] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:284]
5. k9s (Apache-2.0) gives the header three columns, context facts left, key menu in the middle and an optional logo right, and puts crumbs and one transient flash line at the bottom; with no header it falls back to one status line. [SOURCE: https://github.com/derailed/k9s/blob/master/internal/view/app.go#L166-L180] [SOURCE: https://github.com/derailed/k9s/blob/master/internal/view/app.go#L305-L329] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:112]
6. aerc (MIT) marks a message read only after it has stayed selected in the split for a set delay and puts unread counts in the tab title template; we have neither read marks nor a split dwell. [SOURCE: https://git.sr.ht/~rjarry/aerc/blob/master/doc/aerc-config.5.scd#L269-L274] [SOURCE: https://git.sr.ht/~rjarry/aerc/blob/master/doc/aerc-config.5.scd#L371-L380] [SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:17]
7. aerc's message list split opens a message pane beside or below the list by default setting, with an empty-message string per pane. [SOURCE: https://git.sr.ht/~rjarry/aerc/blob/master/doc/aerc-config.5.scd#L232-L252] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:898]
8. iamb (Apache-2.0, ratatui) grades unread by kind, mention over notification over plain, and can sort unread rows into a section of their own; our Activity groups by run state only. [SOURCE: https://github.com/ulyssa/iamb/blob/main/src/windows/mod.rs#L51-L64] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:527]
9. ccmanager (MIT) and agent-deck both use filled, half and hollow circles for busy, waiting and idle, a shape ladder that reads without colour; our working marker is a middle dot that looks like a separator. [SOURCE: https://github.com/kbwo/ccmanager/blob/main/src/constants/statusIcons.ts#L3-L14] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:57]
10. Codex CLI's approval is a list selection with a bold question title, sentence options and Esc bound to a decline, and its status row sits above the composer as a single line with elapsed time so height never churns. [SOURCE: https://github.com/openai/codex/blob/main/codex-rs/tui/src/bottom_pane/approval_overlay.rs#L1-L12] [SOURCE: https://github.com/openai/codex/blob/main/codex-rs/tui/src/status_indicator_widget.rs#L1-L7] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:320]
11. opencode (MIT) frames a permission request and a composer with a left border stripe only, in a feedback colour, instead of a box; our chat composer draws two full-width rules. [SOURCE: https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/session/permission.tsx#L505-L515] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1687]
12. agent-of-empires gives every row an activity-age column fixed at the right edge, with the title clipped before it, so ages line up however wide the pane is; our time sits at a fixed offset after the name and the rest of the row is blank. [SOURCE: https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/render.rs#L786-L813] [SOURCE: https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/render.rs#L860-L885] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:740]

## Questions Answered
- Which terminal apps online run, watch, answer or chat with agents or bots, or are praised for their look, what do their layouts, headers, footers, colour, density and empty states do better than ours, and under which licence?

## Questions Remaining
- How Orca's traits translate
- What fills a large empty screen from our own reads
- Which VR rows change

## Ruled Out
- A logo block in the header: k9s and opencode use one, but it costs five rows and the packet forbids Orca artwork and Anthropic branding
- Charts in the k9s pulse view: our reads carry no time series to chart

## Dead Ends
- gemini-cli component names were listed but its text was not read, so no claim rests on it

## Edge Cases
- None.

## Sources Consulted
- .skilled/crates/bots-tui/src/theme.rs:57
- .skilled/crates/bots-tui/src/view/footer.rs:112
- .skilled/crates/bots-tui/src/view/header.rs:64
- .skilled/crates/bots-tui/src/view/overlay.rs:320
- .skilled/crates/bots-tui/src/view/panes.rs:1687
- .skilled/crates/bots-tui/src/view/panes.rs:284
- .skilled/crates/bots-tui/src/view/panes.rs:527
- .skilled/crates/bots-tui/src/view/panes.rs:570
- .skilled/crates/bots-tui/src/view/panes.rs:740
- .skilled/crates/bots-tui/src/view/panes.rs:780
- .skilled/crates/bots-tui/src/view/panes.rs:898
- .skilled/crates/bots-tui/src/view/tabs.rs:17
- https://git.sr.ht/~rjarry/aerc/blob/master/doc/aerc-config.5.scd#L232-L252
- https://git.sr.ht/~rjarry/aerc/blob/master/doc/aerc-config.5.scd#L269-L274
- https://git.sr.ht/~rjarry/aerc/blob/master/doc/aerc-config.5.scd#L371-L380
- https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_frame.go#L1208-L1256
- https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_frame.go#L728-L790
- https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_preview.go#L23-L45
- https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_preview.go#L665-L745
- https://github.com/derailed/k9s/blob/master/internal/view/app.go#L166-L180
- https://github.com/derailed/k9s/blob/master/internal/view/app.go#L305-L329
- https://github.com/jesseduffield/lazygit/blob/master/pkg/gui/controllers/helpers/window_arrangement_helper.go#L152-L175
- https://github.com/kbwo/ccmanager/blob/main/src/constants/statusIcons.ts#L3-L14
- https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/render.rs#L786-L813
- https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/render.rs#L860-L885
- https://github.com/openai/codex/blob/main/codex-rs/tui/src/bottom_pane/approval_overlay.rs#L1-L12
- https://github.com/openai/codex/blob/main/codex-rs/tui/src/status_indicator_widget.rs#L1-L7
- https://github.com/sst/opencode/blob/dev/packages/tui/src/routes/session/permission.tsx#L505-L515
- https://github.com/ulyssa/iamb/blob/main/src/windows/mod.rs#L51-L64

## Assessment
- New information ratio: 0.7
- 10 of 12 findings add a mechanism with a file line; two deepen iteration 1.

## Reflection
- Worked: the config manual of aerc states behaviour the README does not.
- Failed: gitui and gemini added nothing read in full.
- Next: Orca source, then our reads against the empty space.

## Recommended Next Focus
Orca desktop and mobile source: tokens, rows, states, attention order, composer and approvals.

