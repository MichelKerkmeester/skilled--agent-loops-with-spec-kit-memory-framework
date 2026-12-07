# Q144 reference pack: the compact bots column (3.4) and the Activity fold (3.5)

The operator asked for more context and reference screenshots before deciding whether to build Fable's items 3.4 and 3.5. This pack holds three kinds of picture: today's screen, mockups of each proposal and the reference screens the clones ship.

Head: `e84cfbc050c6027f02660a0a2b06a960c989c787`, `bots-ui 0.1.0 contract 1`, release build of this worktree.

## How the pictures were made

- **Today's screen** is the real `bots-ui` release binary run in a private tmux session by the 020.008 capture harness, copied to `002-coverage-gaps/scratch/capture/capture.sh`, and drawn to PNG by the SF Mono renderer of 020.009 (`009-visual-redesign/design/mockups/render_sfmono.py`). The shot list is `shots.tsv`.
- **The fleet** is twelve bots instead of the four of the crate's fixture, so the Activity list outgrows an 80 by 24 body. `002-coverage-gaps/scratch/capture/fleet/make-fleet.py` writes it beside a copy of the crate's fake CLI. The "9d ago" ages come from the fixture's 25 November timestamps read on 5 December.
- **The mockups** exist in no crate. `mockup.py` splices them from frames the real screen drew (`source/`, shot list `source-shots.tsv`): every row that is not part of the proposal is the screen's own bytes. 3.4 puts a seven-cell column in front of a frame the screen drew seven cells narrower. 3.5 keeps the open groups of a tall frame and folds the quiet ones.
- **The reference screens** are image files copied from the clones under `specs/system-skilled-bots/context/`. Nothing in the clones was run.

## Today's screen

| Picture | What it shows |
|---|---|
| `today/emulated/01-activity-80x24.png` | The Activity tab at 80 by 24 with twelve bots. The body ends inside Done: the fourth Done row, Stopped, Failed and all five Recurring rows sit below the screen. Failed, the group that most needs a look after Needs you, is off screen. |
| `today/emulated/02-main-100x30.png` | The main screen at 100 columns: the Activity list and the detail band of the selected row. There is no per-bot view. |
| `today/emulated/03-main-120x30.png` | The same at 120 columns, a common split size. Still no per-bot view, the list and the detail band only widen. |
| `today/emulated/04-main-132x30.png` | At 132 columns the 29-cell bots column appears on the left: tile, name and age per bot, the selected bot marked with a bar. At 30 rows Recurring is already off screen here too. |

The source frames for the mockups are `source/emulated/01-activity-80x40.png` (the whole list at 80 columns), `02-main-93x30.png` and `03-main-113x30.png`.

## 3.4 A compact bots column between 100 and 131 columns

Fable's text, quoted from `004-continuous-improvement/002-reference-repo-review/research/fable-review.md`:

> **3.4 A compact bots column between 100 and 131 columns**
>
> - **Reference:** Herdr `herdr-main/src/config/model.rs:137-143` has a compact collapsed sidebar as its default. Agent Deck `agent-deck-main/internal/ui/embedded_sidebar.go:17-20` holds a card to a 28-cell minimum and at most three lines.
> - **What it fixes here:** the bots column draws only from 132 columns (`src/style/metrics.rs:23`) at 29 wide (`:27`). In a 120-column split, a common size, there is no per-bot view at all.
> - **Where it lands:** a one-line tier from 100 columns in `src/layout/frame.rs` and `src/components/sidebar.rs`: the tile and the state glyph, about five cells, with the same attention order as 2.5.
> - **Size:** M, mostly the golden and gallery rewrite.
> - **License:** Apache-2.0 and MIT. Pattern only.
> - **Confidence:** Medium. This is a design judgement with no usage data behind it.

What it changes: from 100 to 131 columns a narrow column appears on the left. Each bot is one line, its tile and one state glyph, ordered needs you, then failed, then working, then the rest. The name and age are dropped, so the tile letter is the only name (two bots here share `D`, digest and deps-audit). The list loses seven cells.

