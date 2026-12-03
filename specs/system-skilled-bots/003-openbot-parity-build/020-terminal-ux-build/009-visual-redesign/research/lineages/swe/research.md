# Research: bots-ui terminal visual redesign — swe lineage (F-1-003 context-repo survey)

Lineage `fanout-swe-1796225077167-4ecsfd`, frontier share F-1-003 + children F-2-004..007: which terminal, chat, inbox and approval surfaces the context repos expose and what they do better than bots-ui. Six iterations, all frontier nodes answered. Orca's own desktop/mobile sources are a sibling frontier share; rows below cite Orca-descendant behaviour through OpenBot (the Orca-descendant app, MIT) where evidence exists, and are marked where direct Orca citation is owned by siblings.

## Orca Look

| Trait | Desktop source | Mobile source | Terminal translation | Keeps without colour |
|---|---|---|---|---|
| One accent, status by glyph | OpenBot one-colour doctrine, app-guidelines.md; primary dot bots-panel.tsx:151-157 | same scheme per doctrine | accent reserved for waiting/busy states only | glyphs `!` `❯` dot carry the state |
| Unread = semibold + dot | channel-item-content.tsx:42-48,92 | same row grammar | bold row text + mark column | weight and mark alone |
| Waiting row tint | board-row.tsx:109-115 warning/10+30 | same card | `!` gutter in needs_you colour | `!` glyph, no fill needed |
| Single badge count on icon corner | attention.tsx:293-320 BotsNavBadge | same badge | count inside tab label `2 Inbox·3` | the number itself |
| Quiet renders nothing | attention.tsx:284-293 (no badge at zero) | same | hide badge and empty segments entirely | absence is the state |
| Row folds by its own width | board-row.tsx:24-40 @container 40rem | narrow stacks actions under | meta/actions drop to next line at pane floor | order, never cut content |
| Expandable rows under border | bots-panel.tsx:175-179 border-l indent | same list | `❯` expand mark + 2-space indent | indent and mark |
| Error says so with Retry | bots-panel.tsx:249-262 | same | error body + retry key | wording and key |
| Pinned-first ordering | bots-panel.tsx:82-83 pinnedFirst | same | pinned group heading first | order |
| Meta joined by mid-dot | board-row.tsx:136-145 `·` pieces | same | fixed columns already do this | spacing |

## Terminal App Survey

| Source | Terminal UI | Better than ours | Licence | Evidence |
|---|---|---|---|---|
| OpenBot-main | none (web sidebar/chat) | needs-you board, badge count, unread semibold, container-query rows | MIT | app/src/components/app-sidebar/bots-panel.tsx; needs-you/board-row.tsx; bot-profile/attention.tsx |
| openhuman-tui | real ratatui TUI | one generic overlay shell (22 kinds), mouse hit targets, Fenwick viewport cache, expandable entries, Thinking dim kind | MIT | crates/openhuman-tui/src/cockpit.rs:8-96; actions.rs; viewport.rs:8-50; state.rs:28-245 |
| OpenGhost-main | none (web) | transcript virtualization + first-block anchor, whole-write when unwatched, priority-ordered panel collapse, live demo toggles | MIT | thread-window.js:2-60; stream-view.js:1-106; side-panels.js:3-50; settings-composer.js |
| OpenMausBot-main | none (web) | ask-cards with inbox copies that auto-close; per-turn tool-approval with grant scope | Apache-2.0 | server/host/ask-cards.ts; server/host/chat-tool-approval.ts |
| rakazo-main | none (web/mobile/desktop) | effect-bound approval card (secret redaction, onceOnly, receipt, unattended expiry); routines in chat + mention batcher | Apache-2.0 | packages/adapters/src/approvals/approval-ask.ts:30-50; approval-expiry.ts; packages/core/src/routines/ |
| buzz-main | buzz-cli | feed facets mentions/needs_action/activity/agent_activity + channel_unread counts | Apache-2.0 | crates/buzz-cli/src/commands/feed.rs:1-20; channel_unread.rs |
| tinychannels-main | none (client lib) | in-chat approval prompts per provider capability | GPL-3.0 (pattern only, nothing lifted) | README.md:30-40 src/approvals/ |
| hermes-muse-main | plugin status page | no inbox at all: follow-ups arrive in chat | MIT | dashboard/dist/index.js; plugin_api.py |
| turnstone-main | none (web console) | snapshot+delta SSE, dash-grid fixed columns 68/110/1fr/56/44, launcher home with cached pickers, by-project rail | Apache-2.0 | turnstone/console/static/app.js:1-30; style.css:371-390 |
| lazygit (online) | TUI | status panel + command log fill wide layouts; legend footer | MIT | https://github.com/jesseduffield/lazygit |
| k9s (online) | TUI | fixed-column resource tables + breadcrumb header readable at any width | Apache-2.0 | https://github.com/derailed/k9s |

