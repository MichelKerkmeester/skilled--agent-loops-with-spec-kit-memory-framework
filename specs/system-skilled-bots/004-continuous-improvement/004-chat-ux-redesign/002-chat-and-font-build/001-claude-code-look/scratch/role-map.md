# Role map: the C frames against the sheet

Each colour role and glyph the C frames in `001-references-and-mockups/scratch/mockups/frames/` draw, and the entry in `bots-tui/src/style/sheet.rs` that draws it. Colours are the dark page's 256-table and 24-bit values.

| C frame part | What C draws | Sheet entry |
|---|---|---|
| Secondary text: sender rows, times, inactive tabs, key words | soft grey, xterm 145 `#afafaf` | `colors.dim` |
| Rules, the input frame, the working line, key caps, the pane title | pale blue, xterm 153 `#afd7ff` | `colors.accent`, `colors.working` |
| The picked bot's tile | black on lavender, xterm 189 `#d7d7ff` | `colors.tile_band`, `colors.tile_ink` |
| What waits on you: the needs-you dot, the count, `2 waiting on you` | salmon, xterm 174 `#d78787` | `colors.needs_you` |
| The active tab | white on grey, xterm 231 on 59 `#5f5f5f` | `colors.tab_ink`, `colors.tab_fill`, role `tab_chip` |
| The picked row's band | grey `#4e4e4e`, one step below the tab chip | `surfaces.dark.selection` |
| Reply text and your line | the terminal's own foreground | `colors.text` |
| A failed send | red, xterm 160 | `colors.error`, `colors.failed` |
| Your line's mark | `▎` in the accent, `|` under `--ascii` | glyph `quote_bar`, role `turn_bar` |
| A reply's mark | `●` in the text ink, `+` under `--ascii` | glyph `reply` |
| The input's caret mark | `❯`, `>` under `--ascii` | glyph `composer_prompt` |
| The input frame's corners | `╭ ╮ ╰ ╯`, `+` under `--ascii` | glyphs `corner_top_left` and the other corners |
| The needs-you mark | `●`, `!` under `--ascii` | glyph `needs_you` |
| The bot icon before the bot's name | U+F06A9, only under `--nerd-font` | glyph `bot` (an `icon`) |
| The branch icon before the branch | U+E0A0, only under `--nerd-font` | glyph `branch` (an `icon`) |
| The tab strip and the key row | no fill, the page itself | no surface, drawn by `header.rs` and `footer_keys.rs` |
