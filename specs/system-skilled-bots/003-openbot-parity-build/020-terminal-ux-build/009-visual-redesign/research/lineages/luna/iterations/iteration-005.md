# Iteration 5: Mobile patterns at the terminal floor

**Captured at:** 2026-12-02 16:06:07 UTC

## Focus

Frontier node F-3-008 (depth 3, scope .skilled/crates/bots-tui/src/view/panes.rs and src/view/overlay.rs): Which Orca mobile session and approval patterns still read clearly in a 24x8 ratatui frame with NO_COLOR, --ascii, and only the approved key map?

## Actions Taken

- Re-read the lineage config, state, strategy and steer status; the current Next Focus is F-3-008 and no steer file is present. The frontier block says the depth cap leaves no child slots.
- Traced the 24x8 frame bands, body size, composer behavior and approval overlay inner room; checked existing floor and ASCII test cases without running tests.
- Inspected current mono/ASCII environment handling and overlay key rows, then compared those constraints to the previously sourced Orca mobile list, reply and approval hierarchy.
- Checked 020.001's key-map spec and the source path it identifies as the already-approved baseline.

## Findings

1. At the 24x8 floor, the shell's seven rows leave a one-row body. The built Chat view gives that row to the selected bot or composer; there is no vertical room for a simultaneous transcript, reply dock, request context and actions. Orca's single active pane still transfers, but mobile's fixed reply dock cannot transfer literally at this floor. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:80-110] [SOURCE: .skilled/crates/bots-tui/src/state.rs:851-863] [SOURCE: .skilled/crates/bots-tui/tests/panes.rs:149-167,322-345]

2. The approval overlay is laid out inside the body, reserving three vertical rows for its border and status. At 24x8 the body is one row, so `view_size` gives zero content rows and the draw path returns after rendering a zero-height inner panel. The existing overlay therefore cannot show Orca's request-before-actions sequence at the exact floor; reclaim chrome rows or clearly defer the approval details until a taller frame. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:58-66,164-190,320-363] [INFERENCE: from the cited 24x8 body height and overlay layout arithmetic]

3. Mono mode is enabled by non-empty `NO_COLOR` or `TERM=dumb`, and `--ascii` selects ASCII markers, focus and separators. This keeps the visual grammar readable without hue or Unicode; status words and explicit `n deny`, `y approve once`, `Enter` and `Esc` labels must remain visible after any compact reflow. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:88-104,213-227] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:104-108,157-195,221-249] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:505-632]

4. The useful mobile transfer is content order: a one-column list with Needs you first, a single selected item, then readable context before a distinct decision. At 24x8 that sequence must be staged across existing list/detail navigation and existing actions; it cannot be shown as two columns or as a multi-row dock. A full approval context needs a larger body or a responsive shell that yields rows to it. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsTab.tsx:139-203,228-273] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemPage.tsx:293-350,366-378] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:99-188,194-204] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:320-363]

5. The prompt's reference to an approved 020.001 key map does not match the checked-in child state: its spec says its `design/key-map.md` is not present and names the approved 016.004 map as the baseline that stays approved. Keep recommendations key-neutral and grounded in current `keys.rs`; any future key change belongs in the 020.001 approval path. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/spec.md:42-51,68-81] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:505-632]

## Questions Answered

- F-3-008: Explicit words, ASCII markers and a one-column priority order transfer. The fixed reply dock and full request-plus-actions approval do not fit in the current 24x8 body; the approval layout needs additional rows or responsive chrome compression. No key change is needed for this finding.

## Questions Remaining

- Which terminal agent/chat/inbox/dashboard apps offer independently evidenced patterns and useful licence/source detail?
- Which current redesign frames, VR rows, child specs 001-007 and prior TX rows are covered already, and which unlisted changes best rank against the operator's complaints?
- How should the final Orca Look, app survey, ranked recommendations and 100-column frames be assembled from the remaining evidence?

## Ruled Out

- Keeping the mobile multi-part reply/approval dock inside the current 24x8 body; the single body row cannot hold its required reading order.
- Using colour or Unicode marks as the sole status signal; both NO_COLOR and --ascii are explicit terminal modes.
- Changing the key map based on an assumed approved 020.001 artifact; its checked-in spec names 016.004 as the current approved baseline and reports the child map missing.

## Dead Ends

- At 24x8, the current overlay's calculated inner height is zero, so adding content inside its present body rectangle cannot make the approval sequence legible without giving that rectangle more rows. [INFERENCE: based on .skilled/crates/bots-tui/src/view/mod.rs:80-110 and .skilled/crates/bots-tui/src/view/overlay.rs:58-66,164-190,359-363]

## Edge Cases

- Ambiguous input: the request names an approved 020.001 map, while the child's current spec says its approval artifact is absent and 016.004 remains approved. I used the checked-in current key bindings and recommend no key changes until the child artifact is present.
- Contradictory evidence: none beyond that map-reference mismatch.
- Missing dependencies: none.
- Partial success: none; source inspection established the body/overlay limits and mode behavior.
- Workflow conflict: the workflow pins `graph_convergence` to bookkeeping rather than the append gateway; iteration state used the gateway, while convergence used its configured command with no direct projection write. [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:170-178,1099-1119]

## Sources Consulted

- .skilled/crates/bots-tui/src/view/mod.rs:80-110
- .skilled/crates/bots-tui/src/state.rs:851-863
- .skilled/crates/bots-tui/src/view/overlay.rs:58-66,164-190,320-363
- .skilled/crates/bots-tui/src/lib.rs:88-104,213-227
- .skilled/crates/bots-tui/src/theme.rs:104-108,157-195,221-249
- .skilled/crates/bots-tui/src/keys.rs:505-632
- .skilled/crates/bots-tui/tests/panes.rs:149-167,322-345
- specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsTab.tsx:139-203,228-273
- specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemPage.tsx:293-350,366-378
- specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:99-188,194-204
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/spec.md:42-51,68-81
- .skilled/commands/deep/assets/deep-research.yaml:170-178,1099-1119

## Assessment

- New information ratio: 0.90; four findings add new floor, mode, overlay or map evidence and one applies previously gathered mobile patterns to the exact floor.
- Questions addressed: F-3-008.
- Questions answered: F-3-008.

## Reflection

- What worked and why: computing the body from the existing band layout and then following the overlay's inner-room calculation exposed the specific approval failure at the minimum supported frame.
- What did not work and why: the expected 020.001 `design/key-map.md` is absent, so that future delta cannot serve as current key evidence; its own spec identifies the still-approved 016.004 baseline.
- What I would do differently: next inspect the terminal surfaces in the OpenBot-style context repositories and verify each candidate's licence from repository-native files before comparing online apps.

## Recommended Next Focus

Survey terminal UI surfaces in OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main and tinychannels-main; establish which have real agent/chat/approval interfaces and record source-backed transfer patterns and licences.
