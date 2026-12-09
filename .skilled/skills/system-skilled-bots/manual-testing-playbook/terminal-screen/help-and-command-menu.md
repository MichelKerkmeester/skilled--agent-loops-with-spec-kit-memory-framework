---
title: "BOT-065 -- The help panel lists the tab you are on and the command menu runs nothing until a confirm line is confirmed"
description: "This scenario proves that `?` outside typing opens a key panel whose rows are the bound keys of the Chat tab and, after `Alt+1`, of the Activity tab, that PgDn pages it and `?`, Esc or Ctrl+C closes it, that `/` and Ctrl+P open a `Commands` panel with a filter line, an entry count, arrow moves and a filter that narrows the list, that a verb entry draws its confirm line and Esc cancels it without running the verb, and that Ctrl+C draws `Second Ctrl+C quits` before a second press leaves."
version: 1.0.3.2
---

# BOT-065 -- The help panel lists the tab you are on and the command menu runs nothing until a confirm line is confirmed

This document is the execution contract for `BOT-065`. It names the two panels, the keys that move them and the requirement they prove, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary once, builds a throwaway world holding one chat bot, and opens the screen at 100 columns by 30 rows. Inside the screen the operator presses Esc and then `?` to open the key panel on the Chat tab, presses PgDn to page it, closes it with `?`, Esc and Ctrl+C, presses `Alt+1` and `?` to read the same panel on the Activity tab, returns to Chat with `Alt+4`, opens the command menu with `/`, walks its entries with Down and Up, types three letters to filter it, presses Enter on a verb to draw its confirm line, cancels it with Esc, opens the same menu with Ctrl+P, and presses Ctrl+C once, then `q`, then Ctrl+C twice to leave. The Evidence section records what each turn showed.

### Why This Matters

The help panel is the only place several keys are written down at all: `Ctrl+L redraw`, `Alt+T theme`, `Alt+H highlight`, `d detail`, `Home End jump` and `y run` sit on no status bar, so an operator who cannot find them cannot use them. A panel that lists another tab's keys is worse than no panel, because every key it names does nothing where the operator is standing, and the panel is opened by the same `?` on all four tabs. The command menu is the one place a single Enter can act on a bot, so a verb that ran on the first Enter would let a stray press pause a bot, and the confirm line plus its Esc are the whole distance between a press that asks and a press that acts. The exit hint is the same shape at the other end: a key that quits the screen must say once that it will quit, so one press is never the last thing an operator does by accident.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the help panel lists the bound keys of the tab it was opened on, that it pages and closes on `?`, Esc and Ctrl+C, that the command menu opens on `/` and Ctrl+P with its `Commands` title, count, filter line and Chat tab entries, that a filter and the arrows move it, that a verb entry draws a confirm line that Esc cancels without running the verb, and that Ctrl+C asks once before it quits.
- Real user request: `Show me the bots screen's help panel and command menu: the key list ? opens on the Chat tab and on the Activity tab, the menu / and Ctrl+P open with its filter and arrows, Esc cancelling a verb's confirm line before it runs, and Ctrl+C asking once before it quits.`
- Prompt: `Show me the bots screen's help panel and command menu: the key list ? opens on the Chat tab and on the Activity tab, the menu / and Ctrl+P open with its filter and arrows, Esc cancelling a verb's confirm line before it runs, and Ctrl+C asking once before it quits.`
- Expected execution process: build the release binary, build the throwaway world, open the screen at 100x30, then press Esc and `?`, PgDn, `?`, Esc and Ctrl+C in the panel, `Alt+1` and `?`, Esc and `Alt+4`, `/`, Down and Up, `p a u`, Enter, Esc twice, Ctrl+P, Esc, and Ctrl+C, `q`, Ctrl+C twice, then read the world.
- Expected signals: the Chat key list opening on ` Alt+1..4 tabs` with no title row above it, its Chat-only rows `Enter type`, `b bot`, `Home End jump` and `Ctrl+P commands`, the `Typing a message`, `Choosing a bot` and `Command menu` headings reached by paging, the Activity list holding ` ↑↓ select` and ` Enter open` and no Chat row, ` Commands` with `1 of 22` and the filter line ` /`, the same menu on Ctrl+P, the filter line ` /pau` with `1 of 1`, the line ` confirm  Send bots pause -- pb-chat? Nothing is sent before Enter or y.`, its removal on Esc with the menu still open, `Second Ctrl+C quits` at the status bar's right end once, and `screen exit=0` with no pause switch file and an empty `"messages"` array.
- Desired user-visible outcome: the operator sees the key list name the tab they are on, the menu list the twenty-two Chat tab commands behind a title and a filter line, a verb ask before it acts, and the exit ask before it leaves.
- Pass/fail: PASS if every named string appears in the turn named for it, the panel lists the Chat rows on the Chat tab and the list rows on the Activity tab, PgDn moves the list, `?`, Esc and Ctrl+C each close it, the menu carries ` Commands` and `1 of 22`, Down and Up move the mark, `p a u` narrows the list to `1 of 1`, Enter draws the confirm line, Esc removes it and leaves the menu open, a second Esc closes it, Ctrl+P opens the same menu, one Ctrl+C draws `Second Ctrl+C quits` and `q` clears it, the second Ctrl+C pair closes the screen, and the world holds no pause switch and no message. FAIL if the panel names another tab's keys or draws a title row, a close key leaves it open, a menu count, filter line or entry row differs from the twenty-two the source builds, Enter runs the verb without its confirm line, Esc closes the menu instead of the confirm line, Ctrl+C quits on the first press, or the world holds a pause switch or a message.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me the bots screen's help panel and command menu: the key list ? opens on the Chat tab and on the Activity tab, the menu / and Ctrl+P open with its filter and arrows, Esc cancelling a verb's confirm line before it runs, and Ctrl+C asking once before it quits.`

Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **Screen size.** Open the terminal at exactly 100 columns by 30 rows. The Chat tab's menu builds twenty-two entries, and the panel draws one row per entry only while the pane has the rows for them. A shorter terminal pages the same twenty-two and draws no `Alt+S health` row until the window moves. The help panel is read from a full body too, because a short body pages the key list before its sections.

