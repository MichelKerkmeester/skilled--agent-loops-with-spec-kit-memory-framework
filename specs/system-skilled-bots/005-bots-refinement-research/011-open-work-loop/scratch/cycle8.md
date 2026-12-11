## Focused File Review: bots docs against the code (cycle 8, second pass)

Second docs pass, run against the five commits since `5ca8df512e9`. The commits closed the CLI and
terminal states they name, and every refusal text they touched now matches the binary. The docs pass
that should have followed them did not happen: the four terminal follow-ups cycle 6 logged are all
still open, and so is the `channel-roster-missing` row cycle 7 reported. Two of the four were half
fixed, in that the guide's fenced transcript and the playbook moved to the new text while the refusal
table did not. Five P1s and six P2s, and eight of the eleven are one-line corrections to prose that
the code has outgrown.

Severity basis used for this pass: P1 where the line makes a reader run something that fails, press a
key that does nothing, or look for output the CLI or the screen never produces. P2 where the line is
imprecise, truncated or a variant of the drawn form, and the reader still reaches the right action.

### Review Scope

- Docs read in full: `USER-GUIDE.md` (2,868 lines), `INSTALL-GUIDE.md` (727), `ARCHITECTURE.md`
  (921), `SKILL.md` (139).
- Docs read in the regions that quote a changed behavior: `feature-catalog/terminal-screen/terminal-screen.md`
  (lines 36, 44, 63, 65, 73), `feature-catalog/feature-catalog.md:70`,
  `feature-catalog/foundations/first-run-setup.md:30`,
  `manual-testing-playbook/conversations/channel-link-and-reply.md` (whole file),
  `manual-testing-playbook/conversations/chat-switch-bot.md:45`,
  `manual-testing-playbook/terminal-screen/banner-and-overlay.md:3-19`, `:56-64`, `:95-116`,
  `runtime/bots-tui/design/mockups.md:2007`.
- Code read: `.skilled/bin/bots.cjs` (`describeRefusal` `:876-886`, `describeOutcome` `:3860-3880`,
  `setupVerb` `:2455-2494`, `runSetupVerb` `:2648-2690`, `scheduleVerb` `:2987-3022`),
  `runtime/lib/channel-link.ts:161-165` and `:398-405`, `definition.ts:487-505`,
  `installer.ts:570-580`, `:640-650`, `:725-735`, `:1190-1270`, `:1370-1400`,
  `channel-setup.ts:1225-1240`, `first-run-setup.ts:1358-1372`, `activity.ts:168-182`, `:274-282`,
  `state-root.ts:828-870`.
- Screen read: `components/too_small.rs` (whole), `components/help_panel.rs` (whole),
  `components/routine_row.rs:40-232`, `components/activity_row.rs:70-283`,
  `components/footer_keys.rs:20-80`, `components/welcome.rs:95-260`, `layout/overlay.rs:500-549`,
  `layout/palette.rs:345-368`, `state/overlay.rs:78-160`, `state/rows.rs:110-160`,
  `state/help.rs:125-140`, `keys/mod.rs:584-615`, `update/mod.rs:320-340`,
  `update/overlay.rs:95-115` and `:1540-1580`, `text/age.rs:128-155`.
- Drawn forms quoted from the committed goldens: `tests/golden/lists.txt:11468-11480` (a Routines
  block with rows) and `tests/golden/panels.txt:2373-2396` (an idle grant prompt), `:2788-2812` (the
  same prompt with its confirm line open). The goldens were re-recorded in `72ce3f1559b`, and the two
  components behind findings 1, 2, 3 and 5 last changed in `6045d0e01d4` (2026-12-05), before this
  range, so the quoted frames are the ones the crate draws as of `HEAD`.
- Tests read: `tests/cli-run.vitest.ts:48-62`, `:678-686`; `tests/cli-setup.vitest.ts:143-161`;
  `tests/cli-channel.vitest.ts:300-330`; `tests/render_keys.rs:694-744`; `tests/answer_flow.rs:688-694`;
  the `too_small.rs` and `help_panel.rs` unit tests.
