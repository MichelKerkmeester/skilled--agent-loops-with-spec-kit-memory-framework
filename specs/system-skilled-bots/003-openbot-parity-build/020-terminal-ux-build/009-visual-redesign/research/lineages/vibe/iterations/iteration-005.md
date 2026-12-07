# Iteration 5: The approval card and its owning VR row (frontier node F-2-008)

## Focus

Frontier node F-2-008 (depth 2, scope `.skilled/crates/bots-tui/src/view`, `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md`): how the one-card-for-every-question pattern should map onto the crate's existing approval surface, and which VR row owns that card.

The node exists because iteration 1 found that Orca draws every question and every approval in one card, and iteration 2 found that the crate already has an overlay with an `Approval` and a `Question` title. This iteration reads the overlay's geometry, content order and status line to see how much of the pattern is already there and what the redesign still owes.

## Actions Taken

1. Read `overlay_rect` for the panel's size rule.
2. Read `status_text` for the panel's last-row vocabulary.
3. Read `content_rows` for the content order, the numbered list and the grant and confirm fields.
4. Read the title selection and the `Block::bordered()` construction.
5. Read the hidden-line border counters.
6. Read the VR-10 row in `spec.md` and the docked-panel target in `visual-spec.md`.

## Findings

1. The overlay is one panel for both shapes: a decision item with no options titles `Approval`, a choice item titles `Question`, so the crate already has the one-card-for-every-question pattern in substance. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:343]

2. The panel rectangle is centred in the body, `body.width - 2` capped at 100 wide and `body.height` capped at 17 tall, so it is a fixed box rather than sized to its content. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:59]

3. The content order is the head, a blank, the wrapped question, a blank, the numbered option list, a blank, the `grant` field, a blank, the `confirm` field, a blank, then the typed line. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:213]

4. Options are numbered `  1. label` with the number width derived from the list length and the label wrapped to `width - indent`, so the number is the terminal's radio button. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:230]

5. The grant is a `grant` field line reading `kind X · rung Y`, and the confirm line sits under the grant it would give so the operator reads both before Enter. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:241]

6. The panel's last inner row is a `status` field line: `ready`, `typing · single-key shortcuts paused`, `sending… keys locked`, the refusal's first line, or `This item is no longer open. Esc closes.` [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:70]

7. Hidden lines are counted in the border titles, `↑N` top-right and `↓N` bottom-right, so a scrolled panel says how much it hides. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:352]

8. The panel is a `Block::bordered()` with horizontal padding 1, so today it is a square-cornered box; the redesign's rounded corners are VR-10's change. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:348]

9. The redesign already assigns the card to VR-10, whose row reads "Docked panels of sections 6, 9 and 10: overlay, command menu, help" and whose test is `vr_10_panels_dock_to_the_bottom_and_fit_their_content`. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:127]

10. The redesign's target for the card is to dock to the bottom of the body, be as tall as its content, be as wide as the body inside its margins, and mute the body behind it instead of clearing it. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:116]

11. Terminal translation: Orca's ask card and the crate's overlay are the same object with different geometry. Orca floats it where the composer was at the composer's inset; the crate centres a fixed 17-row box. The one-card pattern is already present, so what is missing is the sizing rule and the docking, not the card. [INFERENCE: based on MobileNativeChatAsk.styles.ts:14 and overlay.rs:59]

12. Terminal translation: Orca's footer of Not now plus Send maps onto the crate's numbered list plus the confirm line, but the crate has no explicit back-out affordance in the card; Esc is the back-out and it is named only in the Gone phase. [INFERENCE: based on MobileNativeChatAsk.styles.ts:14 and overlay.rs:70]

13. Terminal translation: Orca's title row with a glyph over the radios maps onto the crate's numbered list, and the number is the better terminal radio because it is one column, it is ASCII, and it survives `NO_COLOR`. [INFERENCE: based on MobileNativeChatAsk.styles.ts:14 and overlay.rs:230]

14. Terminal translation: the `↑N` and `↓N` border counters are a terminal-native trait Orca has no equivalent for, because a phone scrolls and a fixed panel must say what it hides; they should be kept rather than replaced. [INFERENCE: based on overlay.rs:352]

## Ruled Out

- Proposing a new VR row for the approval card: VR-10 already owns it, and a second row would split one change across two commits against D6.
- Copying Orca's floating-card geometry: a character grid has no float, and the redesign's dock-to-bottom rule is the terminal form of the same idea.

## Dead Ends

- Orca's `radii.floating` as the card's corner: eliminated in iteration 1, a cell has no radius; the redesign's rounded box-drawing corners are the substitute.
- Orca's "Not now" button as a new key: eliminated, it would be a key change and D2 forbids one.

## Edge Cases

- Ambiguous input: the node asks "which VR row owns that card", which presumes no row owns it. Selected interpretation: VR-10 owns it and the answer is the confirmation plus the two gaps. Deferred alternative: a new row, ruled out above.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none. All six planned reads succeeded.

## Sources Consulted

- .skilled/crates/bots-tui/src/view/overlay.rs:59
- .skilled/crates/bots-tui/src/view/overlay.rs:70
- .skilled/crates/bots-tui/src/view/overlay.rs:213
- .skilled/crates/bots-tui/src/view/overlay.rs:230
- .skilled/crates/bots-tui/src/view/overlay.rs:241
- .skilled/crates/bots-tui/src/view/overlay.rs:343
- .skilled/crates/bots-tui/src/view/overlay.rs:348
- .skilled/crates/bots-tui/src/view/overlay.rs:352
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:127
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:116
- specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatAsk.styles.ts:14

## Assessment

- New information ratio: 0.86
- Questions addressed: the F-2-008 approval-card question
- Questions answered: the F-2-008 question

## Reflection

- What worked and why: reading the content order before the geometry showed that the pattern is already present and only the sizing is wrong, which turned a "new card" proposal into a two-line amendment to VR-10.
- What did not work and why: nothing failed, but the `↑N`/`↓N` counters were nearly missed because they are set in the border titles rather than in the content; they are the one trait the crate has that Orca does not.
- What I would do differently: read the block construction before the content, because the border titles carry state and are easy to treat as decoration.

## Recommended Next Focus

The context repos under `specs/system-skilled-bots/context`, OpenBot-main above all, for any terminal interface, chat surface or approval surface. The frontier is now drained of the nodes this lineage proposed, and the brief's second part has not been started.