> **No live state.** The world holds one bot, `pb-chat`, in a throwaway checkout, and the stub executor answers a send with `stub done`, so no read here touches a real bot.

### Commands

Run from the repository root in a POSIX shell. One block, eight turns, the eight done inside the screen.

```bash
# 1. Build the binary once, then a throwaway world with one chat bot.
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-chat" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
#    Turn 1 starts with Esc and turn 8 leaves on Ctrl+C twice, so the Ctrl+D pair is
#    only the fallback for a turn that was skipped.
pui
echo "screen exit=$?"
# 3. Read what the run changed: no pause switch, and no message in the conversation.
find "$W/state" -name 'pb-chat.paused.json' -print | wc -l; echo "exit=$?"
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- Esc leaves typing and `?` opens the key panel on the Chat tab

- Expected: the launch frame opens on the Chat tab with the composer typing, so `Esc` leaves typing and the composer row becomes ` ❯ Enter to type`.
- Expected: `?` then opens the help panel: one rule row across the pane's width, and under it the first key row ` Alt+1..4 tabs           Go straight to Activity, Inbox, Routines or Chat`.
- Expected: the panel keeps the Chat tab's own rows, so ` Enter type              Start typing a message to the bot`, ` b bot                   Choose which bot the chat talks to`, ` Home End jump           Jump to the first or the newest message` and ` Ctrl+P commands         Open the command menu for the tab you are on` are all in the list.
- Expected: the panel draws no title row. The title the source builds for this tab reads `Keys · Chat tab`, from `format!("Keys \u{b7} {tab} tab")` at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/help.rs:137`, and no draw path in the crate calls it: `draw_help` draws the panel's rule and its key rows only. The tab is named by the keys it lists, and the first row under the rule is a key row, not a tab name. The reference prose that titles this panel is therefore ahead of the crate (see Failure Triage 6).
- Expected: the panel docks above the composer rather than over it, so the composer row ` ❯ Enter to type` is still on the screen.
- Expected: the status bar switches to the panel's own keys and names `↑↓ scroll` first, then `Esc/? close`, then `Ctrl+D exit`. They stand on one line, each key in the accent and bold with its label quiet, a space between each pair and no separator. `PgUp/PgDn page` still pages the panel, but the bar no longer draws it.

