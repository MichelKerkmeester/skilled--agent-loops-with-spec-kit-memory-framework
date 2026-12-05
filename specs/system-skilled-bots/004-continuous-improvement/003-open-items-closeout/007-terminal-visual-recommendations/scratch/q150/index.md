# Q150 design direction: bots-ui at the ceiling of a terminal grid

The operator said "the terminal looks like 1995 basic undesigned slop still. Where is that desktop app style polish that for example Warp CLI has or Herdr", chose "TUI at its ceiling" and named the Herdr and Warp clones as sources to learn from. This pack holds two directions, drawn on real cell frames, for the operator to approve before child 007 builds anything. No crate or runtime file changed.

Both directions build on what is already approved: the six Q148 changes (muted tiles, thin rounded rules with the focused one in the accent and titles on the rule, bold spaced headings, the one-line footer, glyph-only marks, no repeated fact; Q149) and the two Q144 changes (the compact column from 100 to 131 columns, the fold of the quiet Activity groups; Q147). Neither undoes one.

## Look at these first

| Picture | What it shows |
|---|---|
| `compare/C1-herdr-baseline-A-B-main-132x30.png` | Herdr's shipped screenshot, the approved P7, then A and B on the same twelve bots |
| `frames/A1-main-132x30.png` | A, the recommended direction, main screen |
| `frames/A5-chat-132x30.png` | A's Chat: each exchange a block, the composer a raised field |
| `frames/A4-inbox-answer-132x30.png` | A's answer card over the Inbox, the rest under a scrim |
| `compare/C2-baseline-A-B-activity-80x24.png` | P8, A and B at 80 by 24 side by side |

## The two directions in plain words

**A, calm cards (Warp-like).** Every region becomes a card: a fill one step lighter than the terminal's page, the approved thin rounded rule on its edge, one cell of padding inside and one cell of page between cards. A real header bar runs across the top on its own fill, with the active tab on an accent pill and the three run counts (`● 3 need you`, `◑ 2 working`, `✗ 2 failed`) as hued pills at its right end, so they show on every tab instead of only in the Activity title. Group counts sit on small chips. The footer's keys sit on key caps. The ask in the detail is a nested block with its two keys. Chat exchanges are blocks with half-row edges, the operator's line on an accent-tinted band and the time on the right; the composer is a raised field with half-row padding. The answer panel docks as a raised card with a half-row shadow over a scrim that greys what is behind it.

Why it reads as an app: a desktop app separates regions by material, not by lines. Warp's cards, its accent-tinted input and its key chips (`welcome_agent.png`, `agents_3_terminal_use.png`) are all fills with padding. A terminal can paint a cell's background in 24-bit colour, so the same move is available, and it is the one Q148 did not make.

**B, crisp panes (Herdr-like).** Every pane keeps the page inside its thin rounded rule, and panes stand one cell apart, as Herdr's do. The tab strip and the status bar are chrome strips; the active tab is a solid accent chip with dark text, the rest sit on quiet chips. The focused pane's title carries the run counts as coloured words. Each bot in the column carries its state mark after its name, as Herdr's workspace rows carry a dot. The status bar prints each key in the accent, bold, with its label quiet. Chat stays a transcript on the page with the composer between two rules.

Why it reads as an app: Herdr's finish is discipline: one accent, used only for focus; chrome on its own strip; every state in its hue; nothing boxed twice. B takes Q148 the rest of the way to that finish and adds no new material.

## Recommendation: A

A, because Q148 already brought the screen to Herdr's line language and the operator still called it 1995. B finishes that language; it does not change what the screen is made of. A changes the material, and that is the difference between Herdr's screenshot and Warp's app. A costs no row against today (see costs), keeps every approved change, and falls back to exactly B's structure (rules, glyphs, weights) wherever fills cannot draw, so the low tiers lose nothing. Take B's filled accent tab only if the operator finds A's accent pill too quiet; it is the one B piece that would sit well in A.

