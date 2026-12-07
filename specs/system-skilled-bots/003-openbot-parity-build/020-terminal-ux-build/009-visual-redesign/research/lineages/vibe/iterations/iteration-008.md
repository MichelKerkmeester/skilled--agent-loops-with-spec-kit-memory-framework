# Iteration 8: The ranked recommendation set

## Focus

Turn the Orca traits from iterations 1 to 5 and the survey patterns from iterations 6 and 7 into ranked `OX` rows with an area, a value, a cost, a VR row, a key-map verdict, a licence verdict, the files each touches and its first acceptance check, then pick the top twelve and record the rejected patterns with their reasons.

This is a synthesis iteration: it reads the redesign's own target to find what the current VR rows already cover, so every row it proposes is a genuine gap rather than a restatement.

## Actions Taken

1. Read the VR-01 to VR-13 rows in `spec.md` to fix what the redesign already owns.
2. Read `design/visual-spec.md` sections 5 to 10 for the frame grammar, the four complaint areas and the screen-by-screen target.
3. Read the crate's `bands()`, `body_rows()`, `page_rows()` and `wide()` to state each gap as arithmetic.
4. Read `kept_groups()` to confirm the activity list's order.
5. Read the chat renderer's message, scroll-marker and composer functions to see what the chat already draws.
6. Ranked the gaps by value to the operator against effort, then wrote the twelve rows, the top twelve and the rejected patterns.

## Findings

1. The redesign already owns thirteen build rows: VR-01 palette and glyphs, VR-02 five chrome rows, VR-03 top bar and tab underline, VR-04 status row priority, VR-05 footer key and verb styling, VR-06 list panes, VR-07 detail card, VR-08 empty and first-run bodies, VR-09 chat headers and composer, VR-10 docked panels, VR-11 the final sweep, VR-12 docs and VR-13 the after captures. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118]

2. The redesign's frame grammar is five chrome rows with the body at `rows - 5`, so the body is 3 at 24x8, 19 at 80x24, 25 at 100x30 and 35 at 140x40, against today's 1, 17, 23 and 33. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:85]

3. The crate's `body_rows()` is `rows - 7` and `page_rows()` is `body_rows - 2`, so at 40 rows a list draws 31 rows while a three-bot fleet fills three of them. [SOURCE: .skilled/crates/bots-tui/src/state.rs:857]

4. The activity groups are drawn in payload order, so the list's order is the status read's order and not the operator's need. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:526]

5. The detail column appears only at 120 columns or more, so a 100-column terminal draws a list with no detail card and 25 body rows of which a short list uses three. [SOURCE: .skilled/crates/bots-tui/src/state.rs:866]

6. The chat already draws a scrolled-window marker for the messages above and below the window, so the "jump to latest" affordance `openhuman-tui` adds is already present in substance. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1533]

7. The chat has no tool-call block: a message is a label line and text lines, so `OpenBot`'s terminal block and its nine-word outcome vocabulary have no surface to attach to. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1474]

8. The redesign's empty states are the caption, a blank row, the state's first line in text and its other lines muted at indent 3, and the first-run card names the next command, so the empty-state pattern is already owned by VR-08. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:101]

9. The redesign's footer splits each label into its key and its verb and mutes the verb, and it drops labels by the approved priority when the line does not fit, but it draws no marker when labels are dropped. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:147]

10. The redesign's top bar carries the bot count and the index age on the right, and the warning flag replaces them when a read fails, so the header's remaining gap is the age's threshold rather than its content. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:125]

11. The redesign's palette is seven pinned roles with a 3:1 contrast floor and a `NO_COLOR` path, but it has no named monochrome preset, so the colour-free path is a flag rather than a theme the operator can choose. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:45]

12. The overlay wraps the question and numbers the options, but it never refuses an approval it cannot show in full, so the deny-only rule `tapin` applies has no counterpart in the crate. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:213]

13. The crate draws bot text through `printable()` and `clip_spans()`, which strip and truncate, but neither escapes a control character into a visible picture, so a bot's text can still carry a carriage return or an escape into the grid. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1474]