### Turn 2 -- PgDn pages the panel to the sections under the main list

- Expected: after one PgDn the first row under the rule is no longer ` Alt+1..4 tabs`, so the panel moved by a page of rows at once.
- Expected: the sections the list holds are drawn as a bold heading above the keys it heads: ` Typing a message` above the typing keys, and ` Choosing a bot` above ` Enter choose`.
- Expected: keep pressing PgDn and the ` Command menu` heading comes into view with its own keys under it, ` Enter select`, ` Esc close` and ` y run`.
- Expected: once the last page is reached, another PgDn leaves the frame unchanged, because the scroll stops where a whole page of rows still fits.

### Turn 3 -- `?`, Esc and Ctrl+C each close the panel

- Expected: `?` closes the panel and the frame returns to the Chat pane with the composer row ` ❯ Enter to type`.
- Expected: `?` again opens it at its first row, ` Alt+1..4 tabs` under the rule, so the panel reopens at the top and not where the last page left it.
- Expected: `Esc` closes it, and the frame holds no rule row and no key row.
- Expected: `?` once more and then Ctrl+C closes it too, and the screen stays: no `Second Ctrl+C quits` appears on the status bar, because Ctrl+C closes the panel there rather than arming the exit.

### Turn 4 -- Alt+1 then `?` lists the Activity tab's keys

- Expected: `Alt+1` selects the Activity tab, which then stands as `1 Activity` on the tab strip's accent chip.
- Expected: `?` opens the panel on that tab's keys, so ` ↑↓ select               Select the row above or below in the list` and ` Enter open              Open the selected row` are listed.
- Expected: paging the whole panel shows no ` b bot`, ` Home End jump` or ` Enter type` row, so the list is the Activity tab's and not the Chat tab's.
- Expected: the status bar is the panel's own again, `↑↓ scroll` first, then `Esc/? close`, then `Ctrl+D exit`, on the one line with no separator between pairs.

### Turn 5 -- `/` opens the command menu with its title, count, filter line and entries

- Expected: `Esc` closes the panel and `Alt+4` returns to the Chat tab, then `/` opens the command menu under one rule: the title row ` Commands` at the panel's first column with `1 of 22` at its last column, a blank row, the filter line ` /`, a blank row, then the entries.
- Expected: the menu lists six verbs, the first marked and selected, ` ❯ run                bots run -- pb-chat`, then `stop` with `bots stop -- pb-chat`, `pause` with `bots pause -- pb-chat`, `resume` with `bots resume -- pb-chat`, `enable` with `bots enable -- pb-chat` and `disable` with `bots disable -- pb-chat`, and after them `print` carries `write this conversation to the shell on exit`.
- Expected: the command entry for the bot follows, `bot` with `go to pb-chat on the Chat tab`, because the chosen bot is one of the checkout's bots.
- Expected: the key entries follow in the key table's order, each name padded into the sheet's name column and its description beside it: `? help` with `Open this list of keys for the tab you are on`, `r refresh` with `Read the tab's data again now`, `Ctrl+F search` with `Search the transcript, then n and N to step`, `Ctrl+O transcript` with `Read the whole transcript full screen`, `Enter type` with `Start typing a message to the bot`, `b bot` with `Choose which bot the chat talks to`, `t title` with `Rename the conversation on screen`, `Ctrl+L redraw` with `Clear the terminal and draw the whole screen again`, `Alt+T theme` with `Pick a theme from a list that previews each one`, `Alt+H highlight` with `Turn code colouring in replies off or back on`, `d detail` with `Open the conversation's fields in a panel under the transcript` `Ctrl+Z suspend` with `Suspend the screen to the shell, fg brings it back`, `Alt+N next waiting` with `Open the next question waiting on you` and `Alt+S health` with `Open the health page: what each bot needs from you`.
- Expected: those twenty-two rows are the whole list, which is the count the title names. A label whose keys run more than one action, such as `Alt+1..4 tabs` or `↑↓ scroll`, is no entry, because one Enter cannot press four tabs or two directions at once.
- Expected: the status bar names the menu's keys on one line, `↑↓ select`, then `type to filter`, `Bksp delete`, `Enter select`, `Esc close` and `Ctrl+D exit`, with no separator between pairs.
- Expected: `Down` moves the mark to the second entry and the title's count becomes `2 of 22`. `Up` puts the mark and the count back to `1 of 22`.

