# Iteration 10: the operator's day-one journey across the CLI, the screen and the approvals surface

## Focus
Broadened angle, the last of the run. The iteration asked what a first day looks like across the three surfaces — the `bots` CLI, the `bots ui` terminal screen and the approvals path — and which surface teaches the operator what to do next. Scope read: the `ui` verb in `.skilled/bin/bots.cjs`, the `bots-tui` view modules (`panes.rs`, `banner.rs`, `keys.rs`), and three web sources on agent-console onboarding and empty states.

## Actions Taken
1. Read the `ui` verb for the crate check, the binary check, the contract check and the environment override.
2. Read `panes.rs` for every empty-state line and the error and stale notes.
3. Read `banner.rs` for the needs-you banner's text, count and suppression rule.
4. Read `keys.rs` for the key map and its repetition across contexts.
5. Searched the web for comparable agent-console onboarding and for empty-state design guidance.

## Findings
1. `bots ui` refuses on a fresh install: the verb needs `.skilled/crates/bots-tui` and a built `bots-ui` binary and returns exit 4 with `ui-unavailable` or `ui-not-built`, so the surface with the richest empty states is the one the operator cannot reach without a cargo build. [SOURCE: .skilled/bin/bots.cjs:1985] [SOURCE: .skilled/bin/bots.cjs:1997]
2. The screen teaches in every empty state and the CLI teaches in none: the routines pane draws three lines explaining what a routine is, the activity pane two, the inbox pane two, and the chat pane names the key to press, while the CLI's equivalents print one bare line or nothing. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:49] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:92] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:98] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:65]
3. The screen tells a failed read from an empty list: `ERROR_NOTE` reads "No rows yet. The last read failed." and `CHAT_ERROR_NOTE` reads "No messages yet. The last read failed.", so a broken read never reads as an empty repository. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:103] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:56]
4. The screen keeps stale data and says so: `STALE_NOTE` reads "Messages from the last successful read stay on screen.", which is the honesty pattern a single-shot CLI line cannot express. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:71]
5. The screen has a needs-you banner with a count and a key: `! {count} pending approvals · {key} → inbox`, and it draws nothing when nothing waits, so the count is the only always-on signal the operator gets. [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:52] [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:73]
6. The banner's pluralisation is hand-rolled for two cases and zero is handled by an early return, so the noun never has to carry the empty case. [SOURCE: .skilled/crates/bots-tui/src/view/banner.rs:60]
7. The key map is one map: four tabs on Alt+1 to Alt+4, `[` and `]` to move, Ctrl+P for the palette, `?` for help and Ctrl+C or Ctrl+D to quit, repeated identically for the main and inbox contexts, so the operator learns it once. [SOURCE: .skilled/crates/bots-tui/src/view/keys.rs:21] [SOURCE: .skilled/crates/bots-tui/src/view/keys.rs:77]
8. A comparable agent TUI shipped a first-run check page and an empty-session welcome screen because a new user's first run showed "14 look-alike tools with no installed mark" and a box "full of jargon", which is the same shape as the skilled bots first run. [SOURCE: https://github.com/asheshgoplani/agent-deck/pull/3056]
9. Empty-state guidance separates the first-run case from the filtered-to-nothing case and warns that the second "should celebrate or acknowledge, not re-teach", so one empty line cannot serve both. [SOURCE: https://www.72technologies.com/blog/empty-states-as-onboarding-design]
10. NN/g's guidance treats the empty state as the place to link documentation and offer the first action from inside it, which is what the routines pane's three lines do and what the CLI does not. [SOURCE: https://www.nngroup.com/articles/empty-state-interface-design/]
11. The Carbon design system notes empty states "are often treated as an afterthought" and become essential when designed, which matches the split here: the screen designed them and the CLI did not. [SOURCE: https://www.carbondesignsystem.com/building-blocks/core/patterns/empty-states]
12. The `ui` verb checks a payload contract version against the binary's `--version` line and refuses `ui-contract-mismatch` on a mismatch, so a stale binary is caught rather than drawn wrong, which is a strength worth keeping. [SOURCE: .skilled/bin/bots.cjs:2003]
13. `BOTS_UI_BIN` lets the operator point the verb at any binary and the override skips both the crate check and the build check, so the one path that works on a fresh install is an environment variable. [SOURCE: .skilled/bin/bots.cjs:1978]

## Ruled Out
- Reading the `ui-not-built` refusal as a defect: shipping a Rust binary in a source checkout is a real constraint, so the opportunity is a printed build command and a fallback, not a bundled binary.
- Reading the banner's hand-rolled pluralisation as a bug: two cases plus an early return is correct for a count that is never negative, so it is recorded as a shape note rather than an opportunity.

## Dead Ends
- Looking for a CLI equivalent of the screen's empty-state teaching: no verb prints a second explanatory line, so the gap is uniform across the CLI rather than local to one verb.

## Edge Cases
- Ambiguous input: the broadened focus was chosen by this lineage; the alternative was to stop early, which the max-iterations policy forbids.
- Contradictory evidence: none.
- Missing dependencies: the `bots-ui` binary is not built in this checkout, so the screen was read from its source rather than observed running; the findings rest on the view modules and are marked as source evidence.
- Partial success: none.

## Sources Consulted
- `.skilled/bin/bots.cjs:1978`
- `.skilled/bin/bots.cjs:1985`
- `.skilled/bin/bots.cjs:1997`
- `.skilled/bin/bots.cjs:2003`
- `.skilled/crates/bots-tui/src/view/panes.rs:49`
- `.skilled/crates/bots-tui/src/view/panes.rs:56`
- `.skilled/crates/bots-tui/src/view/panes.rs:65`
- `.skilled/crates/bots-tui/src/view/panes.rs:71`
- `.skilled/crates/bots-tui/src/view/panes.rs:92`
- `.skilled/crates/bots-tui/src/view/panes.rs:98`
- `.skilled/crates/bots-tui/src/view/panes.rs:103`
- `.skilled/crates/bots-tui/src/view/banner.rs:52`
- `.skilled/crates/bots-tui/src/view/banner.rs:60`
- `.skilled/crates/bots-tui/src/view/banner.rs:73`
- `.skilled/crates/bots-tui/src/view/keys.rs:21`
- `.skilled/crates/bots-tui/src/view/keys.rs:77`
- `https://github.com/asheshgoplani/agent-deck/pull/3056`
- `https://www.72technologies.com/blog/empty-states-as-onboarding-design`
- `https://www.nngroup.com/articles/empty-state-interface-design/`
- `https://www.carbondesignsystem.com/building-blocks/core/patterns/empty-states`

## Assessment
- New information ratio: 0.95
- Questions addressed: What does a first day look like across the CLI, the terminal screen and the approvals path, and which surface teaches the operator what to do next?
- Questions answered: What does a first day look like across the CLI, the terminal screen and the approvals path, and which surface teaches the operator what to do next?

## Reflection
- What worked and why: reading the screen's view modules as a set made the contrast with the CLI a single comparison rather than ten separate observations, because every pane carries its own empty-state constant.
- What did not work and why: the screen could not be observed running because the binary is not built here, so the findings rest on source and the limitation is recorded rather than glossed.
- What I would do differently: read the `ui` verb's refusal paths before the view modules, because the build requirement reframes the whole day-one story and it was found last.

## Recommended Next Focus
The run has reached its iteration cap. The next step is synthesis: rank the opportunities gathered across all ten iterations into one table, with a phase-shaped plan seed per row.