## Recommendations

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
|---|---|---|---|---|---|---|
| OX-01 | Source: OpenBot-main. Ours: inbox rows are fixed columns with an answer overlay; a question is not a card in the watched stream. Target: needs-you items render as one row shape (icon mark, title, meta) and the chat transcript can hold an answered card. | layout | High | L | SOURCE .skilled/crates/bots-tui/src/view/panes.rs:939; SOURCE specs/system-skilled-bots/context/OpenBot-main/app/src/components/needs-you/board-row.tsx:24-175 | Redesign: new. Key map: unchanged. Licence: MIT. Files: src/view/panes.rs src/state.rs. First check: inbox row composes mark+title+meta from one shape. |
| OX-02 | Source: OpenBot-main. Ours: Activity groups have no per-bot status mark. Target: per-bot group header carries orb mark, name, waiting dot, expandable rows under an indent. | layout | High | M | SOURCE .skilled/crates/bots-tui/src/view/panes.rs:624; SOURCE specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/bots-panel.tsx:121-181 | Redesign: VR-06. Key map: unchanged. Licence: MIT. Files: src/view/panes.rs. First check: activity group header shows mark+name+dot. |
| OX-03 | Source: OpenBot-main. Ours: tab labels hold no waiting count. Target: needs-you count inside the Inbox tab label, nothing at zero. | header | High | S | SOURCE .skilled/crates/bots-tui/src/view/tabs.rs:75-78; SOURCE specs/system-skilled-bots/context/OpenBot-main/app/src/components/bot-profile/attention.tsx:293-310 | Redesign: VR-03. Key map: unchanged. Licence: MIT. Files: src/view/tabs.rs src/state.rs. First check: label reads `2 Inbox·3` with 3 waiting, `2 Inbox` with 0. |
| OX-04 | Source: OpenBot-main. Ours: no unread concept; selection is REVERSED only. Target: unread inbox/activity rows draw bold + dot mark, reading clears it. | colour | High | M | SOURCE .skilled/crates/bots-tui/src/view/panes.rs:939-972; SOURCE specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx:42-92 | Redesign: VR-01 and VR-06. Key map: unchanged. Licence: MIT. Files: src/theme.rs src/view/panes.rs src/state.rs. First check: unread row differs from read row by weight+glyph alone under NO_COLOR. |
| OX-05 | Source: openhuman-tui. Ours: Overlay, Palette and Help are three bespoke structs. Target: one row-list overlay shell (kind, title, rows, selected, filter, status) hosts answer, palette, help, settings. | interaction | High | M | SOURCE .skilled/crates/bots-tui/src/state.rs:148-215; SOURCE specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs:8-77 | Redesign: VR-10. Key map: unchanged. Licence: MIT. Files: src/state.rs src/view/overlay.rs. First check: palette and help render through the shared shell. |
| OX-06 | Source: buzz-main. Ours: inbox filter is one free-text input. Target: type facets (mentions, needs action, activity, agent activity) as a caption row or filter shorthand. | content | Medium | S | SOURCE .skilled/crates/bots-tui/src/view/panes.rs:863-880; SOURCE specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/commands/feed.rs:1-20 | Redesign: VR-06. Key map: unchanged. Licence: Apache-2.0. Files: src/view/panes.rs src/state.rs. First check: facet word narrows rows like the text filter. |
| OX-07 | Source: turnstone-main + OpenGhost-main. Ours: a wide terminal leaves the body mostly empty. Target: fixed-column tables sized like dash-grid, grouped lists and aggregates fill width; detail column folds first, wanted-vs-room remembered. | layout | High | M | SOURCE .skilled/crates/bots-tui/src/view/mod.rs:47-112; SOURCE specs/system-skilled-bots/context/turnstone-main/turnstone/console/static/style.css:371-390; SOURCE specs/system-skilled-bots/context/OpenGhost-main/side-panels.js:3-20 | Redesign: VR-02 and VR-06. Key map: unchanged. Licence: Apache-2.0. Files: src/view/mod.rs src/view/panes.rs. First check: 140-col body fills with columns+groups, detail folds at 24. |
| OX-08 | Source: openhuman-tui + OpenGhost-main. Ours: chat rows window by index but re-wrap every frame. Target: cached wrapped blocks with a height index and first-visible-block anchor plus bottom follower. | layout | Medium | L | SOURCE .skilled/crates/bots-tui/src/view/panes.rs:905-915; SOURCE specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/viewport.rs:8-50; SOURCE specs/system-skilled-bots/context/OpenGhost-main/thread-window.js:2-30 | Redesign: new. Key map: unchanged. Licence: MIT. Files: src/view/panes.rs src/state.rs. First check: 10k-entry chat scrolls without per-frame rewrap. |
| OX-09 | Source: OpenGhost-main. Ours: every frame redraws the stream. Target: when no frame draws, the reply lands whole; grapheme-safe clipping of streamed text. | interaction | Medium | S | SOURCE .skilled/crates/bots-tui/src/view/panes.rs:624; SOURCE specs/system-skilled-bots/context/OpenGhost-main/stream-view.js:1-40 | Redesign: new. Key map: unchanged. Licence: MIT. Files: src/view/mod.rs src/state.rs. First check: state advances with draws suppressed. |
| OX-10 | Source: OpenBot-main. Ours: counts and labels draw at zero state. Target: badge segments and notices render nothing when quiet. | colour | Medium | S | SOURCE .skilled/crates/bots-tui/src/view/tabs.rs:75-78; SOURCE specs/system-skilled-bots/context/OpenBot-main/app/src/components/bot-profile/attention.tsx:284-300 | Redesign: VR-03 and VR-04. Key map: unchanged. Licence: MIT. Files: src/view/tabs.rs src/view/footer.rs. First check: zero-state frame contains no badge text. |
| OX-11 | Source: OpenGhost-main. Ours: help lists keys as text. Target: each help/palette row shows a one-line live preview of what the key does. | content | Low | S | SOURCE .skilled/crates/bots-tui/src/state.rs:209-216; SOURCE specs/system-skilled-bots/context/OpenGhost-main/settings-composer.js:5-45 | Redesign: VR-10. Key map: unchanged. Licence: MIT. Files: src/view/overlay.rs. First check: help row carries a dim preview phrase. |
| OX-12 | Source: tinychannels-main + rakazo-main + openhuman-tui. Ours: approvals live only in Inbox. Target: approval cards as chat transcript entries with an Approvals overlay kind; inbox holds a copy that auto-closes. | content | High | L | SOURCE .skilled/crates/bots-tui/src/state.rs:230-280; SOURCE specs/system-skilled-bots/context/tinychannels-main/README.md:30-40; SOURCE specs/system-skilled-bots/context/rakazo-main/packages/adapters/src/approvals/approval-ask.ts:30-50 | Redesign: new. Key map: unchanged. Licence: Apache-2.0 (GPL source pattern only). Files: src/state.rs src/view/panes.rs src/view/overlay.rs. First check: answering in chat clears the inbox copy. |
| OX-13 | Source: openhuman-tui. Ours: chat lines are flat; long tool output floods. Target: entries carry expanded flag; tool entries collapse to one line; thinking renders dim. | interaction | Medium | M | SOURCE .skilled/crates/bots-tui/src/state.rs:230-289; SOURCE specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/state.rs:28-67 | Redesign: VR-09. Key map: unchanged. Licence: MIT. Files: src/state.rs src/view/panes.rs. First check: collapsed tool entry draws one line. |
| OX-14 | Source: OpenBot-main + rakazo-main. Ours: busy shows a marker but no accent on the row's time/status cell. Target: busy rows tint the status cell in the accent colour. | colour | Low | S | SOURCE .skilled/crates/bots-tui/src/view/panes.rs:939-972; SOURCE specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx:59-80 | Redesign: VR-06. Key map: unchanged. Licence: MIT. Files: src/view/panes.rs src/theme.rs. First check: busy row status cell uses accent at 3:1 contrast. |