### Turn 6 -- a filter narrows the list and a verb draws a confirm line that Esc cancels

- Expected: type `p`, `a`, `u`: the filter line reads ` /pau`, the title count becomes `1 of 1`, and the one row left is `pause`, drawn as ` ❯ pause    bots pause -- pb-chat` because a one-row list falls back to the sheet's nine-column name floor.
- Expected: the letters the filter matched are drawn in the menu's bold weight, so the row shows why it is listed.
- Expected: `Enter` on that row draws the confirm line under a blank row, ` confirm  Send bots pause -- pb-chat? Nothing is sent before Enter or y.`, and the status bar drops the list's keys for `Enter confirm`, `Esc back` and `Ctrl+C close`, with `Ctrl+D exit` last.
- Expected: nothing else changes: the filter line still reads ` /pau`, the status bar draws no new line, and the bot's pause is not sent, because the line says what it will do and waits.
- Expected: `Esc` cancels it: the confirm row and the blank row above it are gone, the entry row and the filter line ` /pau` stay, and the status bar returns to `↑↓ select`, `type to filter`, `Bksp delete`, `Enter select` and `Esc close`, so the verb ran nothing.
- Expected: `Esc` again closes the menu and the frame returns to the Chat pane.

### Turn 7 -- Ctrl+P opens the same menu

- Expected: Ctrl+P opens the command menu again: ` Commands` with `1 of 22`, the filter line ` /`, and `❯` on `run`.
- Expected: the entries and the status bar are the ones turn 5 read, because the menu is built from the tab the screen is on and Ctrl+P is the same action as `/`.
- Expected: `Esc` closes it and the frame returns to the pane.

### Turn 8 -- Ctrl+C draws its hint, another key clears it, and the second press leaves

- Expected: the screen is on the Chat tab with no panel open, so the exit is armed on the tab the run started on.
- Expected: the first Ctrl+C draws `Second Ctrl+C quits` at the right end of the status bar and the screen stays, so one press of the exit key never leaves.
- Expected: `q` clears it: the status bar no longer reads `Second Ctrl+C quits`, and the rest of the frame is unchanged, because `q` binds no row in this context.
- Expected: Ctrl+C twice in a row, the second press inside the two seconds the hint stands, closes the screen and returns to the shell with `screen exit=0`.
- Expected: the read steps then print `0` for the pause switch count and a transcript whose `"messages"` array is empty, so neither the cancelled verb nor the cancelled menu sent anything to the bot.

### Expected

- The help panel opens on the Chat tab with ` Alt+1..4 tabs` under its rule, no title row, the Chat rows `Enter type`, `b bot`, `Home End jump` and `Ctrl+P commands` in the list, and the panel's own keys on the status bar.
- PgDn moves the list by a page and the `Typing a message`, `Choosing a bot` and `Command menu` headings stand above their keys.
- `?`, Esc and Ctrl+C each close the panel, and Ctrl+C in the panel arms no exit hint.
- On the Activity tab the list holds ` ↑↓ select` and ` Enter open` and no Chat row.
- The menu carries ` Commands` and `1 of 22`, the filter line ` /`, the eight command rows and the fourteen key rows, and its own status bar.
- `Down` and `Up` move the mark and the count between `1 of 22` and `2 of 22`.
- `p a u` narrows the list to ` /pau` with `1 of 1`, Enter draws ` confirm  Send bots pause -- pb-chat? Nothing is sent before Enter or y.`, and Esc removes the line and keeps the menu.
- Ctrl+P opens the same menu, and the second Esc closes it.
- One Ctrl+C draws `Second Ctrl+C quits`, `q` clears it, and Ctrl+C twice closes the screen with `screen exit=0`, no pause switch file and no message.

### Evidence

Each turn's screen text as it appeared: the composer row after Esc, the panel's first row and its Chat rows in turn 1, the changed first row and each section heading in turn 2, the closed and reopened panel in turn 3, the Activity list in turn 4, the full menu with its title, count, filter line and every entry row in turn 5, the mark and count after Down and Up, the ` /pau` filter line, the one-row list, the confirm line and its removal in turn 6, the same menu on Ctrl+P in turn 7, the right end of the status bar after each Ctrl+C and after `q` in turn 8, the shell prompt with `screen exit=0`, and the two read outputs with their exits. The whole terminal transcript of the command block, with every `exit=` line, is the record of the run.

