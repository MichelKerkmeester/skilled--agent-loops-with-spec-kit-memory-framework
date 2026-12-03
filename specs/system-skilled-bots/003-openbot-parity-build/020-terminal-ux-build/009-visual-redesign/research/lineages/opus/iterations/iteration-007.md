# Iteration 7: Fit with bots-ui, the VR rows and the siblings

## Focus
Frontier node F-2-008 (depth 2, scope .skilled/crates/bots-tui): Which of these patterns fit bots-ui with no new dependency and no key change, and which VR row does each change or collide with?

Checked what data each pane already holds before ranking any layout idea.

## Actions Taken
- Read state.rs refresh, panes.rs geometry, paint, inbox, routines and chat bodies, overlay.rs content, header.rs, footer.rs, banner.rs and tabs.rs
- Read the fixture payloads and models
- Read visual-spec sections 5 to 13 and the sibling scope rows

## Findings
1. Only status and inbox are polled on every tab. Activity is read on its own tab, routines on its own and chat for the chosen bot, so any strip of state counts outside Activity can claim only needs-you and must date the rest. [SOURCE: .skilled/crates/bots-tui/src/state.rs:961] [SOURCE: .skilled/crates/bots-tui/src/state.rs:970] [SOURCE: .skilled/crates/bots-tui/src/state.rs:975]
2. The status row's working count comes from the last activity read, so on the other tabs it is an old count beside its own read age. A header count must drop or date it. [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:99] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:117]
3. The status payload's bot rows hold ok or held words, not run states, and the model drops the payload's last run, so per-bot run state off the Activity tab would need a model field and no new read. [SOURCE: .skilled/crates/bots-tui/src/model.rs:45] [SOURCE: .skilled/crates/bots-tui/tests/fixtures/payloads/status.json:1]
4. The Inbox detail lists id, bot, kind, state, times and options and omits the question, while the row clips the question, so a long question reads whole only in the overlay. VR-07 adds the question to the card but holds one 46 column card. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:980] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:961] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:183]
5. From 120 columns the list keeps width minus 48 whatever it holds, so 92 columns of a 140 column screen hold two short columns. VR-07 sizes the card and leaves the left side as wide as before, so the empty half the operator complains of stays. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:39] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:14]
6. Below 120 columns there is no detail at all, which sibling 004 answers with a key. A card under a short list at 40 or more rows needs no key and no read, and TX-03's panel must then leave that width alone. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md:92]
7. The chat pane draws reply text across the whole list width, 92 columns at 140, and the transcript is bottom-anchored with blank rows above it, so a short conversation leaves the top empty and a wide terminal reads long lines. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1938] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1420]
8. The overlay content already holds wrapped question, numbered options, grant and confirm line, so an option description needs only words the grant model has and no new key. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:195] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:208]
9. VR-01 to VR-04 already remove reverse video, merge the chrome bands and mark the tab with a glyph, so Orca's quiet chrome, tab indicator and count translate into rows that exist; what is missing is the content that fills the freed rows. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:130] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:143] [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:81]
10. DV-19 keeps hue off words, which every Codex, Orca mobile and openhuman finding agrees with for a terminal of unknown background, so no opportunity here needs a light palette; child 005 owns that one. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:263] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21]
11. Footer verbs stay on two lines because a cut changes the key map, so density work in the footer is limited to key styling and to dropping the chrome rows around it. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:240] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:76]

## Questions Answered
- Which of these patterns fit bots-ui with no new dependency and no key change, and which VR row does each change or collide with?

## Questions Remaining


## Ruled Out
- A tab count on Routines or Chat: neither is polled off its tab
- A per-bot run state off the Activity tab without a model field

## Dead Ends
- A 256 colour selection fill: the default palette cannot name a lightness step that holds on both backgrounds

## Edge Cases
- None.

## Sources Consulted
- .skilled/crates/bots-tui/src/model.rs:45
- .skilled/crates/bots-tui/src/state.rs:961
- .skilled/crates/bots-tui/src/state.rs:970
- .skilled/crates/bots-tui/src/state.rs:975
- .skilled/crates/bots-tui/src/theme.rs:21
- .skilled/crates/bots-tui/src/view/footer.rs:117
- .skilled/crates/bots-tui/src/view/footer.rs:76
- .skilled/crates/bots-tui/src/view/footer.rs:99
- .skilled/crates/bots-tui/src/view/mod.rs:81
- .skilled/crates/bots-tui/src/view/overlay.rs:195
- .skilled/crates/bots-tui/src/view/overlay.rs:208
- .skilled/crates/bots-tui/src/view/panes.rs:1420
- .skilled/crates/bots-tui/src/view/panes.rs:1938
- .skilled/crates/bots-tui/src/view/panes.rs:283
- .skilled/crates/bots-tui/src/view/panes.rs:36
- .skilled/crates/bots-tui/src/view/panes.rs:39
- .skilled/crates/bots-tui/src/view/panes.rs:961
- .skilled/crates/bots-tui/src/view/panes.rs:980
- .skilled/crates/bots-tui/tests/fixtures/payloads/status.json:1
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md:92
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:14
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:130
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:143
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:183
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:240
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:263

## Assessment
- New information ratio: 0.4
- Five findings are new facts about our data and widths; six confirm the fit.

## Reflection
- Worked: the poll list decides what a strip may claim.
- Failed: nothing.
- Next: synthesis.

## Recommended Next Focus
Synthesis.