## Orca Direction

Activity (100 cols): per-bot group headers carry mark+name+dot; busy rows accent their status cell; the detail column folds under the body at narrow widths; title line carries counts.

```
┌ Activity ──────────────────────────────────────────────────────────────────────── 3 groups · 9 rows · 1 stale ┐
│ ❯ ● nova          4 rows   · working 2m                                                                      │
│     ⏱ tests           running  2m    cargo test -p bots-core                                                 │
│     ✓ deploy          ok       14m   rolled out r812                                                         │
│   ● kestrel       3 rows   · waiting                                                                         │
│     ! review          needs you 5m   approve the diff plan                                                   │
│     ⏱ lint            running  5m                                                                            │
│   ○ wren          2 rows   · idle                                                                            │
│     ✓ backup          ok       1h                                                                            │
╰ detail: nova ▸ tests — 14 lines of log tail, exit pending ══════════════════════════════════════════════════╯
```

Inbox (100 cols): one row shape; open rows carry `!` in the gutter and bold title while unread; meta is one muted line of pieces; expired items collapse to a note; the tab label holds the count.

```
┌ Inbox ───────────────────────────────────────────────────────────────────────────── 3 open · 1 expired · f:all ┐
│ ❯ ! nova      decision   5m    approve the diff plan for crates/bots-core                                    │
│       asks: Allow once · Allow here · Deny                                        in #ops · asked 5m ago     │
│   ! kestrel   question   9m    which channel should the release notes post to?                               │
│       type your answer                                                          in #releases · asked 9m ago│
│   · wren      reminder   1h    standup summary is due                                                        │
│                                                                                                            │
│   1 expired item moved below — it closed itself when the run ended                                         │
╰ facets: all · mentions · needs action · agent activity ═════════════════════════════════════════════════════╯
```