14. The recommendation set is twelve rows: OX-01 a state summary block under a short list, OX-02 a priority order for the activity list, OX-03 a deny-only rule for an unshowable approval, OX-04 control-character escaping, OX-05 a detail card from 100 columns, OX-06 a needs-you count in the Activity caption, OX-07 an empty tab that names its command, OX-08 a footer cut marker, OX-09 an index-age threshold, OX-10 a monochrome preset, OX-11 a folded long message and OX-12 a glyph legend in the empty body. [INFERENCE: derived from findings 1 to 13 and the survey in iterations 6 and 7]

15. Terminal translation: the four operator complaints map onto the twelve rows unevenly — six rows answer layout and empty space, one answers the header, one answers the footer, one answers colour, and three answer interaction and content, which is the honest shape because the redesign already covers the header, footer and colour in VR-03, VR-05 and VR-01. [INFERENCE: based on findings 1 to 13]

## The recommendation table

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
|----|-------------|------|-------|------|----------|-----------|
| OX-01 | Source: btop. Ours: a short list leaves 28 of 31 body rows blank at 40 rows. Target: when the list needs fewer rows than the body has, draw a summary block under it with a count per state, the oldest waiting item and the index age. | layout | High | M | [SOURCE: .skilled/crates/bots-tui/src/state.rs:857] [SOURCE: https://github.com/aristocratos/btop] | Redesign: new. Key map: unchanged. Licence: none. Files: src/view/panes.rs, src/view/mod.rs, tests/panes.rs. First check: a 140x40 Activity frame with three bots draws a summary block and no blank row between it and the footer. |
| OX-02 | Source: tapin. Ours: activity groups draw in payload order. Target: order the list by what needs the operator, needs-you first, then failed, then working, then done and idle, with the cursor on the oldest waiting item. | content | High | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:526] [SOURCE: https://github.com/Thevi99/tapin] | Redesign: VR-06. Key map: unchanged. Licence: none. Files: src/view/panes.rs, tests/panes/activity.rs. First check: a status read whose payload lists a done bot before a needs-you bot draws the needs-you row first. |
| OX-03 | Source: tapin. Ours: the overlay wraps the question and never refuses an approval it cannot show whole. Target: when the question or the grant cannot be drawn in full, offer deny only and say why in the status line. | interaction | High | S | [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:213] [SOURCE: https://github.com/Thevi99/tapin] | Redesign: VR-10. Key map: unchanged. Licence: none. Files: src/view/overlay.rs, tests/panes.rs. First check: a question longer than the panel's inner width draws no confirm field and a status line naming the reason. |
| OX-04 | Source: turnstone. Ours: bot text is stripped and clipped but a control character reaches the grid. Target: draw every control character in bot text as its Control Pictures symbol before styling, so a carriage return or an escape cannot rewrite the frame. | content | High | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1474] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:76] | Redesign: VR-09. Key map: unchanged. Licence: Apache-2.0. Files: src/view/panes.rs, src/theme.rs, tests/chat.rs. First check: a message holding a carriage return draws U+240D and the frame's row count is unchanged. |
| OX-05 | Source: openhuman-tui. Ours: the detail card needs 120 columns, so 100 columns draws none. Target: draw the detail card from 100 columns with its fields stacked, and keep the 120-column form above that. | layout | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/state.rs:866] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:151] | Redesign: VR-07. Key map: unchanged. Licence: none. Files: src/view/panes.rs, src/state.rs, tests/panes.rs. First check: a 100x30 Activity frame with a selected row draws the detail card and the list keeps its full width. |
| OX-06 | Source: tapin. Ours: the Activity caption counts groups and rows but not the items that need the operator. Target: add a needs-you count to the caption, in bold attention, and drop it when it is zero. | content | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:539] [SOURCE: https://github.com/Thevi99/tapin] | Redesign: VR-06. Key map: unchanged. Licence: none. Files: src/view/panes.rs, tests/panes/activity.rs. First check: a caption with two needs-you rows reads the count in bold attention and a caption with none omits it. |
| OX-07 | Source: openhuman-tui. Ours: an empty tab draws today's text and no command. Target: each empty tab names the command that fills it, in the same shape as the first-run card's run lines. | content | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:66] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:159] | Redesign: VR-08. Key map: unchanged. Licence: none. Files: src/view/panes.rs, tests/panes.rs. First check: an empty Inbox draws one muted run line naming its command under the empty text. |
| OX-08 | Source: lazygit. Ours: the footer drops labels by priority and draws no marker. Target: when a footer line drops a label, end it with a muted ellipsis so the operator knows keys are hidden. | footer | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:75] [SOURCE: https://github.com/jesseduffield/lazygit] | Redesign: VR-05. Key map: unchanged. Licence: none. Files: src/view/footer.rs, tests/render_keys.rs. First check: a 24-column footer that drops a label ends its line with the ellipsis and a footer that drops none does not. |
| OX-09 | Source: tapin. Ours: the index age draws muted at every age. Target: draw the age in bold attention once it passes the refresh interval, so a stale index reads before the stale flag fires. | header | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:5] [SOURCE: https://github.com/Thevi99/tapin] | Redesign: VR-03. Key map: unchanged. Licence: none. Files: src/view/header.rs, src/theme.rs, tests/panes.rs. First check: an age past the interval draws in bold attention and an age inside it draws muted. |
| OX-10 | Source: openhuman-tui. Ours: the colour-free path is a flag, not a theme. Target: add a monochrome preset that resets every role, selectable beside the existing theme override, so `NO_COLOR` and the preset draw the same frame. | colour | Medium | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:45] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:72] | Redesign: VR-01. Key map: unchanged. Licence: none. Files: src/theme.rs, tests/theme.rs. First check: the monochrome preset and `NO_COLOR` produce byte-identical frames at 80x24. |
| OX-11 | Source: OpenBot. Ours: a long message draws every line it has. Target: fold a message past its first screenful behind a muted more row that names how many lines are hidden. | content | Medium | M | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1474] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/computer/terminal-block.tsx:27] | Redesign: VR-09. Key map: unchanged. Licence: MIT. Files: src/view/panes.rs, src/state.rs, tests/chat.rs. First check: a message of 40 lines draws its first screenful and a more row naming the hidden count. |
| OX-12 | Source: btop. Ours: an empty body draws text and no key to the glyphs. Target: draw a one-line glyph legend under the empty text, muted, so the state marks read without colour. | layout | Low | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:66] [SOURCE: https://github.com/aristocratos/btop] | Redesign: VR-08. Key map: unchanged. Licence: none. Files: src/view/panes.rs, tests/panes.rs. First check: an empty Activity body draws the legend line and a populated one does not. |

## Top 12

| Rank | ID | Why |
|------|----|-----|
| 1 | OX-01 | It is the only row that fills the empty body the operator named first, and it uses counts the status read already carries. |
| 2 | OX-02 | It makes the top of the list what needs the operator, which is the cheapest change with the largest effect on a short list. |
| 3 | OX-03 | It closes a safety hole in the approval card, where an approval that cannot be read in full can still be granted. |
| 4 | OX-04 | It stops a bot's text from rewriting the frame, which is the one survey pattern the crate cannot safely omit. |
| 5 | OX-05 | It gives a 100-column terminal the detail card it currently loses, at the width most terminals are set to. |
| 6 | OX-06 | It puts the needs-you count where the operator already looks, in the caption of the tab that lists them. |
| 7 | OX-07 | It turns each empty tab into a next step, which is the pattern every surveyed app shares. |
| 8 | OX-08 | It tells the operator when the footer has hidden a key, which today reads as a complete list. |
| 9 | OX-09 | It makes a stale index visible before the stale flag fires, using a threshold the header already computes. |
| 10 | OX-10 | It makes the colour-free path a theme the operator can choose, so `NO_COLOR` and the preset cannot drift apart. |
| 11 | OX-11 | It keeps a long message from pushing the conversation off the screen, at the cost of a fold rule. |
| 12 | OX-12 | It teaches the glyphs in the one place the operator is already reading, at the lowest cost of the set. |

## Rejected

| Pattern | Source | Why rejected |
|---------|--------|--------------|
| Lua-defined panes | thurbox | A scripting layer is a new dependency and a new configuration surface, both outside the brief. |
| Jump to a tmux pane on Enter | tapin | It is a new key and a new integration, and D2 forbids the key. |
| Braille graphs | btop | The crate has no measured series to plot and braille does not survive `--ascii`. |
| Markdown rendering in the transcript | crush | Its licence is FSL-1.1-MIT and not OSI-approved, and a renderer is a new dependency. |
| Always-allow scope on the approval card | rakazo | It is a policy surface owned by another child, and it changes what a bot may do without asking. |
| A `:` command mode | k9s | The crate already has `/` for the palette and `?` for help, and a second entry would be a key change. |
| A one-line status subcommand for the shell prompt | tapin | It is a CLI surface outside the TUI, and the brief keeps the work inside the crate's screens. |
| Four named themes | openhuman-tui | The crate's theme override contract is owned by child 005, and a fourth theme would collide with it. |
| A floating approval card | Orca mobile | A character grid has no float, and the redesign's dock-to-bottom rule is the terminal form of the same idea. |
| A toast for notifications | Orca desktop | A toast is a transient overlay with no terminal equivalent beyond the status row the redesign already owns. |

## Ruled Out

- Proposing a new VR row for the approval card: VR-10 already owns it, and a second row would split one change across two commits against D6.
- Proposing a footer label change: it collides with 001's key map and VR-05.
- Proposing a new colour role: it collides with 005's field-by-field `--theme` override contract, so every colour row reuses the seven pinned roles.

## Dead Ends

- `OpenBot`'s nine-word outcome vocabulary: the crate has no tool-call block, so there is no surface for the words.
- `tapin`'s per-agent identity glyph: the crate's status read carries no bot type, so a per-agent mark would need a new field.
- `openhuman-tui`'s composer context bar: the crate has no model selector, so the bar would carry one field and read as a label.

## Edge Cases

- Ambiguous input: "rank order of value to the operator against effort" could rank by value alone or by value divided by cost. Selected interpretation: value first, then cost as the tie-break, because the operator named the complaints in an order and the empty-space complaint leads. Deferred alternative: a pure value-over-cost ratio, which would have put OX-02 first and OX-01 fourth.
- Contradictory evidence: none. The redesign's own target and the crate's code agree on every geometry the rows cite.
- Missing dependencies: none. Every file a row names exists.
- Partial success: none. Twelve rows were written, ranked and given a plan seed; the ten rejected patterns are recorded above.

## Sources Consulted

- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:45
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:85
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:101
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:125
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:147
- .skilled/crates/bots-tui/src/state.rs:857
- .skilled/crates/bots-tui/src/state.rs:866
- .skilled/crates/bots-tui/src/view/panes.rs:66
- .skilled/crates/bots-tui/src/view/panes.rs:526
- .skilled/crates/bots-tui/src/view/panes.rs:539
- .skilled/crates/bots-tui/src/view/panes.rs:1474
- .skilled/crates/bots-tui/src/view/panes.rs:1533
- .skilled/crates/bots-tui/src/view/overlay.rs:213
- .skilled/crates/bots-tui/src/view/footer.rs:75
- .skilled/crates/bots-tui/src/view/header.rs:5
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:151
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:159
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:72
- specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:76
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/computer/terminal-block.tsx:27
- https://github.com/Thevi99/tapin
- https://github.com/aristocratos/btop
- https://github.com/jesseduffield/lazygit

## Assessment

- New information ratio: 0.75
- Questions addressed: which further UI and UX improvements the crate should adopt, in what order, and which patterns to reject
- Questions answered: the same

## Reflection

- What worked and why: reading the VR rows before proposing anything turned the exercise from a wish list into a gap analysis, which is why twelve rows came out instead of thirty and why each one names the row it changes. Reading `body_rows()` and `wide()` made the empty-space complaint arithmetic — 31 rows of body against three rows of list — so OX-01 could be stated as a fill rule rather than as a taste.
- What did not work and why: the first pass proposed a composer context bar and a per-agent identity glyph, both of which died on inspection because the crate has no model selector and no bot type; the survey patterns that need a field the crate does not carry are the ones that fail.
- What I would do differently: check the crate's state fields before adopting a survey pattern, because three of the ten rejected patterns were rejected for a missing field rather than for a licence or a key.

## Recommended Next Focus

The Orca Look table and the direction frames: one row per trait with its desktop and mobile source, its terminal translation and whether it keeps without colour, then the Activity, Inbox and Chat screens drawn at 100 columns in the proposed look, so the operator can approve a picture rather than a table.