| Picture | What it shows |
|---|---|
| `mockups/M2-compact-column-120x30.png` | 120 columns with the compact column. The list and the detail band stay, each a little narrower. Three orange needs-you marks lead, then the red failed mark, the two working marks and the quiet rest. |
| `mockups/M1-compact-column-100x30.png` | 100 columns with the compact column. The list is left 93 cells wide, which is under the 100-column line where the detail band starts (`DETAIL_FROM`, `src/style/metrics.rs:35`). So at 100 to 106 columns the column would cost the detail band unless the tier counts its own cells when it decides the band. The mockup shows that cost as it would happen today. |

## 3.5 Fold the quiet groups when the list is taller than the body

Fable's text, quoted from the same file:

> **3.5 Fold the quiet groups when the list is taller than the body**
>
> - **Reference:** Pane `Pane-main/frontend/src/stores/attentionInboxStore.ts:24-30` lists only what needs the user and keeps a show-all switch. Emdash renders nothing for an idle agent (reported at `agent-status.tsx:6`, not opened by hand).
> - **What it fixes here:** Activity draws seven groups in full. In capture `05-activity-rows.png` one bot appears in four of them, and at 80 by 24 the Recurring rows sit a page away (`USER-GUIDE.md:1130`).
> - **Where it lands:** `src/screens/activity.rs`. When the rows outgrow the body, Scheduled, Done, Stopped and Recurring fold to their heading and count and open when selected.
> - **Size:** M.
> - **License:** AGPL-3.0 for Pane, so pattern only.
> - **Confidence:** Medium. A design judgement.

What it changes: when the rows are taller than the body, Scheduled, Done, Stopped and Recurring each draw as one heading line with a fold mark and a count. Needs you, Working and Failed stay open. The group order does not change. Selecting a folded heading opens it, which the still picture does not show.

| Picture | What it shows |
|---|---|
| `mockups/M3-activity-fold-80x24.png` | The same twelve bots at 80 by 24, folded. All seven groups now fit with two lines to spare, and Failed and Recurring are on the first screen. Compare `today/emulated/01-activity-80x24.png`. |

## Reference screens

| Picture | Source path under `specs/system-skilled-bots/context/` | License | What it shows |
|---|---|---|---|
| `reference/R1-herdr-main-screenshot.png` | `herdr-main/assets/screenshot.png` | Apache-2.0 (`herdr-main/LICENSE`) | Herdr's own screenshot: a narrow left sidebar with one or two lines per workspace and an agents list with `idle` and `working` beside each name, next to two panes. It is the shipped look, not the collapsed setting Fable cites. |
| `reference/R2-agent-deck-sidebar-sessions-dark.png` | `agent-deck-main/tests/e2e/visual-regression/__screenshots__/main-views.spec.ts/sidebar-sessions-dark-1280x800.png` | MIT (`agent-deck-main/LICENSE`) | Agent Deck's web sidebar with four sessions: one line per session, a coloured state dot, grouped and counted. It is the web app, not the terminal card at `embedded_sidebar.go` that Fable cites. |
| `reference/R3-agent-deck-row-density-compact.png` | `agent-deck-main/tests/e2e/visual-regression/__screenshots__/p1-regressions.spec.ts/row-density-compact-1280x800.png` | MIT (`agent-deck-main/LICENSE`) | The same sidebar in its compact row density with nine sessions, and a status bar that counts running, waiting and error sessions with one dot each. |

Pane ships images (for example `Pane-main/images/qol-status-dots.png`, a session list with a dot on the one that wants attention), but Pane is AGPL-3.0, so no Pane file is copied into this repository. The path is named for the operator to open locally. No Pane image shows the attention inbox itself. The Herdr and Agent Deck terminal screens Fable cites are source files, not images, so they appear here only as the quoted line references.

## Files

- `shots.tsv`, `source-shots.tsv`: the harness shot lists. Rerun with `BC_SHOTS=<list> BC_OUT=<folder> BC_FIXTURES=<002 capture>/fixtures BC_RENDER=<render_sfmono.py> bash <002 capture>/capture.sh --set after --no-window`.
- `mockup.py`: rebuilds `mockups/` from `today/` and `source/`, run as `/usr/bin/python3 mockup.py <render_sfmono.py>`.
- Every PNG has its `.ans` and a `.txt` beside it.
