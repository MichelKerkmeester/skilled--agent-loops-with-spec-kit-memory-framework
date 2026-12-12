---
title: "BOT-067 -- Themes and the theme list"
description: "This scenario proves that each of the four `--theme` values opens the screen in its own inks, that `--theme neon` is refused with `bots-ui: unknown theme: neon (system, dark, light or mono)` and the usage line at exit 2, and that the `Theme` list draws `System`, `Dark`, `Light` and `Mono` with the cursor `❯` on the theme the screen opened in, previews each theme on the whole screen as `Down` moves, puts the opening theme back on `Esc`, keeps `Light` on `Enter`, and offers `Mono` alone while colour is off."
version: 1.0.7.0
---

# BOT-067 -- Themes and the theme list

This document is the execution contract for `BOT-067`. It names the four theme values, the refusal, the keys the list binds and the ink each launch draws, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator opens the screen four times with one theme flag each: `--theme dark`, `--theme light`, `--theme mono`, then `--theme neon`. On each of the first three the operator sends one short chat line so a turn and its facts line are on the screen, then compares the frame against the one before it: the quiet ink, the fills the frame carries, and the colour that is left. The fourth launch is refused before any terminal is opened, and the operator reads the two stderr lines and the exit code. The operator then opens the screen with no flag, leaves the composer with `Esc`, opens the `Theme` list with `Alt+T`, walks the cursor down through every theme with `Down`, puts the opening theme back with `Esc`, and opens the list again to keep `Light` with `Enter`. The last launch sets `NO_COLOR=1`, where the same list offers `Mono` alone. The block ends by reading the conversation the three sends left and the checkout, which holds no change.

### Why This Matters

A theme the operator cannot pick without relaunching is a restart per comparison, and a screen read at an angle in a bright room is one the operator will otherwise abandon. The preview matters because a list that recolours only its own rows tells the operator nothing about the frame they will be reading for an hour, so every arrow repaints the whole screen instead. `Esc` matters because the theme the operator wants back is the one they were just using, not the one the process launched with, and a list that keeps a previewed theme on `Esc` turns a look into a change. The mono list matters because a terminal that cannot show colour must not offer a theme it cannot draw, or the name alone would promise colour a later pick could not deliver.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the four `--theme` values each draw their own inks, that an unknown value is refused with exit 2, and that the theme list previews, restores and keeps a theme and offers `Mono` alone while colour is off.
- Real user request: `Show me the four themes on the real screen, show me a theme name being refused, and let me pick one from the list without relaunching.`
- Prompt: `Show me the four themes on the real screen, show me a theme name being refused, and let me pick one from the list without relaunching.`
- Expected execution process: build the binary, open the screen once per theme flag including the refused one, open it twice with no flag to drive the theme list and the colourless list, then read the conversation and the checkout.
- Expected signals: each launch draws its own quiet ink, its own fills and its own amount of colour; the refusal prints `bots-ui: unknown theme: neon (system, dark, light or mono)` and the usage line with `exit=2`; the list draws the title `Theme` over the rows `System`, `Dark`, `Light` and `Mono` with `❯` on the launch theme, and its status bar names `↑↓ preview`, `Enter keep`, `Esc restore` and `Ctrl+D exit`; `Down` repaints the whole screen; `Esc` gives the opening theme back; `Enter` keeps `Light`; `NO_COLOR=1` draws `❯ Mono` alone; the closing reads hold the three sent lines and no checkout change.
- Desired user-visible outcome: the operator sees four themes as four frames, sees one theme name refused by name, and picks `Light` from a list that previews every theme and gives the opening one back.
- Pass/fail: PASS if each launch draws its theme's inks, the refusal prints both lines with exit 2, the list draws the named rows with the cursor on the launch theme, `Down` repaints the frame, `Esc` restores the opening theme, `Enter` keeps `Light` and a colourless screen offers `Mono` alone. FAIL if two launches draw the same inks, the refusal exits 0 or prints one line, a row or the cursor differs, an arrow recolours the list alone, `Esc` keeps the preview, `Enter` drops the theme, or a colourless screen still offers four themes.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me the four themes on the real screen, show me a theme name being refused, and let me pick one from the list without relaunching.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. Turns 1 to 3 each send one line, so every one of them needs a plain shell.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, and `pbots` and `pui` both read that folder's state root, so nothing here touches the operator's own bots.