The risk is the one 011 named and only a real window settles: whether a 1.21 step (A's card on `#1e1e1e`) reads on the operator's display. On the light page the card stands only 1.07 off `#fafafa`, which is above the 1.05 guard but faint; the rule on its edge carries the shape there.

## How the frames were made

- **Content.** Every word, age and glyph is the real screen's, from frames `bots-ui` drew: the twelve-bot fleet of the Q144 and Q148 packs, the Inbox and answer panel of 011's captures, and the failed-turn conversation of `002-coverage-gaps/scratch/conversation-shots/emulated/109-chat-fixture-failed-turn.txt`. `fleet.py` names the file each part comes from.
- **Frames.** `screens.py` lays each direction out on a grid of cells (`canvas.py`), and `canvas.py` writes the grid as SGR at truecolor, at 256 colours, at 16 colours, in Mono or in ASCII from the same drawing, as the crate's `Look` resolves a role per tier. Every frame is one character per cell, 24-bit or indexed colour and one font.
- **Pictures.** `render.py` draws each `.ans` with the 020.009 SF Mono renderer, unchanged, plus three things a modern terminal does: the half and quarter blocks drawn as geometry (Kitty, WezTerm, Ghostty, iTerm2 and Alacritty draw them so), Nerd Font icons from JetBrainsMono Nerd Font for the `-icons` frames only, and the Kitty avatars pasted over their cells for `A9` only.
- **Rerun.** `/usr/bin/python3 build.py <009-visual-redesign/design/mockups/render_sfmono.py>` rebuilds `frames/`, writes `costs.tsv` and rebuilds `compare/`. `/usr/bin/python3 tokens.py --check` reruns the contrast check (`checked=224 failures=0`), and `tokens.py` alone prints `tokens.md`.

## Frames

Each direction: `1` main 132x30, `2` main 120x30 with the compact column, `3` Activity 80x24 with the fold, `4` Inbox with the answer panel open, `5` Chat, `6` main on the light page, `7` Chat on the light page, `8` main with Nerd Font icons on, `F1` to `F4` Activity 80x24 at 256 colours, 16 colours, Mono and ASCII. `A9` is A's main screen with Kitty avatars. Every PNG has its `.ans` and `.txt` beside it.

## Tokens

Fills are mixes of the page toward the terminal's foreground (or toward the accent), the way Warp pre-blends its overlays because a cell holds no alpha, so a fill moves with the page the OSC 11 query reports. The inks are the sheet's own; on the selection band the hues take 011's selection pair. Full tables with every ink on every fill, at truecolor and at the nearest 256 index, are in `tokens.md`, produced and checked by `tokens.py`. Floors are the guard of `src/style/look.rs` (`pair_passes`): fill 1.05 off the page, word 4.5, muted word, glyph or accent rule 3.

### A, calm cards

| Token | Dark page `#1e1e1e` | Off page | Light page `#fafafa` | Off page | Role |
|---|---|---|---|---|---|
| `chrome` | `#272727` (5% fg) | 1.12 | `#ebebeb` | 1.14 | header bar |
| `card` | `#2d2d2d` (8% fg) | 1.21 | `#f2f2f2` | 1.07 | every card |
| `nested` | `#373737` | 1.40 | `#e5e5e5` | 1.21 | ask block, count chips, Chat blocks |
| `keycap` | `#3d3d3d` | 1.53 | `#dfdfdf` | 1.28 | key caps |
| `sel` | `#3a434a` (card + 15% accent) | 1.65 | `#d4e0ea` | 1.29 | selection band |
| `input` | `#313d45` (page + 19% accent) | 1.50 | `#dfe9f2` | 1.18 | operator turn, composer |
| `edge` | `#424242` | | `#cccccc` | | quiet card rule |
| `accent` | `#84bfeb` | | `#1d6fb8` | | focused rule, focus mark, tab pill |
| `pill_q` / ink | `#563321` / `#f3a379`, 5.46 | | `#e1d5c5` / `#583000`, 7.90 | | needs-you pill |
| `pill_work` / ink | `#4b3d1f` / `#dbba75`, 5.68 | | `#dbd5c5` / `#443000`, 8.59 | | working pill |
| `pill_fail` / ink | `#5b3434` / `#ffa7a7`, 5.71 | | `#e1c5c5` / `#580000`, 9.18 | | failed pill |
| `pill_a` / ink | `#435562` / `#c8e2f6`, 5.77 | | `#bed0e0` / `#134878`, 5.97 | | active tab |
| `shadow` | `#121212` | | `#dcdcdc` | | half-row shadow above the answer card |

Lowest ink figures, dark: question glyph on the card 3.87 (3.47 at 256), failed glyph on the band 3.39. Light: question glyph on the card 4.21, accent on the header bar 4.38. Words on every fill clear 7.36 dark and 12.70 light.

### B, crisp panes

| Token | Dark | Light | Role |
|---|---|---|---|
| `chrome` | `#303030`, 1.26 off page (011's chrome) | `#dadada` | tab strip, status bar, answer panel, ask block |
| `chip` | `#3b3b3b` | `#dddddd` | inactive tab |
| `tab` / `tab_ink` | `#84bfeb` / `#1e1e1e`, 8.5 | `#1d6fb8` / `#ffffff` | active tab |
| `rule` | `#585858` (P7's rule) | `#b4b4b4` | quiet pane rule |
| `sel` | `#3a3a3a` (011's selection) | `#d0d0d0` | selection band |

### Spacing, corners and pills

| | A | B |
|---|---|---|
| Spacing rhythm | 1 cell of padding inside a card, 1 cell of page between cards, 1 blank row between groups (P3), a gap row under the header and a padding row at the top of each card from 30 rows | 1 cell of padding inside a pane, 1 cell between panes, 1 blank row between groups, no padding rows |
| Corners | rounded `╭╮╰╯` rule on the card's fill | rounded `╭╮╰╯` rule on the page |
| Pills | state word on a chip of its hue, one space each side; round caps `` `` with Nerd Font icons on | none besides the active tab chip; state is a coloured word |
| Half blocks | Chat block edges, the composer field's padding, the answer card's shadow | none |

## Costs at 80x24

Measured from the frames by `build.py` (`costs.tsv`).

| Frame | List rows | Text columns | Bytes per full frame | Background runs |
|---|---|---|---|---|
| P8, approved | 18 | 76 | 5,115 | 24 |
| A | 20 | 74 | 7,597 | 170 |
| B | 20 | 74 | 5,811 | 45 |
| A or B at 16 colours | 20 | 74 | 3,085 / 3,042 | 0 |

Both give the list two rows more than P8: the tab's underline row goes (the pill or chip marks the active tab) and the status row's freshness moves onto the focused card's bottom rule at 80 columns, or into the strip at the top in B. Both give up two columns to the outer margin. A writes about half again as many bytes per full repaint as P8, all of it SGR for the fills; ratatui sends only changed cells after the first frame, so the cost is paid on a full redraw, which matters over a slow SSH link or on the phone. At 132x30 A's gap and padding rows use exactly the rows the underline and status rows give back, so its list keeps P7's 24 rows; B's list gets 26. A's detail column is 42 columns of text against P7's 47.

## Fallbacks

| Tier | A | B |
|---|---|---|
| 256 colours | Every fill takes its nearest index (table in `tokens.md`); the guard passes for all 224 checks at 256 too. Pill fills fall to greys (`237`, `238`) because the cube has no dark orange near them; the pill word keeps its hue. `AF1` | Chrome 236, selection 237, accent 110. `BF1` |
| 16 colours | No fill. The structure is B's: rules, glyphs in their hue words, bold headings. The active tab draws in reverse video, the counts as hued glyphs and numbers, keys bold with quiet labels. `AF2` | No fill; active tab in reverse, keys bold. `BF2` |
| Mono | As 16 with no colour. Every weight stays, and reverse marks the tab. `AF3` | `BF3` |
| ASCII | The sheet's stand-ins, rules as `+ - |`, no fill and no half block, no byte above 0x7F (checked: `grep -c '[\x80-\xff]'` prints 0 for both). `AF4` | `BF4` |
| Nerd Font icons | Off by default. On (`-icons`): app, tab icons and round pill caps; state marks stay the sheet's glyphs | Off by default. On: app and tab icons |
| Kitty graphics | Optional avatars in the bots column (`A9`), two cells by one row per bot; the tile letter stays where Kitty graphics are absent | Not proposed |

The fold mark `▸` of Q144 3.5 has no stand-in in the sheet. The ASCII frames draw `>`, which the focus mark also uses; the column tells them apart, as `>` already stands for both `❯` and `→`. That stand-in is a choice for child 007 to confirm.

## Build list for child 007, in landing order (A)

1. **Surface tokens.** Add `card`, `nested`, `keycap`, `input`, `edge`, `shadow` and the four pill pairs to the `Surfaces` of `src/style/sheet.rs` as `Pair`s, derived from the OSC 11 page by the existing `derive` in `src/style/look.rs` with the targets of this pack, and extend `pair_passes` to them. All or none, as today.
2. **Card frame.** A `card` role in `src/components/pane_frame.rs` that paints the fill under the approved rule and title, plus 1-cell padding; the gap row and top padding row only from 30 rows. Golden and gallery rewrite.
3. **Header bar.** `src/components/header.rs` and `tab_bar.rs`: the bar on `chrome`, the active tab on the accent pill (reverse at 16 colours and in Mono), the run counts moved from the Activity title to the bar as pills, compact (`● 3`) under 100 columns. The underline row goes.
4. **Key caps footer.** The one-line footer of P4 on key caps, freshness at its right end from 100 columns, on the focused card's bottom rule below that.
5. **Count chips and the nested ask.** Group counts on `nested`; the detail's ask as a nested block with its two keys (Activity, Inbox).
6. **Selection band on the accent tint** with the selection-pair hues.
7. **Chat blocks and composer.** Exchanges as `nested` blocks with half-row edges, the operator line on `input` with its time on the right, the composer as an `input` field with half-row padding. The half blocks need a terminal that draws them as geometry; under ASCII and 16 colours they are not drawn.
8. **Answer card.** The docked answer panel as a raised card with the accent rule, the half-row shadow and the scrim on what is behind it; the list under it keeps no band and no mark (011 section 9).
9. **Nerd Font switch.** `--icons` and `BOTS_ICONS=1`, or detection by `TERM_PROGRAM`; ASCII and Unicode glyphs stay the default.
10. **Kitty avatars, optional.** Behind detection and an opt-out, as Herdr gates its own Kitty graphics; last, because it is the only item with a new protocol.

Each row costs no key and no meaning; every row draws today's frame at 16 colours, in Mono and in ASCII except where the table above says what replaces the fill.

## References, with their licenses

Nothing from either clone was run, and no code or asset was copied. Herdr's screenshot is the Q144 copy under Apache-2.0. Warp's images are AGPL-3.0 and are named here for the operator to open, not copied.

| Choice | Source | License |
|---|---|---|
| Focused rule and title in the accent, bold; quiet rule otherwise (both) | `herdr-master/src/ui/panes.rs:596-603`, `:764-773` | Apache-2.0 |
| Title run on the rule, padded with a space each side (both) | `herdr-master/src/ui/panes.rs:24-31` | Apache-2.0 |
| One cell between panes (B, and A's gutter) | `herdr-master/src/ui/panes.rs:189-195`, default on at `src/config/model.rs:1219` | Apache-2.0 |
| Active tab filled with the accent, dark text; inactive tabs on a quiet chip (B) | `herdr-master/src/client/shell/tabs.rs:103-116`, `src/app/state.rs:79-85` (`accent_foreground`) | Apache-2.0 |
| Chrome strip with keys in the accent, bold (B's status bar) | `herdr-master/src/client/shell/render.rs:31-62` | Apache-2.0 |
| Selected and focused rows on their own band (both) | `herdr-master/src/client/shell/sidebar.rs:317-323` | Apache-2.0 |
| State glyph after a bot's name, coloured per state (B) | `herdr-master/src/client/shell.rs:178-197`, `:225-237` | Apache-2.0 |
| A surface tint derived from the host's colours with a contrast floor (both, already in 011) | `herdr-master/src/app/state.rs:171-246` | Apache-2.0 |
| Kitty graphics behind an enable switch with an opt-out (A9) | `herdr-master/src/kitty_graphics.rs:113-121`, `src/config/model.rs:2044-2055` | Apache-2.0 |
| Surfaces as the page blended with the foreground at 5, 10 and 15 percent (A's fills) | `warp-master/crates/warp_core/src/ui/theme/color.rs:490-509` | AGPL-3.0, pattern only |
| Text at 90 and 60 percent of the foreground for main and sub text (A's ink levels) | `warp-master/crates/warp_core/src/ui/theme/color.rs:41-44`, `crates/warp_tui/src/tui_builder.rs:97-125` | AGPL-3.0, pattern only |
| Accent-tinted input background, page plus 10 percent twice (A's `input`) | `warp-master/crates/warp_tui/src/tui_builder.rs:276-283` | AGPL-3.0, pattern only |
| Accent-tinted card for menus, page plus 10 percent (A's `sel` and pill recipe) | `warp-master/crates/warp_tui/src/tui_builder.rs:287-290` | AGPL-3.0, pattern only |
| Pre-blending because a cell holds no alpha, over the probed page (all fills) | `warp-master/crates/warp_tui/src/tui_builder.rs:109-117`, `:342-347`, `src/terminal_background.rs:18-27` | AGPL-3.0, pattern only |
| One padding row at the top of a block, one between sections (A's padding rows) | `warp-master/crates/warp_tui/src/transcript_view.rs:42`, `src/agent_block.rs:1938-1951` | AGPL-3.0, pattern only |
| Cards, count chips, key chips and blocks as the look to reach (A) | `warp-master/app/assets/async/png/onboarding/welcome_agent.png`, `app/assets/async/png/oz_agent_management.png`, `app/assets/async/png/agents_3_terminal_use.png` | AGPL-3.0, image named, not copied |
| Surfaces, guard floors, OSC 11 derivation, selection pair, tiers, Mono and ASCII rules | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs`, `look.rs:746-900`; 011 `design/visual-spec.md` sections 3 to 11 | this repository |

Only `warpui_core` and `warpui` in the Warp clone are MIT (`LICENSE-MIT`); `warp_tui` and `warp_core` take the workspace's `AGPL-3.0-only` (`Cargo.toml:27`), so every Warp row above is a pattern studied, with no value or line carried over. A's hex values are this pack's own, computed by `tokens.py` from the sheet's page and inks.

## Files

`tokens.py` and `tokens.md`, `canvas.py`, `fleet.py`, `screens.py`, `build.py`, `render.py`, `compare.py`, `costs.tsv`, `frames/` (25 frames, each `.ans`, `.txt`, `.png`, plus `A9`'s `.kitty.json`) and `compare/` (four sheets).
