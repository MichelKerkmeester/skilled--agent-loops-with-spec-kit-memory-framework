# Iteration 8: Recovery: second sources for the layout answers and the citation graph

## Focus
[All tracked questions are resolved]

Recovery pass. The stop was blocked on source diversity for every answered node because iterations 1 to 7 declared FINDING nodes in their graph events, which stops the upsert from deriving SOURCE nodes and CITES edges. This pass records the SOURCE and CITES links for every finding already in the deltas, with the same ids the derivation uses, and adds second sources for the layout findings, the weakest-sourced answer.

## Actions Taken
- Read upsert.cjs derivation and the convergence source count
- Fetched television layout.rs and LICENSE, yazi preset, ratatui flex.rs and borders.rs, lazygit window arrangement, k9s pulse.go and logo.go

## Findings
1. television (MIT, ratatui) splits results and preview by a configured percentage and has a landscape and a portrait orientation, so a ratatui app of our kind already stacks the preview under the list on a tall narrow screen. [SOURCE: https://github.com/alexpasmantier/television/blob/main/television/screen/layout.rs#L77-L80] [SOURCE: https://github.com/alexpasmantier/television/blob/main/television/screen/layout.rs#L268-L299] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283]
2. yazi's default column ratio is 1 to 4 to 3, so its preview takes three eighths of the width; ours takes 47 of 140 columns, a third, while the list keeps the rest even when it holds a few short rows. [SOURCE: https://github.com/sxyazi/yazi/blob/main/yazi-config/preset/yazi-default.toml#L7] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:39]
3. lazygit picks portrait mode on its own when the width is at most a set maximum and the height at least a set minimum, which is the rule a stacked detail under the list needs. [SOURCE: https://github.com/jesseduffield/lazygit/blob/master/pkg/gui/controllers/helpers/window_arrangement_helper.go#L152-L164] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36]
4. ratatui 0.30 already ships Flex Center and the Rounded and Thick border types, so a centred empty state and the redesign's rounded card need no new crate. [SOURCE: https://github.com/ratatui/ratatui/blob/main/ratatui-core/src/layout/flex.rs#L128-L148] [SOURCE: https://github.com/ratatui/ratatui/blob/main/ratatui-widgets/src/borders.rs#L59-L81] [SOURCE: .skilled/crates/bots-tui/Cargo.toml:1]
5. k9s (Apache-2.0) has a pulse view that lays its summary tiles on a grid, the overview a cluster tool shows when there is little to list, beside a fixed width logo block in the header. [SOURCE: https://github.com/derailed/k9s/blob/master/internal/view/pulse.go#L83] [SOURCE: https://github.com/derailed/k9s/blob/master/internal/ui/logo.go#L18-L22] [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:121]

## Questions Answered
- None in full.

## Questions Remaining


## Ruled Out
- Recording the earlier findings again as new FINDING rows: the CITES links attach to the existing ids instead

## Dead Ends
- None.

## Edge Cases
- Graph omission: iterations 1 to 7 declared FINDING nodes in graphEvents, which suppresses the derived SOURCE and CITES evidence; fixed by explicit SOURCE and CITES events in this pass, no earlier file rewritten.

## Sources Consulted
- .skilled/crates/bots-tui/Cargo.toml:1
- .skilled/crates/bots-tui/src/view/header.rs:121
- .skilled/crates/bots-tui/src/view/panes.rs:283
- .skilled/crates/bots-tui/src/view/panes.rs:36
- .skilled/crates/bots-tui/src/view/panes.rs:39
- https://github.com/alexpasmantier/television/blob/main/television/screen/layout.rs#L268-L299
- https://github.com/alexpasmantier/television/blob/main/television/screen/layout.rs#L77-L80
- https://github.com/derailed/k9s/blob/master/internal/ui/logo.go#L18-L22
- https://github.com/derailed/k9s/blob/master/internal/view/pulse.go#L83
- https://github.com/jesseduffield/lazygit/blob/master/pkg/gui/controllers/helpers/window_arrangement_helper.go#L152-L164
- https://github.com/ratatui/ratatui/blob/main/ratatui-core/src/layout/flex.rs#L128-L148
- https://github.com/ratatui/ratatui/blob/main/ratatui-widgets/src/borders.rs#L59-L81
- https://github.com/sxyazi/yazi/blob/main/yazi-config/preset/yazi-default.toml#L7

## Assessment
- New information ratio: 0.3
- Five findings, two new facts (yazi ratio, television orientation); three corroborate earlier rows with a second source.

## Reflection
- Worked: the derivation code names the exact ids.
- Failed: earlier records declared nodes and lost their citations.
- Next: stop check, then synthesis.

## Recommended Next Focus
Synthesis.

