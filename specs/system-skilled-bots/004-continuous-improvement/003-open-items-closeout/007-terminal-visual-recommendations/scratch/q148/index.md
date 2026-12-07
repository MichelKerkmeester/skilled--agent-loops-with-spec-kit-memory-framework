# Q148 polish mockups: six changes toward a Herdr-level finish

The operator said "Our ui is not as polished as herdr yet" and chose mockups first (Q148). This pack shows today's screen, one mockup per change and one with all six together, for the operator to approve before child 007 builds anything. The comparison is Herdr's own screenshot, `../q144/reference/R1-herdr-main-screenshot.png` (Apache-2.0, `herdr-main/LICENSE`): the pattern is taken and no code.

Head: `e84cfbc050c6027f02660a0a2b06a960c989c787` for the crate (unchanged on this branch), `bots-ui 0.1.0 contract 1`.

## How the pictures were made

- **Today** (`today/`) is the real release binary in a private tmux session, the twelve-bot fleet from the Q144 pack, drawn by the SF Mono renderer: `04-main-132x30.png`, the main screen at 132 by 30 with the bots column, and `01-activity-80x24.png`, the Activity tab at 80 by 24.
- **The mockups** (`mockups/`) exist in no crate. `mockup.py` cuts today's frames into their panes with `grid.py`, which reads each saved cell with its colour and weight: the bots column, the Activity list and the detail band at 132 columns, and the list at 80 columns. Every line inside a pane is the screen's own cells. A change only restyles cells, moves lines, or draws the rules and the footer it names. The Activity list is read from a taller capture (`source/`, shot list `source-shots.tsv`) with its blank rows dropped, which gives the same lines as the 30-row frame plus the ones below them, so a change that frees a row shows what moves up.
- `P0-unchanged-main-132x30` is the builder run with no change. Its text equals today's frame line for line, which checks the builder before any change is applied.
- Rerun with `/usr/bin/python3 mockup.py <009-visual-redesign/design/mockups/render_sfmono.py>`.

## What Herdr does that we do not

In R1 the sidebar is quiet text, a number, a name and a small dot, with no filled block. Every pane sits in a thin rounded rule, the focused one in blue and titled on its rule ("Claude Code v2.1.87"). Sections are labelled once ("agents") with space around them. State is a small coloured dot or word (`idle`, `working`). Nothing on screen says the same thing twice, and there is no key legend taking rows at the bottom.

## The six changes

| Picture | Change | What it changes on screen |
|---|---|---|
| `mockups/P1-muted-tiles-132x30.png` | 1. Muted tile column | The bots column's letters keep their light blue ink and lose the solid fill. Only the selected bot (`hello`) keeps a filled tile, so the column reads as names and one marked row instead of a stripe of blue blocks. The detail band's tile is muted the same way. |
| `mockups/P2-pane-borders-132x30.png` | 2. Thin pane rules, focused accent, titled detail | Each pane gets a thin rounded rule. The focused pane, the Activity list, has its rule in the accent ink. The other two are quiet. Each pane's first line moves onto its rule as a title: `Bots 12`, `Activity · 3 need you · 2 working · 2 failed` and `hello · 1 needs you`. The rule under the tabs keeps only the active tab's underline, so two rules never stack. The rules cost two body rows. |
| `mockups/P3-group-headings-132x30.png` | 3. Stronger, spaced group headings | `Needs you 3`, `Working 2` and the rest are bold in the bright ink instead of the quiet one, with one blank line before every group after the first. At 30 rows the extra lines push Stopped and Failed further down. |
| `mockups/P4-one-line-footer-132x30.png` | 4. One-line footer | The two key rows become one, led by the selected row's own action (`Enter answer` on a needs-you row), then `↑↓ select`, `Alt+1..4 tabs`, `/ commands`, `? help` and one exit label, `Ctrl+D exit`. `Ctrl+C exit`, `[ ] cycle`, `jk` and `PgUp/PgDn page` leave the line and stay in `?` help. The freed row goes to the list. |
| `mockups/P5-light-marks-132x30.png` | 5. Lighter needs-you and failed marks | The `●` of needs you and the `✗` of failed draw as a glyph in the state ink (orange, red) with no filled block behind it, in the list, the column and the detail band. A selected row keeps its band. |
| `mockups/P6-no-repeats-132x30.png` | 6. No repeated facts | The detail band drops its first line (`H hello ● 1 needs you`), because the selected row and the column already say both. The status row drops `2 working`, which the summary line says, and `● 2 need you · Alt+2 → inbox`, which the summary and the Inbox tab's `(2)` say. The header drops `12 bots` while the column shows `Bots 12`. |
| `mockups/P7-all-main-132x30.png` | All six together, 132 by 30 | The six combined. With the rules in place the detail band's title is just `hello`. |
| `mockups/P8-all-activity-80x24.png` | All six together, 80 by 24 | The Activity tab alone at 80 by 24, in one rule titled with the summary. There is no column and no detail band at this size, so changes 1 and 6 touch only the header and the status row. |

## What to weigh

- Changes 2 and 3 each cost body rows: the rules two, the spaced headings one per group. At 80 by 24 the list shows Needs you, Working, Scheduled and the Done heading (P8), against Needs you to the third Done row in today's frame. The Q147 fold (3.5) gives those rows back, because folded groups take one line each.
- Change 4 hands one row back, and change 6 makes the status row short.
- The summary line counts `3 need you` while the status row and the Inbox tab count `2`. Activity counts needs-you rows and the Inbox counts open items, so both are right, but a reader sees two numbers for one idea. Change 6 removes the status row's copy. The tab count stays.
- Two bots share the tile `D` (digest, deps-audit). Muting the fill (change 1) does not change that.

## Files

- `grid.py`: reads a saved frame into cells and writes cells back as ANSI.
- `mockup.py`: builds `mockups/` from `today/`, `source/` and the Q144 pack's 80-column source frame.
- `source-shots.tsv`: the shot list of the taller 132 by 40 source frame, taken with the harness copy in `002-coverage-gaps/scratch/capture/`.
- Every PNG has its `.ans` and `.txt` beside it.
