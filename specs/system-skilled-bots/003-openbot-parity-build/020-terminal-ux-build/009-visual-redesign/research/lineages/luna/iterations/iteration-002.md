# Iteration 2: Sparse large-terminal layout

**Captured at:** 2026-12-02 15:50:20 UTC

## Focus

Frontier node F-1-005 (depth 1, scope .skilled/crates/bots-tui/src/view and the bots CLI JSON reads, against the sources above): What do good terminal apps do with a large terminal and little data, such as 140 by 40 with ten rows, and which of those fill the empty space with useful content that our bots CLI reads already provide?

## Actions Taken

- Re-read the lineage config, state projection, strategy, and steer file status before selecting the frontier node. The state contains one prior iteration and the strategy points to F-1-005; no steer file is present.
- Read the existing TUI layout, pane behavior, payload models, readme, and earlier terminal UX survey. The screenshot index named in the brief is absent from this checkout; its read-only copy was available in the sibling 020.008 worktree.
- Compared the current screen with K9s Pulse and btop's official UI/configuration descriptions, and checked OpenHuman's wide-screen transcript layout as a less relevant alternative.

## Findings

1. The built screen reserves seven rows for chrome, gives the body the remaining rows, and at 120+ columns always divides off a 48-column detail area with a vertical rule spanning the whole body. Empty Activity still draws just two list lines and a three-line “No row selected” detail; the empty area below remains unused. The captured index includes 140×40 empty and ten-row states, confirming those comparison cases exist. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:80-110] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:282-318,373-385,569-585] [SOURCE: ../638-openbot-020-008-screen-captures/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md:1-22]

2. The current CLI reads already contain enough passive data for a compact overview without a new endpoint: status rows include bot state and checkout, listeners include channel state, activity groups include run state/time/actor, inbox items include question/state/expiry/grants, and routines include next-fire and failure-streak fields. Summary content should preserve each source's freshness instead of making a stale pane look current. [SOURCE: .skilled/crates/bots-tui/src/model.rs:42-72] [SOURCE: .skilled/crates/bots-tui/src/model.rs:85-115] [SOURCE: .skilled/crates/bots-tui/src/model.rs:128-150] [SOURCE: .skilled/crates/bots-tui/src/model.rs:174-202] [SOURCE: .skilled/crates/bots-tui/src/state.rs:111-124]

3. K9s adds a separate Pulses overview that aggregates salient resource states and health/activity metrics, then lets the operator open the corresponding resource table and return. The useful transfer is an at-a-glance, read-only overview grounded in loaded bot data; a separate new tab or key is unnecessary under the fixed key map. [SOURCE: https://github.com/derailed/k9s/blob/master/change_logs/release_v0.16.0.md] [SOURCE: https://github.com/derailed/k9s]

4. btop's screen composes several persistent data boxes, allows box visibility and presets to vary, and documents a TTY mode with simpler symbols. For bots-tui, this supports a responsive panel composition, but bot payloads are state snapshots rather than sampled metric series, so text counts and labeled state summaries fit better than invented charts. [SOURCE: https://github.com/aristocratos/btop/blob/main/README.md] [SOURCE: https://github.com/aristocratos/btop/blob/main/LICENSE]

## Questions Answered

- What useful content can occupy a wide screen when a list is short? A compact health and activity overview can use the existing status, listener, inbox, activity, and routine payloads; K9s and btop show that dashboards use independent panels to make overview data legible.

## Questions Remaining

- Which independently refreshed payloads can be combined in an overview, and how should a stale or failed read be labeled without implying that all sections share one freshness time?
- Orca mobile flows, the remaining context-repository surfaces, and online agent terminal apps remain open.

## Ruled Out

- A new overview tab with a new shortcut: this would change the approved key map. Prefer an overview inside the existing Activity layout.
- Btop-style time-series graphs: the current payload models do not expose sampled metric history.
- OpenHuman's transcript-first layout as a model for filling sparse Activity or Inbox screens: its README says wide screens keep the same compact header, transcript, composer, and status layout. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:34-36]

## Dead Ends

- The current empty-pane copy cannot fill a 140×40 viewport by itself; adding more generic empty-state prose would still leave most of the body without useful bot state. [INFERENCE: based on .skilled/crates/bots-tui/src/view/panes.rs:93-112,569-585 and .skilled/crates/bots-tui/src/view/mod.rs:80-110]

## Edge Cases

- Ambiguous input: selected the large-terminal, low-row-count portion of F-1-005 and used the available payloads as the constraint for useful content.
- Contradictory evidence: none.
- Missing dependencies: the requested screenshot index path is not present in this checkout; a copy in the sibling 020.008 worktree supplied the shot names and dimensions. Screenshot pixels were not treated as inspected evidence.
- Partial success: none; source code and alternative dashboard references answered the focus.
- Workflow conflict: the workflow pins `graph_convergence` to `bookkeeping_log` and says it is never routed through the gateway, while the dispatch directs every state record through that gateway. I followed the workflow's event schema, did not submit a known-refusing bookkeeping row, and recorded this conflict here. [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:170-178,1119]

## Sources Consulted

- .skilled/crates/bots-tui/src/view/mod.rs:80-110
- .skilled/crates/bots-tui/src/view/panes.rs:93-112,282-318,373-385,427-494,526-585
- .skilled/crates/bots-tui/src/model.rs:19-72,74-115,117-202
- .skilled/crates/bots-tui/src/state.rs:111-124
- .skilled/crates/bots-tui/README.md:17-23
- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md:64-91
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:34-36
- ../638-openbot-020-008-screen-captures/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md:1-22
- https://github.com/derailed/k9s/blob/master/change_logs/release_v0.16.0.md
- https://github.com/derailed/k9s
- https://github.com/aristocratos/btop/blob/main/README.md
- https://github.com/aristocratos/btop/blob/main/LICENSE

## Assessment

- New information ratio: 0.75 (two findings are new to this lineage; the K9s and btop layout patterns extend app families already listed in the earlier TX survey).
- Questions addressed: F-1-005 sparse wide-terminal layout and existing data sources.
- Questions answered: F-1-005.

## Reflection

- What worked and why: inspecting the payload structs alongside the renderer showed that the blank region can host an overview without adding CLI reads or dependencies.
- What did not work and why: the current checkout lacks the requested screenshot index, so only its sibling copy could confirm capture names and sizes; no screenshot appearance claim is made from the index.
- What I would do differently: inspect per-payload refresh/error behavior before recommending any merged status summary.

## Recommended Next Focus

Investigate the freshness contract for the status, activity, inbox, and routines remotes, then continue with the open Orca mobile frontier node.
