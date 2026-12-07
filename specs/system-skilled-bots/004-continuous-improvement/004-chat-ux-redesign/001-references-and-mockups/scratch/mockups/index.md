# Chat redesign mockups

Three directions for the bots chat, each drawn on real cell frames in JetBrainsMono Nerd Font, for the operator to pick one before any crate or runtime file changes. Nothing outside this folder changed.

Start with `compare-main-132x30.png` and `compare-main-80x24.png`. Each puts today's chat beside the three directions, drawn from the same conversation: two of your messages, one finished reply and one bot still working, with a draft in the input. The edge sheets (`A-edges.png`, `B-edges.png`, `C-edges.png`) show each direction's empty chat, a ten-line draft, a reply taller than the window, a failed send and the ASCII fallback, plus its main frame at 80x24.

How they are made: `frames.py` writes every frame as ANSI cells into `frames/`, `render.py` draws each one with the 009 cell renderer (a copy in `render_cells.py`) switched to JetBrainsMono Nerd Font, and `sheets.py` lays them out. Today's frames are the `references/today/` captures. Rerun all three scripts in that order to rebuild every picture.

## A. Open transcript (the Claude Code way)

The chat loses its box. Your line sits on a full-width grey band with a `❯` and the sender and time at its right end. A reply follows a `●` gutter mark with its text indented two cells, and a quiet done line under it says who replied and how long it took. While a bot works, one amber line above the input shows a moving glyph, `digest is working…`, the seconds, what it is doing and `Esc to stop`. The input is one row between two rules, with a hint row under it naming the bot it goes to and the keys. The bot list keeps its place on the left, behind one thin rule.

References: Claude Code's band, gutter, working line and ruled input (`references/index.md`, Claude Code rows). Warp's one blank row between blocks and its unadorned reply.

Row cost: the transcript gets 19 rows at 132x30 and 13 at 80x24, against today's 23 and 17. The four rows go to the title row with its blank row under it and to the hint row under the input. The sample conversation takes 12 rows, the fewest of the three.

Trade-off: the calmest and the closest to Claude Code, and the cheapest to build, because today's chat already draws rules and marks. It adds no new material, so it changes the least of the "1995" look the operator objected to in Q150.

## B. Blocks and a raised field (the Warp way)

Each exchange becomes a block on its own fill, one step lighter than the page, with half-row edges so it reads as a card. Your message is the block's first row, on an accent tint with a Nerd Font person icon and the time at the right. The reply follows inside the same block under a robot icon and the bot's name, with "replied in 4s" at the right. While a bot works, its block ends with the amber working row and `Esc stop` at the right. The input is a raised field on the accent tint, with the target bot as a chip at its right end, and the keys under it sit on key caps. The bot list and the footer take the same material: a card and key caps.

References: Warp's accent-tinted user band, its blank row between blocks and its working row (`references/index.md`, Warp rows). The Q150 calm-cards direction A for fills, chips and half-row edges.

Row cost: the same 19 and 13 transcript rows, but each block spends two edge rows and one gap row, so the sample conversation takes 16 rows. At 80x24 that already pushes your first message off the top.

Trade-off: the most app-like, and the biggest step away from the look the operator objected to. It needs 24-bit fills to look right. On a 16-colour or ASCII terminal it falls back to plain rows with no material, as the ASCII frame shows. It also costs the most rows and the most new drawing code.

## C. Hybrid: open transcript, framed input, status line

The transcript is A's, with one change: your line gets an accent bar on its left edge instead of a band, and its sender and time sit on the row under it. The working line is A's. The input is a rounded frame in the accent colour with the target bot named in its top edge, so it reads as the place you type, the way earlier Claude Code builds drew it. A status line under the frame carries the branch, the message count and the keys, with what waits on you in orange at its right end.

Colours (Q187): C is drawn in Claude Code's own colour roles, read from the captures. Secondary text is one soft grey, the rules, the input frame and the working line are pale blue, the reply mark takes the terminal's own foreground, the selected bot is lavender and what waits on you is Claude Code's salmon. `C-claude-code-colours.png` sets C beside a live Claude Code pane. A and B keep the app's current palette.

References: Claude Code's working line and gutter marks, Warp's bordered input and its one-row status line (`references/index.md`).

Row cost: the same 19 and 13 transcript rows. The sample takes 14, because each of your messages spends a row on its sender line.

Trade-off: keeps A's calm transcript but gives the input a clear home and puts the needs-you count next to where you type. The frame and the status line are two more parts to draw and test than A, and at 80 columns the status line drops its key hints to fit.

## Edge frames, all three directions

- Empty chat: a centred robot icon with the bot's name, one line saying there are no messages yet and a suggested first question.
- Ten-line draft: the input grows to six rows and then scrolls, with an `↑ 4 more lines` mark on its top edge. The transcript gives up the rows. Six is Warp's cap too.
- A reply taller than the window: the view sticks to the bottom, and a chip such as `↑ 19 lines above · PgUp` sits at the top right of the transcript.
- Failed send: the message stays in the transcript, marked in red with the reason, and the draft goes back into the input with `Enter sends it again`.
- ASCII fallback: every mark, rule and icon has a one-cell plain stand-in (`>`, `*`, `|`, `-`, `+`, `@`), and fills are dropped, so the layout keeps its shape on a terminal with no Unicode or no Nerd Font.

## Recommendation

C, because it keeps A's calm, Claude Code-like transcript and still makes the input and the needs-you count stand out. A is the fallback if C's frame reads as too heavy. Take B only if the operator wants the full Warp material and accepts its row cost at 80 columns.