> **The size matters.** Resize the terminal to 80 columns by 24 rows before the first turn. The tests that assert the list's rows and its status bar draw at that size, and a body shorter than six rows drops the rule row above the list. The text rows inside a pane are the terminal's rows less four: the strip, the status bar and the pane's top and bottom rows. On a list tab those two rows are the pane's rules. On the Chat tab they are the caption row and one blank row. So 80 columns by 24 rows gives 20 text rows.

> **Option must be Meta.** `Alt+T` is the only key that opens the list, and the screen binds it as Meta and `t`. Where the terminal sends no Meta for Option the list turns are a Skip, and `--theme` is the fallback the README names.

> **A fill needs a colour.** The strip, the status bar and the active tab's chip are fills, so each draws only where the colour tier keeps one. At the 16-word tier a fill falls back to the terminal's own background, and under mono no fill draws at all.

### Commands

Run from the repository root in a POSIX shell. One block, nine turns: the block builds the binary once, opens the screen five times, and reads the conversation and the checkout once every screen has exited. The second block removes the world.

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
# 2. Turn 1: the dark theme. Do the turn in the screen, then press Ctrl+D twice to leave.
pui --theme dark
# 3. Turn 2: the light theme.
pui --theme light
# 4. Turn 3: the mono theme.
pui --theme mono
# 5. Turn 4: a theme name no theme answers to is refused before the terminal opens.
pui --theme neon; echo "exit=$?"
# 6. Turns 5 to 8: the theme list in a default screen.
pui
# 7. Turn 9: the same list while colour is off.
NO_COLOR=1 pui
# 8. Read what the scenario changed: the three sent lines, and a checkout with nothing in it.
pbots chat pb-chat --transcript --json; echo "exit=$?"
git -C "$W/checkout" status --porcelain; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- `--theme dark` draws the dark sheet

- Action: launch with `pui --theme dark` at 80 columns by 24 rows. The screen opens on the Chat tab and its first read hands the composer the keys, so wait until the composer's one row reads `❯   Message pb-chat`, type `theme dark`, then press `Enter`. Wait for the reply `stub done`, then press `Ctrl+D` twice to leave.
- Expected: the quiet ink is the dark sheet's inactive grey: the terminal's own ink at the 16-word tier, colour 246 at the 256 table and `#999999` at 24-bit (`src/style/sheet.rs:18`). The muted facts line under each turn, the status bar's quiet labels, the hints and the tab labels at rest are where it shows.
- Expected: the frame is the one plain `pui` draws on a dark page or on a terminal that reports no page, because the dark theme is the system sheet as written (`DARK = SHEET`, `src/style/sheet.rs:226`). Only a terminal that reports a light page tells the two apart, because there the system theme takes the light sheet.
- Expected: the operator's turn and the muted facts line under it stand on the page with no fill behind them, as they do in the system theme, because the transcript draws plain text in the open chat pane, which draws no rule, and no theme adds a band behind a turn.
- Expected: every glyph (`❯`, `─`, `→`) and every label is the one the system theme draws, because a theme changes what a cell is painted with and never what it says.
- Expected: the reply to `theme dark` reads `stub done`.

### Turn 2 -- `--theme light` darkens the quiet text and keeps the turn on the page

- Action: launch with `pui --theme light`, type `theme light` once the composer reads `❯   Message pb-chat`, press `Enter`, wait for `stub done`, then press `Ctrl+D` twice.
- Expected: the quiet ink darkens: black at the 16-word tier, colour 242 at the 256 table, `#6b6963` at 24-bit, and no cell of the frame draws in DarkGray at any tier.
- Expected: the operator's turn draws no band in the light theme either, because the transcript draws plain text in the open chat pane, which draws no rule, so the accent bar `▎` in front of the turn and the muted facts line under it are what tell it from the reply.
- Expected: the active tab's solid chip is the quickest place to see the sheet change, because the chip is the one solid fill on a frame that holds no list: near-black words on the light grey `#e7e6e1` here, where the dark sheet draws white on `#505050`.
- Expected: the reply reads `stub done`, and the words and glyphs are the ones Turn 1 drew.