Chat (100 cols): transcript holds user/assistant/tool/system kinds; tool entries fold to one line; an approval card sits in-stream; composer box accents only while typing.

```
┌ Chat · nova ─────────────────────────────────────────────────────────────────────────── #ops · streaming ┐
│ you          run the flaky test with the seed from CI                                                    │
│ nova         running `cargo test -p bots-core -- --seed 9x41`                                            │
│ ▸ tool       cargo test — 41 lines collapsed                              (enter expands)                │
│ nova         the seed reproduces it; the failure is in retry backoff                                     │
│ ╭ approval ─────────────────────────────────────────────────────────────── in-stream · expires 15m ╮    │
│ │ nova wants to run `git push origin fix/backoff`                                                    │    │
│ │ (a)llow once   allow (h)ere   (d)eny                                                             │    │
│ ╰──────────────────────────────────────────────────────────────────────────────────────────────────╯    │
│ thinking     weighing two back-off curves…                                      (dimmed)                 │
│ ╭──────────────────────────────────────────────────────────────────────────────────────────────────╮    │
│ │ _                                                                                              │    │
│ ╰──────────────────────────────────────────────────────────────────────────────────────────────────╯    │
```

## Top 12

| Rank | ID | Why |
|---|---|---|
| 1 | OX-07 | The operator's first complaint: wide empty screens. Fixed columns + grouped lists + fold order fixes it at M cost. |
| 2 | OX-01 | The card-in-stream model is the deepest cross-repo pattern; reframes inbox and chat together. |
| 3 | OX-03 | One count on the tab label answers "what needs me" without leaving the screen; S cost. |
| 4 | OX-04 | Unread bold+dot is cheap, works without colour, and closes a real gap (selection conflates with unread today). |
| 5 | OX-02 | Per-bot rows with waiting dot give Activity the identity the board gives OpenBot. |
| 6 | OX-12 | In-stream approval + auto-closing inbox copy is how three repos keep the conversation primary. |
| 7 | OX-05 | One overlay shell replaces three bespoke structs; every future surface inherits selection+filter free. |
| 8 | OX-06 | Feed facets make the inbox triage-able with one word; S cost. |
| 9 | OX-09 | Whole-write when unwatched is a correctness-adjacent rule terminals get for free. |
| 10 | OX-13 | Collapsible tool entries keep chat scannable; medium effort, daily payoff. |
| 11 | OX-10 | Rendering nothing when quiet keeps the chrome honest; S cost. |
| 12 | OX-14 | Accent on busy status cells finishes the state grammar with S effort. |