- Carried, then re-checked here: cycle 6 findings 6, 7, 8, 9 and 10 (the terminal follow-ups this
  cycle's dispatch names) and cycle 7 finding 3 (the four `channel-roster-missing` sites). This pass
  does not present them as new. Each is marked `Carried from` below, with what changed since.
- New in this pass: findings 6, 8, 10 and 11, plus the second and third documentation sites that
  repeat finding 1 and finding 7.

### Summary

- Overall assessment: REQUESTED_CHANGES
- Files reviewed: `USER-GUIDE.md`, `INSTALL-GUIDE.md`, `ARCHITECTURE.md`, `SKILL.md`, `feature-catalog/terminal-screen/terminal-screen.md`, `manual-testing-playbook/conversations/channel-link-and-reply.md`, `manual-testing-playbook/conversations/chat-switch-bot.md`, `runtime/bots-tui/design/mockups.md`
- Baseline used: the sk-code code-review mode's floor, `sk-code-review/references/review-core.md` sections 2 to 8 (severity, reach, security and correctness minimums, default lens), the final-line and findings checkers in `sk-code-review/scripts/`
- Surface evidence used: the resolver placed every reviewed file in surface `SKILLED` with checklists `code-quality-standards.md`, `universal-checklist.md` and `skill-authoring.md`, and the Rust files add `overview-and-p0-parity.md`, `p0-safety-and-boundary-discipline.md`, `p1-required.md` and `p2-evidence-validation-and-resources.md`
- Quality gate evidence: absent, no `sk-code-quality` verdict was handed to this review
- Advisory score: 79/100
- Rule sources: code-quality-standards, universal-checklist, skill-authoring, overview-and-p0-parity, p0-safety-and-boundary-discipline, p1-required, p2-evidence-validation-and-resources. Overrides: none. Refused: none. Ignored: none. Conflicts: none

### Advisory Score Breakdown

| Dimension | Score | Max | Basis |
| --- | --- | --- | --- |
| Correctness | 17 | 30 | Eleven document lines describe a line, key or time the code does not produce. Five of them sit on a path a reader acts on, and one names a status value that is unreachable. |
| Security | 25 | 25 | No security behavior is misstated in the reviewed lines. The refusal text that tells an operator how to install Skilled or set an identity now matches the binary, and the identity check itself is unchanged. |
| Patterns | 17 | 20 | The guides' house style holds, and the fenced transcripts added in this range are exact. The same claim now differs across four documents, which is a citation problem the resolver cannot see. |
| Maintainability | 11 | 15 | Eleven sites, each a one-line edit, and eight of them were reported in an earlier cycle and left. The cost of the next pass grows with each unfixed duplicate. |
| Performance | 9 | 10 | No cost. Two of the eleven corrections shorten a sentence and one removes a claim rather than adding one. |
| **Total** | **79** | **100** | Advisory only. The verdict follows severity alone. |

## Findings

### P1 - High

1. `USER-GUIDE.md:1187` tells the reader the Routines tab draws two labelled lines it never draws, a `starts` line and a `state` line with a streak and a last-run column
- Case: open the screen on a repository with one cron bot, press `Alt+3`. The block draws the start at the right end of the name row, then the `does` line, then a `next` line of its own, then the switch. Nothing reads `starts` or `state`, and no line holds `streak <n>`.
- Doc text: "`3 Routines` lists every bot with a routine block, four lines each: the bot, then `    starts  <start> · does <does>`, with ` · until \"<until>\"` appended when the routine carries one, then `    state   <switch> · streak <n> · next <next> · last <last>`, then a blank line."
- Code, drawn form. `components/routine_row.rs:213` builds each line. `name_line` (`:78-123`) puts the focus mark, the state marker, the bot id and the start held at the row's right end (`:117-121`). `sentence_line` (`:140-148`) draws `    <does> · until <until>` with no quotes. `next_line` (`:155-173`) draws `    next in 5d · 1 Dec 00:15`, or `due` once the fire has passed. `switch_line` (`:176-210`) draws `    <switch> · last run <outcome>`, turning the outcome into `last <n> runs failed` once the streak reaches two, then ` · <n> slot missed` or ` · <n> slots missed`. `routine_height` (`:49-54`) returns 4 with a next fire and 3 without, and `screens/routines.rs:158` spaces the blocks by that height. The golden at `tests/golden/lists.txt:11471-11474` draws exactly:

  ```text
   │ ❯ ✓ digest                                                        every 6h │
   │     tell · until the digest is sent                                        │
   │     next in 5d · 1 Dec 00:15                                               │
   │     enabled · last run completed                                           │
  ```

- Smallest corrected text: replace the sentence with "`3 Routines` lists every bot with a routine block, four lines each when the routine names a next fire and three when it does not: the bot's name with its start at the row's right end, then `    <does>`, with ` · until <until>` appended when the routine carries one, then `    next <wait> · <date>`, or `    due <age> · <date>` once that fire has passed, then `    <switch> · last run <outcome>`, with ` · <n> slot missed` or ` · <n> slots missed` when the runtime names missed slots and the streak in place of the outcome once it reaches two, as ` · last <n> runs failed`, then a blank line."
- Carried from cycle 6 finding 6. Nothing in this range touched it, and `routine_row.rs` has not changed since `6045d0e01d4`.

2. `feature-catalog/terminal-screen/terminal-screen.md:36` repeats the same `state` line the guide documents, so the feature inventory describes a routine row nothing draws
- Case: a catalog reader looking for how a routine's next fire draws finds a single `state` line holding `next <instant|->`. The screen draws the next fire on its own row, above the switch.
- Doc text: "The Routines tab draws each routine's state line as `state   <switch> · streak <n> · next <instant|-> · last <outcome|->`, and its detail pane names `nextFire`, `lastRun`, `lastFire` and `missed` beside the fields it already shows."
- Code: the same four builders as finding 1 (`components/routine_row.rs:78-210`), and the golden at `tests/golden/lists.txt:11471-11474`. The `|->` placeholder for an absent next fire is also dead: a routine with no next fire drops the line and draws three rows, not a row with a dash.
- Smallest corrected text: replace the first clause with "The Routines tab draws each routine as its name with the start at the row's right end, then `    <does> · until <until>`, then `    next in 5d · 1 Dec 00:15` or `    due 1h ago · 1 Dec 00:15`, then `<switch> · last run <outcome>`, with the streak as `last <n> runs failed` once it reaches two and any missed slots as ` · <n> slot missed`, and its detail pane names `nextFire`, `lastRun`, `lastFire` and `missed` beside the fields it already shows."
- Not in the set the commits touched. It is in the doc set this review names, and it carries the same stale claim the guide carries, so one edit pass should take both.

3. `USER-GUIDE.md:1335` names a help panel title that no drawing code produces
- Case: press `?` on any tab. The panel draws its rule, then the tab's keys. Nothing reads `Keys · Chat tab` or `Keys · Inbox tab`.
- Doc text: "The panel's title reads `Keys · <tab> tab`."
- Code: `components/help_panel.rs:28-60` renders only `HelpRow::Section`, `HelpRow::Keys` and `HelpRow::Gap` under the rule, and the first group's heading is the empty string, so the panel opens on a key row. `state/help.rs:130-138` defines `help_title` returning `Keys · {tab} tab`, and nothing in `src/` calls it. Its only other mentions are `src/state/README.md:55` and `:97`, which describe the dead function. The unit test `help_pages_through_its_own_scroll` asserts the first row is a `HelpRow::Keys`.
- Smallest corrected text: replace the first sentence with "The panel draws no title of its own: the first row under its rule is the first of the tab's keys, then a group for each mode that tab draws beside it: `Command menu` on every tab, `Answering a prompt` on the Inbox tab and `Typing a message` and `Choosing a bot` on the Chat tab."
- Carried from cycle 6 finding 7. Unchanged since.

4. `USER-GUIDE.md:1417` says the grant expiry draws in UTC with a `YYYY-MM-DD` form, and both are wrong, which makes the row read an hour the grant does not use
- Case: an operator on CET reads `Approve and stop asking for send from hello until 22:14` at 21:14 local, and the guide tells them the row names UTC, so they believe the grant ends at 22:14 UTC and plan around an hour that has already passed locally.
- Doc text: "A decision that carries a grant lists one row more, `Approve and stop asking for <kind> from <bot> until <time>`, where the time is `HH:MM UTC` within a day and `YYYY-MM-DD HH:MM UTC` beyond it. The grant lasts one hour, so the row reads `until <HH:MM UTC>`."
- Code: `state/overlay.rs:151` formats the row with `short_date(now, grant_expiry(now), offset)`, and `text/age.rs:133-155` returns the reader's own clock: `HH:MM` on the same local day, `1 Dec 23:14` in the same local year, `1 Dec 2026 23:14` beyond it, with no zone suffix in any form. `update/overlay.rs:1543-1560` pins both zones in one test, `until 22:14` under `utc` and `until 23:14` under `plus_hour`, so the value follows the reader's zone by design. The golden at `tests/golden/panels.txt:2391` draws `2. Approve and stop asking for send from hello until 22:14`.
- Smallest corrected text: replace the time clause with "where the time is the reader's own clock: `HH:MM` on the same local day, `1 Dec 23:14` in the same local year and `1 Dec 2026 23:14` beyond it. The grant lasts one hour, so the row usually reads `until <HH:MM>`." `USER-GUIDE.md:1442` uses the `<time>` this sentence defines, so correcting 1417 corrects its placeholder too.
- Carried from cycle 6 finding 8. Unchanged since.

5. `USER-GUIDE.md:1436` lists a status value the panel cannot draw, omits the one that explains a dead `y`, and calls a line the panel often does not draw the overlay's last line
- Case: open a decision whose question is taller than the panel and page down past its last line, then press `y`. Nothing is sent and the panel's status line reads `read the ask first`, a string the guide never names. With the ask in view, an idle panel draws no status line at all.
- Doc text: "The overlay's last line is its `status` field, and it reads one of six things: `ready`, `typing · single-key shortcuts paused`, `sending…  keys locked`, `waiting for Enter · nothing is written yet` while the grant row's confirm line is open, the refusal's first stderr line or `This item is no longer open. Esc closes.`"
- Code: `layout/overlay.rs:504-524`. `status_text` returns `None` for `Phase::Idle` (`:518`), so no status line is drawn and `ready` is unreachable. It returns `read the ask first` at `:514-516` for an idle panel whose ask is not shown. `update/overlay.rs:107-113` sends an approval only while `ask_shown` holds, so `y` is a no-op in exactly that state. The golden at `tests/golden/panels.txt:2395` shows an idle panel whose last line is `send · asks because of its kind`, and at `:2805` the confirm state draws `waiting for Enter · nothing is written yet`. The crate's own `src/layout/README.md:93` names `read the ask first`, and `tests/answer_flow.rs:688-694` asserts the row is drawn.
- Smallest corrected text: replace the sentence with "The overlay draws its status line under the list, and it stands only while it says more than that the answer is ready: `typing · single-key shortcuts paused`, `sending…  keys locked`, `waiting for Enter · nothing is written yet` while the grant row's confirm line is open, `read the ask first` while the question's last line is out of view, where `y` sends nothing until `PgDn` brings that line back, the refusal's first stderr line or `This item is no longer open. Esc closes.`" The key table at `USER-GUIDE.md:1399` needs the same guard: "| `y` | Approve once, on a decision only, and only while the question's last line is in view |".
- Carried from cycle 6 finding 9. Unchanged since.

### P2 - Suggestion

6. `USER-GUIDE.md:1442` puts a `confirm  ` label on the overlay's grant confirm line and calls the panel's status line the status bar, and neither is what the screen draws
- Case: press `Enter` on an Inbox decision with a grant, then `2`. The confirm line draws two columns in with no label, and the `waiting for Enter` text draws inside the panel while the real status bar under it reads `Enter confirm   Esc back   Ctrl+C close   Ctrl+D exit`.
- Doc text: "Picking that row opens a confirm line under it, `confirm  Approve this and stop asking for <kind> from <bot> until <time>?`, and the status bar reads `waiting for Enter · nothing is written yet`."
- Code: `layout/overlay.rs:539-548` formats the sentence with no prefix, and the golden at `tests/golden/panels.txt:2802` draws `  Approve this and stop asking for send from hello until 22:14?`. The status line is drawn in the panel at `:2805`, and the status bar at `:2807` reads ` Enter confirm   Esc back   Ctrl+C close   Ctrl+D exit`. The `confirm  ` label belongs to the command menu's own confirm line, `layout/palette.rs:412`.
- Smallest corrected text: "Picking that row opens a confirm line under it, `Approve this and stop asking for <kind> from <bot> until <time>?`, and the panel's status line reads `waiting for Enter · nothing is written yet`."
- Carried in part from cycle 6 finding 8, which named the label and not the status bar wording.

7. `USER-GUIDE.md:1509` quotes one of the three forms the too-small line takes as the only form it takes
- Case: resize to 20 columns and 40 rows. The frame draws `Ctrl+D exit` alone, not `Too small · Ctrl+D exit`. At 48 columns and 6 rows it draws the full form with both sizes in it.
- Doc text: "Below either bound the frame draws one line, `Too small · Ctrl+D exit`, and nothing else."
- Code: `components/too_small.rs:25-39` builds the full `Too small {cols}x{rows} · needs {MIN_COLS}x{MIN_ROWS} · Ctrl+D exit`, returns `Too small · Ctrl+D exit` when the full one does not fit, and `Ctrl+D exit` when the short one does not either. Its unit test at `:75-80` draws 48x6 for the full form, 23x8 for the short one and 22x8 for `Ctrl+D exit`. `tests/render_keys.rs:716-725` asserts the same split across the sweep.
- Smallest corrected text: "Below either bound the frame draws one line and nothing else, taking the longest form that fits: `Too small <cols>x<rows> · needs 24x8 · Ctrl+D exit` where the width holds it, `Too small · Ctrl+D exit` from 23 columns, and `Ctrl+D exit` alone under that."
- Two other sites carry the same claim and need the same edit: `feature-catalog/terminal-screen/terminal-screen.md:73` ("Below either bound the frame draws one line, `Too small · Ctrl+D exit`, and nothing else") and `manual-testing-playbook/conversations/chat-switch-bot.md:45` ("a terminal under 24 columns or 8 rows draws `Too small · Ctrl+D exit` alone"). For the catalog: "Below either bound the frame draws one line and nothing else, the longest of `Too small <cols>x<rows> · needs 24x8 · Ctrl+D exit`, `Too small · Ctrl+D exit` from 23 columns and `Ctrl+D exit` alone under that, and the too-small context binds `Ctrl+D` alone." For the playbook: "a terminal under 24 columns or 8 rows draws the too-small line alone, `Too small · Ctrl+D exit` from 23 columns and `Ctrl+D exit` under that".
- Carried from cycle 6 finding 5, which named `USER-GUIDE.md:1509` only. The catalog and playbook sites are new.

8. `USER-GUIDE.md:1511` states the footer's priority order and leaves out the send key that now ranks above the close and quit keys
- Case: on the Chat tab while typing, narrow the window until labels start dropping. `Enter send` survives a bar that has already dropped `Esc close`, because the send key ranks with `? help`.
- Doc text: "A narrow terminal loses whole labels rather than cutting one in half, and it keeps them by priority rather than from the right: `Ctrl+D exit` first, then `? help`, then the other close and quit keys, then the rest in the line's order."
- Code: `keys/mod.rs:596-611`. `label_priority` returns 1 for `Ctrl+D exit`, 2 for `? help` and for `Action::OpenHelp | Action::SendText`, 3 for the close and quit actions, 4 for the rest. The commit added the `Action::OpenHelp | Action::SendText => 2` arm so the send key would survive to phone width, and the guide sentence was not revisited.
- Smallest corrected text: "...`Ctrl+D exit` first, then `? help` and `Enter send`, then the other close and quit keys, then the rest in the line's order."

9. `USER-GUIDE.md:2760` still quotes the pre-fix `channel-roster-missing` text, which the binary has not printed since `58937005fb4`
- Case: an operator with no roster runs `bots channel link telegram` and greps the refusal table at `:2760` for the line they saw. The table's first cell stops before the command the line now carries.
- Doc text: "| `bots: channel-roster-missing: add an owner first` | `bots channel link` found no roster, so there is nobody to link the chat to | `bots channel roster add <name> --role owner` |"
- Code: `runtime/lib/channel-link.ts:164` and `:401` both return `detail: 'add an owner first: run bots channel roster add <name> --role owner'`, and `tests/cli-channel.vitest.ts:305` and `:326` pin the full line. The fenced transcript at `USER-GUIDE.md:1567` and both playbook sites carry the new sentence, so the table is the one place left on the old text.
- Smallest corrected text: "| `bots: channel-roster-missing: add an owner first: run bots channel roster add <name> --role owner` | `bots channel link` found no roster, so there is nobody to link the chat to | `bots channel roster add <name> --role owner` |"
- Carried from cycle 7 finding 3. The fix commit corrected three of the four sites and missed this one, which is the row a reader greps for the line.

10. `runtime/bots-tui/design/mockups.md:2007` says the too-small line is truncated at 20 columns, which the crate stopped doing in `72ce3f1559b`
- Case: a designer checking the mockups against a 20-column terminal expects `Too small · Ctrl+D e`. The screen draws `Ctrl+D exit`.
- Doc text: "| The too-small screen at 20 columns | The message is drawn truncated to the frame width, so at 20 columns it reads `Too small · Ctrl+D e`. It fits whole from 23 columns up. |"
- Code: `components/too_small.rs:25-39` picks a shorter complete form instead of clipping, so nothing is ever cut mid-word. Its test at `:78-79` draws 23x8 as `Too small · Ctrl+D exit` and 22x8 as `Ctrl+D exit`.
- Smallest corrected text: "| The too-small screen at 20 columns | The line takes the longest form that fits rather than truncating, so at 20 columns it reads `Ctrl+D exit`, from 23 columns `Too small · Ctrl+D exit`, and the full `Too small <cols>x<rows> · needs 24x8 · Ctrl+D exit` wherever that fits. |"

11. `USER-GUIDE.md:1185` says a working row's second line is always what its run is doing, and leaves out the row that warns instead
- Case: a run dies while its executor child still holds the bot. The runtime keeps that row `working` and sets `reason: 'leftover-child'` (`activity.ts:279-281`), so the row draws `✗ <bot>` and then the warning, and nothing about what the run was doing.
- Doc text: "A working row says what its run is doing on a second line, read from the run's output log and never its text: ... A read from a runtime that names no progress leaves the row on its one line."
- Code: `components/activity_row.rs:103-106` returns no progress line when `reason(row)` is `Some`, so the second line is the reason and detail instead, drawn in the warn ink at `:247-264`. `reason` covers `Failed | Stopped | Working` (`:77-94`), and `state/rows.rs:119-139` counts that row as two lines, which matches what draws. The detail text is `child pid <n> of a run that died holds the bot until <deadline>; bots stop <bot> ends it now` (`activity.ts:181-183`).
- Smallest corrected text: add one sentence after the working-row sentence: "A working row whose run died and left its executor child holding the bot names that instead, `    leftover-child · child pid <n> of a run that died holds the bot until <deadline>; bots stop <bot> ends it now`, and draws nothing of what the run was doing."

## What the five commits changed and where the docs already agree

Checked and left alone, so the next pass does not re-derive them:

- **Setup outcome lines.** A declined `bots setup` step prints only `bots: setup-waiting: <step>: setup-waiting` now (`bots.cjs:2489`, `:2686`, pinned by `tests/cli-setup.vitest.ts:159`). The removal declines still print `bots: nothing changed` first, from the library rather than the CLI (`channel-setup.ts:1234`, `first-run-setup.ts:1369`), so `USER-GUIDE.md:1687`, `USER-GUIDE.md:2850`, `INSTALL-GUIDE.md:644` and the transcript at `INSTALL-GUIDE.md:122-133` are all right. `bots: setup-needs-tty: nothing changed` is a different line and also unchanged.
- **The roster refusal**, apart from finding 9. `USER-GUIDE.md:1567` and `manual-testing-playbook/conversations/channel-link-and-reply.md:102` and `:137` quote the new sentence.
- **`runner-unresolved`** has two arms and the guide covers both. `INSTALL-GUIDE.md:541` quotes the missing-dependencies arm (`installer.ts:647`), and the row added at `INSTALL-GUIDE.md:715` quotes the missing-binary arm (`installer.ts:574`).
- **`identity-unknown` and `run-folder-refused` before dispatch.** `describeOutcome` now routes both through `describeRefusal` (`bots.cjs:3866-3874`), so `USER-GUIDE.md:2725`, `:2726`, `:2727` and `INSTALL-GUIDE.md:297` all match, and `tests/cli-run.vitest.ts:53-60` pins the two full sentences.
- **`definition-missing` against `definition-unreadable`.** `definition.ts:495-503` splits on `ENOENT`, and both doc rows match: `USER-GUIDE.md:2721` for the `schedule preview` shape (`bots.cjs:3046`, `tests/cli-run.vitest.ts:684`) and `USER-GUIDE.md:2786` for the reason codes.
- **The schedule hold line.** `USER-GUIDE.md:2008` says a first `bots schedule install intake:clickup` is held disabled and prints `bots: held disabled (first-install); ...`. That holds for an intake job as for any first install (`installer.ts:1394`, `bots.cjs:3013-3018`). The template fix in `0ee2ec01742` was about the verbs that never print the line, not about intake.
- **The failed status read.** It now marks the three list panes and the Chat welcome names the error's first line (`update/mod.rs:326-333`, `welcome.rs:130-137`). No doc line claims otherwise. `USER-GUIDE.md:1177` already said the block "says so instead ... when the read failed", and `USER-GUIDE.md:1233` covers the pane that keeps its rows.
- **Activity folding.** The fold now measures two-line rows from one function the component also uses (`state/rows.rs:119`, `activity_row_lines`), and `FOLDED_GROUPS` is still `scheduled, done, stopped, recurring` (`:57`), so `USER-GUIDE.md:1185`'s group list holds.
- **Empty Inbox keys.** The bar now skips the open and select labels when the pane is empty (`footer_keys.rs:58-67`, `tests/render_keys.rs:736-744`). No doc line promises those keys on an empty Inbox, and the two mockups that did were corrected in `72ce3f1559b`.

## Next steps

1. Correct the five P1 lines in one docs commit: `USER-GUIDE.md:1187`, `USER-GUIDE.md:1335`, `USER-GUIDE.md:1417`, `USER-GUIDE.md:1436` with `:1399`, and `feature-catalog/terminal-screen/terminal-screen.md:36`. These are the cycle 6 follow-ups, so no code change is needed and no test asserts the prose.
2. Correct the six P2 lines in the same pass: `USER-GUIDE.md:1442`, `:1509`, `:1511`, `:2760`, `:1185`, plus `feature-catalog/terminal-screen/terminal-screen.md:73`, `manual-testing-playbook/conversations/chat-switch-bot.md:45` and `runtime/bots-tui/design/mockups.md:2007`.
3. Decide whether `help_title` should live or die. `state/help.rs:130` computes a title nothing draws, and `src/state/README.md:55` and `:97` document it. Correcting the guide alone leaves dead code that a later reader will trust.
4. If the loop wants this checked mechanically, add a docs-versus-golden case per screen form, the way `tests/render_keys.rs` already pins labels against the key table. Every finding above is a prose claim about a cell the goldens already hold.

## Evidence and commands

- `git log --oneline 5ca8df512e9..HEAD` gives five commits: `08f953739d5`, `72ce3f1559b`, `3f2d1d5faa8`, `58937005fb4`, `0ee2ec01742`. Exit 0.
- `git diff --stat 5ca8df512e9..HEAD -- <the four docs, the catalog, the playbook, bots.cjs, runtime/lib, bots-tui/src>` gives 15 files, +132/-42. Exit 0.
- `git show --name-only 08f953739d5 72ce3f1559b 0ee2ec01742 58937005fb4` gives the touched-file set. Only one catalog or playbook file appears, `manual-testing-playbook/conversations/channel-link-and-reply.md`, which is how findings 2, 7 and 10 are marked as outside it. Exit 0.
- `sed -n '11468,11480p' tests/golden/lists.txt` prints the Routines block quoted in findings 1 and 2. Exit 0.
- `sed -n '2373,2396p'` and `'2788,2812p' tests/golden/panels.txt` print the idle and confirm grant prompts quoted in findings 5 and 6. Exit 0.
- `awk 'NR==1187||NR==1335||NR==1399||NR==1417||NR==1436||NR==1442||NR==1509||NR==1511||NR==2760' USER-GUIDE.md` prints the exact text every finding quotes, at the line number it cites. Exit 0.
- `awk 'NR==36||NR==73' feature-catalog/terminal-screen/terminal-screen.md` and `awk 'NR==45' manual-testing-playbook/conversations/chat-switch-bot.md` and `awk 'NR==2007' runtime/bots-tui/design/mockups.md` do the same for the catalog and playbook sites. Exit 0.
- `rg -n 'Keys ·|"starts |"state ' src/` finds `state/help.rs:137` and no caller for it, which is finding 3. Exit 0.
- `rg -n 'short_date' src/state/overlay.rs src/layout/overlay.rs` plus `sed -n '133,155p' src/text/age.rs` gives the local-clock format in finding 4. Exit 0.
- `node sk-code/sk-code-quality/scripts/quality-gate.cjs --explain <seven files>` returns `"status": "advisory"`, `"exit_code": 2`, surface `SKILLED` for every file, and the checklist set quoted in the summary. Exit 2, advisory.
- `node sk-code/sk-code-review/scripts/check-review-final-line.js` and `check-review-findings.js` over this report both print `OK`. Exit 0.
- `git status --porcelain` was empty before this report was written, and lists this report and nothing else after it.

Not checked: no `cargo test`, `cargo clippy` or `vitest` run, so the drawn forms quoted here come from the committed goldens and the source rather than from a fresh build, and the unit tests behind findings 3, 5 and 7 were read, not executed. The two components behind findings 1 to 3 and 5 have not changed since `6045d0e01d4` and the goldens were re-recorded in `72ce3f1559b`, which is what stands in for a run here. `INSTALL-GUIDE.md` was read in full and only its refusal rows were tested against the binary, so its install walk prose is unchecked against a live walk. `ARCHITECTURE.md` and `SKILL.md` carry no contradiction with the five commits in the regions read, and neither was re-verified against every citation it holds. The `.skilled/commands/bots` assets and the `specs/` copies of the design mockups are outside this review's doc set.

Review status: REQUESTED_CHANGES