### Turn 3 -- `--theme mono` keeps every glyph and drops every colour

- Action: launch with `pui --theme mono`, type `theme mono`, press `Enter`, wait for `stub done`, then press `Ctrl+D` twice.
- Expected: no cell of the frame carries a colour, so every mark and every weight does the work: the bold tab label with no chip behind it, the composer's `❯` prompt, the turn's `▎` bar and the state glyphs are all the ones Turn 1 drew.
- Expected: the fills the two themes before it painted are gone from the strip, the status bar and the active tab's chip, and no band stands behind the operator's turn, so the accent bar `▎` in front of the turn and the muted facts line under it carry it alone.
- Expected: the reply reads `stub done`, and the words are the ones the two themes before it drew.

### Turn 4 -- `--theme neon` is refused with the theme's own usage line

- Action: run `pui --theme neon` from the shell, with no turn inside the screen.
- Expected: the first stderr line reads `bots-ui: unknown theme: neon (system, dark, light or mono)`, so the refusal quotes the value the operator typed and names the four values the flag takes.
- Expected: the second stderr line reads `usage: bots-ui --repo <path> --skilled-tree <path> [--mono] [--ascii] [--bell] [--bell-failed] [--no-mouse] [--no-motion] [--nerd-font] [--theme system|dark|light|mono] | --version`.
- Expected: the process exits 2, so the block prints `exit=2`. The refusal happens while argv is parsed, before the terminal is opened, so the shell comes back with the terminal untouched and no screen is drawn.

### Turn 5 -- `Alt+T` opens the Theme list while Inbox is active

- Action: launch with `pui` alone, at 80 columns by 24 rows. The screen opens on the Chat tab and the composer takes the keys, so press `Esc`, then `Alt+2` to select Inbox and `Alt+T` with Option held.
- Expected: while the composer holds the keys the Chat context is the only one bound and it binds `Esc leave` with no `Alt+T`, so `Esc` has to come first. After `Esc` the composer's one row reads `❯ Enter to type` and the main context takes the keys. `Alt+2` selects Inbox before the theme shortcut is used.
- Expected: the tab bar still marks Inbox as active when the overlay opens. `Alt+T` opens the Theme list over Inbox and does not change the active tab.
- Expected: `Alt+T` docks the list at the bottom of the main pane under a rule row, and it draws the title `Theme` over the four theme rows `System`, `Dark`, `Light` and `Mono`.
- Expected: the cursor `❯` sits on `System`, because the list opens on the theme the screen draws and this screen launched with no flag, so `System` is the launch theme.
- Expected: the status bar now names `↑↓ preview`, `Enter keep`, `Esc restore` and `Ctrl+D exit` in place of the tab keys, so the keys the list binds are written where the operator looks for them.

### Turn 6 -- Down previews each theme on the whole screen

- Action: press `Down` three times, watching the frame rather than the list alone, then press `Up` once.
- Expected: the cursor walks `❯ Dark`, then `❯ Light`, then `❯ Mono`, and each step repaints the whole screen in the theme under it: dark draws the inactive grey quiet ink of the system sheet, light darkens it, and mono drops every colour.
- Expected: the operator's turn from Turn 3 stays where it is and keeps its words, so the same turn is the thing compared at every preview. It stands on the page in every theme, so the ink and the fills around it are what each preview changes.
- Expected: the list keeps its rule row, its `Theme` title and its four theme rows at every step, and the cursor's row is always drawn, so the theme the screen draws is always the theme the list says it is.
- Expected: the `Up` at the end walks the cursor back to `❯ Light`, so the last preview on screen is the light frame.

### Turn 7 -- Esc puts back the theme the list opened on

