# Iteration 4: Independent freshness in a combined overview

**Captured at:** 2026-12-02 16:01:37 UTC

## Focus

Frontier node F-2-007 (depth 2, scope .skilled/crates/bots-tui/src/state.rs and src/app.rs): Can bots-tui combine status, activity, inbox, and routines in a read-only overview without overstating freshness when each CLI read succeeds, fails, or goes stale independently?

## Actions Taken

- Re-read the lineage config, state, strategy, and steer status; the reducer's Next Focus still names F-2-007 and no steer file is present.
- Traced the four read surfaces through `Remote<T>`, `refresh`, `on_fetched`, successful storage and failed-read handling; checked the pane state tests and existing empty Activity rendering.
- Compared the model payload fields with the current tab-polling rule to determine what an overview can display and which freshness claims its data supports.

## Findings

1. The four read-only surfaces already have separate `Remote<T>` state: last successful timestamp, last error, in-flight bit, generation and retained rows; pane state is independently derived as loading, error, stale, empty or rows. This supports a composite view with a per-section status and age, not one shared freshness badge. [SOURCE: .skilled/crates/bots-tui/src/state.rs:81-124,769-784]

2. Polling currently requests Status and Inbox on every refresh, but only fetches Activity, Routines or Chat for the active tab; it schedules the next poll five seconds later. A combined Activity overview that promises all four sections are current would need to request Routines too while that overview is active, using the existing read surface and without adding a tab or key. [SOURCE: .skilled/crates/bots-tui/src/state.rs:959-997] [SOURCE: .skilled/crates/bots-tui/src/data.rs:126-162]

3. Each successful surface read stores its own `state.now` as `last_ok_at` and clears only that surface's error; a failure records the error on its own surface without replacing its last successful timestamp or payload. The pane tests confirm that failed Activity and Inbox reads keep their old rows and label the pane stale with its own age. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1025-1073,1707-1757] [SOURCE: .skilled/crates/bots-tui/tests/panes/states.rs:74-113]

4. Existing payloads expose overview-ready facts without another data dependency: status rows include bot state and listeners; Activity has grouped run rows and timestamps; Inbox has state, question, expiry and grants; Routines has switch, next-fire, last-run, failure-streak and missed-slot fields. A read-only overview can summarize those snapshots, while preserving each surface's own read state and avoiding any bot-start or scheduling control. [SOURCE: .skilled/crates/bots-tui/src/model.rs:35-72,74-115,128-151,166-202] [SOURCE: .skilled/crates/bots-tui/src/state.rs:81-94]

5. A quiet Activity body currently uses two explanatory lines plus “No row selected” in the wide detail area, so showing compact status, inbox and routine summaries there would address the previously identified sparse frame (F-1-005); that earlier layout observation is repeated here only as the space for this data-backed overview. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:93-112,282-318,569-585] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:80-110]

## Questions Answered

- F-2-007: Yes. The data and state model can support a read-only composite in the existing Activity surface. Keep timestamps, loading/in-flight and failure indicators per section; if the overview is expected to refresh all four sections, request all four through their existing reads while it is active. Do not equate an old successful payload with a fresh one just because no error is present.

## Questions Remaining

- Which Orca mobile session and approval patterns still read clearly in a 24×8 terminal with NO_COLOR, --ascii and the approved key map?
- Which context-repository and online agent terminal apps offer the strongest transferable patterns and licence evidence?
- How should the final recommendations rank across layout, header, footer, colour, interaction and content while satisfying the visual spec and constraints?

## Ruled Out

- Treating the four independent reads as one atomic snapshot or displaying one “updated” time for the whole overview; the stored success time and error belong to each surface.
- Adding a new overview tab or shortcut; the existing Activity surface can host the read-only overview without changing the approved key map.
- Treating an old payload as fresh merely because no recent error was recorded; age and error are distinct states.

## Dead Ends

- The current polling policy does not poll every payload on each tick: hidden tab data can age while the visible tab refreshes. The overview must either add its existing Routines read while active or label the age accurately. [SOURCE: .skilled/crates/bots-tui/src/state.rs:959-997]

## Edge Cases

- Ambiguous input: none; “read-only overview” is interpreted as a composite rendered inside the existing Activity surface, not a new tab.
- Contradictory evidence: none.
- Missing dependencies: none; all four payload models and independent read state exist in the crate.
- Partial success: none; source tracing answered the in-scope question.
- Workflow conflict: the dispatch routes every state record through the append gateway, while the YAML pins `graph_convergence` to bookkeeping output. Iteration and idea records use the gateway; convergence followed the YAML command and its own internal recording behavior, with no direct projection write. [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:170-178,1099-1119]

## Sources Consulted

- .skilled/crates/bots-tui/src/state.rs:81-124,769-784,959-997,1005-1073,1707-1772
- .skilled/crates/bots-tui/src/data.rs:104-172
- .skilled/crates/bots-tui/src/model.rs:35-72,74-115,128-151,166-202
- .skilled/crates/bots-tui/src/view/panes.rs:93-112,282-318,569-585
- .skilled/crates/bots-tui/src/view/mod.rs:80-110
- .skilled/crates/bots-tui/tests/panes/states.rs:74-113
- .skilled/commands/deep/assets/deep-research.yaml:170-178,1099-1119

## Assessment

- New information ratio: 0.80; three findings add new flow/state evidence and two extend the already noted independent-freshness and sparse-body observations.
- Questions addressed: F-2-007.
- Questions answered: F-2-007.

## Reflection

- What worked and why: following the refresh path from surface selection through per-surface storage and errors showed exactly when a composite is current and when it is only showing a last-known snapshot.
- What did not work and why: the pane-state enum calls a failed later read “stale” but does not by itself age a successful hidden-tab payload; timestamp age must remain separately visible in an overview.
- What I would do differently: inspect the minimum terminal frames and existing overlay constraints next, then survey each context repository for actual terminal interfaces before leaning on web examples.

## Recommended Next Focus

Check mobile-to-terminal session and approval patterns at 24×8, NO_COLOR, --ascii and existing keys, then use the remaining depth-3 frontier for a tightly scoped terminal-rendering feasibility pass.