### Pass / Fail

- **Pass**: the panel lists the Chat tab's keys on the Chat tab and the list's keys on the Activity tab, it draws no title row, PgDn moves it, `?`, Esc and Ctrl+C each close it, the menu carries ` Commands` and `1 of 22` with its filter line and its twenty-two rows, Down and Up move the mark and the count, `p a u` narrows the list to `1 of 1`, Enter draws the confirm line, Esc removes it with the menu still open, a second Esc closes the menu, Ctrl+P opens the same menu, one Ctrl+C draws `Second Ctrl+C quits` and `q` clears it, Ctrl+C twice closes the screen with `screen exit=0`, and the reads print `0` pause switches and an empty `"messages"` array.
- **Fail**: the panel names another tab's keys, draws a title row, or fails to page or close on a named key. The menu's count, filter line, entry order or entry row differs from the twenty-two the source builds. The arrows leave the near-match ranking. Enter runs the verb without its confirm line. Esc closes the menu instead of the confirm line. The first Ctrl+C quits, or `q` leaves the hint standing, or the world holds a pause switch file or a message.
- **Skip**: only when no interactive terminal is available, `cargo` is missing, or the release binary fails to build, naming which of the three is the blocker.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is absent. Read the crate list in the phase 003 spec.
2. A compile error: read the error and the file it names before running the screen again.
3. The panel opens on the typing keys instead of the tab's own: the Esc before `?` did not leave typing, so the stack is still the typing context. Read the `Esc leave` row in `keys.rs` and the stack `help_stack` builds.
4. The first row under the rule is a key row that is not ` Alt+1..4 tabs`: the panel is scrolled from an earlier press. Press PgUp to the top, or close and reopen.
5. The Activity tab's list holds ` b bot`: the groups were built for the wrong tab. Read the active-tab checks in `help_groups`.
6. A title row is expected where the panel opens: the crate builds the title in `help_title` and calls it from no draw path, so the panel has no title row. Treat a title row as a change to the crate, not as this run's result.
7. The title's count is not `1 of 22`: one entry the source builds is missing or extra. Read `palette_listed`: six verbs and `print` for the chosen bot, `bot` while the Chat tab draws it, and every key label that resolves to one action.
8. A key entry the source builds is off the panel: the entries do not fit and the panel pages them. Resize to 100x30 or taller, or press Down to walk the window.
9. An extra entry appears for a label whose keys run more than one action: the label's actions were not compared. Read the row merge in `palette_keys`.
10. A verb acts on the first Enter: the confirm branch was skipped, so `PaletteRun` ran the row. Read the `Command::Verb` arm.
11. Esc closes the menu instead of the confirm line: the confirm was never armed, so the key had a menu to close. Read `PaletteBack` and the confirm field the verb sets.
12. A pause switch file exists after the run: the confirm line was answered somewhere. Read the second read step and the state root it searched.
13. The first Ctrl+C quits: the hint was already armed by an earlier press, or the second press came after the two seconds the hint stands. Read the exit arm and the hint lifetime.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/help-and-command-menu.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/help_panel.rs` | Draws the help panel's rule and its paged key rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_panel.rs` | Draws the `Commands` title, the count, the filter line and the entry rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_confirm.rs` | Draws the confirm line the menu shows under its entries |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/palette.rs` | Places both panels and builds the help rows and the confirm text |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/` | Builds the menu entries, the help groups and the title, and arms the exit hint |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/shell.rs` | Sends a confirmed verb |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/` | The palette, help and chat key rows whose labels and actions the menu and panel list |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden/panels.txt` | The drawn frames the expected rows are quoted from |

The menu entry list is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs:128], the key list the menu draws beside its commands is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs:196], the help groups are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/help.rs:58], the help title is built at [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/help.rs:130] and drawn nowhere, the confirmed verb is sent at [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/shell.rs:249], the confirm line Esc cancels is cleared at [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/shell.rs:253], and the exit hint is armed at [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:795].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-065
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/help-and-command-menu.md`