- Action: press `Esc`.
- Expected: the list closes and the screen returns to `System`, the theme it drew when the list opened, so the quiet ink and the active tab's chip go back to what the system sheet gives them on the page the terminal reported.
- Expected: the list's rows go with it, leaving the Inbox pane active. The status bar goes back to the tab keys because the list's context is gone with the list.
- Expected: the previewed `Light` is not kept, so the frame is the one `Alt+T` covered.

### Turn 8 -- Alt+T again, Light under the cursor, Enter keeps it

- Action: after `Esc` returned to Inbox, press `Alt+T` again, press `Down` twice, then press `Enter`.
- Expected: the cursor opens on `System` again, because the screen draws that theme again after the restore and the list opens on the theme the screen draws.
- Expected: after the two `Down` presses the whole screen is the light frame and the cursor's row reads `❯ Light`.
- Expected: `Enter` closes the list and keeps `Light`, so the quiet ink stays dark, the active tab's chip stays filled and the status bar goes back to the tab keys. The kept theme is screen state, so no file is written and the next launch draws `System` again.

### Turn 9 -- `NO_COLOR=1` offers Mono alone

- Action: press `Ctrl+D` twice to leave the screen, launch `NO_COLOR=1 pui`, press `Esc`, then `Alt+T`.
- Expected: the whole frame draws with no colour, because `NO_COLOR` set to a value that is not empty forces mono, and that mono wins over any theme.
- Expected: the list draws `Theme` and one row, `❯ Mono`, because a colourless screen offers the one theme it can draw and names it under the cursor.
- Expected: press `Ctrl+D` twice to leave. `Ctrl+D` is the exit key in the list's context too, so the list does not hold the screen open.
- Expected: back in the shell, `pbots chat pb-chat --transcript --json` lists the three lines this scenario sent (`theme dark`, `theme light`, `theme mono`) with their `stub done` replies, and `exit=0`.
- Expected: `git -C "$W/checkout" status --porcelain` prints nothing with `exit=0`, so a theme is screen state alone and no launch or key wrote a file.

### Expected

- Four theme launches, three of them drawing their own quiet ink, their own fills and their own amount of colour, and the fourth refused.
- `bots-ui: unknown theme: neon (system, dark, light or mono)` and the usage line, both on stderr, with `exit=2`.
- The list's title and its four theme rows with `❯` on the theme the screen drew when the list opened, and the status bar `↑↓ preview   Enter keep   Esc restore   Ctrl+D exit`.
- An arrow moving the cursor repaints the whole screen, and the cursor's row is drawn at every step.
- `Esc` gives back the theme the list opened on, and `Enter` keeps the theme under the cursor.
- `NO_COLOR=1` draws the list with `Mono` alone and no colour anywhere in the frame.
- The conversation holds the three sent lines with their replies, and the checkout holds no change.

### Evidence

Copy the frame from each of the three theme launches with the operator's turn on screen, so the three quiet inks and the three sets of fills can be compared side by side. Keep both stderr lines from Turn 4 with `exit=2`. Copy the list with `❯ System` at Turn 5, the same list with `❯ Light` at the end of Turn 6, the restored frame at Turn 7, the light frame after `Enter` at Turn 8 and the single `❯ Mono` row at Turn 9. Keep the transcript read with its three lines and its `exit=0`, and the empty `git status` with its `exit=0`.

### Pass / Fail

