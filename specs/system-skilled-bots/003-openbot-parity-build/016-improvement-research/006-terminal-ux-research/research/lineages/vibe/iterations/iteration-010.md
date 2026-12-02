# Iteration 10: Ranking, licences and the patterns that were rejected

## Focus

The ranking pass: order the collected opportunities by value to the operator against effort, fix each row's licence and key-map consequence, and record the patterns that were considered and rejected.

## Findings

1. The key map is approved at 84 rows across eight contexts, so a row that changes a key must name the keys it changes and cannot silently re-purpose one. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md:265]
2. The key map's own approval line reads `| **Approved** | Met |`, so the map is a closed contract rather than a draft that a new row may edit freely. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md:266]
3. UI-30 is the only unbuilt UI row that a 018 child owns, and it waits on child 013's grant store, so it cannot be ranked as a row this crate can build alone. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md:839]
4. UI-31 is deferred with no owner of the payload field it reads, so it is not a buildable row and is excluded from the ranking rather than ranked low. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md:862]
5. turnstone is Apache-2.0, which makes its line-buffered markdown renderer the one surveyed artefact whose code can be lifted, with its notice. [SOURCE: specs/system-skilled-bots/context/turnstone-main/pyproject.toml:10]
6. openhuman-tui is GPL-3.0, so its diff overlay is a pattern to mirror and never code to lift. [SOURCE: specs/system-skilled-bots/context/openhuman-main/LICENSE:1]
7. lazygit is MIT, so its undo and filter patterns are liftable with notice, and the same holds for the other MIT terminal applications surveyed. [SOURCE: https://github.com/jesseduffield/lazygit]
8. The crate depends on six crates, ratatui, crossterm, serde, serde_json, unicode-width and libc, so a markdown renderer has to be hand-written rather than pulled in as a dependency. [SOURCE: .skilled/crates/bots-tui/Cargo.toml:18]
9. The transcript already wraps every message line to the pane width minus four columns, so markdown rendering is a styling pass over lines that already exist rather than a new layout. [SOURCE: .skilled/crates/bots-tui/src/state.rs:3615]
10. The command palette already ranks a word-start match above a near match, so a palette over every action reuses the existing rank rather than adding one. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1374]
11. The numbered approval list is already built and asserted, `1. Approve once` and `2. Deny`, so the approval rows are not candidates for the ranking. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:481]
12. `Ctrl+L` redraw and `Ctrl+Z` suspend are already bound, so a redraw or suspend row would collide with an approved key and is not a candidate. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:112]
13. The Help context already exists and is fed by the same table as the footer, so a help improvement is a content change rather than a new screen. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:348]
14. The colour decision is one four-line function, so adding the missing tty condition is a two-line change at a single site. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:101]
15. `elapsed_label` already turns a millisecond span into a stable-width label, so a spinner is a glyph animation over an existing timer rather than a new timer. [SOURCE: .skilled/crates/bots-tui/src/state.rs:3661]

## Ranking Method

Value is the operator's gain: High when the surface is one the operator meets on every send or every read, Medium when it is met on a specific task, Low when it is a preference. Cost is the effort inside this crate: S is one file and no new dependency, M is two or three files or a new state mode, L is a new subsystem or a new dependency. A row ranks above another when its value is higher, and within a value band the lower cost ranks first. A row that changes a key ranks below an equal-value row that does not, because the key map is approved and every change costs a re-approval.

## Ruled Out

- Ranking UI-30 and UI-31 as rows. Both are blocked outside this crate, so ranking them would put an unbuildable row in front of a buildable one.
- Ranking a redraw or suspend row. Both keys are already bound, so the row would be a no-op.
- Ranking a full markdown parser. The line-buffered subset covers what a chat reply uses at a fraction of the cost.

## Dead Ends

- A licence for the Claude Code patterns. Its documentation is public but its code is not, so every Claude Code row is `Licence: none` and mirrors the interaction only.
- A cost estimate in hours. The crate has no build-time baseline in this packet, so cost stays S, M or L rather than a number.

## Edge Cases

- Ambiguous input: "value to the operator" has no measured source. The rubric above is the stated interpretation, and it is recorded so a later pass can disagree with the rubric rather than with the order alone.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: the ranking is a judgement over cited evidence, not a measurement, and it is labelled as such.

## Sources Consulted

- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md:265
- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md:266
- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md:839
- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md:862
- specs/system-skilled-bots/context/turnstone-main/pyproject.toml:10
- specs/system-skilled-bots/context/openhuman-main/LICENSE:1
- https://github.com/jesseduffield/lazygit
- .skilled/crates/bots-tui/Cargo.toml:18
- .skilled/crates/bots-tui/src/state.rs:1374
- .skilled/crates/bots-tui/src/state.rs:3615
- .skilled/crates/bots-tui/src/state.rs:3661
- .skilled/crates/bots-tui/src/view/overlay.rs:481
- .skilled/crates/bots-tui/src/keys.rs:112
- .skilled/crates/bots-tui/src/keys.rs:348
- .skilled/crates/bots-tui/src/lib.rs:101

## Assessment

- New information ratio: 0.67
- Questions addressed: the order of the opportunities, the licence of each source, and the key-map consequence of each row.
- Questions answered: the ranking question, with the rubric stated so the order can be audited.

## Reflection

- What worked and why: reading the key map's approval line before ranking fixed the tie-break rule, because a closed contract turns every key change into a cost rather than a free choice.
- What did not work and why: looking for a build-time baseline to turn S, M and L into hours found none in the packet, so the cost column stays ordinal. The search assumed a measurement the packet does not carry.
- What I would do differently: establish the cost rubric from the crate's own file layout before reading the sources, because the layout is what makes a cost estimate defensible.

## Recommended Next Focus

None. The ten iterations are spent, and the synthesis writes the survey, the ranked table, the top fifteen and the rejected patterns from the evidence recorded here.
