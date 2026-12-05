# Red runs, step 1: direction B and the polish pass

Every behaviour below was pinned by a test that failed against the code before its fix. The raw output of each red run is the file named in the first column, under `red/`. Each test passed after its fix, and the whole suite passed through `suite-lock.sh` afterwards.

| Red output | What failed | Fix |
|---|---|---|
| `red/selection-rule.txt` | A drag across two replies copied the pane's side rule once the panes gained their rules. | The selection region is the text inside the rule of the pane the press stands in. |
| `red/compact-inbox-count.txt` | The compact tab strip dropped the Inbox count beside the hidden tab's digit. | A hidden Inbox tab with open items keeps its `(n)` count run. |
| `red/composer-click.txt` | A click on the composer's draft row missed the composer, whose rows were counted from the foot of the whole pane. | The composer's rows are counted from the foot of the text inside the pane's rule. |
| `red/detail-column-width.txt` | At 99 columns the key logic read the terminal width against the region threshold, so `d` thought the detail column drew. | The key logic reads the same region width the pane split reads, the terminal less the body's margins. |
| `red/fields-dock.txt` | At 92x12 the Chat fields panel docked under the input instead of above it. | The fields dock above the input while the kept pane holds no transcript row above the composer. |
| `red/drill-crumb.txt` | A drill from Activity to the Inbox lost its `from Activity` crumb at 80 columns once the strip carried the read age. | The read age gives way to the crumb on a full strip. |
| `red/page-state-words.txt` | A detail page drawn over the list at 80 columns said nothing of the item's state. | The page's first line names the bot and what it does now, and a detail pane lifts that line onto its rule. |
| `red/bar-status-ink.txt` | The status bar drew a failure in the page's error ink on the chrome strip. | The status bar draws with the look on the chrome surface. |
| `red/welcome-fill.txt` | The welcome block kept the raised fill under page inks after the transcript moved onto the page. | The welcome block stands on the page inside the pane's rule. |
| `red/lifted-title-blank.txt` | A detail pane drew a blank row under its lifted title, so the page opened one row low. | The blank line that set the lifted line off goes with it. |
| `red/empty-page-column.txt` | The empty Activity page started its words one column right of the list rows. | The page's words and the bots column start in the pane's first text column. |
| `red/landscape-bare-composer.txt` | At 92x12 a framed composer took three of the pane's eight text rows and cut a two-turn conversation. | The composer frames itself from nine text rows, so a landscape phone keeps one bare row. |
| `red/page-title-on-rule.txt` | A detail page drawn over the whole body after `d` left its rule untitled and opened on the bot's name. | The page lifts its first line onto the pane's rule, as the detail pane beside a list does. |
| `red/activity-fold.txt` | Scheduled, Done, Stopped and Recurring drew every row at 80x24, so Failed and Recurring sat a page away. | A list taller than its pane folds the quiet groups to their headings, and a heading opens while it is selected. |
| `red/fold-only-when-taller.txt` | With the fold drawn at every size, a 120x40 list that fits drew its quiet groups closed. This red was taken by forcing the fold on in a scratch copy of the measure. | The quiet groups fold only when the whole list, blank rows included, is taller than the pane. |
| `red/dock-text-rows.txt` | At 90x30 a narrow list docked its detail, because the dock measured the pane's rules as rows. | The dock counts the text rows inside the rules, as every other row threshold does. |
| `red/compact-column-and-defined-bots.txt` | From 107 to 131 columns no bots column drew, and a bot the checkout defines with no status row was missing from the column. | The compact one-line column draws from 107 columns, and every defined bot is listed, a never-run one last with its idle mark. |
| `red/compact-click.txt` | A click on a compact tile could not show its bot. This red was taken with the compact route removed from a scratch copy of the click handler. | A click on a compact tile shows that bot. |
| `red/reasons-and-done-weight.txt` | A failed or stopped row with a reason drew one line, a failed routine run named no reason, and a done run not yet seen drew as quiet as an old one. | A failed or stopped row draws its reason on a second line in the quiet ink, a routine names it after `last run failed:`, and a fresh done run draws its glyph and name bold. |
| `red/no-motion.txt` | `--no-motion` was an unknown option, a still look stepped the spinner, and a chat send set the fast tick. | `--no-motion` and `BOTS_NO_MOTION=1` hold the working glyph still and keep the one-second tick. |
| `red/markdown-blocks.txt` | A reply drew `> `, `[x]`, the table's pipes and a literal `---`. | A quote draws behind a bar, task items with a done or idle mark, a table aligned under a bold header and rule, and `---` as a rule. |
| `red/walk-skips-rowless-bot.txt` | BOT-123's runs found `Alt+J` stalling on a list tab when the next bot had no row there, such as a never-run bot on Activity. | The walk passes a bot the list cannot show and moves to the next one. |