- **Pass**: each of the four `--theme` values behaves as its turn names, the refusal prints both lines with exit 2 before the terminal opens, the list draws the five named rows with the cursor on the launch theme, an arrow repaints the frame, `Esc` restores the opening theme, `Enter` keeps `Light`, a colourless screen offers `Mono` alone, and both closing reads land as named.
- **Fail**: two launches draw the same inks, the refusal exits 0 or prints one line, a row, the title or the cursor differs from the turn, an arrow recolours the list alone, `Esc` leaves the preview on screen, `Enter` drops the theme, a colourless screen still offers four themes, or a launch writes a file.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.
- **Skip**: the list turns alone, 5 to 8 and the list half of 9, when the terminal sends no Meta for Option, so `Alt+T` never reaches the screen. The four `--theme` turns still run, `--theme system|dark|light|mono` is the fallback the README names, and the command menu's `Alt+T theme` entry is the other way in. Name the terminal as the environment cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the 020 terminal UX build spec before running any turn.
2. `bots-ui: unknown option: --theme`: the release binary predates the flag. Rebuild with the block's first command and print its `--version` line.
3. Two theme launches look identical: `--theme dark` and plain `pui` draw the same sheet on a dark page or a terminal that reports no page, so that pair matching is expected. Any other pair matching means the terminal reports the 16-word tier, where a fill falls back to the terminal's own background and the quiet ink is the terminal's own ink. Set `COLORTERM=truecolor` before `pui` or compare at a terminal that takes the 256 table.
4. No fill shows on any theme: the strip, the status bar and the active tab's chip are fills, and a fill shows only where the tier keeps one, so a 16-word tier falls back to the terminal's own background and mono drops every fill. Compare at 256 colours with no `--mono`.
5. `pui --theme neon` opens the screen: the value is not checked. Read the `--theme` arm of the argument parser and confirm the theme's own parse refuses a value it does not name.
6. The refusal prints the first line but exits 0: the parse error arm returns a clean code. Read that arm and return 2.
7. `Alt+T` does nothing at all: the terminal sends no Meta for Option. Press `/`, type `theme` and press `Enter`, which opens the same list from the command menu, and read the `Alt+T` row of the KEYS table against the terminal's Meta setting.
8. `Alt+T` does nothing while the command menu, the help panel, a prompt or the composer holds the keys: each of those contexts takes the keys and none of them binds `Alt+T`. Close it with `Esc` and press `Alt+T` again.
9. The frame draws `>` in place of `❯` and `-` in place of `─`: the screen is in an ASCII frame. Run without `--ascii`.
10. A `Down` press moves the cursor and repaints nothing: the preview writes the theme into the screen state, which the draw reads once per frame. Read the list's arrow arm and the draw's theme read.
11. `Esc` leaves the previewed theme on screen: the list kept no opening theme. Read the restore arm and confirm it writes back the theme saved when the list opened.
12. `NO_COLOR=1` still offers four rows: the mono flag never reached the screen, because the value has to be set for the function call itself. Confirm `NO_COLOR=1` prefixes `pui` and that stdout is a terminal, since a piped screen forces mono as well.
13. `--theme mono` alone still offers four rows: a mono theme draws without colour but does not force mono, so the list keeps all four. Use `--mono` or `NO_COLOR` where the shortened list is the thing being shown.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/themes-and-theme-list.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` | The `--theme` flag, its four values, the refusal message, the usage line and exit 2, and `NO_COLOR` forcing mono |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/look.rs` | `ThemeName`, its four labels, and the look that drops every colour under mono |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs` | The system sheet, the `DARK` and `LIGHT` sheets and `sheet_for` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs` | The theme list state and the choices it offers |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs` | The preview, keep and restore arms |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/theme_list.rs` | The `Theme` title and the marked theme rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The operator turn's line and its `▎` accent bar, drawn on the page at every tier |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs` | The `Alt+T` row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/theme.rs` | The list's `↑↓ preview`, `Enter keep` and `Esc restore` rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | `Esc leave` on the Chat tab |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/mod.rs` | The theme the frame draws with, read once per frame |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs` | `colour_off` taken from the mono flag, and the launch theme kept beside it |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes.rs` | The theme tests: the four values, the refusal, the light and dark inks, mono, the preview and restore, and the list's rows |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/end_to_end.rs` | The list opening on the launch theme, and a mono start offering `Mono` alone |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` | The `--theme` row and the `Alt+T` row of the KEYS table |

The four `--theme` values, the list's preview and the mono-first rule are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:98]. The order in which mono beats a theme, and the list then showing Mono only, is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:122], and the same rule stated for a terminal that draws no colour is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:246]. The two quiet greys and the restore of the opening theme rather than the launch theme are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:155].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-067
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/themes-and-theme-list.md`