## Rejected

| Pattern | Source | Why rejected |
|---|---|---|
| Typewriter pacing of streamed replies (PACE/WAVE) | OpenGhost stream-view.js | Terminal streams lay text as it arrives; only grapheme-safety and whole-write-when-unwatched transfer (OX-09). |
| Vertical icon rail (section strip) | OpenBot section-strip.tsx | Burns a column at 80-100 chars; the existing horizontal tab strip already does the job. |
| Drag-resizable side panels | OpenGhost side-panels.js | Character grids snap to columns; only the priority-collapse order transfers (OX-07). |
| Inline action buttons on rows | OpenBot board-row.tsx | TUI rows are key-driven; primary actions stay in footer hints + answer overlay (key map frozen). |
| Standalone Notifications screen | none in scope | Notifications are inbox/feed rows or OS-level; a fourth tab adds chrome with no surface. |
| Adopting all 22 overlay kinds | openhuman cockpit.rs | bots-ui's surface set is smaller; the lesson is one shell, not the catalog (OX-05). |
| Full mouse hit-testing as core | openhuman actions.rs | Stretch only; the approved key map stays keyboard-first. |
| hermes-muse dashboard as donor | hermes-muse dist/index.js | Thin plugin status page; its real lesson is "no inbox — chat holds follow-ups" (OX-12). |
| turnstone console as TUI model | turnstone console | Browser dashboard; only snapshot/delta and dash-grid columns transfer (OX-07). |
| MiniChat pop-out windows | OpenGhost split-view.js | A terminal has no floating panes; split lives in the pane layout (OX-07). |
| Routine mention flooding | rakazo routines | No routine surface in the crate yet; when it lands, batch mentions per routine. |

## Convergence Report

- Stop reason: converged (frontier drained — all 5 nodes answered: F-1-003, F-2-004, F-2-005, F-2-006, F-2-007)
- Total iterations: 6 (of max 10)
- Questions answered: 5 / 5
- New-info ratios: 0.94 → 0.81 → 0.85 → 0.83 → 0.86 → 0.84
- Limit check: every OX row keeps the hard limits — no new Cargo deps, key map untouched (each Plan seed says unchanged), glyph+weight carry state under NO_COLOR/--ascii/TERM=dumb, 24/100/140 widths and 24x8 floor preserved, ≥3:1 contrast rows flagged, no Orca naming or artwork copied, MIT/Apache-2.0 sources cited by path (tinychannels GPL-3.0 used as pattern only).
